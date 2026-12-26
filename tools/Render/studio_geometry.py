# SPDX-License-Identifier: MPL-2.0
"""Portable geometry contract used by importers and the optional script worker. No graphics context."""
from dataclasses import dataclass, field
import numpy as np
from studio_values import euler

@dataclass
class Mesh:
    pos:np.ndarray
    norm:np.ndarray
    uv:np.ndarray
    indices:np.ndarray
    node:int=-1
    rgba:tuple=(1.,1.,1.,1.)
    image:bytes=None
    mode:str='OPAQUE'
    cutoff:float=.5
    skin:object=None
    morphs:dict=field(default_factory=dict)
    unlit:bool=False

@dataclass
class Model:
    parts:list
    names:list
    parents:list
    morphs:list
    local:object
    root:object
    order:list
    controls:list
    initial_yaw:float=0.

    def guides(self,nodes,placement,state,key,j):
        """Live picking in the free editor camera, with axes in the actual key space."""
        xyz=(placement@nodes[self.controls])[:,:3,3]
        result=dict(jointPoints=xyz.astype("f4").ravel().tolist(),jointIndex=-1)
        if not 0<=j<len(self.controls):return result
        i=self.controls[j]
        parent=next(p for index,p in self.order if index==i)
        parent_space=placement@(self.root if parent<0 else nodes[parent])
        # A position channel is a translation in parent space, before rotation.
        # Unity Z-X-Y Euler axes act in successively rotated joint spaces.
        y,x=(state.get(key+'.j'+str(j)+'r'+a,0.) for a in 'yx')
        rest=parent_space[:3,:3]@self.local[i,:3,:3]
        pitch=rest@euler([0,y,0])
        roll=rest@euler([x,y,0])
        rot=np.stack((pitch[:,0],rest[:,1],roll[:,2]))
        result.update(jointIndex=j,
            jointMove=parent_space[:3,:3].T.astype('f4').ravel().tolist(),
            jointSpin=rot.astype('f4').ravel().tolist())
        return result

    def transforms(self,state,key):
        mats=self.local.copy()
        for joint,index in enumerate(self.controls):
            prefix=key+'.j'+str(joint)
            rot=[state.get(prefix+'r'+d,0.) for d in 'xyz']
            xyz=[state.get(prefix+d,0.) for d in 'xyz']
            if any(rot):mats[index,:3,:3]=mats[index,:3,:3]@euler(rot)
            if any(xyz):mats[index,:3,3]+=xyz
        for i,parent in self.order:
            mats[i]=(self.root if parent<0 else mats[parent])@mats[i]
        return mats

def normals(pos,idx):
    tri=idx.reshape(-1,3)
    faces=pos[tri]
    cross=np.cross(faces[:,1]-faces[:,0],faces[:,2]-faces[:,0])
    n=np.zeros_like(pos)
    for i in range(3):np.add.at(n,tri[:,i],cross)
    return n/np.maximum(np.linalg.norm(n,axis=1,keepdims=True),1e-8)

def polygon(data):
    xyz=np.ascontiguousarray(data['vertices'],dtype='f4').reshape(-1,3)
    idx=np.ascontiguousarray(data['triangles'],dtype='i4').reshape(-1)
    if not len(idx) or len(idx)%3 or len(xyz)>4000000 or idx.min()<0 or idx.max()>=len(xyz) or not np.isfinite(xyz).all():
        raise ValueError('Expected finite vertices and valid triangle indices')
    n=np.array(data['normals'],dtype='f4').reshape(xyz.shape) if 'normals' in data else normals(xyz,idx)
    uv=np.asarray(data['uv'],dtype='f4').reshape(-1,2) if 'uv' in data else np.zeros((len(xyz),2),'f4')
    if len(uv)!=len(xyz) or not np.isfinite(n).all():raise ValueError('Check mesh attributes')
    return Mesh(xyz,n,uv,idx)
