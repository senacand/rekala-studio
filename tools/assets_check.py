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
        filename=root/"sound.wav"
        with wave.open(str(filename),'wb') as out:
            out.setparams((1,2,48000,0,"NONE",""))
            out.writeframes(b"\x00\x00"*48000)
        pending=write("import_asset",path=filename.name,background=True)["group"]
        for i in range(120):
            info=read("get_context")
            assert info["importTicket"]==pending, info.keys()
            if info["importState"] in ("done","failed"):break
            time.sleep(.05)
        assert info["importState"]=="done",info.get("importFailure")
        audio=info["importResult"]
        layer=write("edit_asset",asset=audio,action="place")["group"]
        assert any(x["uses"]==1 for x in read("list_assets")["assets"] if x["id"]==audio)
        write("delete_objects",frame=0,members=[layer])
        write("edit_asset",asset=audio,action="forget")
        assert (root/"Assets"/"Audio"/"sound.wav").exists()
        print("Background import, lookup, placement and removal from library OK")
        camera=obj("camera")
        for kind in ("2d","effect","transition","3d"):
            reply=write("create_script",kind=kind,name=kind+" sample")
            aid=reply["group"]
            data=next(x for x in read("list_assets")["assets"] if x["id"]==aid)
            assert not data["enabled"] and len(data["parameters"])>0
            script=root/data["path"]
            script.write_text(script.read_text("utf-8")+"\n# test reload\n","utf-8")
            write("edit_asset",asset=aid,action="reload")
            if kind=="effect":write("add_effect",group=camera,content=aid)
            elif kind!="transition":write("edit_asset",asset=aid,action="place_3d" if kind=="2d" else "place")
        info=read("get_context")
        assert info["pythonReviewPending"] and not info["pythonEnabled"]
        path=root/"Test.cube";path.write_text("LUT_1D_SIZE 2\n1 1 1\n0 0 0\n","ascii")
        lut=write("import_asset",path=path.name)["group"]
        write("add_effect",group=camera,content=lut)
        assert all(not a["trusted"] for a in read("list_assets")["assets"] if a["kind"]=="script")
        print("LUT, 4 template types, reload, placement and no MCP approval OK")
if __name__=="__main__":main()
