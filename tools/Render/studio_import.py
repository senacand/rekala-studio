# SPDX-License-Identifier: MPL-2.0
"""Read local media without running extensions, resolving URIs, or altering originals.

The inspector probe and the render worker use the same parser, so joint and
shape indices cannot diverge. Model files must contain their own buffers.
"""
from pathlib import Path
import base64, io, json, re, struct, sys
if __name__=='__main__':sys.path.insert(0,str(Path(__file__).resolve().parent))
import numpy as np
from PIL import Image,ImageFont
from studio_geometry import Model,Mesh,normals

def clean(name,fallback):
    return re.sub(r'[\x00-\x1f<>]+',' ',str(name or '')).strip()[:54] or fallback

def distinct(name,items):
    base=name;n=1
    while name in items:
        n+=1;name=base[:48]+' '+str(n)
    return name

def skeleton(nodes,parents,order,bones):
    names=[];relative=[];indices=[];slots={}
    for i,parent in order:
        if i not in bones:continue
        slots[i]=len(indices)
        while parent>=0 and parent not in slots:parent=parents[parent]
        relative.append(slots.get(parent,-1));indices.append(i)
        names.append(distinct(clean(nodes[i],'Bone '+str(i+1)),names))
    return names,relative,indices

def hierarchy(parents):
    children={}
    for i,p in enumerate(parents):children.setdefault(p,[]).append(i)
    queue=[(i,-1) for i in children.get(-1,())]
    for i,p in queue:queue.extend((j,i) for j in children.get(i,()))
    if len(queue)!=len(parents):raise ValueError('Invalid or cyclic node hierarchy.')
    return queue

def local_matrix(node):
    if 'matrix' in node:return np.array(node['matrix'],float).reshape(4,4).T
    x,y,z,w=node.get('rotation',[0,0,0,1])
    mat=np.eye(4)
    mat[:3,:3]=np.array([[1-2*(y*y+z*z),2*(x*y-z*w),2*(x*z+y*w)],
        [2*(x*y+z*w),1-2*(x*x+z*z),2*(y*z-x*w)],
        [2*(x*z-y*w),2*(y*z+x*w),1-2*(x*x+y*y)]])*node.get('scale',[1.,1.,1.])
    mat[:3,3]=node.get('translation',[0.,0.,0.])
    return mat

def safe_texture(data):
    if not data:return None
    with Image.open(io.BytesIO(data)) as im:
        if im.width*im.height>33554432 or max(im.size)>16384:raise ValueError('Model texture is too large.')
        im.verify()
    return data

def basis4(joints,weights,limit):
    if not np.isfinite(weights).all() or weights.min()<0 or joints.min()<0 or joints.max()>=limit:raise ValueError('Invalid skin weights.')
    if weights.shape[1]>4:
        order=np.argsort(-weights,axis=1)[:,:4]
        joints=np.take_along_axis(joints,order,1);weights=np.take_along_axis(weights,order,1)
    total=weights.sum(axis=1,keepdims=True)
    return joints.astype('i4'),(weights/np.maximum(total,1e-8)).astype('f4')

class BinaryScene:
    def __init__(self,path):
        data=path.read_bytes()
        magic,version,total=struct.unpack_from('<4sII',data)
        if magic!=b'glTF' or version!=2 or total!=len(data):raise ValueError('Expected a binary glTF 2.0 file.')
        p=12;self.arrays={};self.images={};self.blob=memoryview(b'');self.doc={}
        while p<total:
            length,tag=struct.unpack_from('<I4s',data,p);p+=8
            if length>total-p:raise ValueError('Truncated GLB chunk.')
            if tag==b'JSON':self.doc=json.loads(data[p:p+length].rstrip(b' \t\r\n\0').decode('utf-8-sig'))
            if tag==b'BIN\0':self.blob=memoryview(data)[p:p+length]
            p+=length
        if any(k in self.doc.get('extensionsRequired',()) for k in ('KHR_draco_mesh_compression','EXT_meshopt_compression')):
            raise ValueError('Export an uncompressed GLB.')
        if len(self.doc.get('buffers',()))!=1 or 'uri' in self.doc['buffers'][0]:
            raise ValueError('Use a GLB or VRM with embedded buffers.')
        self.morph_bytes=0
    def view(self,index):
        v=self.doc['bufferViews'][index]
        start=v.get('byteOffset',0);stop=start+v['byteLength']
        if start<0 or start>stop or stop>len(self.blob) or v.get('buffer',0)!=0:raise ValueError('Buffer outside file.')
        return self.blob[start:stop],v.get('byteStride')
    def raw(self,index,count,dim,dtype,offset=0):
        raw,step=self.view(index)
        size=np.dtype(dtype).itemsize
        return np.ndarray((count,dim),dtype=dtype,buffer=raw,offset=offset,strides=(step or dim*size,size))
    def access(self,index):
        if index in self.arrays:return self.arrays[index]
        a=self.doc['accessors'][index]
        typ={5120:'i1',5121:'u1',5122:'<i2',5123:'<u2',5125:'<u4',5126:'<f4'}
        dtype=typ[a['componentType']]
        dim={'SCALAR':1,'VEC2':2,'VEC3':3,'VEC4':4,'MAT4':16}[a['type']];size=a['count']
        if size<=0 or size>24000000 or size*dim>48000000:raise ValueError('Model accessor exceeds the supported size.')
        if 'bufferView' in a:value=self.raw(a['bufferView'],size,dim,dtype,a.get('byteOffset',0))
        else:value=np.zeros((size,dim),dtype=dtype)
        if 'sparse' in a:
            s=a['sparse'];i=s['indices'];v=s['values']
            ids=self.raw(i['bufferView'],s['count'],1,typ[i['componentType']],i.get('byteOffset',0)).ravel()
            value=value.copy()
            value[ids]=self.raw(v['bufferView'],s['count'],dim,dtype,v.get('byteOffset',0))
        if a.get('normalized') and np.issubdtype(value.dtype,np.integer):
            value=np.maximum(-1.,value.astype('f4')/np.iinfo(value.dtype).max)
        if not np.isfinite(value).all():raise ValueError('Model has non-finite values.')
        self.arrays[index]=value
        return value
    def texture(self,index):
        key=self.doc['textures'][index].get('source')
        if key is None:raise ValueError('Use PNG or JPEG textures in the model.')
        if key not in self.images:
            im=self.doc['images'][key]
            if 'bufferView' in im:raw=self.view(im['bufferView'])[0].tobytes()
            elif im.get('uri','').startswith('data:image/'):raw=base64.b64decode(im['uri'].split(',',1)[1],validate=True)
            else:raise ValueError('Embed image files when exporting your model.')
            self.images[key]=safe_texture(raw)
        return self.images[key]
    def parse(self):
        doc=self.doc
        nodes=doc['nodes']
        if len(nodes)>16384:raise ValueError('Too many nodes.')
        parents=[-1]*len(nodes)
        for i,n in enumerate(nodes):
            for k in n.get('children',()):
                if k<0 or k>=len(nodes) or parents[k]!=-1:raise ValueError('Check node hierarchy.')
                parents[k]=i
        order=hierarchy(parents)
        roots=set(doc.get('scenes',[{}])[doc.get('scene',0)].get('nodes',[]))
        active=set(i for i,p in order if p==-1 and (not roots or i in roots))
        for i,p in order:
            if p in active:active.add(i)
        local=np.array([local_matrix(n) for n in nodes])
        if not np.isfinite(local).all():raise ValueError('Invalid node transforms.')
        skins=[];bones=set()
        for skin in doc.get('skins',()):
            slots=np.array(skin['joints'],dtype='i4')
            if len(slots)==0 or slots.min()<0 or slots.max()>=len(nodes):raise ValueError('Invalid joints.')
            bones.update(int(i) for i in slots)
            ibm=self.access(skin['inverseBindMatrices']).reshape(-1,4,4).transpose(0,2,1) if 'inverseBindMatrices' in skin else np.repeat(np.eye(4)[None],len(slots),axis=0)
            if len(ibm)!=len(slots):raise ValueError('Bind matrix count does not match joints.')
            skins.append((slots,ibm))
        parts=[];morphs=[];target_ids={};vertices=0
        for i,node in enumerate(nodes):
            if i not in active or 'mesh' not in node:continue
            body=doc['meshes'][node['mesh']]
            for prim in body['primitives']:
                if prim.get('mode',4)!=4:continue
                attr=prim['attributes']
                pos=self.access(attr['POSITION']).astype('f4')
                vertices+=len(pos)
                if vertices>5000000:raise ValueError('Model exceeds five million vertices.')
                idx=self.access(prim['indices']).reshape(-1).astype('i4') if 'indices' in prim else np.arange(len(pos),dtype='i4')
                if idx.min()<0 or idx.max()>=len(pos) or len(idx)%3:raise ValueError('Invalid triangle data.')
                norm=self.access(attr['NORMAL']).astype('f4') if 'NORMAL' in attr else normals(pos,idx)
                uv=self.access(attr['TEXCOORD_0']).astype('f4') if 'TEXCOORD_0' in attr else np.zeros((len(pos),2),'f4')
                if pos.shape!=(len(pos),3) or norm.shape!=pos.shape or uv.shape!=(len(pos),2):raise ValueError('Invalid mesh attributes.')
                m=Mesh(pos,norm,uv,idx,node=i)
                if 'material' in prim:
                    mat=doc['materials'][prim['material']]
                    pbr=mat.get('pbrMetallicRoughness',{})
                    rgba=pbr.get('baseColorFactor',(1.,1.,1.,1.))
                    m.rgba=(*np.power(np.clip(rgba[:3],0.,1.),1/2.2),float(rgba[3]))
                    m.mode=mat.get('alphaMode','OPAQUE');m.cutoff=mat.get('alphaCutoff',.5)
                    if 'baseColorTexture' in pbr:m.image=self.texture(pbr['baseColorTexture']['index'])
                    m.unlit='KHR_materials_unlit' in mat.get('extensions',{})
                if 'skin' in node and 'JOINTS_0' in attr:
                    slots,bind=skins[node['skin']]
                    ids=np.hstack([self.access(attr['JOINTS_'+str(k)]) for k in range(2) if 'JOINTS_'+str(k) in attr])
                    weight=np.hstack([self.access(attr['WEIGHTS_'+str(k)]) for k in range(2) if 'WEIGHTS_'+str(k) in attr])
                    if ids.shape!=weight.shape or len(ids)!=len(pos) or ids.shape[1] not in (4,8):raise ValueError('Check model skin data.')
                    m.skin=(*basis4(ids,weight,len(slots)),slots,bind)
                names=body.get('extras',{}).get('targetNames',[]) or prim.get('extras',{}).get('targetNames',[])
                for j,target in enumerate(prim.get('targets',())):
                    if 'POSITION' not in target:continue
                    key=(node['mesh'],j)
                    if key not in target_ids:
                        name=clean(names[j] if j<len(names) else '', 'Shape '+str(j+1))
                        target_ids[key]=len(morphs);morphs.append(distinct(name,morphs))
                    self.morph_bytes+=pos.nbytes*(1+int('NORMAL' in target))
                    if self.morph_bytes>1200000000:raise ValueError('Morph data exceeds the import budget.')
                    off=self.access(target['POSITION']).astype('f4',copy=False)
                    dn=self.access(target['NORMAL']).astype('f4',copy=False) if 'NORMAL' in target else None
                    if off.shape!=pos.shape or dn is not None and dn.shape!=pos.shape:raise ValueError('Invalid morph target.')
                    m.morphs[target_ids[key]]=(off,dn)
                parts.append(m)
        if not parts:raise ValueError('No triangle meshes in the default scene.')
        names,par,indices=skeleton([n.get('name') for n in nodes],parents,order,bones)
        # The Studio camera looks down positive Z. Keep the file's authored
        # bind transforms intact and convert handedness once at the root.
        root=np.diag([1.,1.,-1.,1.])
        # VRM 0.x faces -Z and VRM 1 faces +Z. Suggest a starting turn on
        # new placements only. Retain bind matrices and authored animation.
        extensions=doc.get("extensions",{})
        turn=180. if "VRM" in extensions and "VRMC_vrm" not in extensions else 0.
        return Model(parts,names,par,morphs,local,root,order,indices,initial_yaw=turn)

def load_model(path):
    ext=path.suffix.lower()
    if ext in ('.vrm','.glb'):return BinaryScene(path).parse()
    if ext=='.fbx':
        from studio_fbx import load_fbx
        return load_fbx(path)
    raise ValueError('Expected a GLB, FBX or VRM model.')

def thumbnail(image):
    import base64,io
    content=io.BytesIO()
    image.convert('RGBA').save(content,format='PNG')
    return base64.b64encode(content.getvalue()).decode('ascii')


def probe(path):
    ext=path.suffix.lower()
    if ext in ('.png','.jpg','.jpeg','.webp'):
        with Image.open(path) as im:
            if im.format not in ('PNG','JPEG','WEBP') or im.width*im.height>33554432 or max(im.size)>16384:
                raise ValueError('Choose a PNG, JPEG or WebP up to 32 megapixels.')
            result=dict(width=im.width,height=im.height)
            im.load()
            im.thumbnail((300,200),Image.Resampling.LANCZOS)
            result.update(thumbnail=thumbnail(im))
            return result
    if ext in ('.ttf','.otf'):
        from PIL import ImageDraw
        font=ImageFont.truetype(str(path),62)
        # Preview text is UI-only. It never becomes a layer in a movie.
        label='Aa 123'
        l,t,r,b=font.getbbox(label)
        sw,sh=r-l,b-t
        if sw>1600 or sh>1600:raise ValueError('Invalid glyph bounds')
        example=Image.new('RGBA',(max(4,sw+16),max(4,sh+16)))
        ImageDraw.Draw(example).text((8-l,8-t),label,font=font,fill=(233,239,250,255))
        example.thumbnail((300,160),Image.Resampling.LANCZOS)
        return dict(width=0,thumbnail=thumbnail(example))
    model=load_model(path)
    return dict(joints=model.names,parents=model.parents,morphs=model.morphs,initialYaw=model.initial_yaw)

if __name__=='__main__':
    try:print(json.dumps(probe(Path(sys.argv[1])),ensure_ascii=False),flush=True)
    except Exception as e:
        print(str(e) or type(e).__name__,file=sys.stderr)
        sys.exit(1)
