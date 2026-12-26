#!/usr/bin/env bash
# SPDX-License-Identifier: GPL-3.0-or-later
# Optional portable cross compiler. No apt install, root privileges or PATH changes.
set -euo pipefail
cd "$(dirname "$0")"
dst=$(realpath -m "${1:?Usage: bash toolchain.sh /tmp/new-toolchain [package-cache]}")
cache=$(realpath -m "${2:-$dst/cache}")
[[ "$dst" != *" "* && ! -e "$dst/usr" ]] || { echo 'Use a fresh Linux folder without spaces.' >&2; exit 1; }
mkdir -p "$dst" "$cache"
while read -r hash url; do
    deb="$cache/${url##*/}"
    if [[ ! -e "$deb" ]]; then
        curl --proto '=https' --retry 3 -fsSL --max-time 300 "$url" -o "$deb.partial"
        mv "$deb.partial" "$deb"
    fi
    echo "$hash  $deb" | sha256sum -c -
    dpkg-deb -x "$deb" "$dst"
done < toolchain.lock
for name in gcc g++ cpp gcc-ar gcc-nm gcc-ranlib; do
    bin=x86_64-w64-mingw32-$name
    ln -s "$bin-posix" "$dst/usr/bin/$bin"
done
# The Ubuntu package uses /etc/alternatives to choose the threading library.
# Select POSIX statically in this private toolchain instead.
lib="$dst/usr/x86_64-w64-mingw32/lib"
for f in "$lib"/*-posix.a; do
    [[ -e "$f" ]] || continue
    ln -s "$(basename "$f")" "${f%-posix.a}.a"
done
echo "Run the build with MV_TOOLCHAIN=$dst"
