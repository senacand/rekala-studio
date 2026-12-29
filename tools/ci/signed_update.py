# SPDX-License-Identifier: MPL-2.0
"""Build the Windows feed from the exact files checked by release.finalize."""
from __future__ import annotations

import hashlib
import json
from pathlib import Path
import re
import subprocess

RELEASES = "https://github.com/senacand/rekala-studio/releases"
SIGNER = Path(__file__).with_name("update-key.cjs")
FEED = "stable.json"


def describe(folder: Path, version: str, revision: str, media_name: str) -> dict:
    """Field order is part of v1. Sign the compact UTF-8 JSON without a line ending."""
    semver = r"(?:0|[1-9][0-9]{0,7})(?:\.(?:0|[1-9][0-9]{0,7})){2}"
    media = re.fullmatch(rf"FFmpeg-({semver})-Windows-x64-Source\.zip", media_name)
    if (not media or not re.fullmatch(semver, version) or not re.fullmatch("[a-f0-9]{40}", revision)):
        raise ValueError("Invalid stable release identity")

    def asset(name):
        file = folder / name
        size = file.stat().st_size
        if not file.is_file() or file.is_symlink() or not 0 < size <= 2**31:
            raise ValueError(f"Invalid package {name}")
        with file.open("rb") as data:
            sha = hashlib.file_digest(data, "sha256").hexdigest()
        return {"url": f"{RELEASES}/download/v{version}/{name}", "size": size, "sha256": sha}

    stem = f"Rekala-Studio-{version}-Windows-x64"
    return {
        "schema": 1, "product": "app.rekala.Studio", "channel": "stable",
        "version": version, "revision": revision, "ffmpeg": media[1],
        "notes": f"{RELEASES}/tag/v{version}",
        "windows": {
            "installer": asset(f"{stem}-Setup.exe"),
            "portable": asset(f"{stem}-Portable.zip"),
            "source": asset(media_name),
            "checksums": asset("SHA256SUMS.txt"),
        },
    }


def sign_feed(folder: Path, receipt: dict, media_name: str, secret: str) -> str:
    if not secret:
        raise ValueError("A release draft needs the protected update signing key.")
    release = describe(folder, receipt["version"], receipt["revision"], media_name)
    # Node's built-in Ed25519 implementation signs the bytes and immediately
    # checks them against the embedded key. Keep the secret off the command line.
    result = subprocess.run(
        ["node", str(SIGNER)], check=True, capture_output=True, timeout=30,
        input=json.dumps({"release": release, "secret": secret}).encode("utf-8"),
    )
    if json.loads(result.stdout)["release"] != release:
        raise ValueError("Signed update does not match the verified packages")
    target = folder.parent / FEED
    target.write_bytes(result.stdout)
    return str(target)
