# SPDX-License-Identifier: MPL-2.0
"""Use the bundled skill and a new local MCP project to build or test the material sample."""
import argparse
import importlib.util
from pathlib import Path
import shutil
import time


def read_example(skill):
    location = skill / "examples/materials/preview.py"
    spec = importlib.util.spec_from_file_location("signal", location)
    example = importlib.util.module_from_spec(spec)
    spec.loader.exec_module(example)
    return example


def check(value, reason):
    if not value:
        raise ValueError(reason)


def run(studio, example, package):
    def write(tool, **data):
        return studio.client.call(tool, {"revision": studio.context()["revision"], **data})

    def wait(reply):
        deadline = time.monotonic() + 80
        while time.monotonic() < deadline:
            job = studio.client.call("package_status", {"ticket": reply["ticket"]})
            if job["state"] == "done":
                return job
            if job["state"] not in ("working", "waiting"):
                raise ValueError(job)
            time.sleep(.15)
        raise TimeoutError("Package transfer timed out")

    def review(edit, source):
        reply = studio.inspect(edit, source=source, frames=[0, 22, 60, 96])
        check(not reply.get("warnings"), reply.get("warnings"))
        return Path(reply["output"])

    if not package:
        proposal = example.build(studio)
        source = proposal["created"]["sources"]["@concert"]
        before = review(proposal, source)
        result = studio.finish(proposal, action="apply")
        after = review(result, source)
        check(before.read_bytes() == after.read_bytes(), "Proposal and applied shots differ")
        studio.save(result)
        report = write("export_package", action="inspect", sources=[source])
        check(len(report["contents"]["sources"]) == 2, "The Set dependency is missing")
        check(not report["contents"].get("pythonRequiresApproval"), "Unexpected executable content")
        output = wait(write("export_package", action="export", sources=[source], name="Sound check"))
        print("Package", output["path"])
    else:
        check(not studio.start.get("dirty") and not studio.read()["document"]["scenes"],
              "Use an empty, saved destination")
        dest = studio.project / "Incoming" / "Sound check.rekalapackage"
        dest.parent.mkdir()
        with package.open("rb") as src, dest.open("xb") as dst:
            shutil.copyfileobj(src, dst)
        relative = str(dest.relative_to(studio.project).as_posix())
        info = write("import_package", action="inspect", path=relative)
        received = wait(write("import_package", action="import", path=relative, digest=info["digest"]))
        check(len(received["sources"]) == 2, "Expected a Scene and a Set")
        doc = studio.read("full")["document"]
        check(len(doc["materials"]) == 5, "Expected five materials")
        revision = studio.context()["revision"]
        after = review({"review": {"revision": revision}}, doc["scenes"][0]["source"])
        write("save_project")
    check(len(list((studio.project / "Assets").rglob("*.rekalamat"))) == 5, "Missing saved material files")
    print("Playback review", after)


if __name__ == "__main__":
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("project", type=Path)
    parser.add_argument("build", type=Path)
    parser.add_argument("--import-package", type=Path)
    args = parser.parse_args()
    root = args.build.resolve(strict=True)
    demo = read_example(root / "Skills/rekala-studio")
    with demo.Session(args.project.resolve(strict=True), runtime=root / "Runtime") as client:
        run(client, demo, args.import_package)
