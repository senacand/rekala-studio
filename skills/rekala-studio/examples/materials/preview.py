# SPDX-License-Identifier: MPL-2.0
"""Use a blank, connected Rekala Studio project and its public MCP endpoint."""
import argparse
import importlib.util
import json
from pathlib import Path
import sys

HERE=Path(__file__).resolve().parent
sys.path.insert(0,str(HERE.parents[1]/"scripts"))
from author import Session


def sources(project):
    target=project/"Source"/"Signal"
    if target.parent.is_symlink() or not target.resolve().is_relative_to(project):
        raise ValueError("Use a local Source folder.")
    spec=importlib.util.spec_from_file_location("signal_geometry",HERE/"geometry.py")
    model=importlib.util.module_from_spec(spec)
    spec.loader.exec_module(model)
    items={"Player.glb":model.robot(),"Stage.glb":model.stage(),
           "Coral.png":model.weave((252,80,42)),"Turquoise.png":model.weave((34,203,185)),
           "Level.png":model.png(256,model.pulse),"Signal.rekalalook":(HERE/"Signal.rekalalook").read_bytes()}
    target.mkdir(exist_ok=True,parents=True)
    for name,content in items.items():
        f=target/name
        if f.is_symlink():
            raise ValueError("Choose a fresh local folder.")
        if f.exists():
            if f.read_bytes()!=content:
                raise FileExistsError(f"Preserving your changes to {f}")
        else:
            with f.open("xb") as out:
                out.write(content)


def build(studio,*,apply=False):
    if not studio.start.get("supportsSurfaceMaterials"):
        raise RuntimeError("Connect to a Rekala Studio session that supports surface materials.")
    if any(studio.start.get(k) for k in ("dirty","playing","dragging","sceneProposal","hasDraft")):
        raise RuntimeError("Use an empty saved project. Stop playback and finish other edits first.")
    snapshot=studio.read()
    if snapshot["document"]["scenes"] or snapshot["document"].get("sets") or snapshot.get("assets"):
        raise RuntimeError("This example needs a blank project.")
    sources(studio.project)
    body=json.loads((HERE/"pair.json").read_text(encoding="utf-8"))
    slots=studio.materials(path=body["assets"]["model"])
    inputs=studio.materials(path=body["assets"]["vinyl"])["inputs"]
    if "Clothing" not in {s["name"] for s in slots["slots"]} or "fabric" not in {t["id"] for t in inputs["textures"]}:
        raise ValueError("The model and shader no longer match the example.")
    return studio.edit(snapshot,title="Sound check",action="apply" if apply else "preview",**body)


if __name__=="__main__":
    parser=argparse.ArgumentParser(description=__doc__)
    parser.add_argument("project",type=Path)
    parser.add_argument("--runtime",type=Path)
    parser.add_argument("--apply",action="store_true")
    options=parser.parse_args()
    with Session(options.project,runtime=options.runtime) as studio:
        result=build(studio,apply=options.apply)
        print(json.dumps({k:result.get(k) for k in ("revision","proposal","review","created")}))
        review=studio.inspect(result,frames=[0,22,42,60,96])
        print("Check both jackets in",review["output"])
        if options.apply:
            print("The edit is live. Save in Rekala Studio to write the material files.")
        else:
            print("Preview only. Confirm or discard it in Rekala Studio. The generated input files stay in Source/Signal.")
