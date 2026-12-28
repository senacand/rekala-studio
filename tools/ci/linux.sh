#!/usr/bin/env bash
# SPDX-License-Identifier: MPL-2.0
# The build job has read access only. Never run package code in the job
# that can update master and create drafts.
set -euo pipefail
cd "$(dirname "$0")/../.."
cache="$PWD/.tools/linux-ci"
packages="$PWD/work/linux"
out="$PWD/dist/Linux"
mkdir -p "$PWD/dist"
mkdir "$out"
python3 -IB tools/linux/build.py --with-smoke-example --cache "$cache" \
    --media "$cache/media" --out "$packages"
(cd "$packages" && sha256sum --check SHA256SUMS)

# Docker Official Image archlinux:base-devel, linux/amd64. Keep host source,
# runner credentials and the Docker socket outside the Arch package builder.
docker run --rm \
    --mount "type=bind,source=$packages,target=/input,readonly" \
    --mount "type=bind,source=$PWD/tools/ci/arch.sh,target=/arch.sh,readonly" \
    --mount "type=bind,source=$out,target=/output" \
    archlinux:base-devel@sha256:754e5935939a70ad97ee24578ecab61bd0d04575d9d6ad0a4063bda57c825d36 \
    /bin/bash /arch.sh
install -m 755 "$packages"/*.AppImage "$out/"
install -m 644 "$packages"/*.flatpak "$out/"

# Inspect the files that will actually be uploaded. No FUSE or Flathub needed.
testdir=$(mktemp -d "$RUNNER_TEMP/rekala-linux-check-XXXXXXXX")
export XDG_RUNTIME_DIR="$testdir/runtime"
mkdir -m 700 "$XDG_RUNTIME_DIR"
(
    cd "$testdir"
    "$out"/*.AppImage --appimage-extract usr > /dev/null
    mkdir arch
    bsdtar -xf "$out"/*.pkg.tar.zst -C arch usr/lib/rekala-studio

    # Exercise a real bundle install in a disposable profile. Skip runtime
    # downloads here. The AppImage runs the full editor test below.
    export HOME="$testdir/home" FLATPAK_USER_DIR="$testdir/user" FLATPAK_SYSTEM_DIR="$testdir/system"
    mkdir -m 700 "$HOME"
    export XDG_DATA_HOME="$HOME/.local/share" XDG_CONFIG_HOME="$HOME/.config" XDG_CACHE_HOME="$HOME/.cache"
    export XDG_DATA_DIRS="$FLATPAK_USER_DIR/exports/share:$FLATPAK_SYSTEM_DIR/exports/share:/usr/local/share:/usr/share"
    flatpak install --user --noninteractive --assumeyes --no-deps --no-related --bundle "$out"/*.flatpak
    app=app.rekala.Studio
    [[ $(flatpak info --user --show-ref "$app") == "app/$app/x86_64/stable" ]]
    ostree fsck --repo="$FLATPAK_USER_DIR/repo" --quiet
    installed=$(flatpak info --user --show-location "$app")
    [[ "$installed" == "$FLATPAK_USER_DIR/app/$app/"* ]]
    ln -s "$installed" flatpak
)
python3 -IB tools/ci/check_linux.py "$testdir"

# Run the release editor over a virtual X11 display using Mesa software Vulkan.
# This exercises the real AppImage launcher, stdio bridge and media tools.
export WGPU_BACKEND=vulkan
"$cache/target/release/examples/collections"
APPIMAGE_EXTRACT_AND_RUN=1 xvfb-run -a -s "-screen 0 1600x960x24 -nolisten tcp" \
    python3 -IB tools/linux/smoke.py --appimage "$out"/*.AppImage \
    --sample work/collections/sky/sky.rekala --output "$testdir/Smoke test"
