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
        styles=read("list_text_styles",limit=64)["styles"]
        assert len(styles)==40,len(styles)
        assert len(read("list_text_styles",source="punch")["styles"][0]["values"])>20
        title=write("edit_text_style",frame=0,action="add",source="punch",content="At the window")["group"]
        family=read("list_fonts")["installed"][0]
        write("set_font",group=title,family=family)
        new=write("edit_text_style",frame=0,action="save",group=title,name="Type")["source"]
        write("edit_text_style",frame=0,action="rename",source=new,name="Type 2")
        write("edit_text_style",frame=0,action="apply",source=new,members=[title],keepFont=True)
        write("edit_text_style",frame=0,action="remove",source=new)
        write("apply_motion",group=title,frame=0,kind="typewriter",duration=55)
        print("Style library, device fonts, saved style and title motion OK",flush=True)
        camera=obj("camera")
        cube=obj("cube")
        light=obj("point")
        write("edit_object",action="aim",group=light,anchor=cube,frame=0)
        write("place_layer",group=title,frame=0,source=camera,anchor=cube)
        write("transform_objects",members=[cube,light],mode="scene",pivot="center",dx=.2,ry=45,frame=0)
        write("set_layer",layer=light,enabled=False)
        copies=write("copy_objects",frame=0,members=[cube,light])["members"]
        write("edit_object",action="rename",group=copies[0],name="Second")
        folder=write("edit_folder",action="create",name="Lighting",members=copies)["group"]
        write("move_row",group=folder,content=cube,mode="before")
        write("edit_folder",action="ungroup",group=folder)
        write("delete_objects",frame=0,members=copies)
        print("Light, camera stacking, transform, copy, reorder and delete OK",flush=True)
        write("place_layer",group=title,frame=0)
        write("arrange_layer",frame=0,group=title,action="crop",points=[.1,0,.9,1])
        write("arrange_layer",frame=0,group=title,action="uncrop")
        fx=write("add_effect",group=camera,content="colorGrade")["group"]
        colors=read("list_effects",kind="colorGrade")["colorPresets"]
        assert len(colors)==12
        write("apply_grade",group=fx,source="amber",frame=0)
        t=read("list_transitions")
        assert len(t["transitions"])==70 and t["boundaries"]
        transition=t["transitions"][0]["id"]
        write("set_transition",edge=0,kind=transition,duration=25)
        assert read("list_transitions")["layerTransitions"]
        write("set_layer_transition",frame=0,incoming=title,kind="cut")
        assert not read("list_transitions")["layerTransitions"]
        print("Crop, grade presets, visual transition apply and remove OK",flush=True)
        (root/"lines.lrc").write_text("[00:00.00]A\n[00:01.50]B\n[00:03.00]\n",encoding="utf-8")
        c=write("import_captions",path="lines.lrc",frame=0,mode="scene")
        assert c["count"]==2
        rows=read("list_captions")["rows"]
        assert [r["first"] for r in rows]==[0,90],rows
        write("edit_captions",action="replace",members=[c["group"]],query="A",content="Welcome")
        write("edit_captions",action="shift",members=c["members"],offset=3)
        assert read("list_captions",query="welcome")["rows"][0]["first"]==3
        for kind in ("srt","lrc","vtt"):
            sub=write("export_captions",kind=kind)
            assert sub["count"]==2 and "Welcome" in Path(sub["output"]).read_text("utf-8")
        prior=read("list_captions")
        end=prior["last"]
        def lrc(t):
            m,s=divmod(t//60,60)
            return f"[{m:02d}:{s:02d}.00]"
        start=(end//60+2)*60
        (root/"long.lrc").write_text(f"{lrc(start)}Closing words\n{lrc(start+120)}\n",encoding="utf-8")
        count=write("import_captions",path="long.lrc",frame=0,mode="extend")["count"]
        after=read("list_captions",query="Closing words")
        assert count==1 and after["rows"][0]["first"]==start and after["last"]==start+119,after
        write("history",action="undo")
        assert read("list_captions")["last"]==end
        print("Timed lyric import, text revisions, shift, SRT, LRC and VTT export, extend and undo OK",flush=True)
if __name__=="__main__":main()
