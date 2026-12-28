#!/usr/bin/env bash
# SPDX-License-Identifier: MPL-2.0
# Runs inside the disposable Arch container. The host mounts only release inputs
# read-only and an empty output directory. Never run makepkg as root.
set -euo pipefail
[[ -e /.dockerenv && -r /input/PKGBUILD && -d /output ]] || exit 2
export LC_ALL=C.UTF-8
useradd -m -s /bin/bash builder
cd /home/builder
install -o builder -g builder -m 644 /input/PKGBUILD /input/*.AppImage .
as_builder() {
    runuser -u builder -- env HOME=/home/builder "$@"
}

# Read the dependencies from the shipped recipe. Select Mesa's CPU driver
# explicitly so pacman never chooses a physical GPU provider on the runner.
as_builder makepkg --printsrcinfo > /tmp/recipe
mapfile -t deps < <(awk '($1 == "depends" || $1 == "makedepends") && $2 == "=" && $3 != "vulkan-driver" {print $3}' /tmp/recipe)
(( ${#deps[@]} > 0 ))
pacman --noconfirm --needed -Syu vulkan-swrast "${deps[@]}"
as_builder makepkg --noconfirm
packages=(rekala-studio-bin-*-x86_64.pkg.tar.zst)
[[ ${#packages[@]} == 1 && -f ${packages[0]} && ! -L ${packages[0]} ]]
pacman --noconfirm -U "${packages[0]}"
pacman -Qkk rekala-studio-bin
as_builder /usr/bin/rekala-studio --version
as_builder /usr/bin/rekala-studio --mcp-stdio --help >/dev/null
install -m 644 "${packages[0]}" /output/
