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

        data=read("list_packs")
        assert len(data["collections"])==6 and len(data["items"])==74
        title=write("edit_text_style",frame=0,action="add",source="punch",content="At the window")["group"];cube=obj("cube")
        assert read("list_packs",kind="pack_foldedNote")["items"][0]["parameters"]
        categories={}
        for i in data["items"]:
            k=i["kind"];a=dict(kind=i["id"],frame=0)
            if k in ("effect","stack"):a["group"]=title
            if k in ("world","surface"):a["enabled"]=True
            if k=="surface":a["group"]=cube
            if k=="transition":a["incoming"]=title
            if k=="type":a["content"]="Two|lines"
            try:
                result=write("apply_pack_item",**a)
                assert result["group"] and result["changed"],(a,result)
            except Exception as e:
                raise RuntimeError(f"{i['id']} {e}") from None
            categories[k]=categories.get(k,0)+1
        print("Inserted",categories,flush=True)
        write("history",action="undo");write("history",action="redo")
        for c in data["collections"]:
            fresh=write("edit_scene_source",action="create",name=c["name"],duration=260)["source"]
            write("open_scene",scene=fresh)
            assert write("apply_pack_item",kind=c["example"],frame=0)["group"]
        print("6 collection examples as editable scenes",flush=True)
        write("save_project")
if __name__=="__main__":main()
