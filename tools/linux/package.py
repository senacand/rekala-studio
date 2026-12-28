# SPDX-License-Identifier: MPL-2.0
"""Wrap a staged native payload. No installs, signing or repository publication."""
import argparse
import os
from pathlib import Path
import shutil
import subprocess
import sys
import tempfile

sys.path.insert(0, str(Path(__file__).resolve().parent))
from stage import APP_ID, bundle, copy, fetch, release_version, require

PLATFORM = "26.08"
RUNTIME_REPO = "https://dl.flathub.org/repo/flathub.flatpakrepo"


def run(*cmd, **opts):
    subprocess.run(cmd, check=True, **opts)


def shared_library(root, home, directory, soname, package):
    prefix = root / "usr"
    library = (prefix / "lib/x86_64-linux-gnu" / soname).resolve(strict=True)
    notice = (prefix / "share/doc" / package / "copyright").resolve(strict=True)
    require(library.is_relative_to(root) and notice.is_relative_to(root), f"Invalid {package} sysroot")
    copy(library, home / directory / soname)
    copy(notice, home / "ThirdParty/Linux" / (package + ".txt"))


def appimage(work, args, dest):
    # Scope the VA dependencies to the two command-line tools. In particular
    # don't override the editor's Vulkan loader, GPU driver, Wayland or ALSA.
    image = work / "AppDir"
    shutil.copytree(args.payload, image / "usr")
    home = image / "usr/lib/rekala-studio"
    for soname, package in (("libva.so.2", "libva2"), ("libva-drm.so.2", "libva-drm2"),
                            ("libdrm.so.2", "libdrm2")):
        shared_library(args.sysroot, home, "va", soname, package)
    for name in ("ffmpeg", "ffprobe"):
        run("patchelf", "--set-rpath", "$ORIGIN/va", home / name)
        run(home / name, "-version", stdout=subprocess.DEVNULL)
    # winit opens this pair dynamically. A desktop may have Wayland's
    # libxkbcommon but lack its X11 adapter, even with a working X server.
    for soname, package in (("libxkbcommon-x11.so.0", "libxkbcommon-x11-0"),
                            ("libxcb-xkb.so.1", "libxcb-xkb1")):
        shared_library(args.sysroot, home, "x11", soname, package)
    run("patchelf", "--set-rpath", "$ORIGIN/x11", home / "rekala-studio")
    run("patchelf", "--set-rpath", "$ORIGIN", home / "x11/libxkbcommon-x11.so.0")
    # appimagetool looks for the older filename in the same metadata directory.
    meta = image / "usr/share/metainfo"
    (meta / f"{APP_ID}.metainfo.xml").rename(meta / f"{APP_ID}.appdata.xml")
    (image / "AppRun").symlink_to("usr/bin/rekala-studio")
    (image / f"{APP_ID}.desktop").symlink_to(f"usr/share/applications/{APP_ID}.desktop")
    (image / f"{APP_ID}.png").symlink_to(f"usr/share/icons/hicolor/256x256/apps/{APP_ID}.png")
    (image / ".DirIcon").symlink_to(f"{APP_ID}.png")
    # Use a local copy verified immediately before execution. Extracting the
    # builder also works on systems which cannot mount FUSE in a build job.
    pins = fetch.inputs()
    tool = work / "appimagetool"
    runtime = work / "runtime"
    for name, path in (("appimagetool", tool), ("appimage-runtime", runtime)):
        path.write_bytes(fetch.checked(args.cache, pins[name]).read())
        path.chmod(0o755)
    run(tool, "--appimage-extract", cwd=work, stdout=subprocess.DEVNULL)
    run(work / "squashfs-root/AppRun", "--runtime-file", runtime, image, dest, cwd=work,
        env={**os.environ, "ARCH": "x86_64"})


def flatpak(work, args, dest):
    # The editor and its media programs were built before packaging. Pin the
    # freedesktop runtime ABI without requiring a full SDK just to export files.
    build = work / "flatpak"
    repo = work / "repo"
    shutil.copytree(args.payload, build / "files")
    (build / "metadata").write_text(
        f"[Application]\nname={APP_ID}\nruntime=org.freedesktop.Platform/x86_64/{PLATFORM}\n"
        f"sdk=org.freedesktop.Sdk/x86_64/{PLATFORM}\n", encoding="ascii")
    run("flatpak", "build-finish", "--command=rekala-studio", "--share=ipc",
        "--socket=wayland", "--socket=fallback-x11", "--socket=pulseaudio", "--device=dri",
        "--filesystem=~/Rekala Studio Projects:create", build)
    run("flatpak", "build-export", repo, build, "stable")
    run("flatpak", "build-bundle", "--runtime-repo=" + RUNTIME_REPO, repo, dest, APP_ID, "stable")


def arch_recipe(out, version, digest):
    """Pin makepkg to this exact AppImage. No Arch packages or network on the build host."""
    template = Path(__file__).with_name("PKGBUILD.in").read_text(encoding="utf-8")
    recipe = template.replace("@VERSION@", version).replace("@SHA256@", digest)
    path = out / "PKGBUILD"
    path.write_text(recipe, encoding="utf-8", newline="\n")
    return path


def package(args):
    args.out.mkdir(parents=True)
    version = release_version.current()
    name = f"Rekala-Studio-{version}-x86_64"
    require(not any(p.is_symlink() for p in args.payload.rglob("*")), "Use the original staged tree")
    run("desktop-file-validate", args.payload / f"share/applications/{APP_ID}.desktop")
    run("appstreamcli", "validate", "--no-net", args.payload / f"share/metainfo/{APP_ID}.metainfo.xml")
    sums = []
    with tempfile.TemporaryDirectory(prefix="rekala-linux-") as temp:
        for ext, wrapper in (("AppImage", appimage), ("flatpak", flatpak)):
            dest = args.out / f"{name}.{ext}"
            wrapper(Path(temp), args, dest)
            digest = bundle.digest(dest)
            sums.append(f"{digest}  {dest.name}\n")
            if ext == "AppImage":
                recipe = arch_recipe(args.out, version, digest)
                sums.append(f"{bundle.digest(recipe)}  {recipe.name}\n")
    (args.out / "SHA256SUMS").write_text("".join(sums), encoding="ascii")


if __name__ == "__main__":
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--sysroot", type=lambda s: Path(s).resolve(strict=True),
                        default=Path("/"), help="Root of the Ubuntu library and license files")
    for key in ("payload", "cache", "out"):
        parser.add_argument("--" + key, type=lambda s: Path(s).resolve(), required=True)
    package(parser.parse_args())
