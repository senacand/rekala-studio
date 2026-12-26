# SPDX-License-Identifier: MPL-2.0
"""FBX adapter. All native lifetime is confined to loading.
No external references, texture searches, scene scripts or exporters are invoked.
"""
import numpy as np
from studio_import import basis4, clean, distinct, hierarchy, safe_texture, skeleton
from studio_geometry import Model, Mesh, normals


def matrix(v):
    result=np.eye(4)
    result[:3]=np.asarray(v).T
    return result


def faces_to_tris(faces,materials):
    """Expand the corner stream. Retain FBX's discontinuous per-corner UVs."""
    sizes=faces[:,1].astype('i4')
    repeats=np.maximum(0,sizes-2)
    if repeats.sum()>6000000:raise ValueError('Too many triangles. Split the model first.')
    starts=np.repeat(faces[:,0].astype('i4'),repeats)
    index=np.arange(len(starts),dtype='i4')-np.repeat(np.cumsum(repeats)-repeats,repeats)
    triangles=np.stack([starts,starts+index+1,starts+index+2],axis=1)
    return triangles,np.repeat(materials,repeats)


def skin_data(skin,hold,bones):
    clusters=hold(list(skin.clusters))
    slots=[hold(c.bone_node) for c in clusters]
    if not slots or any(x is None for x in slots):raise ValueError('Broken FBX skin binding.')
    slots=np.array([x.typed_id for x in slots],dtype='i4')
    bones.update(map(int,slots))
    bind=np.stack([matrix(c.geometry_to_bone) for c in clusters])
    vertex=np.asarray(hold(skin.vertices))
    weights=np.asarray(hold(skin.weights))
    # ufbx sorts influences from largest to smallest.
    ids=vertex[:,0,None].astype('i4')+np.arange(4)
    valid=np.arange(4)<vertex[:,1,None]
    result=np.zeros((*ids.shape,2))
    if len(weights):result[valid]=weights[ids[valid]]
    joint,basis=basis4(result[:,:,0],result[:,:,1],len(slots))
    return joint,basis,slots,bind


def material_data(material,hold):
    pbr=hold(material.pbr)
    base=hold(pbr.base_color)
    values=base.value_vec4 if base.has_value else (1.,1.,1.,1.)
    rgba=(*np.power(np.clip(values[:3],0.,1.),1/2.2),float(values[3]) if base.value_components==4 else 1.)
    texture=hold(base.texture)
    image=safe_texture(bytes(texture.content)) if texture and texture.content else None
    return rgba,image


def load_fbx(path):
    try:import ufbx
    except ImportError:raise ValueError('Missing the FBX reader. Repair the Rekala Studio runtime.') from None
    # ufbx uses borrowed references. Retain all intermediate native owners
    # until the final geometry, bindings and texture bytes have been copied.
    refs=[]
    def hold(x):
        refs.append(x)
        return x
    scene=hold(ufbx.load_file(str(path),file_format=ufbx.FileFormat.FBX,
        ignore_animation=True,generate_missing_normals=True,clean_skin_weights=True,
        load_external_files=False,node_depth_limit=512,normalize_normals=True,
        geometry_transform_handling=ufbx.GeometryTransformHandling.HELPER_NODES,
        target_axes=ufbx.axes_right_handed_y_up,target_unit_meters=1.0))
    nodes=hold(list(scene.nodes))
    if not nodes or len(nodes)>100000:raise ValueError('Invalid number of FBX nodes.')
    parents=[n.parent.typed_id if n.parent is not None else -1 for n in nodes]
    order=hierarchy(parents)
    local=np.stack([matrix(n.node_to_parent) for n in nodes])
    bones={n.typed_id for n in nodes if hold(n.bone) is not None}
    parts=[];morphs=[];vertices=0;morph_bytes=0;materials={}
    for mesh in hold(list(scene.meshes)):
        instances=hold(list(mesh.instances))
        if not instances or not mesh.num_triangles:continue
        vertices+=mesh.num_indices*len(instances)
        if vertices>6000000:raise ValueError('Too many polygon corners. Split this FBX into smaller files.')
        def attribute(key):
            attr=hold(getattr(mesh,'vertex_'+key))
            if not attr.exists:return None,None
            values=np.array(hold(attr.values),dtype='f4',copy=True)
            ids=np.fromiter(hold(attr.indices),dtype='i4')
            if not np.isfinite(values).all():raise ValueError('Invalid '+key+' in FBX.')
            return values,ids
        pos,pid=attribute('position')
        norm,nid=attribute('normal')
        uv,uid=attribute('uv')
        if uv is not None:uv[:,1]=1.-uv[:,1]
        faces=np.asarray(hold(mesh.faces))
        mats=np.fromiter(hold(mesh.face_material),dtype='i4')
        if len(mats)==0:mats=np.zeros(len(faces),'i4')
        triangles,slots=faces_to_tris(faces,mats)
        skins=hold(list(mesh.skin_deformers))
        skin=skin_data(skins[0],hold,bones) if skins else None
        changes={}
        for blend in hold(list(mesh.blend_deformers)):
            for channel in hold(list(blend.channels)):
                shape=hold(channel.target_shape)
                if not shape or not shape.num_offsets:continue
                ids=np.fromiter(hold(shape.offset_vertices),dtype='i4')
                dp=np.asarray(hold(shape.position_offsets),dtype='f4')
                dn=np.asarray(hold(shape.normal_offsets),dtype='f4')
                changes[len(morphs)]=(ids,dp,dn if len(dn) else None)
                morphs.append(distinct(clean(channel.name or shape.name,'Shape '+str(len(morphs)+1)),morphs))
        for slot in np.unique(slots):
            corners,indices=np.unique(triangles[slots==slot].ravel(),return_inverse=True)
            indices=indices.ravel().astype('i4')
            cp=pid[corners];position=pos[cp]
            normal=norm[nid[corners]] if norm is not None else normals(position,indices)
            tex=uv[uid[corners]] if uv is not None else np.zeros((len(cp),2),'f4')
            binding=(skin[0][cp],skin[1][cp],skin[2],skin[3]) if skin else None
            deltas={}
            for index,(ids,dp,dn) in changes.items():
                # Copy only the material parts affected by this shape.
                lookup=np.full(len(pos),-1,'i4');lookup[ids]=np.arange(len(ids))
                pick=lookup[cp];changed=pick>=0
                if not changed.any():continue
                morph_bytes+=position.nbytes*(1+int(dn is not None))
                if morph_bytes>1200000000:raise ValueError('Morph data exceeds the import budget.')
                def spread(vector):
                    a=np.zeros_like(position)
                    a[changed]=vector[pick[changed]]
                    return a
                deltas[index]=(spread(dp),spread(dn) if dn is not None else None)
            for instance in instances:
                m=Mesh(position,normal,tex,indices,node=instance.typed_id,skin=binding,morphs=deltas)
                source=hold(instance.materials) if len(instance.materials) else hold(mesh.materials)
                if 0<=slot<len(source):
                    material=hold(source[int(slot)])
                    if material.typed_id not in materials:materials[material.typed_id]=material_data(material,hold)
                    m.rgba,m.image=materials[material.typed_id]
                    if m.rgba[3]<.999:m.mode='BLEND'
                parts.append(m)
    if not parts:raise ValueError('No mesh in the FBX file.')
    names,par,controls=skeleton([n.name for n in nodes],parents,order,bones)
    return Model(parts,names,par,morphs,local,np.diag([1.,1.,-1.,1.]),order,controls)
