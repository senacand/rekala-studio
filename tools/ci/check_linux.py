# SPDX-License-Identifier: MPL-2.0
"""Inspect the three finished Linux payloads in the read-only build job."""
import argparse
import hashlib
from pathlib import Path
import subprocess
import sys
import zipfile

sys.path.insert(0, str(Path(__file__).resolve().parent))
from release import ROOT, digest, read_receipt, require, verify_snapshot


def check_media(path):
    recipe = ROOT / "tools/media/ffmpeg"
    expected = {}
    for line in (recipe / "sources.sha256").read_text(encoding="ascii").splitlines():
        checksum, name = line.split()
        expected["sources/" + name] = checksum
    for item in (ROOT / "tools/linux/build-media.sh", recipe / "fetch.py",
                 recipe / "COPYING.GPLv3", recipe / "sources.sha256"):
        expected[item.relative_to(ROOT).as_posix()] = digest(item)
    with zipfile.ZipFile(path) as archive:
        require(sorted(archive.namelist()) == sorted(expected), "Incomplete Linux media sources.")
        for name, checksum in expected.items():
            with archive.open(name) as source:
                require(hashlib.file_digest(source, "sha256").hexdigest() == checksum,
                        f"Incorrect media source or build script: {name}")


def inspect(home, receipt):
    print(f"Checking {home}", flush=True)
    snapshot = home / "Source/Rekala-Studio-Source.zip"
    media = home / "ThirdParty/FFmpeg/Corresponding-Source.zip"
    with zipfile.ZipFile(snapshot) as source:
        verify_snapshot(source, receipt)
    check_media(media)
    require((home / "LICENSE").is_file() and (home / "ThirdParty/Notices.txt").is_file(),
            "Missing distribution notices.")
    # Arch adjusts library search paths, so compare the source archives and
    # unchanged bridge and runtime files, not the patched executable bytes.
    return [digest(path) for path in (snapshot, media, home / "Runtime/bin/python3",
                                     home / "Runtime/Tools/bridge/rekala_mcp.py")]


def verify(folder):
    receipt = read_receipt(ROOT / "work")
    app = folder / "squashfs-root/usr/lib/rekala-studio"
    flat = folder / "flatpak/files/lib/rekala-studio"
    arch = folder / "arch/usr/lib/rekala-studio"
    expected = inspect(app, receipt)
    for home in (flat, arch):
        require(inspect(home, receipt) == expected, f"Different payload in {home}")
    version = subprocess.check_output([flat / "rekala-studio", "--version"], text=True).strip()
    require(version == "Rekala Studio " + receipt["version"], "Incorrect Flatpak version")
    metadata = (folder / "flatpak/metadata").read_text(encoding="utf-8")
    require("name=app.rekala.Studio" in metadata and "command=rekala-studio" in metadata,
            "Expected Rekala Studio Flatpak metadata.")
    print("All three Linux packages have matching editor and media sources.")


if __name__ == "__main__":
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("folder", type=Path)
    verify(parser.parse_args().folder)
