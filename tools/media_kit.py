# SPDX-License-Identifier: MPL-2.0
"""Build or stage the Windows media kit. No network or installed editor needed."""
from __future__ import annotations

import argparse
import hashlib
from pathlib import Path, PurePosixPath
import re
import shutil
import tempfile
import zipfile

MEDIA = Path(__file__).resolve().parent / "media"
RECIPE = MEDIA / "ffmpeg"
MANIFEST = "SHA256SUMS.txt"
BINARY_LIST = "reference/binaries.sha256"
SOURCE = "ThirdParty/FFmpeg/FFmpeg-8.1.4-Windows-x64-Source.zip"
STAMP = (2026, 11, 30, 18, 0, 0)


def require(ok, message):
    if not ok:
        raise ValueError(message)


def hashes(path):
    result = {}
    for line in path.read_text("ascii").splitlines():
        value, _, name = line.partition("  ")
        relative = PurePosixPath(name)
        require(re.fullmatch("[0-9a-f]{64}", value) and name and name == relative.as_posix()
                and not relative.is_absolute() and ".." not in relative.parts
                and not re.search(r"[:\\\x00-\x1f]", name) and name not in result,
                f"Invalid entry in {path.name}")
        result[name] = value
    require(result and len(result) == len({p.casefold() for p in result}), f"Check {path.name}")
    return result


def inputs():
    sources = hashes(RECIPE / MANIFEST)
    binaries = hashes(RECIPE / BINARY_LIST)
    require(set(binaries) == {"ffmpeg.exe", "ffprobe.exe"}, "Check the media program list")
    require({"build.sh", "fetch.py", "toolchain.sh", "COPYING.GPLv3", "Notices/GPL-3.0.txt",
             "sources/ffmpeg-8.1.4.tar.xz", BINARY_LIST}.issubset(sources),
            "Incomplete FFmpeg recipe")
    require({n.removeprefix("sources/"): h for n, h in sources.items() if n.startswith("sources/")}
            == hashes(RECIPE / "sources.sha256"), "FFmpeg sources do not match the recipe")
    sources[MANIFEST] = hashlib.sha256((RECIPE / MANIFEST).read_bytes()).hexdigest()
    return sources, binaries


def checked(path, expected):
    require(path.is_file() and not path.is_symlink(), f"Missing regular file: {path}")
    data = path.read_bytes()
    require(hashlib.sha256(data).hexdigest() == expected, f"Checksum mismatch: {path}")
    return data


def add(archive, name, data):
    info = zipfile.ZipInfo(name, STAMP)
    info.create_system = 3
    info.external_attr = (0o100755 if name.endswith(".sh") else 0o100644) << 16
    method = zipfile.ZIP_STORED if name.endswith((".tar.xz", ".zip")) else zipfile.ZIP_DEFLATED
    archive.writestr(info, data, compress_type=method, compresslevel=9)


def verify_source(path, expected):
    # Match every signed-off member, including patches, notices and source tarballs.
    # Compression choices and archive timestamps are immaterial.
    with zipfile.ZipFile(path) as z:
        require(sorted(z.namelist()) == sorted(expected), "Wrong FFmpeg source file list")
        for name, checksum in expected.items():
            require(z.getinfo(name).file_size <= 64 * 1024**2, f"Oversized source: {name}")
            with z.open(name) as member:
                require(hashlib.file_digest(member, "sha256").hexdigest() == checksum,
                        f"Wrong FFmpeg source file: {name}")


def notices(files):
    yield "ThirdParty/FFmpeg/Read me.txt", (MEDIA / "Read me.txt").read_bytes()
    for name, expected in files.items():
        if name.startswith("Notices/"):
            yield "ThirdParty/FFmpeg/" + name, checked(RECIPE / name, expected)


def create(build, sources, output):
    files, binaries = inputs()
    output.parent.mkdir(parents=True, exist_ok=True)
    require(not output.exists(), f"Choose an unused output path: {output}")
    with tempfile.TemporaryDirectory(dir=output.parent) as temp:
        source = Path(temp) / "source.zip"
        with zipfile.ZipFile(source, "x") as z:
            for name, expected in sorted(files.items()):
                path = sources / name[8:] if name.startswith("sources/") else RECIPE / name
                add(z, name, checked(path, expected))
        verify_source(source, files)
        staged = Path(temp) / "kit.zip"
        with zipfile.ZipFile(staged, "x") as z:
            for name, expected in binaries.items():
                add(z, name, checked(build / name, expected))
            add(z, SOURCE, source.read_bytes())
            for name, data in notices(files):
                add(z, name, data)
        with staged.open("rb") as data, output.open("xb") as target:
            shutil.copyfileobj(data, target)
    print(f"Verified FFmpeg and ffprobe with {len(files)} source kit files. Wrote {output}")


def install_media(archive, home):
    """Allow either the standalone kit or a matching Rekala Studio portable ZIP."""
    files, binaries = inputs()
    wanted = {*binaries, SOURCE}
    with zipfile.ZipFile(archive) as package:
        available = {}
        for entry in package.infolist():
            name = entry.filename.removeprefix("Rekala Studio/")
            if name in wanted:
                require(name not in available and entry.file_size < 256 * 1024**2,
                        f"Invalid media member: {name}")
                available[name] = entry
        require(set(available) == wanted, "Select a complete matching Windows media kit")
        # Destinations come exclusively from our recipe. Never expand arbitrary archive paths.
        for name in sorted(wanted):
            path = home / name
            path.parent.mkdir(parents=True, exist_ok=True)
            with package.open(available[name]) as source, path.open("xb") as target:
                shutil.copyfileobj(source, target)
            if name == SOURCE:
                verify_source(path, files)
            else:
                with path.open("rb") as f:
                    require(hashlib.file_digest(f, "sha256").hexdigest() == binaries[name],
                            f"Unexpected {name} build")
    for name, data in notices(files):
        target = home / name
        target.parent.mkdir(parents=True, exist_ok=True)
        with target.open("xb") as f:
            f.write(data)


if __name__ == "__main__":
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--build", required=True, type=Path, help="build.sh output folder")
    parser.add_argument("--sources", required=True, type=Path, help="fetch.py output folder")
    parser.add_argument("--output", required=True, type=Path, help="A new Windows media kit ZIP")
    args = parser.parse_args()
    create(args.build, args.sources, args.output)
