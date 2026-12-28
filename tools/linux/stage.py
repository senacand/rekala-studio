# SPDX-License-Identifier: MPL-2.0
"""Stage one native, relocatable payload for both x86-64 Linux packages."""
import argparse
from pathlib import Path
import platform
import subprocess
import sys
import zipfile

HERE = Path(__file__).resolve().parent
sys.path.insert(0, str(HERE))
import fetch
import runtime
import bundle
from bundle import ROOT, copy, folder, require, release_version

APP_ID = "app.rekala.Studio"
RECIPE = ROOT / "tools/media/ffmpeg"


def executable(src, dst):
    copy(src, dst)
    dst.chmod(0o755)


def media_tools(home, media, sources):
    target = home / "ThirdParty/FFmpeg"
    copy(RECIPE / "COPYING.GPLv3", target / "COPYING.GPLv3")
    folder(RECIPE / "Notices", target / "Notices", skip={"MinGW-w64.txt"})
    # Only package the two outputs of the Linux build, never a Windows
    # media kit or the developer's PATH. Keep corresponding sources with them.
    digests = (media / "binaries.sha256").read_text(encoding="ascii").splitlines()
    for name in ("ffmpeg", "ffprobe"):
        require(f"{bundle.digest(media / name)}  {name}" in digests, f"Unexpected {name}")
        executable(media / name, home / name)
        subprocess.run([home / name, "-v", "error", "-version"], stdout=subprocess.DEVNULL, check=True)
    with zipfile.ZipFile(target / "Corresponding-Source.zip", "x") as z:
        for line in (RECIPE / "sources.sha256").read_text(encoding="ascii").splitlines():
            digest, name = line.split()
            archive = sources / name
            require(Path(name).name == name and not archive.is_symlink()
                    and bundle.digest(archive) == digest, f"Unexpected media source {name}")
            z.write(archive, "sources/" + name)
        for f in (HERE / "build-media.sh", RECIPE / "sources.sha256",
                  RECIPE / "fetch.py", RECIPE / "COPYING.GPLv3"):
            z.write(f, f.relative_to(ROOT))
    (target / "README.txt").write_text(
        "FFmpeg and ffprobe run as separate programs under the GNU GPL v3 or later.\n"
        "Extract Corresponding-Source.zip in a new directory on x86-64 Linux.\n"
        "Install GCC, G++, make, pkg-config, CMake, Ninja, Meson, NASM, Python 3,\n"
        "tar, xz, libva-dev and libdrm-dev. From the extracted directory run\n\n"
        "    bash tools/linux/build-media.sh sources rebuilt\n\n"
        "To replace them, extract the AppImage with --appimage-extract and copy the\n"
        "two executables into squashfs-root/usr/lib/rekala-studio. Launch AppRun.\n"
        "For Flatpak, stage the rebuilt pair with tools/linux/stage.py and repackage.\n",
        encoding="utf-8")


def notices(home):
    third = home / "ThirdParty"
    bundle.crate_notices(home, "x86_64-unknown-linux-gnu")
    folder(ROOT / "licenses", third)
    copy(HERE / "inputs.json", third / "Linux-inputs.json")
    copy(ROOT / "assets/PlusJakartaSans-OFL.txt", third / "PlusJakartaSans-OFL.txt")
    (third / "Notices.txt").write_text(
        "Rekala Studio for Linux\n\n"
        "FFmpeg and ffprobe, source and build instructions    FFmpeg/\n"
        "Rust dependencies and licenses                       Rust/Crates.txt and Rust/\n"
        "DXC, DXIL and LLVM                                   DXC/\n"
        "lilToon reference shader                             lilToon.txt\n"
        "Plus Jakarta Sans                                    PlusJakartaSans-OFL.txt\n"
        "Python                                               ../Runtime/lib/python3.12/LICENSE.txt\n"
        "Python, DXC and packaging tool downloads              Linux-inputs.json\n"
        "NumPy and Pillow                                     ../Runtime/lib/python3.12/site-packages/*dist-info/licenses/\n"
        "ufbx                                                 ufbx-LICENSE.txt\n\n"
        "This software is based in part on the work of the Independent JPEG Group.\n"
        "The modified egui-wgpu renderer serializes surface configuration against preview\n"
        "submissions, widens the filter for scaled textures and adjusts dark glyph coverage.\n",
        encoding="utf-8")
    bundle.stage_source(home)


def stage(args):
    require(sys.platform == "linux" and platform.machine() == "x86_64", "Use x86-64 Linux")
    pins = fetch.inputs()
    # Packaging never runs unverified downloaded tooling or fetches missing inputs.
    for row in pins.values():
        fetch.checked(args.cache, row)
    release_version.plan(ROOT, "none")
    dest = args.out
    dest.mkdir(parents=True)
    home = dest / "lib/rekala-studio"
    executable(HERE / "launcher.sh", dest / "bin/rekala-studio")
    executable(args.release / "rekala-studio", home / "rekala-studio")
    version = subprocess.check_output([home / "rekala-studio", "--version"], text=True).strip()
    require(version == "Rekala Studio " + release_version.current(), "Rebuild the editor")
    runtime.interpreter(home, args.cache, pins)
    runtime.shader_import(home, args.cache, pins, args.release)
    bundle.stage_tools(home, legacy_bridge=False)
    bundle.editor_resources(home)
    media_tools(home, args.media, args.sources)
    notices(home)
    copy(ROOT / "assets/icon.png", dest / f"share/icons/hicolor/256x256/apps/{APP_ID}.png")
    for loc, suffix in (("applications", ".desktop"), ("metainfo", ".metainfo.xml")):
        name = APP_ID + suffix
        copy(HERE / name, dest / "share" / loc / name)
    print(f"Staged {version} in {dest}")


if __name__ == "__main__":
    parser = argparse.ArgumentParser(description=__doc__)
    for key in ("release", "cache", "sources", "media", "out"):
        parser.add_argument("--" + key, type=Path, required=True)
    stage(parser.parse_args())
