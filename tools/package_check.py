# SPDX-License-Identifier: MPL-2.0
"""Black box. Use the published assistant skill against a new project in the desktop build."""
import argparse, json, sys, time, wave, struct, math, base64
from pathlib import Path
from importlib.util import spec_from_file_location,module_from_spec
def main():
    parser=argparse.ArgumentParser()
    parser.add_argument("project",type=Path);parser.add_argument("runtime",type=Path)
    parser.add_argument("--skill",type=Path,default=Path.home()/".codex/skills/mv-studio")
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

        import zipfile
        def wait(job):
            for _ in range(240):
                a=read("package_status",ticket=job["ticket"])
                if a["state"]=="done":return a
                if a["state"]=="failed":raise RuntimeError(a)
                time.sleep(.05)
            raise TimeoutError(job)
        def inspect(path,**selection):
            return write("import_package",action="inspect",path=path,**selection)
        def install(path,**selection):
            data=inspect(path,**selection)
            return wait(write("import_package",action="import",path=path,digest=data["digest"],**selection))
        def reject(op):
            try:op()
            except (ValueError,RuntimeError):return
            raise AssertionError("Operation should have been declined")
        item=inspect("Wildflowers.mvpackage")
        assert item["contents"]["scenes"]==1 and item["contents"]["files"]==1
        reject(lambda:write("import_package",action="import",path="Wildflowers.mvpackage",digest="1"*64))
        garden=install("Wildflowers.mvpackage")
        first=next(iter(garden["sources"].values()))
        print("Unity example, source",first,"media",len(garden["assets"]),flush=True)
        info=write("export_package",action="inspect",sources=[first])
        assert info["contents"]["files"]==1
        send=wait(write("export_package",action="export",sources=[first],name="Flowers"))
        copied=install(send["path"])
        assert first not in copied["sources"].values()
        assert set(copied["assets"].values())==set(garden["assets"].values())
        write("history",action="undo")
        assert next(iter(copied["sources"].values())) not in {r.get("source") for r in read("list_scene_sources")["sources"]}
        write("history",action="redo")
        print("Reimport, new IDs, media reuse, undo and redo OK",flush=True)
        for title in ("Object.mvpackage","All.mvpackage"):
            got=install(title)
            assert got["pythonRequiresApproval"]
            print(title,len(got["sources"]),"scenes",len(got["assets"]),"assets",flush=True)
        assert len(got["sources"])==2 and len(got["assets"])==3
        print("Subset",inspect("All.mvpackage",sources=[next(iter(got["sources"]))])["contents"]["files"],"files")
        with zipfile.ZipFile(root/send["path"]) as z:
            raw=z.read("package.json")
            data=bytearray(z.read("media/00000"))
        data[-1]^=2
        def make_test(m,output):
            with zipfile.ZipFile(root/output,"w") as z:
                z.writestr("package.json",m)
                z.writestr("media/00000",data)
        make_test(raw,"Bad.mvpackage")
        prior=session.context()["revision"]
        reject(lambda:install("Bad.mvpackage"))
        unsafe=json.loads(raw);unsafe["assets"][0]["path"]="../outside.png"
        make_test(json.dumps(unsafe),"Traversal.mvpackage")
        reject(lambda:inspect("Traversal.mvpackage"))
        assert not (root.parent/"outside.png").exists()
        reject(lambda:write("export_package",action="export",sources=[first],name="Flowers"))
        assert session.context()["revision"]==prior
        write("save_project")
        print("Rejected stale digest, changed bytes, unsafe path and overwritten export",flush=True)
if __name__=="__main__":main()
