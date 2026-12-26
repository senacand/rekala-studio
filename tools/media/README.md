# FFmpeg and ffprobe on Windows

Rekala Studio calls two independent command-line programs. **ffprobe** reads stream details. **FFmpeg** decodes and converts media, creates previews and encodes exports. The Rust build runs without either tool. No FFmpeg library is linked into the editor.

| Goal | What you need |
| --- | --- |
| Run a packaged copy | Both programs already sit beside `Rekala Studio.exe`. |
| Develop and test the editor | Put a Windows x64 pair on `PATH`. No cross compiler is required. |
| Build a distributable package | Reuse a verified media kit or create one with the Linux recipe below. A release executable loads the programs beside it. |

## Local development

Download a Windows build linked from the [FFmpeg downloads page](https://ffmpeg.org/download.html#build-windows). Choose a full build with libx264 and HAP support. Add its `bin` folder to your PowerShell session before launching the editor.

```powershell
$bin = Read-Host 'Full path to the folder containing ffmpeg.exe and ffprobe.exe'
$env:Path = (Resolve-Path -LiteralPath $bin).Path + ';' + $env:Path
ffmpeg.exe -version
ffprobe.exe -version
ffmpeg.exe -hide_banner -encoders | Select-String 'libx264|hap'
.\studio.ps1 run --locked
```

The [tool resolver](../../src/media/tools.rs) checks the application directory first. Only debug builds search absolute folders on `PATH`. Some test fixtures also need encoders for MP3 and Vorbis. Keep a full developer build on `PATH` when running those checks.

## Package an existing media kit

If you already have `media-kit.zip` from this recipe, put it at `.tools/media-kit.zip`. You can also pass `--media-kit PATH` to [bundle.py](../bundle.py) with a matching Rekala Studio portable ZIP. The packager checks both executable hashes and the exact contents of the source archive. It ignores other files in the portable ZIP.

## Create the kit from a clean clone

You only need this for Windows distribution if you have no matching kit. The repository contains the pinned recipe, notices and checksums. The downloads and executables stay outside Git.

Open a Bash shell in **Ubuntu 24.04 x86-64**, either on Linux or in WSL 2. Use a Linux home directory with several GB free. The working files go into a new cache directory. Run the commands below in the same shell.

### 1. Check the host tools

Install missing prerequisites on a development machine if needed. The MinGW compiler, NASM, Meson and Ninja are unpacked into a private folder by the recipe.

```bash
sudo apt-get install build-essential cmake pkg-config make perl git xz-utils python3 \
  curl ca-certificates gpg gpgv dpkg
```

### 2. Fetch and verify the exact inputs

From the root of this checkout, run the following. In WSL, use the mounted Windows checkout so the resulting kit is available in PowerShell. Avoid spaces in the Linux compiler path.

```bash
set -euo pipefail
repo="$PWD"
mkdir -p "$HOME/.cache"
trial=$(mktemp -d "$HOME/.cache/mvs-media-XXXXXXXX")
echo "Build directory: $trial"
cp -r "$repo/tools/media/ffmpeg" "$trial/recipe"
cd "$trial/recipe"
sha256sum -c reference/recipe.sha256
bash toolchain.sh "$trial/compiler" "$trial/cache"
python3 fetch.py
```

[fetch.py](ffmpeg/fetch.py) verifies the FFmpeg release signature and the checksums of all 11 upstream files. [toolchain.sh](ffmpeg/toolchain.sh) verifies the Ubuntu packages before extracting them. If you already have the full source ZIP that accompanied a Windows release, you can extract it into `$trial/recipe` instead of copying the recipe and running `fetch.py`. Check `sources.sha256` before building.

### 3. Build and pack the pair

```bash
cd "$trial/recipe"
MV_TOOLCHAIN="$trial/compiler" JOBS=10 bash build.sh "$trial/out"
(cd "$trial/out" && sha256sum -c ../recipe/reference/binaries.sha256)
cd "$repo"
python3 -I -B tools/media_kit.py --build "$trial/out" \
  --sources "$trial/recipe/sources" --output .tools/media-kit.zip
```

Both checks should print `OK`. Reduce `JOBS` if you run short of memory. Use an unused output ZIP path. For a different Linux host, copy the resulting ZIP to `.tools/media-kit.zip` in your Windows checkout. Continue with the [Windows packaging steps](../../README.md#assemble-a-windows-build).

If your checksums differ, compare `$trial/out/tools.txt` with [the reference versions](ffmpeg/reference/tools.txt). Keep the original checksums until you have verified the reason for the difference. A deliberate toolchain or codec update requires reviewing the full recipe, source lists, notices, hashes, and the expected binary names and versions together.

## Distribution

This recipe builds **FFmpeg and ffprobe 8.1.4** with `--enable-gpl --enable-version3 --disable-nonfree`. The two programs and their build scripts are licensed under [GPL-3.0-or-later](ffmpeg/COPYING.GPLv3). Rekala Studio’s own editor code uses [MPL 2.0](../../LICENSE).

Keep the matching `ThirdParty/FFmpeg` directory with the programs. It includes the notices, license, source tarballs, compiler instructions and build scripts. The Windows packaging step also emits a standalone copy of the corresponding source ZIP. The [offline instructions](ffmpeg/README.md) apply after extracting that ZIP. [FFmpeg’s licensing page](https://ffmpeg.org/legal.html) describes the upstream licensing options.
