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
        media=read("list_assets")["assets"]
        sources=read("list_scene_sources")["sources"]
        def folder(name,items,area="assets",parent=""):
            return write("edit_folder",area=area,action="create",name=name,members=items,**({"parent":parent} if parent else {}))["group"]
        def by(rows,kind):
            return [v["id"] for v in rows if v["kind"]==kind]
        movies=by(media,"video")
        assert len(movies)>3
        roll=folder("Footage",movies[:2])
        detail=folder("Cutaways",movies[2:5],parent=roll)
        try:write("edit_folder",area="assets",action="move",group=roll,parent=detail)
        except Exception as ex:
            assert "itself" in str(ex),ex
        else:raise AssertionError("cycle allowed")
        models=by(media,"model")
        if models:folder("3D models",models)
        shots=[v["id"] for v in sources if not v.get("isSet")]
        folder("Sequence",shots[:2],area="scenes")
        if len(shots)>2:folder("Shots",shots[2:],area="scenes")
        before=read("list_assets")["folders"]
        write("edit_folder",action="ungroup",area="assets",group=detail)
        assert len(read("list_assets")["folders"])==len(before)-1
        write("history",action="undo")
        assert read("list_assets")["folders"]==before
        write("save_project")
        print('Folder checks passed',len(shots),'Scenes',len(media),'assets',len(before),'folders')
if __name__=="__main__":main()
