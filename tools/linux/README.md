# Linux packages

The [GitHub release workflow](../../docs/releases.md) builds all three formats alongside Windows. For local builds, use an x86-64 Linux filesystem, including Ubuntu in WSL 2. The build produces an AppImage, a Flatpak, a matching Arch package recipe and SHA-256 checksums. Run the recipe on Arch to produce a native package for Omarchy. All three formats contain the same optimized editor, native media programs and private Python installation. Local builds are unsigned.

## Try a build

Choose one format. For a GitHub build, download `SHA256SUMS-Linux.txt` with the package. From the download folder, run `sha256sum --ignore-missing -c SHA256SUMS-Linux.txt` and check that your package reports `OK`. Local builds use `SHA256SUMS` instead.

**Omarchy and Arch Linux** can install the local `.pkg.tar.zst` directly. Use this option to launch Rekala Studio from the app menu or open a `.rekala` file from the file manager. Run the install command in a folder with exactly one version of the package.

```sh
sudo pacman -U ./rekala-studio-bin-*-x86_64.pkg.tar.zst
rekala-studio
```

The package uses Arch's Vulkan driver, Wayland libraries and desktop portal. Hyprland can use a file chooser from `xdg-desktop-portal-gtk` if the configured portal lacks one. The Wayland app ID is `app.rekala.Studio`. No custom window rules are required. To uninstall, use `sudo pacman -R rekala-studio-bin`. To update, install the next local package with `pacman -U`.

**AppImage** is the quickest option on an Ubuntu 24.04 or similar desktop with glibc 2.39, ALSA and a Vulkan driver. Keep the executable in a stable folder if you use MCP. Moving it changes the command an assistant runs.

```sh
chmod +x ./Rekala-Studio-*-x86_64.AppImage
./Rekala-Studio-*-x86_64.AppImage
```

If FUSE is unavailable, run `APPIMAGE_EXTRACT_AND_RUN=1 ./Rekala-Studio-*-x86_64.AppImage`. This extracts the package on each launch.

**Flatpak** supplies its own userspace through the Freedesktop 26.08 runtime. The first install can download the runtime and graphics extensions. The bundle points to Flathub for those dependencies. The editor itself comes from your local file.

```sh
flatpak install --user --bundle ./Rekala-Studio-*-x86_64.flatpak
flatpak run app.rekala.Studio
```

The default Flatpak project directory is `~/Rekala Studio Projects`. Use the desktop file chooser to grant access elsewhere. File selection requires a working XDG desktop portal. The sandbox requests graphics, sound, display and shared memory access. It has no general network or home-directory permission. Check the installed permissions with `flatpak info --user --show-permissions app.rekala.Studio`.

## Build from source

Use the repository root. On Ubuntu 24.04, install Rust through [rustup](https://rustup.rs/) at or above the version in [Cargo.toml](../../Cargo.toml). The build uses the GNU x86-64 target, Python 3.12, and these packages.

```sh
sudo apt install build-essential pkg-config libasound2-dev libdrm-dev libva-dev \
  libxkbcommon-x11-0 libxcb-xkb1 libvulkan1 mesa-vulkan-drivers \
  patchelf flatpak desktop-file-utils appstream squashfs-tools \
  ca-certificates curl git gnupg python3 xz-utils cmake ninja-build meson nasm
```

Run `python3 -IB tools/linux/test_packaging.py` to check the runtime contents, launcher, Arch recipe and Flatpak permissions before building. A quick `cargo run --locked` starts the editor. For both complete packages, use a cache outside the source tree and a fresh output path.

```sh
cache="$HOME/.cache/rekala-linux"
out="$PWD/dist/linux-$(date +%Y%m%d-%H%M%S)"
python3 -IB tools/linux/build.py --cache "$cache" --out "$out"
(cd "$out" && sha256sum -c SHA256SUMS)
```

The first build fetches locked Rust dependencies, the [runtime inputs](inputs.json) and [media sources](../media/ffmpeg/sources.sha256). To reuse a populated cache, append `--offline`. Keep the verified AppImage tooling in the cache. Its upstream continuous releases can change. If the digest differs, stop and check the replacement before updating a pin.

The default build recompiles FFmpeg and FFprobe. To iterate on the editor alone, build the tools once and reuse their directory with `--media`.

```sh
bash tools/linux/build-media.sh "$cache/sources" "$cache/media"
python3 -IB tools/linux/build.py --offline --cache "$cache" --media "$cache/media" \
  --out "$PWD/dist/linux-next"
```

Use a fresh media directory after changing the recipe, sources or toolchain. Set `JOBS` to limit the media build. The optional `--sysroot` points the AppImage packager at an extracted Ubuntu filesystem containing the library files and their copyright notices. It defaults to `/`.

## Build the Omarchy package on Arch

The [recipe template](PKGBUILD.in) uses the version from Cargo and the digest of the finished AppImage. Copy the generated `PKGBUILD`, its matching AppImage and `SHA256SUMS` together to a fresh folder on Arch or Omarchy. Run these commands as a regular user with `base-devel` installed. Review the recipe before running it. The dependency step may prompt for permission to install missing Arch packages.

```sh
sha256sum --ignore-missing -c SHA256SUMS
makepkg --syncdeps
sha256sum ./rekala-studio-bin-*-x86_64.pkg.tar.zst
```

`makepkg` verifies the AppImage again, extracts its payload and checks the editor, Python and media tools. The installed editor runs from `/usr/bin/rekala-studio`. It uses the system VA-API, DRM and X11 libraries and has no runtime dependency on the AppImage or FUSE. The private Python runtime omits Tk and the legacy Unix `crypt` module. The package registers `.rekala` files through the shared MIME database.

## Check the finished packages

Use a disposable desktop account or test profile. Run the command for each format you built. The checks start a visible editor, open a new copy of an example, enable local MCP for the copy and write files there. Close other test instances first. Run each command with a fresh output folder. Install the Flatpak in the test profile before its check.

```sh
cargo run --locked --example collections
sample="$PWD/work/collections/sky/sky.rekala"
tests="$HOME/Rekala Studio Projects"
python3 -IB tools/linux/smoke.py --sample "$sample" --appimage "$out"/*.AppImage \
  --output "$tests/AppImage test"
python3 -IB tools/linux/smoke.py --sample "$sample" --flatpak \
  --output "$tests/Flatpak test"
python3 -IB tools/linux/smoke.py --sample "$sample" --native /usr/bin/rekala-studio \
  --output "$tests/Arch test"
```

The test requests an image and audio from the editor through MCP, checks that stale edits are rejected, exports an MP4 and reopens the saved project. Inspect `review.jpg`, `reopened.png` and the file in `exports`. The expected result is 24 frames at 960 × 540 and 30 fps with a 48 kHz soundtrack. The test tone is generated locally.

On Arch, check the installed files with `pacman -Qkk rekala-studio-bin`. Run `gio open "$sample"` and confirm the project opens. With Hyprland, use `hyprctl clients` to check the window class and confirm it is running on native Wayland. Try a tiled layout and a maximized window.

On each target system, check Wayland and X11 as available. Import the exported MP4 into a new project, play it with sound and scrub an effect. Open a project outside the default folder through the chooser and export it. Record both the Vulkan adapter and the encoder. A working NVENC export can still use a software renderer. Hardware acceleration depends on the installed drivers and device access. Check Automatic and CPU separately.

## How the package fits together

- [build.py](build.py) coordinates locked builds. [stage.py](stage.py) assembles the editor, [private runtime](runtime.py), Python adapter, Looks converter, SDK, Daybreak example, skill and notices. Python loads only its packaged standard library, native modules and wheels. Project code still requires the editor's normal session approval.
- [package.py](package.py) wraps the same staged directory under `/usr` in the AppImage and `/app` in the Flatpak. AppImage library paths are scoped to the binaries that need them. Leave the Vulkan driver to the host. The Flatpak uses the Freedesktop graphics extension.
- [launcher.sh](launcher.sh) starts either the editor or the stdio bridge. Copy the connection from **Connect MCP** after enabling it in a project. The [desktop](../../src/desktop/connect/launcher.rs) emits the AppImage path or `flatpak run app.rekala.Studio` followed by `--mcp-stdio --project` and the project directory. The sandbox keeps its mailbox under its own XDG data directory. The transport never listens on a port.
- The [native graphics policy](../../src/gpu/backend.rs) is shared by the window, offscreen rendering and exports. The Linux release uses Vulkan. DXC in the package converts imported HLSL to portable shaders. The [encoder probe](../../src/export/encoder.rs) checks NVIDIA, Intel, AMD and VA-API support separately and falls back to x264 in Automatic mode.
- All packages include the corresponding media source and build recipe under `lib/rekala-studio/ThirdParty/FFmpeg`. For public distribution use a clean checkout, verify the matching editor source snapshot and review every notice. Local packaging does not modify release tags, hosted downloads or the Windows installer.
