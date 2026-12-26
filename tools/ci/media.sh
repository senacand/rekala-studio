#!/usr/bin/env bash
# SPDX-License-Identifier: MPL-2.0
# Run on Ubuntu 24.04. Copy the exact recipe out of the checkout before building.
set -euo pipefail
cd "$(dirname "$0")/../.."
repo="$PWD"
build=$(mktemp -d "$RUNNER_TEMP/media-XXXXXXXX")
cp -r tools/media/ffmpeg "$build/recipe"
cd "$build/recipe"
sha256sum --check reference/recipe.sha256
bash toolchain.sh "$build/compiler" "$build/cache"
python3 fetch.py
export MV_TOOLCHAIN="$build/compiler"
export JOBS
JOBS=$(nproc)
if ! bash build.sh "$build/out" > "$build/build.log" 2>&1; then
    tail -100 "$build/build.log"
    exit 1
fi
(cd "$build/out" && sha256sum --check ../recipe/reference/binaries.sha256)
cd "$repo"
python3 -I -B tools/media_kit.py --build "$build/out" --sources "$build/recipe/sources" \
    --output .tools/media-kit.zip
