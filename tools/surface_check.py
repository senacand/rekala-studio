# SPDX-License-Identifier: MPL-2.0
"""Complete public-stdio check with the skill's own project document."""
import argparse
import importlib.util
import json
from pathlib import Path


def main():
    ap=argparse.ArgumentParser()
    ap.add_argument("project",type=Path)
    ap.add_argument("runtime",type=Path)
    ap.add_argument("--skill",type=Path,required=True)
    opt=ap.parse_args()
    spec=importlib.util.spec_from_file_location("signal",opt.skill/"examples/materials/preview.py")
    demo=importlib.util.module_from_spec(spec)
    spec.loader.exec_module(demo)
    with demo.Session(opt.project,runtime=opt.runtime) as session:
        def write(tool,**kwargs):
            return session.client.call(tool,dict(revision=session.context()["revision"],**kwargs))
        print("Tools",len(session.schemas),"version",session.start.get("version"),flush=True)
        preview=demo.build(session)
        token=preview["proposal"]
        assert not session.read()["document"]["scenes"]
        assert not list(opt.project.rglob("*.rekalamat"))
        ids=preview["created"]
        m=ids["materials"]["@hoodie"]
        sc=ids["sources"]["@duo"]
        a=ids["layers"][sc]["@first"]
        b=ids["layers"][sc]["@second"]
        assert session.materials(material=m,proposal=token)["total"]==2
        first=session.materials(group=a,proposal=token,slot="Clothing",frame=22)["slots"][0]
        second=session.materials(group=b,proposal=token,slot="Clothing",frame=22)["slots"][0]
        assert first["resolvedTextures"]["fabric"]==ids["assets"]["@coral"]
        assert second["resolvedTextures"]["fabric"]==ids["assets"]["@turquoise"]
        assert first["overrides"]["emission"][0]["keys"]==6
        assert "emission" not in second.get("overrides",{})
        assert len(session.materials(shader=ids["assets"]["@vinyl"],proposal=token)["inputs"]["textures"])==2
        snap=session.read("full",proposal=token)
        assert len(snap["document"]["materials"])==5
        def picture(result,name,source=None):
            if source:
                result=session.inspect_set(result,source=source,frames=[0,22],eye=[2.8,1.8,-5.9],aim=[0,1,0],fov=25)
            else:
                result=session.inspect(result,source=ids["sources"]["@concert"],frames=[0,22,60,96])
            assert not result.get("warnings"),result.get("warnings")
            path=Path(result["output"])
            dest=opt.project.parent/(name+path.suffix)
            dest.write_bytes(path.read_bytes())
            if source:
                # The Set review uses a fixed lens. Compare jacket pixels at
                # ticks 0 and 22, leaving the frame labels outside both crops.
                from PIL import Image
                with Image.open(path) as sheet:
                    assert sheet.size==(508,676),sheet.size
                    def lit(y,x):
                        crop=sheet.crop((x,y,x+68,y+40)).convert("RGB")
                        return sum(min(px)>210 for px in (crop.get_flattened_data() if hasattr(crop,"get_flattened_data") else crop.getdata()))
                    assert lit(501,133)>lit(189,133)+90, "No light on the selected jacket"
                    assert abs(lit(511,295)-lit(199,295))<18, "The second jacket lit up too"
            print(name,dest,flush=True)
        picture(preview,"pair")
        picture(preview,"set",sc)
        # Revise and apply that exact proposal, then undo as one step.
        revision=session.edit(snap,action="preview",materials=[{"id":m,"values":{"shine":.14}}])
        token=revision["proposal"]
        assert session.materials(material=m,proposal=token)["values"]["shine"]==.14
        session.finish(revision,action="apply")
        write("history",action="undo")
        assert not session.read()["assets"]
        write("history",action="redo")
        assert session.materials(material=m)["total"]==2
        write("save_project")
        assert len(list(opt.project.rglob("*.rekalamat")))==5
        # Migrate aliases by semantic role, then restore a previous layout.
        mat="edit_material"
        draft=write(mat,action="edit_shared",material=m,patch={"shader":"toon"},preview=True)
        slot=session.materials(group=a,slot="Clothing",proposal=draft["proposal"])["slots"][0]
        assert slot["resolvedTextures"]["baseColorTexture"]==ids["assets"]["@coral"]
        assert slot["overrides"]["emission"][0]["keys"]==6
        picture(draft,"toon")
        session.finish(draft,action="apply")
        write(mat,action="edit_shared",material=m,patch={"shader":ids["assets"]["@vinyl"]})
        independent=write(mat,action="independent",group=a,slot="Clothing")
        private=independent["created"]["materials"]["@material"]
        assert session.materials(material=m)["total"]==1
        assert session.materials(material=private)["total"]==1
        write(mat,action="override",group=a,slot="Clothing",patch={"values":{"shine":.9}})
        assert session.materials(group=a,slot="Clothing")["slots"][0]["resolvedValues"]["shine"]==.9
        assert session.materials(group=b,slot="Clothing")["slots"][0]["resolvedValues"]["shine"]==.14
        write(mat,action="reset",group=a,slot="Clothing")
        assert "material" not in session.materials(group=a,slot="Clothing")["slots"][0]
        # Restore the saved demonstration for visual checks.
        for _ in range(5):
            write("history",action="undo")
        assert session.materials(material=m)["total"]==2
        assert not session.context().get("dirty")
        print("One document, preview, Set and Scene review, revision, apply, undo/redo, save, shader swap, overrides, independent copy, reset OK",flush=True)


if __name__=="__main__":
    main()
