# SPDX-License-Identifier: MPL-2.0
"""Verify all five native Rekala Look templates, including a declarative edit and a live reload."""
import argparse, json, time
from pathlib import Path
from importlib.util import spec_from_file_location,module_from_spec
def main():
    parser=argparse.ArgumentParser()
    parser.add_argument("project",type=Path);parser.add_argument("runtime",type=Path)
    parser.add_argument("--skill",type=Path,default=Path.home()/".codex/skills/rekala-studio")
    opts=parser.parse_args();root=opts.project.resolve();runtime=opts.runtime.resolve()
    spec=spec_from_file_location("duet",opts.skill/"examples/duet/preview.py")
    demo=module_from_spec(spec);spec.loader.exec_module(demo)
    with demo.Session(root,runtime=runtime) as session:
        print(len(session.schemas),"tools;",session.start["revision"],session.start["title"],flush=True)
        def write(tool,**kw):return session.client.call(tool,dict(revision=session.context()["revision"],**kw))
        def read(tool,**kw):return session.client.call(tool,kw)
        if not read("list_scene_sources")["sources"]:
            scene=write("edit_scene_source",action="create",name="Title shot · 東京",duration=360)["source"]
            write("open_scene",scene=scene)
        looks={}
        for kind,name in (("world","Dusk"),("surface","Bands"),("2d","Glint"),("effect","Tide"),("transition","Edge")):
            entry=write("create_script",kind=kind,name=name,language="wgsl")
            source=(root/entry["path"]).resolve()
            assert source.is_relative_to(root/"Assets"/"Looks") and source.suffix==".rekalalook",entry
            manifest=json.loads(source.read_text(encoding="utf8").splitlines()[0].split("// rekala: ")[1])
            assert manifest["kind"]==kind and len(manifest["parameters"])==3
            looks[kind]=entry["group"]
            if kind=="2d":star=source
        print("Created editable templates",sorted(looks),flush=True)
        snap=read("read_scene",mode="full")["document"]
        outline={k:snap[k] for k in ("source","base","version")}
        outline.update(output={"material":looks["world"],"values":{"material_dusk":0.22}},
                       layers=[
            {"new":"star","kind":"script","asset":looks["2d"],"name":"Glint",
             "values":{"x":0.85,"y":0.22,"width":1.5,"height":1.5},
             "keys":{"param_size":[[0,0.05],[30,0.51],[60,0.19]],"param_spin":[[0,0],[60,120]]}},
            {"new":"globe","kind":"sphere","material":looks["surface"],
             "keys":{"x":[[0,-0.7],[60,0.35]],"material_edge":[[0,0.35],[60,0.95]]}},
            {"new":"lens","kind":"camera","values":{"x":0,"y":0,"z":-3,"aimX":0,"aimY":0,"aimZ":0,"fov":38}}],
            effects=[{"kind":looks["effect"],"new":"wave","values":{"scope":"@output"},"keys":{"param_amount":[[0,0.0],[60,0.02]]}}])
        change=write("propose_scene",document=outline,title="Native materials and graphics")
        token=change["proposal"]
        assert read("read_scene",mode="full")["document"]==snap
        draft=read("review_scene",proposal=token,frames=[0,30,60])
        assert draft["state"]=="done" and not draft["warnings"],draft.get("warnings")
        preview=Path(draft["output"]).read_bytes()
        (root/"before.jpg").write_bytes(preview)
        print("GPU preview",root/"before.jpg",flush=True)
        write("apply_scene",proposal=token)
        after=read("read_scene",mode="full")["document"]
        glint=next(v for v in after["layers"] if v.get("name")=="Glint")
        assert len(glint["keys"]["param_size"])==3
        session.context()
        read("open_view",view="scene",frame=30)
        write("set_editor_view",frame=30,mode="plane",enabled=True)
        write("set_editor_view",frame=30,mode="grid",enabled=False)
        for _ in range(160):
            ctx=read("get_context")
            if ctx["preview"]=="live" and ctx.get("canvasDistance",0)>0:break
            time.sleep(.04)
        assert ctx["showCanvas"] and not ctx["groundGrid"] and ctx["canvasDistance"]>0,ctx.get("previewError")
        (root/"plane.png").write_bytes(Path(write("capture_workspace")["output"]).read_bytes())
        print("Plane",root/"plane.png",flush=True)
        write("set_editor_view",frame=30,mode="plane",enabled=False)
        session.context()
        read("open_view",view="canvas",frame=30)
        version=session.context()["revision"]
        source=star.read_text(encoding="utf8")
        star.write_text(source+"\nfn debug_bad()->f32{return broken_name;}\n",encoding="utf8")
        try:write("edit_asset",action="reload",asset=looks["2d"])
        except Exception as e:
            assert "broken_name" in str(e),e
            assert session.context()["revision"]==version
        else:raise AssertionError("Invalid WGSL accepted")
        finally:star.write_text(source.replace("1.,0.24,0.06","0.14,0.47,1."),encoding="utf8")
        write("edit_asset",action="reload",asset=looks["2d"])
        active=read("read_scene",mode="full")["document"]
        assert next(v for v in active["layers"] if v["id"]==glint["id"])["keys"]==glint["keys"]
        changed=read("review_scene",frames=[0,30,60])
        assert not changed["warnings"],changed["warnings"]
        sample=Path(changed["output"]).read_bytes()
        assert preview!=sample
        (root/"after.jpg").write_bytes(sample)
        print("Updated",changed["output"],flush=True)
        write("save_project")
        print("Three native frames reviewed. Compiler error rejected, keys preserved.")
if __name__=="__main__":main()
