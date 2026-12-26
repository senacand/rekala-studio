# SPDX-License-Identifier: MPL-2.0
"""Small parametric record player. Distances are in metres, Y points up.
The pivots for the record and the arm stay at their model origins.
"""
from functools import lru_cache
from math import cos, sin, tau, pi, sqrt
import json
import struct
import numpy as np

INK="141626"
BODY="f0482b"
CHROME="dadad5"
GOLD="f6ba63"
PAPER="fff1c9"
EDGE="ab2f22"
BLUE="283acc"
GLOW="9cffe3"


@lru_cache(maxsize=None)
def rgb(code):
    return np.array(list(bytes.fromhex(code)),dtype=float)/255


class Mesh:
    def __init__(self):
        self.vertices=[]
        self.faces=[]

    def ring(self,vertices,previous=None):
        row=len(self.vertices)
        self.vertices.extend(vertices)
        if previous is None:
            return row
        n=len(vertices)
        for j in range(n):
            k=(j+1)%n
            self.faces.extend((previous+j,previous+k,row+j,previous+k,row+k,row+j))
        return row

    def turn(self,x,z,profile,n=128):
        """Revolve a list of radius, height, normal tilt and color stations."""
        last=None
        for r,y,angle,color in profile:
            row=[]
            for j in range(n):
                t=tau*j/n
                c=color(t,j) if callable(color) else rgb(color)
                row.append((x+r*cos(t),y,z+r*sin(t),cos(angle)*cos(t),sin(angle),cos(angle)*sin(t),*c))
            last=self.ring(row,last)

    def dial(self,x,z,r,a,b,col,edge=None,n=64):
        e=edge or col
        d=min(.004,(b-a)*.32,r*.1)
        self.turn(x,z,[(r,a,0,e),(r,b-d,0,e),(r-d,b,pi/2,col),(0,b,pi/2,col)],n)

    def box(self,x,z,w,d,a,b,col,corner=.012,bevel=.005,edge=None):
        r=min(corner,w*.495,d*.495)
        u=min(r*.75,bevel,(b-a)*.4)
        e=edge or col
        last=None
        for radius,h,normal,c in [(r,a,0,e),(r,b-u,0,e),(r-u,b,pi/2,col),(0,b,pi/2,col)]:
            row=[]
            for side,(sx,sz) in enumerate(((1,1),(-1,1),(-1,-1),(1,-1))):
                for j in range(9):
                    t=(side+j/8)*pi/2
                    row.append((x+sx*(w/2-r)+radius*cos(t),h,z+sz*(d/2-r)+radius*sin(t),
                                cos(t)*cos(normal),sin(normal),sin(t)*cos(normal),*rgb(c)))
            last=self.ring(row,last)
        self.faces.extend((last,last+9,last+18,last+18,last+27,last))

    def pipe(self,a,b,r,col,n=24):
        tangent=np.subtract(b,a)
        tangent=tangent/np.linalg.norm(tangent)
        i=np.cross(tangent,[0,1,0])
        i=i/np.linalg.norm(i)
        j=np.cross(tangent,i)
        last=None
        for anchor in (a,b):
            row=[]
            for k in range(n):
                t=tau*k/n
                normal=i*cos(t)+j*sin(t)
                row.append((*(anchor+normal*r),*normal,*rgb(col)))
            last=self.ring(row,last)

    def save(self,path):
        """One interleaved per-vertex design, exported as standard GLB accessors."""
        verts=np.array(self.vertices,dtype="<f4")
        verts[:,[2,5]]*=-1
        arrays=[verts[:,0:3],verts[:,3:6],verts[:,6:9],np.array(self.faces,dtype="<u4")]
        raw=bytearray()
        views,accessors=[],[]
        for i,arr in enumerate(arrays):
            chunk=arr.tobytes()
            views.append(dict(buffer=0,byteOffset=len(raw),byteLength=len(chunk)))
            accessors.append(dict(bufferView=i,count=len(arr),componentType=5125 if i==3 else 5126,
                                  type="SCALAR" if i==3 else "VEC3"))
            raw.extend(chunk)
        accessors[0].update(min=arrays[0].min(0).tolist(),max=arrays[0].max(0).tolist())
        primitive=dict(attributes=dict(POSITION=0,NORMAL=1,COLOR_0=2),material=0,indices=3)
        gltf=dict(asset=dict(version="2.0"),scene=0,scenes=[dict(nodes=[0])],
                  nodes=[dict(name=path.stem,mesh=0)],meshes=[dict(primitives=[primitive])],
                  materials=[dict(name="Enamel",doubleSided=True)],buffers=[dict(byteLength=len(raw))],
                  bufferViews=views,accessors=accessors)
        header=json.dumps(gltf,separators=(",",":")).encode()
        header+=b" "*(-len(header)%4)
        path.write_bytes(struct.pack("<4s4I",b"glTF",2,28+len(header)+len(raw),len(header),0x4e4f534a)
                         +header+struct.pack("<II",len(raw),0x004e4942)+raw)


def deck():
    m=Mesh()
    m.box(.23,0,3.32,2.66,-.33,-.17,INK,.19,.024)
    m.box(.23,0,3.36,2.71,-.20,.015,BODY,.19,.028,EDGE)
    m.box(.23,0,3.28,2.62,.012,.023,"fc5a34",.16)
    m.dial(0,0,1.24,.022,.038,INK,n=160)
    m.dial(0,0,1.203,.035,.103,CHROME,"515369",160)
    m.dial(0,0,1.174,.099,.118,"232539",INK,160)
    # Strobe dots on the rim.
    for j in range(150):
        t=j*tau/150
        m.dial(1.19*cos(t),1.19*sin(t),.007,.102,.105,INK,n=8)
    for x in (-1.29,1.735):
        for z in (-1.16,1.16):
            m.dial(x,z,.032,.022,.031,"c43928",n=16)
            m.dial(x,z,.018,.031,.034,"a22b24",n=16)
            m.box(x,z,.021,.004,.034,.035,INK,.001)
    m.dial(1.32,.76,.292,.023,.072,"303042",INK)
    m.dial(1.32,.76,.272,.071,.097,CHROME,"6d7988")
    m.dial(1.32,.76,.225,.096,.241,INK,"28263d")
    for j in range(18):
        t=(j+1)*pi/19+.12
        m.dial(1.32+.25*cos(t),.76+.25*sin(t),.006,.098,.101,"464861",n=8)
    m.box(1.51,-.415,.37,1.26,.022,.029,"cb3427",.035)
    m.box(1.51,-.415,.334,1.21,.027,.034,INK,.03)
    for j in range(21):
        m.box(1.43,-.91+.05*j,.091 if j%5==0 else .04,.008,.034,.035,PAPER,.002)
    m.box(1.57,-.408,.032,1.06,.034,.036,"505065")
    m.box(1.55,-.594,.21,.13,.035,.106,CHROME,.015,edge="687284")
    m.box(1.55,-.594,.175,.014,.106,.109,INK,.002)
    m.dial(-1.065,-1.005,.192,.023,.035,INK)
    m.dial(-1.065,-1.005,.165,.034,.099,PAPER,CHROME)
    m.dial(-1.065,-1.005,.132,.099,.103,CHROME)
    m.dial(-1.065,-1.005,.115,.102,.105,PAPER)
    m.box(-1.065,-.921,.013,.071,.105,.106,INK,.003)
    for j in range(5):
        m.box(-1.156+.045*j,.94,.024,.303,.023,.03,INK,.012)
    m.box(1.52,.34,.254,.047,.023,.033,INK,.018)
    m.box(1.52,.34,.218,.018,.033,.036,GLOW,.008)
    return m


def vinyl():
    m=Mesh()
    m.dial(0,0,1.145,0,.027,INK,"212333",n=224)
    # Grooves have two subtly different normal angles. A band catches light
    # when the camera moves. Wider lead-outs separate the four tracks.
    def ink(t,j):
        beam=abs(cos(t-1.07))**16
        return rgb("191c30")+beam*rgb("243055")
    rows=[]
    for j in range(94):
        r=1.134-j*.00775
        gap=j in (0,1,24,25,52,53,80,81,92,93)
        rows.extend([(r,.028,pi*.53,"465170" if gap else ink),
                     (r-.003,.029,pi*.457,"21243b" if gap else ink)])
    m.turn(0,0,rows,n=192)
    m.dial(0,0,.404,.029,.032,INK,n=144)
    m.dial(0,0,.382,.032,.035,PAPER,n=144)
    m.dial(0,0,.364,.035,.036,BODY,n=144)
    # Printed interlocking waves.
    m.dial(-.006,.139,.142,.036,.037,PAPER,n=72)
    for j in range(7):
        z=.015+.024*j
        half=sqrt(.142**2-(z-.139)**2)
        m.box(-.006,z,2*half,.009,.037,.038,BODY,.004)
    m.box(0,-.237,.23,.018,.036,.037,INK,.004)
    m.box(0,-.273,.145,.008,.036,.037,INK,.003)
    for i in range(5):
        m.box(-.14+.07*i,-.144,.038,.062+.02*i,.036,.037,PAPER,.004)
    m.dial(0,0,.059,.038,.043,"c33523")
    m.dial(0,0,.032,.042,.126,CHROME,"96959c")
    return m


def arm():
    m=Mesh()
    m.dial(0,0,.164,-.065,.057,"515467",INK)
    m.dial(0,0,.125,.057,.098,"ece6d9","96959c")
    m.dial(0,0,.082,.098,.105,INK)
    m.dial(0,0,.064,.105,.108,GOLD)
    m.pipe((0,0,.16),(0,0,.448),.052,"606380")
    m.pipe((0,0,.215),(0,0,.382),.116,INK)
    for i in range(6):
        z=.24+i*.022
        m.pipe((0,0,z),(0,0,z+.01),.119,"5e6470")
    # Cantilever, cartridge and a stylus at deck height.
    m.pipe((0,0,-.102),(0,0,-.945),.033,CHROME)
    m.pipe((0,.026,-.127),(0,.026,-.947),.009,"fffbe8")
    m.pipe((0,0,-.875),(0,0,-.984),.047,INK)
    m.box(0,-1.081,.147,.236,-.046,.038,INK,.029)
    m.box(0,-1.136,.144,.131,-.112,-.042,GOLD,.016)
    m.box(0,-1.145,.092,.086,-.123,-.108,INK,.008)
    m.pipe((0,-.121,-1.14),(0,-.145,-1.164),.008,"e4e3df",12)
    m.pipe((.05,0,-1.05),(.27,.048,-1.05),.014,CHROME,12)
    for q in (-.039,.039):
        m.dial(q,-1.041,.015,.038,.045,CHROME,n=12)
    for i in range(3):
        m.box(0,-1.112-i*.018,.079,.006,.038,.041,PAPER,.002)
    return m


def build(folder):
    for name,make in (("Deck",deck),("Pressing",vinyl),("Arm",arm)):
        make().save(folder/(name+".glb"))
