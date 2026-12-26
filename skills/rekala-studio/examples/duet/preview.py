# SPDX-License-Identifier: MPL-2.0
"""Stage Duet in an empty, connected project. Use --apply for a direct first cut."""

from argparse import ArgumentParser
import json
from pathlib import Path
import sys

HERE = Path(__file__).resolve().parent
sys.path.insert(0, str(HERE.parents[1] / "scripts"))
from author import Session


def build(studio, *, apply=False):
    state = studio.start
    if any(state.get(key) for key in ("dirty", "dragging", "playing", "hasDraft", "sceneProposal")):
        raise ValueError("Use a saved, empty project with playback stopped and no pending edits.")
    read = studio.read()
    if read["document"]["scenes"] or read["document"].get("sets") or read.get("assets"):
        raise ValueError("Create a blank project for this example. The current contents are unchanged.")
    body = json.loads((HERE / "duet.json").read_text(encoding="utf-8"))
    return studio.edit(read, action="apply" if apply else "preview", title="Duet", **body)


def main():
    parser = ArgumentParser(description=__doc__)
    parser.add_argument("project", type=Path, help="Folder of the open, blank project")
    parser.add_argument("--runtime", type=Path, help="Rekala Studio's Runtime folder")
    parser.add_argument("--apply", action="store_true", help="Place the cut on the timeline immediately")
    args = parser.parse_args()
    with Session(args.project, runtime=args.runtime) as studio:
        result = build(studio, apply=args.apply)
        print(json.dumps({key: result.get(key) for key in ("revision", "proposal", "main", "created", "reviewTool", "review")}), flush=True)
        review = studio.inspect(result, frames=[0, 30, 119, 120, 150, 239])
        print("Open this picture to check the motion and the cut:", review["output"])
        if args.apply:
            print("The edit is on the timeline. Undo once to remove it. Save in Studio to keep it.")
        else:
            print("Choose Edit > Review project proposal in Studio to apply or discard Duet.")


if __name__ == "__main__":
    main()
