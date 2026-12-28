# SPDX-License-Identifier: MPL-2.0
"""Build the AppImage, Flatpak and matching Arch recipe without installing them."""
import argparse
import os
from pathlib import Path
import platform
import subprocess
import sys
import tempfile

sys.path.insert(0, str(Path(__file__).resolve().parent))
import package
import stage
from stage import HERE, ROOT, require


def run(*command, **kwargs):
    subprocess.run(command, cwd=ROOT, check=True, **kwargs)


def build(args):
    require(platform.machine() == "x86_64" and sys.platform == "linux", "Build on x86-64 Linux")
    require(not args.out.exists(), "Choose a fresh output folder")
    args.sources = args.cache / "sources"
    downloads = args.cache / "downloads"
    target = args.cache / "target"
    if not args.offline:
        run(sys.executable, "-IB", HERE / "fetch.py", downloads)
        run(sys.executable, "-IB", ROOT / "tools/media/ffmpeg/fetch.py", args.sources)
        run("cargo", "fetch", "--locked", "--target", "x86_64-unknown-linux-gnu")

    # Strip symbols and remap the paths Rust embeds in panic diagnostics.
    env = os.environ.copy()
    env["CARGO_PROFILE_RELEASE_STRIP"] = "symbols"
    flags = [f"--remap-path-prefix={path}={stable}" for path, stable in (
        (Path.home(), "/build"), (args.cache, "/build/inputs"), (ROOT, "/build/rekala"))]
    env["CARGO_ENCODED_RUSTFLAGS"] = "\x1f".join(flags)
    examples = ["--example", "collections"] if args.with_smoke_example else []
    run("cargo", "build", "--release", "--offline", "--locked", "--features", "shader-tools",
        "--target-dir", target, "--bin", "rekala-studio", "--example", "validate_shader", *examples, env=env)
    with tempfile.TemporaryDirectory(prefix="rekala-stage-") as tmp:
        work = Path(tmp)
        if not args.media:
            args.media = work / "media"
            run("bash", HERE / "build-media.sh", args.sources, args.media,
                env={**os.environ, "TMPDIR": tmp})
        payload = work / "payload"
        stage.stage(argparse.Namespace(cache=downloads, release=target / "release",
                                      sources=args.sources, media=args.media, out=payload))
        package.package(argparse.Namespace(cache=downloads, sysroot=args.sysroot,
                                           payload=payload, out=args.out))
    print(f"Packages and SHA256SUMS are in {args.out}")


if __name__ == "__main__":
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--out", type=Path, required=True)
    parser.add_argument("--cache", type=Path, required=True,
                        help="Build directory with downloads, sources and target subfolders")
    parser.add_argument("--with-smoke-example", action="store_true",
                        help="Also build the sample project generator for package tests")
    parser.add_argument("--offline", action="store_true", help="Use verified cached inputs")
    parser.add_argument("--media", type=Path, help="Reuse a trusted result of build-media.sh")
    parser.add_argument("--sysroot", type=Path, default=Path("/"), help="Ubuntu library and notice root")
    options = parser.parse_args()
    for key in ("out", "cache", "media", "sysroot"):
        if path := getattr(options, key):
            setattr(options, key, path.resolve())
    build(options)
