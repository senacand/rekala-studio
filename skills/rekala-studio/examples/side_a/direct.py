# SPDX-License-Identifier: MPL-2.0
"""Produce a whole native edit from a shared score. This is an example,
not a template to impose on the next film. Change the art and the direction.
"""
from pathlib import Path
import argparse
import json
import sys
from uuid import uuid4

here=Path(__file__).resolve().parent
sys.path[:0]=[str(here.parents[1]/"scripts"),str(here)]
from author import Session
from score import beat, sample, switches
import cut
import deck

NAVY="15172b"
CREAM="fff2ce"
MINT="9affe3"
ORANGE="ff512f"
GOLD="ffca5e"
BLUE="3140ce"
BPM=cut.BPM


def ink(color):
    return dict(zip("rgb",deck.rgb(color).tolist()))


def layer(alias,kind,name,**values):
    return dict(new=alias,kind=kind,name=name,values=values)


def text(alias,words,x,y,w,h,color=CREAM,align="Center",weight=900,**kw):
    return dict(layer(alias,"text",words,x=x,y=y,width=w,height=h,weight=weight,
                      align=align,**ink(color),**kw),text=words)


def rect(alias,x,y,w,h,color,name=None,kind="solid"):
    return layer(alias,kind,name or alias,x=x,y=y,width=w,height=h,**ink(color))


def disk(alias,x,y,r,color,name):
    return rect(alias,x,y,2*r,2*r,color,name,"ellipse")


def key(row,prop,*points,curve="smooth"):
    row.setdefault("keys",{})[prop]=list(points)
    row.setdefault("curves",{})[prop]=curve
    return row


def music_grid(n):
    return dict(bpm=BPM,ticks=list(range(0,n,beat(1,BPM))))


def component(alias,asset,name,**values):
    return dict(layer(alias,"model",name,**values),asset="@"+asset)


def player(start,n,shots,level):
    """One moving turntable. A cut changes cameras, the arm keeps moving."""
    stylus=component("arm","arm","Tonearm",x=1.32,y=.292,z=.76)
    # Record any authored performance in local object controls. For each
    # subsequent shot evaluate the same contact at the matching song tick.
    def tracking(t):
        u=min(1,t/27)
        return {"ry":6+14*u*u*(3-2*u)+t*.013,
                "y":.292+.066*(1-min(1,max(0,(t-21)/9)))}
    motion=sample(start,start+n,tracking,{"y":.0005,"ry":.08},keep=[21,27,30])
    stylus['values'].update(motion.pop('values',{}))
    stylus.update(motion)
    disc=component("record","record","Record",y=.118)
    # 33 1/3 RPM gives 200 degrees per second.
    key(disc,"ry",(0,start*200/60),(n-1,(start+n-1)*200/60),curve="linear")
    base=component("chassis","chassis","Player",ry=0)
    sun=layer("sun","directional","Softbox",x=0,y=0,z=0,rx=56,ry=-28,
              intensity=.99,shadowStrength=.87,shadowSize=5.6,shadowDepth=5,
              shadowBlur=3,shadowBias=.00082)
    light=layer("edge","point","Blue rim",x=-1.2,y=.87,z=1.58,radius=3.6,**ink("4e78ef"))
    # The rim light follows the recorded signal with a short decay.
    key(light,"intensity",*[(t,round(.35+1.48*level[t+start],3))
                            for t in range(0,n,3)],curve="linear")
    floor=layer("table","cube","Midnight tabletop",x=0,y=-.4,z=0,
                sizeX=24,sizeZ=24,sizeY=.14,**ink("19192d"))
    cameras=[]
    for i,(a,b,first,last) in enumerate(shots):
        lens=layer("camera"+str(i),"camera","Angle %02d"%(i+1))
        if a or b!=n:
            lens["keys"]={"enabled":switches([(a,b)],length=n)}
        for name,x,y in zip(("x","y","z","aimX","aimY","aimZ","bank","fov"),first,last):
            if x==y:
                lens["values"][name]=x
            else:
                key(lens,name,(a,x),(b-1,y),curve="linear")
        cameras.append(lens)
    return cameras+[stylus,disc,base,sun,light,floor]


def caption():
    label=text("title","Side A",-.95,.07,1.32,.61,spacing=-.045)
    key(label,"scale",(0,.93,[.18,.94,.28,1.22]),(23,1),(119,1.022))
    key(label,"y",(0,-.06,"back"),(24,.07),(119,.07))
    mono=text("mono","STEREO", -1.34,.446,.5,.096,MINT,spacing=.23)
    speed=text("speed","33 RPM",-.53,.446,.5,.096,MINT,spacing=.2)
    rule=rect("rule",-.94,.446,.225,.008,MINT,"Rule")
    return [label,mono,rule,speed]


def meter(n,levels):
    rows=[]
    for j in range(25):
        bar=rect("bar%d"%j,-1.54+j*.052,-.361,.032,.04,
                 (ORANGE if j<18 else GOLD if j<22 else MINT),"Meter %02d"%(j+1))
        # Use a short delay across the strip, then write the measured envelope.
        def height(t):
            value=levels[max(0,t-j)]
            return dict(height=.014+min(.24,.49*value))
        bar.update(sample(0,n,height,.012))
        rows.append(bar)
    return rows


def live_scene(start,stop,alias,title,shots,levels,labels=False):
    n=stop-start
    layers=player(start,n,shots,levels)
    folders=[dict(name="Turntable",members=["@arm","@record","@chassis"]),
             dict(name="Lighting",members=["@sun","@edge"])]
    if labels:
        type_layers=caption()
        bars=meter(n,levels[start:stop])
        layers=type_layers+bars+layers
        for name,group in (("Title",type_layers),("Level meter",bars)):
            folders.append(dict(name=name,members=["@"+r["new"] for r in group]))
    return dict(new=alias,name=title,duration=n,beats=music_grid(n),
                output=dict(values=dict(ambient=.48,**ink(NAVY))),layers=layers,folders=folders,
                effects=[dict(new="glint",kind="glow",values=dict(scope="@output",strength=.115,
                                                                   threshold=.79,radius=9))])


def print_scene():
    """A flat composition where the label becomes a sun and the grooves spread."""
    n=120
    words=text("word","PLAY",-.04,.02,2.62,.96,spacing=.002,italic=True,stroke=.55,shadow=.68)
    key(words,"scale",(0,.08,"back"),(17,1),(58,.93),(64,1.13),(90,.95),(119,1.14))
    stripes=[]
    for j in range(15):
        r=.145+j*.088
        color=[ORANGE,NAVY,CREAM,NAVY,GOLD,NAVY,ORANGE,BLUE,CREAM,BLUE,MINT,BLUE,NAVY,BLUE,NAVY][j]
        ring=disk("disc%d"%j,0,0,r,color,"Groove %02d"%(j+1))
        key(ring,"scale",(0,.18),(21,1),(30,1.15),(49,.86),(60,1.05),(89,.8),(119,2.2))
        key(ring,"x",(0,-.13),(31,.19),(71,-.29),(119,.28))
        stripes.append(ring)
    # A single reusable flash returns on separate note onsets.
    glint=rect("spark",0,0,3.6,2,CREAM,"Paper flash")
    glint["values"]["opacity"]=.45
    glint["keys"]={"visible":switches([(0,2),(29,31),(59,61),(90,92)],length=n)}
    marks=[]
    for j,x in enumerate([-1.47,1.47]):
        for k,y in enumerate([-.72,.72]):
            star=text("star%d%d"%(j,k),"✦",x,y,.255,.255,GOLD)
            key(star,"rz",(0,0),(119,-275 if k==j else 275),curve="linear")
            marks.append(star)
    return dict(new="print",name="03  /  Play",duration=n,beats=music_grid(n),
                layers=[glint,words]+marks+stripes,output=dict(values=ink(BLUE)),
                folders=[dict(name="Grooves",members=["@"+r["new"] for r in stripes])])


def direct(levels,paths):
    # Pose tuples contain eye xyz, target xyz, roll, vertical FOV.
    lead=[(0,120,(-1.535,5.88,-1.03,-1.535,0,.34,12,42),
                    (-1.40,5.62,-1.24,-1.40,0,.22,8,42))]
    macro=[(0,60,(1.395,.94,-1.72,.89,.15,-.284,-4,32),
                   (1.02,.75,-1.48,.84,.16,-.29,3,32)),
           (60,90,(-.42,2.91,-1.42,0,.12,0,13,37),
                    (-.17,2.56,-1.27,0,.12,0,9,37)),
           (90,120,(-.25,1.32,-1.32,0,.16,.03,-11,37),
                    (-.1,1.24,-1.08,0,.16,.05,-8,37))]
    glide=[(0,75,(-1.47,1.67,-2.44,-.18,.21,0,-4,38),
                  (-.41,1.29,-2.32,-.08,.21,.14,7,40)),
           (75,120,(1.51,1.64,-1.9,.45,.14,-.1,12,37),
                    (1.08,1.95,-1.63,.38,.14,-.05,5,37)),
           (120,180,(.2,3.89,-1.97,.2,.04,0,10,49),
                     (.2,4.98,-.88,.2,.04,0,-4,42)),
           (180,240,(-.16,2.99,-.42,0,.13,0,18,48),
                     (0,1.51,-.42,0,.13,0,0,31))]
    end=[(0,120,(-1.36,5.45,-1,-1.36,0,-.19,-7,42),
                  (-1.53,5.88,-1.01,-1.53,0,.20,7,42))]
    sources=[
        live_scene(0,120,"first","01  /  Side A",lead,levels,True),
        live_scene(120,240,"macro","02  /  Contact",macro,levels),
        print_scene(),
        live_scene(360,600,"glide","04  /  Spin",glide,levels),
        live_scene(600,720,"outro","05  /  Return",end,levels,True)]
    main=dict(new="cut",name="Stereo",duration=cut.TICKS,beats=music_grid(cut.TICKS),
              layers=[],effects=[dict(new="paper",kind="grain",values=dict(
                  scope="@output",strength=.026,grainSize=1.15))])
    cursor=0
    for i,source in enumerate(sources):
        main["layers"].append(dict(new="shot%d"%i,name=source["name"],kind="scene",
                                   source="@"+source["new"],start=cursor,duration=source["duration"]))
        cursor+=source["duration"]
    assert cursor==cut.TICKS
    main["layers"].append(dict(new="music",kind="audio",asset="@music",name="Side A",
                               duration=cursor,audio=dict(guide=True)))
    main["transitions"]=[dict(kind="white",duration=8,**{"from":"@shot3","to":"@shot4"})]
    return dict(title="Side A",format=dict(width=1920,height=1080,fps=60),
                assets=paths,scenes=[main]+sources)


def make(project):
    folder=project/"Source"/("Pressing-"+uuid4().hex[:8])
    folder.mkdir(exist_ok=False,parents=True)
    deck.build(folder)
    levels=cut.compose(folder/"Side A.wav")
    relatives={name:(folder/file).relative_to(project).as_posix() for name,file in (
        ("arm","Arm.glb"),("record","Pressing.glb"),("chassis","Deck.glb"),("music","Side A.wav"))}
    return direct(levels,relatives)


def run(project,runtime,action):
    with Session(project,runtime=runtime) as studio:
        read=studio.read()
        if read["index"] or read["assets"] or read.get("pending") or studio.start.get("dirty"):
            raise ValueError("This example needs a fresh empty native project.")
        result=studio.edit(read,action=action,**make(studio.project))
        print(json.dumps({k:result.get(k) for k in ("applied","revision","proposal","scenes","changes")}),flush=True)
        # Copy the ephemeral previews while this connection is open.
        review=studio.project/"Review"/("Side A "+uuid4().hex[:8])
        review.mkdir(parents=True,exist_ok=False)
        # Resolve aliases once. A later pass can address those objects without
        # depending on the display names or rebuilding the artist's timeline.
        receipt=dict(projectId=read["projectId"],revision=result["revision"],
                     proposal=result.get("proposal"),created=result.get("created"))
        (review/"Bindings.json").write_text(json.dumps(receipt,indent=2),encoding="utf-8")
        for i,frames in enumerate([[0,30,108,145,192,227],[252,314,390,470,518,655]]):
            data=studio.inspect(result,frames=frames)
            (review/f"Frames {i+1}.jpg").write_bytes(Path(data["output"]).read_bytes())
        data=studio.listen(result,0,359)
        (review/"Intro.wav").write_bytes(Path(data["path"]).read_bytes())
        print("Inspect",review,flush=True)


if __name__=="__main__":
    parser=argparse.ArgumentParser(description=__doc__)
    parser.add_argument("project",type=Path)
    parser.add_argument("--runtime",type=Path)
    parser.add_argument("--action",choices=["preview","apply"],required=True)
    options=parser.parse_args()
    run(options.project,options.runtime,options.action)
