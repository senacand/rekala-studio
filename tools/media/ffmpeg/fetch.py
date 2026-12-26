# SPDX-License-Identifier: GPL-3.0-or-later
"""Optional online maintainer tool. Rebuilding an extracted source kit never runs this."""
import concurrent.futures
import hashlib
import os
from pathlib import Path
import subprocess
import sys
import tempfile

ROOT = Path(__file__).resolve().parent
FF = "ffmpeg-8.1.4.tar.xz"
KEY = "FCF986EA15E6E293A5644F10B4322F04D67658D8"
RELEASE = "8155bdaf6640bfcec206d543a152832d1737a225eb64edf7d9e4f912f0f04bac"
# name, upstream, ref (or pinned commit), object ID, optional paths. Only
# AMD's public headers and license are needed, never its runtime binaries.
REPOS = [
    ("x264-b35605a", "code.videolan.org/videolan/x264", "", "b35605ace3ddf7c1a5d67a2eb553f034aef41d55", []),
    ("dav1d-1.5.5", "code.videolan.org/videolan/dav1d", "1.5.5", "0218c8dd014e7aafe0e96c62a8fcb32eb67b5ac7", []),
    ("nv-codec-headers-12.2.72.0", "github.com/FFmpeg/nv-codec-headers", "n12.2.72.0", "157becbf51c8b813425572b75c06c370bd43d8fd", []),
    ("AMF-1.5.3", "github.com/GPUOpen-LibrariesAndSDKs/AMF", "v1.5.3", "57ee0cfb0e1a08d9041f77435653794c1b012be0",
        ["amf/public/include", "LICENSE.txt"]),
    ("libvpl-2.17.0", "github.com/intel/libvpl", "v2.17.0", "d77f9195cf495b937631607333288fd917ae8939", []),
    ("zlib-1.4", "github.com/madler/zlib", "v1.4", "dd9d5c2d62b52e8acb0e678de5768087eedce914", []),
    ("libvpx-1.17.0", "github.com/webmproject/libvpx", "v1.17.0", "82615ff0733cd4063838c352bc2e2ab225f37ade", []),
    ("snappy-1.3.1", "github.com/google/snappy", "1.3.1", "9c28114a38866f6deeaa826db918293bc28ae410", []),
]


def digest(file):
    return hashlib.sha256(file.read_bytes()).hexdigest()


def release(dest):
    def download(name, url):
        path = dest / name
        if not path.exists():
            with tempfile.TemporaryDirectory(dir=dest) as directory:
                temporary = Path(directory) / name
                subprocess.run(["curl", "-fsSL", "--proto", "=https", "--retry", "3",
                                "--max-time", "300", "-o", temporary, url], check=True)
                temporary.rename(path)
        return path
    key = download("ffmpeg-devel.asc", "https://ffmpeg.org/ffmpeg-devel.asc")
    tar = download(FF, "https://ffmpeg.org/releases/" + FF)
    asc = download(FF + ".asc", "https://ffmpeg.org/releases/" + FF + ".asc")
    if digest(tar) != RELEASE:
        raise ValueError("Release digest mismatch")
    with tempfile.TemporaryDirectory() as work:
        keyring = Path(work) / "public.gpg"
        subprocess.run(["gpg", "--dearmor", "-o", keyring, key], check=True)
        status = subprocess.check_output(["gpgv", "--keyring", keyring, "--status-fd", "1", asc, tar], text=True)
        if "[GNUPG:] VALIDSIG " + KEY + " " not in status:
            raise ValueError("Unexpected release signer")


def checkout(dest, row):
    name, upstream, tag, expected, paths = row
    url = "https://" + upstream + ".git"
    path = dest / (name + ".tar.xz")
    if path.is_file():
        return
    with tempfile.TemporaryDirectory() as work:
        def git(*args):
            return subprocess.check_output(["git", *args], cwd=work, env=dict(os.environ,
                GIT_TERMINAL_PROMPT="0", GIT_CONFIG_GLOBAL=os.devnull, GIT_CONFIG_NOSYSTEM="1"))
        git("init", "-q")
        git("remote", "add", "origin", url)
        git("fetch", "-q", "--depth=1", "--no-tags", *(["--filter=blob:none"] if paths else []),
            "origin", "refs/tags/" + tag if tag else expected)
        if git("rev-parse", "FETCH_HEAD").decode().strip() != expected:
            raise ValueError(f"{name} upstream object changed")
        rev = git("rev-parse", "FETCH_HEAD^{commit}").decode().strip()
        if paths:  # Prefetch the selected headers together instead of a request per blob.
            git("checkout", "-q", rev, "--", *paths)
        git("archive", "--format=tar", "--prefix=" + name + "/", "-o", "source.tar", rev, "--", *paths)
        subprocess.run(["xz", "-T1", "-6", "source.tar"], cwd=work, check=True)
        path.write_bytes((Path(work) / "source.tar.xz").read_bytes())
        print(name, rev, digest(path), flush=True)


def main():
    dest = Path(sys.argv[1]).resolve() if len(sys.argv) > 1 else ROOT / "sources"
    dest.mkdir(parents=True, exist_ok=True)
    release(dest)
    with concurrent.futures.ThreadPoolExecutor(max_workers=3) as pool:
        list(pool.map(lambda row: checkout(dest, row), REPOS))
    if (ROOT / "sources.sha256").is_file():
        subprocess.run(["sha256sum", "-c", ROOT / "sources.sha256"], cwd=dest, check=True)


if __name__ == "__main__":
    main()
