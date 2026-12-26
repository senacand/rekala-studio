# SPDX-License-Identifier: MPL-2.0
"""The Stage data model. Evaluates the same keyed properties in Shot, Scene and Export."""
from pathlib import Path
from bisect import bisect_right
from math import cos,sin,tan,atan,radians
import json
import numpy as np

def asset(root,name):
    path=(Path(root)/name).resolve()
    if not path.is_relative_to(root) or not path.is_file():raise ValueError("Unavailable project asset: "+str(name))
    return path

def read(root,name):
    return json.loads(asset(root,name).read_text(encoding='utf-8-sig'))

def norm(v):return v/max(1e-10,np.linalg.norm(v))

def euler(a):
    """Unity's Z-X-Y convention."""
    x,y,z=map(radians,a)
    sx,sy,sz=sin(x),sin(y),sin(z)
    cx,cy,cz=cos(x),cos(y),cos(z)
    return np.array([[cy*cz+sy*sx*sz,-cy*sz+sy*sx*cz,sy*cx],
                     [cx*sz,cx*cz,-sx],[-sy*cz+cy*sx*sz,sy*sz+cy*sx*cz,cy*cx]])

def translate(x,y,z):
    result=np.eye(4);result[:3,3]=[x,y,z]
    return result

class Curve:
    def __init__(self,tr):
        self.name=tr["id"]
        self.mode='hold' if tr.get("hold") else tr.get("curve") or "smooth"
        self.keys=tr.get("keys") or []
        self.times=[k["frame"] for k in self.keys]
        self.base=tr["initial"]
        self.take=None
    def bind(self,c,buffer):
        if not c.get('sampleCount'):return
        if buffer is None:raise ValueError('Missing animation samples')
        self.start=c['sampleFirst']
        self.take=buffer[c['sampleOffset']:c['sampleOffset']+c['sampleCount']]
        if len(self.take)!=c['sampleCount']:raise ValueError('Truncated take for '+self.name)
        keys=c['defaults']
        def signature(k):return tuple(k.get(n,0) for n in ('frame','value','inSlope','outSlope'))
        ref={signature(k):i for i,k in enumerate(keys)}
        original=c.get('curve') or 'smooth'
        match=[ref.get(signature(k),-2) if self.mode==original else -2 for k in self.keys]
        self.exact=[j>=0 for j in match]
        self.linked=[j>=0 and (i+1<len(match) and match[i+1]==j+1 or i+1==len(match) and j+1==len(keys)) for i,j in enumerate(match)]
    def at(self,frame):
        if not self.times:return self.base
        idx=bisect_right(self.times,frame)
        if idx==0:return self.keys[0]["value"]
        if self.take is not None and 0<=frame-self.start<len(self.take):
            if self.linked[idx-1] or self.times[idx-1]==frame and self.exact[idx-1]:return float(self.take[frame-self.start])
        a=self.keys[idx-1]
        if idx==len(self.keys) or self.mode=='hold' or a['frame']==frame:return a['value']
        b=self.keys[idx];dt=b['frame']-a['frame'];u=(frame-a['frame'])/dt
        p=u if self.mode=='linear' else u*u*(3-2*u)
        v=a['value']+(b['value']-a['value'])*p
        if self.mode=="cubic":
            v+=dt*u*(1-u)*((1-u)*a.get("outSlope",0)-u*b.get("inSlope",0))
        return v

def routing(items):
    """The player sends just the current scene. Exports bind the same descriptors once."""
    effects,panels={},{}
    for item in items or ():
        scene=item['scene']
        key=item['id']
        if item.get('panel'):
            panels.setdefault(scene,[]).append(dict(id=key,ranges=item.get('ranges')))
        else:
            params={name:'@'+key+'.'+name for name in item['parameters']}
            effects.setdefault(scene,[]).append(dict(id=key,material=item['material'],ranges=item.get('ranges'),
                mips=item.get('mips',False),uniforms=dict(t='$time',**params)))
    return effects,panels

def export_routing(seq):
    catalog={t['id']:t for t in seq.get('effectTypes') or ()}
    for r in seq.get('rigs',()):
        if not r.get('ownerScene') or r.get('unplaced'):continue
        if r.get('addedPanel'):
            yield dict(scene=r['ownerScene'],id=r['id'],panel=True,ranges=r.get('ranges'))
        elif r.get('effectType'):
            spec=catalog[r['effectType']]
            yield dict(scene=r['ownerScene'],id=r['id'],material=spec['id'],ranges=r.get('ranges'),
                       mips=spec.get('mips',False),parameters=[c['id'] for c in spec['parameters']])

def export_sets(seq):
    """Keep user-camera slots stable, including while the output is muted."""
    rigs=seq.get('rigs',())
    cameras={r['id']:r for r in rigs if r.get('userSet') and r.get('type')=='Camera'
             and r.get('setCamera')==r['id']}
    if not cameras:return
    objects={}
    for r in rigs:
        if r.get('type')=='Mesh' and r.get('setSource') and r.get('setCamera') in cameras:
            objects.setdefault(r['setCamera'],[]).append(dict(id=r['id'],source=r['setSource']))
    for scene in seq.get('scenes') or ():
        keys=[key for key in scene.get('feeds') or () if key in cameras
              and cameras[key].get('ownerScene')==scene['id']]
        if keys:
            yield (scene['first'],scene['last'],scene['id'],
                   [dict(id=key,objects=objects.get(key,[])) for key in keys])

def export_art(seq):
    art={}
    fonts={a['id']:a.get('path') for a in seq.get('library') or () if a['kind']=='font'}
    for r in seq.get('rigs',()):
        if r.get('type')!='Artwork' or not r.get('artKind') or not r.get('ownerScene'):continue
        scene=r['ownerScene']
        art.setdefault(scene,[]).append(dict(id=r['id'],scene=scene,kind=r['artKind'],
            source=r.get('artSource') or '',font=fonts.get(r.get('fontId')),ranges=r.get('ranges')))
    for scene in seq.get('scenes') or ():
        source=scene.get('sourceId') or scene['id']
        if source in art:
            yield scene['first'],scene['last'],scene['id'],[dict(r,scene=scene['id']) for r in art[source]]

def workspace_objects(seq,approved=()):
    if seq.get('stage')!='@studio':return
    files={a['id']:a for a in seq.get('library') or ()}
    rigs={r['id']:r for r in seq['rigs']}
    for sc in seq.get('scenes',()):
        components=[]
        for key in sc['groups']:
            r=rigs[key];src=files.get(r.get('assetId'),{})
            kind={'Camera':'camera','CameraFeed':'feed','Artwork':'art','CameraEffect':'effect'}.get(r['type'],r.get('component'))
            components.append(dict(id=key,kind=kind,set=r.get('setCamera') or '',source=src.get('path'),
                hash=src.get('hash'),material=r.get('effectType'),
                textParams=[p["id"] for p in src.get("parameters") or () if p.get("kind")=="text"],
                allowed=src.get('kind')=='script' and src.get('hash') in approved))
        yield sc,components

class Score:
    def __init__(self,doc,root=None):
        self.doc=doc
        self.curves={t["id"]:Curve(t) for t in doc.get("tracks",())}
        self.labels={t["id"]:t.get("text","") for t in doc.get("tracks",())}
        self.layers={l["id"]:l["enabled"] for l in doc["sequence"].get("layers",())}
        self.defaults={c["id"]:c["start"] for r in doc["sequence"].get("rigs",()) for c in r["channels"]}
        seq=doc['sequence']
        self.effects,self.panels=routing(export_routing(seq))
        self.studio=list(workspace_objects(seq,doc.get('_session',())))
        self.local_clock=seq.get('sourceClock',False) and bool(self.studio)
        self.transitions=seq.get('transitions') or ()
        self.scenes={s['id']:s for s in seq.get('scenes') or ()}
        self.transition_sources={a['id']:dict(id=a['id'],source=a['path'],hash=a['hash'],allowed=a['hash'] in doc.get('_session',()))
            for a in seq.get('library') or () if a.get('kind')=='script' and a.get('scriptType')=='transition'}
        self.userSets=[] if self.studio else list(export_sets(seq))
        self.art=list(export_art(seq))
        self.stack=[(s['first'],s['last'],{g:i for i,g in enumerate(s['groups'])})
                    for s in seq.get('scenes') or () if s.get('hierarchyOrder') or s.get('folderLayout')]
        data=np.fromfile(asset(root,seq['samples']),dtype='<f8') if seq.get('samples') else None
        bounds={}
        base=dict(self.curves)
        for r in seq.get('rigs',()):
            tracks={c['id']:base.pop(c['id']) for c in r['channels']}
            if r.get('unplaced'):continue
            for c in r['channels']:tracks[c['id']].bind(c,data)
            for span in r.get('ranges') or [{'first':0,'last':seq['frames']-1}]:
                bounds.setdefault((span['first'],span['last']),{}).update(tracks)
        self.parts=[(a,b,m) for (a,b),m in bounds.items()]
        self.always=base
        self.active={}
        self.start=self.stop=-1
    def at(self,frame,join=True):
        if not self.start<=frame<self.stop:
            self.active=dict(self.always)
            self.start,self.stop=0,self.doc['sequence']['frames']
            for a,b,m in self.parts:
                if frame<a:self.stop=min(a,self.stop)
                elif frame>b:self.start=max(b+1,self.start)
                else:
                    self.start=max(a,self.start);self.stop=min(b+1,self.stop)
                    self.active.update(m)
        placement=next(((c,rows) for c,rows in self.studio if c['first']<=frame<=c['last']),None)
        local=frame
        if placement and self.local_clock:
            clip=placement[0]
            local=frame-clip['first']+clip.get('sourceIn',0)
        values={name:c.at(local) for name,c in self.active.items()}
        changes={}
        for name,c in self.active.items():
            base=c.take[frame-c.start] if c.take is not None and 0<=frame-c.start<len(c.take) else c.base
            diff=values[name]-base
            if diff:changes[name]=diff
        state=State(frame,values,self.labels,self.layers,self.defaults,changes)
        state.effects,state.panels=self.effects,self.panels
        for a,b,scene,layers in self.art:
            if a<=frame<=b:
                state.userScene=scene
                state.artLayers=layers
                break
        for a,b,scene,sets in self.userSets:
            if a<=frame<=b:
                state.userScene=scene
                state.userSets=sets
                break
        if placement:
            sc,state.components=placement
            state.slots=sc['feeds'];state.targets=sc['targets']
            state.userScene=sc['id'];state.sceneFirst=frame-local if self.local_clock else sc['first']
        state.order=next((order for a,b,order in self.stack if a<=frame<=b),{})
        if join and self.studio:
            tr=next((t for t in self.transitions if t['first']<=frame<=t['last']),None)
            if tr:
                state.transition=tr
                state.transition_source=self.transition_sources.get(tr.get('assetId'))
                after=state.userScene==tr['incoming']
                other=self.scenes.get(tr['outgoing' if after else 'incoming'])
                if other:state.neighbor=self.at(other['last' if after else 'first'],False)
        return state

class State:
    @classmethod
    def live(cls,q):
        state=cls(q["frame"],{t["id"]:t["value"] for t in q["values"]},
                   {t["id"]:t.get("text") or "" for t in q["values"]},
                   {l["id"]:l["enabled"] for l in q["layers"]},{},{t["id"]:t["delta"] for t in q["values"] if t.get("delta")})
        state.effects,state.panels=routing(q.get('routing'))
        state.userScene=q.get('userScene') or ''
        state.userSets=q.get('userSets') or ()
        state.artLayers=q.get('artLayers') or ()
        state.components=q.get('components') or ()
        state.slots=q.get('slots') or ();state.targets=q.get('targets') or ()
        state.sceneFirst=q.get('sceneFirst',0)
        state.poseRig=q.get('poseRig')
        state.poseIndex=q.get('poseIndex',-1)
        if (q.get('transition') or {}).get('kind'):
            state.transition=q['transition']
            state.transition_source=q.get('transitionSource')
            if q.get('blendSample'):state.neighbor=cls.live(json.loads(q['blendSample']))
        if state.userSets:state.defaults={v['id']:v['value'] for v in q.get('setDefaults') or ()}
        state.order={g:i for i,g in enumerate(q.get('sceneOrder') or ())}
        return state
    def __init__(self,frame,values,labels,layers,defaults,changes=None):
        self.changes=changes or {}
        self.order={}
        self.transition=None;self.transition_source=None;self.neighbor=None
        self.userSets=();self.userScene='';self.artLayers=();self.components=();self.sceneFirst=0
        self.frame=frame;self.values=values;self.labels=labels;self.layers=layers;self.defaults=defaults
        self.get=values.get
    def active(self,node):
        if not node.get('first',0)<=self.frame<=node.get('last',2**31):return False
        # Match StudioRouting.For when exporting an entire scene at once.
        # A short-lived camera effect must never fall back to output scope
        # just because its channels are absent outside the rig's active span.
        if node.get('ranges') and not any(r['first']<=self.frame<=r['last'] for r in node['ranges']):return False
        if not self.layers.get(node.get("layer"),True):return False
        ident=node.get("id")
        if ident and not self.get(ident+".visible",1):
            # A compound pass can own a separate, explicitly named bypass
            # image. Keep its slot so it can restore the unfiltered source.
            if node.get('type')!='post' or not node.get('bypassBuffer'):return False
        for key,val in node.get("when",{}).items():
            if isinstance(val,list):
                if self.values[key] not in val:return False
            elif self.values[key]!=val:return False
        return True
    def vec(self,key,axes="xyz",default=0.):
        return np.array([self.get(key+"."+i,default) for i in axes],float)
    def transform(self,id,origin=(0.,0.,0.)):
        out=np.eye(4)
        if not id:return out
        a=self.vec(id,("rx","ry","rz"));s=self.get(id+".scale",1.)
        if s!=1 or a.any():out[:3,:3]=euler(a)*s
        origin=np.array(origin,dtype=float)
        out[:3,3]=origin+self.vec(id)-out[:3,:3]@origin
        return out

def camera(position,target,ratio,vertical=48.,bank=0,near=.05,far=80.,reflect=False):
    eye=np.asarray(position,dtype=float)
    f=norm(np.asarray(target)-eye)
    x=norm(np.cross(f,[0,1,0] if abs(f[1])<.99999 else [0,0,1]))
    y=np.cross(x,f)
    if bank:
        a=radians(bank);x,y=x*cos(a)+y*sin(a),y*cos(a)-x*sin(a)
    view=np.eye(4);view[:3,:3]=np.stack([x,y,-f]);view[:3,3]=-view[:3,:3]@eye
    h=tan(radians(vertical)*.5)
    vp=np.array([[1/ratio/h,0,0,0],[0,1/h,0,0],[0,0,(near+far)/(near-far),2*far*near/(near-far)],[0,0,-1,0]])@view
    # Reflect the projected axis as a whole. A negative focal length alone
    # loses the signs of exact zeros in an axis-aligned camera packet.
    if reflect:vp[0]*=-1
    return vp,eye

def camera_offset(vp,eye,state,id="camera"):
    pos=eye+state.vec(id);angles=state.vec(id,("rx","ry","rz"))
    m=state.get(id+".fov",37.)/37.
    if not angles.any() and np.array_equal(pos,eye) and m==1:return vp,eye
    old=vp[:,:3];vp=vp.copy()
    if np.any(angles):
        f=norm(vp[3,:3]);r=norm(np.cross(vp[1,:3],f));mat=np.column_stack((r,np.cross(f,r),f))
        vp[:,:3]=old@mat@euler(angles).T@mat.T
    vp[:,3]+=old@eye-vp[:,:3]@pos
    if m!=1:
        half=atan(1./np.linalg.norm(vp[1,:3]))
        vp[:2]*=tan(half)/tan(min(radians(86),max(radians(.25),half*m)))
    return vp,pos

def rect(vp,p,size,model=None):
    m=vp if model is None else vp@model
    c=np.asarray(p)
    pts=c+np.array([[x,y,z] for x in [-.5,.5] for y in [-.5,.5] for z in [-.5,.5]])*size
    projected=pts@m[:,:3].T+m[:,3]
    if (projected[:,3]<1e-4).any():return []
    xy=projected[:,:2]/projected[:,3:]*[.5,-.5]+.5
    lo=xy.min(axis=0);hi=xy.max(axis=0)
    return [*lo,*(hi-lo)]
