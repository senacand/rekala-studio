# SPDX-License-Identifier: MPL-2.0
"""Stage the current debug binary under the name used by the 0.9.9 tests.

Use the same local interpreter as the debug renderer. Get FFmpeg and
FFprobe from a local, packaged Rekala Studio build.
The legacy test tools can now use the Rust process in a new scratch folder.
"""
from argparse import ArgumentParser
from pathlib import Path
import shutil
import re

ROOT = Path(__file__).resolve().parents[1]


def stage(build: Path, name: str) -> Path:
    if not re.fullmatch(r"[a-zA-Z0-9][a-zA-Z0-9_-]{0,54}", name):
        raise ValueError("Choose a simple folder name under work")
    sources = {
        "Rekala Studio.exe": ROOT / "target" / "debug" / "rekala-studio.exe",
        "ffmpeg.exe": build / "ffmpeg.exe",
        "ffprobe.exe": build / "ffprobe.exe",
    }
    for src in [*sources.values(), build / "Rekala Studio.exe", ROOT / "Runtime" / "python.exe"]:
        if not src.is_file():
            raise FileNotFoundError(src)
    folder = ROOT / "work" / name
    folder.mkdir(parents=True, exist_ok=False)
    for dst, src in sources.items():
        shutil.copyfile(src, folder / dst)
    shutil.copytree(ROOT / "Runtime", folder / "Runtime",
                    ignore=shutil.ignore_patterns("Tools", "__pycache__", "*.pyc"))
    for name in ("Render", "bridge"):
        shutil.copytree(ROOT / "tools" / name, folder / "Runtime" / "Tools" / name,
                        ignore=shutil.ignore_patterns("__pycache__", "*.pyc"))
    shutil.copytree(ROOT / "docs" / "guide", folder / "Guide")
    for name in ("Rekala-Studio.png", "Rekala-Studio-on-dark.png", "PlusJakartaSans.ttf"):
        shutil.copyfile(ROOT / "assets" / name, folder / "Guide" / name)
    # These filenames belong to the 0.9 verification suite. Keep its copies
    # isolated from both the editor bundle and a user's imported assets.
    guide = folder / "Guide"
    shutil.copyfile(ROOT / "assets" / "PlusJakartaSans.ttf", guide / "ReviewSans.ttf")
    docs = ROOT.parent / "rekala-studio-docs"
    for name in ("Dusk-FM.rekalascene", "Wildflowers.rekalapackage"):
        for source in (docs / "static" / "downloads", docs / "dist" / "downloads", build / "Guide"):
            if (source / name).is_file():
                shutil.copyfile(source / name, guide / name)
                break
    return folder


if __name__ == "__main__":
    parser = ArgumentParser(description=__doc__)
    parser.add_argument("build", type=Path)
    parser.add_argument("--name", default="Studio2")
    args = parser.parse_args()
    print(stage(args.build.resolve(strict=True), args.name))
