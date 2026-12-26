# SPDX-License-Identifier: MPL-2.0
"""Black box. Use the published assistant skill against a new project in the desktop build."""
import argparse, json, sys, time, wave, struct, math, base64
from pathlib import Path
from importlib.util import spec_from_file_location,module_from_spec
def main():
    parser=argparse.ArgumentParser()
    parser.add_argument("project",type=Path);parser.add_argument("runtime",type=Path)
    parser.add_argument("--skill",type=Path,default=Path.home()/".codex/skills/rekala-studio")
    parser.add_argument("--visual",action="store_true")
    opts=parser.parse_args();root=opts.project.resolve();runtime=opts.runtime.resolve()
    spec=spec_from_file_location("duet",opts.skill/"examples/duet/preview.py")
    demo=module_from_spec(spec);spec.loader.exec_module(demo)
    with demo.Session(root,runtime=runtime) as session:
        print(len(session.schemas),"tools;",session.start["revision"],session.start["title"],flush=True)
        def write(tool,**kw):return session.client.call(tool,dict(revision=session.context()["revision"],**kw))
        def read(tool,**kw):return session.client.call(tool,kw)
        def obj(kind):return write("create_object",kind=kind)["group"]
        if not read("list_scene_sources")["sources"]:
            scene=write("edit_scene_source",action="create",name="Title shot",duration=360)["source"]
            write("open_scene",scene=scene)

        import subprocess
        video=root/"mark.mp4"
        subprocess.run(["ffmpeg","-v","error","-nostdin","-f","lavfi","-i","color=c=0x152239:s=320x180:r=60:d=2[bg];color=c=0xffaa22:s=34x42:r=60:d=2[dot];[bg][dot]overlay=x=64+2*n:y=54:eof_action=pass,drawbox=x=0:y=0:w=iw:h=ih:c=black:t=fill:enable='gte(t,1.2)'","-c:v","libx264","-crf","10",str(video)],check=True)
        asset=write("import_asset",path=video.name)["group"]
        row=write("edit_asset",asset=asset,action="place")["group"]
        title=write("edit_text_style",frame=0,action="add",source="punch",content="Here")["group"]
        fx=write("add_effect",group=row,content="pack_neonEcho")["group"]
        def track(last=60):
            t=read("track_video",group=row,points=[0.208,0.30],first=0,last=last,value=0.12)
            for i in range(200):
                if t["state"]=="done":break
                time.sleep(.04)
                t=read("track_video",reviewId=t["reviewId"])
            assert t["state"]=="done" and t["minScore"]>.78,(t["state"],t.get("minScore"))
            return t
        t=track()
        print("Tracked",t["count"],"ticks",t["samples"][0],t["samples"][-1],"centers",t["centers"],flush=True)
        assert not t["lost"] and t["count"]==61
        assert .56<t["samples"][-1]["u"]<.60
        assert fx in [x["group"] for x in t["centers"]]
        for method,target in [("followVideo",title),("anchorEffect",fx),("smoothVideo",row),("lockVideo",row)]:
            t=track(109 if method=="lockVideo" else 60)
            if method=="lockVideo":
                assert t["lost"] and abs(t["last"]-71)<=2,t
            info=write("apply_motion",frame=0,group=target,kind=method,reviewId=t["reviewId"],enabled=True)
            print(method,info["keysPerAxis"],"keys per axis",flush=True)
            assert info["keysPerAxis"]>=2
        print("Tracking, attachment, effect tracking, stabilization and cut rejection passed")
if __name__=="__main__":main()
