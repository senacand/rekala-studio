# SPDX-License-Identifier: MPL-2.0
"""Small original GLB and textures for the material example. Standard library only."""
import json
import math
import struct
import zlib
from collections import defaultdict


def png(size, pixel):
    def chunk(tag, data):
        return struct.pack(">I", len(data)) + tag + data + struct.pack(">I", zlib.crc32(tag + data))
    buf = bytearray()
    for y in range(size):
        buf.append(0)
        for x in range(size):
            buf.extend(pixel(x / size, y / size))
    return (b"\x89PNG\r\n\x1a\n" + chunk(b"IHDR", struct.pack(">2I5B",size,size,8,2,0,0,0))
            + chunk(b"IDAT", zlib.compress(buf,9)) + chunk(b"IEND",b""))


def weave(color):
    def pixel(x,y):
        if abs(y-.8)<.017 or abs(y-.748)<.006:
            return (255,241,206)
        shade = .92 + .07 * math.sin(math.pi*y) + .015 * math.cos(31*math.pi*(x+y))
        return tuple(round(shade*c) for c in color)
    return png(256, pixel)


def pulse(x,y):
    # Seven rounded equalizer bars.
    u = (x-.5)*16
    i = round(u)
    if abs(i)>3:
        return (0,0,0)
    h = (.08,.14,.055,.17,.095,.14,.06)[i+3]
    d = (u-i)**2 + (max(0.,abs(y-.46)-h)*13)**2
    c = 255 if d<.086 else 0
    return c,c,c


class Mesh:
    def __init__(self):
        self.pieces=defaultdict(lambda: ([],[],[],[]))

    def box(self,slot,center,dims,bevel,tilt=0,front=False):
        """Beveled box with analytic normals. Local +Z faces the camera."""
        p,n,uv,indices=self.pieces[slot]
        c,s=math.cos(tilt),math.sin(tilt)
        def rotate(v):
            return v[0]*c-v[1]*s,v[0]*s+v[1]*c,v[2]
        half=[x*.5 for x in dims]
        r=min(*half,bevel)
        def ticks(k):
            w=half[k]
            e=w-r
            return sorted(set(sign*(e+r*i/6) for sign in (-1,1) for i in range(7)))
        for axis in range(3):
            ax,ay=(axis+1)%3,(axis+2)%3
            for side in (-1,1):
                us,vs=ticks(ax),ticks(ay)
                base=len(p)
                for y in vs:
                    for x in us:
                        xyz=[0.,0.,0.]
                        xyz[axis]=half[axis]*side
                        xyz[ax]=x
                        xyz[ay]=y
                        near=[max(-a+r,min(a-r,b)) for a,b in zip(half,xyz)]
                        diff=[a-b for a,b in zip(xyz,near)]
                        norm=math.hypot(*diff)
                        unit=[a/norm for a in diff]
                        pt=rotate([a+r*b for a,b in zip(near,unit)])
                        p.append(tuple(a+b for a,b in zip(pt,center)))
                        n.append(rotate(unit))
                        u=.5+xyz[0]/dims[0] if front and axis==2 and side>0 else .025
                        uv.append((u,.5-xyz[1]/dims[1]))
                step=len(us)
                for j in range(len(vs)-1):
                    for i in range(step-1):
                        a=base+j*step+i
                        b,d=a+1,a+step
                        indices.extend((a,b,d,b,d+1,d) if side>0 else (a,d,b,b,d,d+1))

    def write(self,colors,unlit=()):
        blob=bytearray()
        views,access,prims,mats=[],[],[],[]
        def stream(rows,dims):
            offset=len(blob)
            for row in rows:
                if dims==1:
                    blob.extend(struct.pack("<I",row))
                else:
                    blob.extend(struct.pack("<"+"f"*dims,*row))
            idx=len(views)
            views.append({"buffer":0,"byteOffset":offset,"byteLength":len(blob)-offset})
            entry={"componentType":5125 if dims==1 else 5126,"bufferView":idx,"count":len(rows),
                   "type":"SCALAR" if dims==1 else "VEC"+str(dims)}
            if dims==3:
                entry.update(min=list(map(min,zip(*rows))),max=list(map(max,zip(*rows))))
            access.append(entry)
            return idx
        for name,(points,normals,coords,indices) in self.pieces.items():
            mat={"name":name,"pbrMetallicRoughness":{"baseColorFactor":[*colors[name],1],
                 "metallicFactor":0,"roughnessFactor":.44}}
            if name in unlit:
                mat["extensions"]={"KHR_materials_unlit":{}}
            mats.append(mat)
            prims.append({"attributes":{"POSITION":stream(points,3),"NORMAL":stream(normals,3),
                                        "TEXCOORD_0":stream(coords,2)},
                          "indices":stream(indices,1),"material":len(mats)-1})
        data={"asset":{"version":"2.0"},"scene":0,"scenes":[{"nodes":[0]}],"nodes":[{"mesh":0}],
              "meshes":[{"primitives":prims}],"accessors":access,"bufferViews":views,
              "buffers":[{"byteLength":len(blob)}],"materials":mats,"extensionsUsed":["KHR_materials_unlit"]}
        header=json.dumps(data,separators=(",",":")).encode()
        header+=b" "*(-len(header)%4)
        return (struct.pack("<4sIII4s",b"glTF",2,28+len(header)+len(blob),len(header),b"JSON")
                + header + struct.pack("<I4s",len(blob),b"BIN\0") + blob)


def robot():
    m=Mesh()
    m.box("Shell",(0,1.42,0),(1.34,1.0,.88),.27)
    m.box("Bezel",(0,1.417,.346),(1.205,.784,.267),.133)
    m.box("Visor",(0,1.425,.40),(1.124,.709,.208),.103)
    m.box("Clothing",(0,.654,0),(.88,.7,.61),.16,front=True)
    m.box("Trim",(0,.96,0),(.8,.14,.58),.069)
    m.box("Trim",(0,.345,0),(.79,.12,.54),.059)
    m.box("Bezel",(0,1.972,-.063),(.95,.038,.22),.018)
    m.box("Shell",(0,1.995,-.063),(.895,.034,.21),.016)
    for d in (-1,1):
        m.box("Display",(d*.235,1.46,.511),(.108,.225,.028),.014)
        m.box("Display",(d*.052,1.305,.519),(.125,.039,.022),.011,d*.48)
        for i in range(3):
            m.box("Accents",(d*(.318+i*.048),1.302,.515),(.026,.057,.025),.012,-.41)
        m.box("Bezel",(d*.71,1.39,-.03),(.188,.63,.56),.09)
        m.box("Clothing",(d*.787,1.39,-.03),(.166,.57,.49),.082)
        m.box("Trim",(d*.87,1.39,-.03),(.025,.337,.31),.012)
        m.box("Shell",(d*.435,1.836,-.064),(.29,.345,.21),.104,d*-.60)
        m.box("Bezel",(d*.60,1.709,-.064),(.169,.29,.21),.084,d*.45)
        m.box("Clothing",(d*.509,.68,0),(.30,.50,.399),.145,d*.28)
        m.box("Trim",(d*.562,.525,.002),(.278,.11,.327),.055,d*.28)
        m.box("Shell",(d*.585,.445,.014),(.247,.237,.30),.116)
        m.box("Bezel",(d*.217,.254,0),(.29,.203,.35),.094)
        m.box("Shell",(d*.237,.137,.045),(.389,.24,.54),.119)
        m.box("Bezel",(d*.239,.047,.045),(.39,.094,.536),.046)
    return m.write({"Shell":(.98,.951,.861),"Bezel":(.111,.128,.215),"Visor":(.037,.052,.115),
                    "Clothing":(1,1,1),"Trim":(.99,.845,.529),"Display":(.33,1,.968),
                    "Accents":(1,.454,.36)},("Display","Accents"))


def stage():
    floor=Mesh()
    floor.box("Backdrop",(0,1.5,-3),(16,12,.3),.1)
    floor.box("Floor",(0,-.28,0),(16,.2,12),.098)
    for d in (-1,1):
        floor.box("Plinth",(d*1.,-.09,0),(1.86,.18,1.50),.089)
        floor.box("Light",(d*1.,-.114,0),(1.867,.024,1.509),.011)
        for j in range(3):
            floor.box("Beam",(d*(2.47+.28*j),1.65,-2.75),(.08,1.43-.36*j,.10),.038,d*-.40)
    return floor.write({"Backdrop":(.169,.178,.365),"Floor":(.122,.127,.262),
                        "Plinth":(.38,.45,.71),"Light":(.337,.965,.911),"Beam":(.305,.414,.666)},
                       ("Beam","Light","Backdrop"))
