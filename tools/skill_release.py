# SPDX-License-Identifier: MPL-2.0
"""Build a reproducible skill ZIP. Optional Unity 0.9 references stay isolated."""
from __future__ import annotations

import argparse
import ast
import hashlib
import io
import json
import posixpath
import re
import zipfile
from pathlib import Path

SKILL = Path(__file__).resolve().parents[1] / "skills/rekala-studio"
ALLOWED = {".md", ".yaml", ".json", ".py", ".rekalalook", ".mvlook", ".cs", ".asmdef", ".shader", ".txt"}


def read_tree(root: Path):
    base = root.resolve(strict=True)
    files = {}
    for file in sorted(base.rglob("*")):
        rel = file.relative_to(base)
        if "__pycache__" in rel.parts or not file.is_file():
            continue
        if any(part.startswith(".") for part in rel.parts) or file.is_symlink() or not file.resolve().is_relative_to(base):
            raise ValueError(f"Unexpected path in skill: {rel}")
        if rel.as_posix()=="references/monitoring.md":
            continue  # Per-project production notes never go in a release.
        if file.suffix.lower() not in ALLOWED:
            raise ValueError(f"Check file before publishing: {rel}")
        files[rel.as_posix()] = file.read_bytes()
    return files


def combine(files: dict[str, bytes], previous: Path):
    """The installed reader and the website can be used with both players."""
    classic = read_tree(previous)
    if "assets/unity/Editor/MVStudioLookBuilder.cs" not in classic:
        raise ValueError("Expected an MV Studio 0.9 skill with the Unity exporter.")
    for name, data in classic.items():
        if name.startswith("assets/unity/") or name == "scripts/look.py":
            files[name] = data
        if name.startswith("references/"):
            text = data.decode("utf-8-sig").replace("](../", "](../../")
            files["references/player09/" + name.split("/",1)[1]] = text.encode("utf-8")
    doc = classic["SKILL.md"].decode("utf-8-sig").split("\n---\n", 1)[-1].lstrip()
    doc = "\n".join(s for s in doc.splitlines() if "references/monitoring.md" not in s)
    doc = doc.replace("](references/", "](")
    for top in ["assets", "examples", "scripts"]:
        doc = doc.replace("](" + top + "/", "](../../" + top + "/")
    files["references/player09/index.md"] = (doc + "\n").encode("utf-8")
    head = files["SKILL.md"].decode("utf-8")
    start = head.index("Use this skill with the Rust")
    end = head.index("\n\n", start)
    routing = (
        "Check §get_context§ on the connected project first. For the Unity player (0.9), "
        "use the [0.9 workflow](references/player09/index.md), including its Unity shader instructions. "
        "For Rekala Studio 0.10 (§previewBackend§ is §wgpu§), follow the instructions below. "
        "Check §supportsSurfaceMaterials§ before using §.rekalamat§ or §inspect_materials§. "
        "Keep the original project intact when comparing editions."
    ).replace("§", chr(96))
    files["SKILL.md"] = (head[:start] + routing + head[end:]).encode("utf-8")


def check(files: dict[str, bytes]):
    required = {"SKILL.md", "scripts/author.py", "scripts/studio.py", "references/surfaces.md",
                "examples/materials/pair.json", "examples/materials/preview.py",
                "examples/materials/geometry.py", "examples/materials/Signal.rekalalook"}
    if not required.issubset(files):
        raise ValueError(f"Missing files: {required.difference(files.keys())}")
    for name, data in files.items():
        text = data.decode("utf-8-sig")
        if "references/monitoring.md" in text or re.search(r"(?i)[a-z]:[\\/]+users[\\/]+[^\\/\r\n]+[\\/]", text):
            raise ValueError(f"Private reference in {name}")
        if name.endswith(".py"):
            ast.parse(text, filename=name)
        elif name.endswith(".json"):
            json.loads(text)
        elif name.endswith(".md"):
            for target in re.findall(r"\]\(([^) \n]+)\)", text):
                path = target.split("#", 1)[0]
                if not path or ":" in path:
                    continue
                resolved = posixpath.normpath(posixpath.join(posixpath.dirname(name), path))
                if resolved not in files and not any(f.startswith(resolved + "/") for f in files):
                    raise ValueError(f"{name} links to missing path {resolved}")


def bundle(previous: Path | None):
    files = read_tree(SKILL)
    if previous is not None:
        combine(files, previous)
    check(files)
    data = io.BytesIO()
    with zipfile.ZipFile(data, "w") as z:
        for name, content in sorted(files.items()):
            item = zipfile.ZipInfo("rekala-studio/" + name, (2026, 12, 21, 0, 0, 0))
            item.create_system = 3
            item.external_attr = 0o100644 << 16
            z.writestr(item, content, compress_type=zipfile.ZIP_DEFLATED, compresslevel=9)
    with zipfile.ZipFile(data) as z:
        if z.testzip() or any(z.read("rekala-studio/" + f) != b for f,b in files.items()):
            raise ValueError("Skill verification failed")
    return data.getvalue()


if __name__ == "__main__":
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("output", type=Path)
    parser.add_argument("--previous", type=Path)
    args=parser.parse_args()
    result = bundle(args.previous)
    args.output.parent.mkdir(parents=True, exist_ok=True)
    args.output.write_bytes(result)
    print(hashlib.sha256(result).hexdigest(), len(result), args.output)
