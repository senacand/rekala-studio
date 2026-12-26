#!/usr/bin/env bash
# SPDX-License-Identifier: GPL-3.0-or-later
# Build the two independent Windows CLI tools from this offline source kit.
set -euo pipefail
here=$(cd "$(dirname "$0")" && pwd)
src=$(realpath "${MV_SOURCES:-$here/sources}")
out=$(realpath -m "${1:-$here/out}")
jobs=${JOBS:-8}
case "$jobs" in ''|0|*[!0-9]*) echo "JOBS must be a positive integer" >&2; exit 1;; esac
( cd "$src" && sha256sum --strict -c "$here/sources.sha256" )
test ! -e "$out" || { echo 'Choose a fresh output directory.' >&2; exit 1; }
mkdir -p "$out"
( cd "$here" && sha256sum build.sh sources.sha256 toolchain.sh toolchain.lock ) > "$out/recipe.sha256"
work=$(mktemp -d -t mvstudio-build-XXXXXXXX)
echo "Build folder: $work"
cd "$work"
export LC_ALL=C TZ=UTC SOURCE_DATE_EPOCH=1796060900
export PATH=/usr/bin:/bin
unset PKG_CONFIG_PATH LD_LIBRARY_PATH CPATH C_INCLUDE_PATH CPLUS_INCLUDE_PATH LIBRARY_PATH CC CXX CFLAGS CXXFLAGS CPPFLAGS LDFLAGS PYTHONPATH PYTHONHOME
if [[ -n "${MV_TOOLCHAIN:-}" ]]; then
    export PATH="$MV_TOOLCHAIN/usr/bin:$PATH"
    export PYTHONPATH="$MV_TOOLCHAIN/usr/lib/python3/dist-packages"
fi
host=x86_64-w64-mingw32
cross=$host-
prefix="$work/prefix"
mkdir -p "$prefix"/{include,lib/pkgconfig}
export PKG_CONFIG_LIBDIR="$prefix/lib/pkgconfig"
export PYTHONNOUSERSITE=1
export PYTHONDONTWRITEBYTECODE=1
for tool in gcc g++ gcc-ar strip windres; do command -v "$cross$tool"; done
for tool in pkg-config make cmake meson ninja nasm perl xz git python3; do command -v "$tool"; done
{
    "$cross"gcc -dumpmachine
    "$cross"gcc -dumpfullversion
    "$cross"ld --version | sed -n '1p'
    nasm -v
    echo "Meson $(meson --version), Ninja $(ninja --version)"
    cmake --version | sed -n '1p'
    make --version | sed -n '1p'
    echo "pkg-config $(pkg-config --version)"
    python3 --version
} > "$out/tools.txt"
for file in "$src"/*.tar.xz; do
    grep -Fqx "$(sha256sum "$file" | cut -d' ' -f1)  ${file##*/}" "$here/sources.sha256" || exit 1
    tar -xf "$file" --no-same-owner
done
# Keep absolute paths and wall clock time out of the final PE files.
flags="-ffile-prefix-map=$work=. -fdebug-prefix-map=$work=. -fno-ident"
link="-static -Wl,--no-insert-timestamp"
cmake_win() {
    cmake -S "$1" -B "$1/build" -G Ninja -DCMAKE_SYSTEM_NAME=Windows -DCMAKE_SYSTEM_PROCESSOR=AMD64 \
        -DCMAKE_C_COMPILER="$cross"gcc -DCMAKE_CXX_COMPILER="$cross"g++ -DCMAKE_RC_COMPILER="$cross"windres \
        -DCMAKE_INSTALL_PREFIX="$prefix" -DCMAKE_INSTALL_LIBDIR=lib -DCMAKE_BUILD_TYPE=Release \
        -DCMAKE_C_FLAGS="$flags" -DCMAKE_CXX_FLAGS="$flags" -DBUILD_SHARED_LIBS=OFF "${@:2}"
    cmake --build "$1/build" --parallel "$jobs"
    cmake --install "$1/build"
}
echo '== zlib, Snappy and Intel VPL =='
(
    cd zlib-1.4
    make -j"$jobs" -f win32/Makefile.gcc PREFIX="$cross" LOC="$flags" libz.a
    cp libz.a "$prefix/lib/"
    cp zconf.h zlib.h "$prefix/include/"
)
cmake_win snappy-1.3.1 -DSNAPPY_BUILD_TESTS=OFF -DSNAPPY_BUILD_BENCHMARKS=OFF
cmake_win libvpl-2.17.0 -DBUILD_TESTS=OFF -DBUILD_EXAMPLES=OFF -DINSTALL_EXAMPLES=OFF
# VPL's generated MinGW .pc omits its static C++ runtime dependency.
# Record it only in our local cross-compilation metadata.
sed -i '/^Libs.private:/s/$/ -lstdc++/' "$prefix/lib/pkgconfig/vpl.pc"
echo '== NVIDIA and AMD headers =='
make -C nv-codec-headers-12.2.72.0 PREFIX="$prefix" install
cp -R AMF-1.5.3/amf/public/include "$prefix/include/AMF"
echo '== dav1d =='
(
    cd dav1d-1.5.5
    CFLAGS="$flags" meson setup build --prefix "$prefix" --libdir=lib --buildtype=release --default-library static \
        --cross-file package/crossfiles/x86_64-w64-mingw32.meson --wrap-mode=nodownload \
        -Denable_tests=false -Denable_tools=false -Denable_examples=false -Denable_docs=false
    ninja -C build -j "$jobs" install
)
echo '== x264 =='
(
    cd x264-b35605a
    ./configure --prefix="$prefix" --host="$host" --cross-prefix="$cross" --enable-static \
        --disable-cli --disable-opencl --disable-avs --extra-cflags="$flags"
    make -j"$jobs"
    make install
)
echo '== libvpx =='
(
    cd libvpx-1.17.0
    # libvpx exposes its configure command at runtime. Keep temporary paths out
    # of the command and pass the real staging directory to make instead.
    CROSS="$cross" CFLAGS="$flags" ./configure --target=x86_64-win64-gcc --prefix=/mvstudio-media --as=nasm \
        --disable-examples --disable-unit-tests --disable-docs --disable-tools --disable-webm-io \
        --disable-libyuv --enable-vp9-highbitdepth
    make -j"$jobs" PREFIX="$prefix"
    make install PREFIX="$prefix" DIST_DIR="$prefix"
    test -f "$prefix/lib/libvpx.a"
)
echo '== FFmpeg and ffprobe =='
cd ffmpeg-8.1.4
# Configure has a fixed logical prefix. Only dependency discovery uses the temp dir.
export CFLAGS="$flags -I$prefix/include" CXXFLAGS="$flags -I$prefix/include"
export LDFLAGS="$link -L$prefix/lib"
./configure --prefix=/mvstudio-media --arch=x86_64 --target-os=mingw32 --enable-cross-compile \
    --cross-prefix="$cross" --pkg-config=pkg-config --pkg-config-flags=--static \
    --disable-autodetect --disable-network --disable-debug --disable-doc --disable-ffplay \
    --enable-static --disable-shared --enable-gpl --enable-version3 --disable-nonfree \
    --disable-devices --enable-indev=lavfi --enable-w32threads \
    --enable-zlib --enable-libx264 --enable-libvpx --enable-libdav1d --enable-libsnappy \
    --enable-ffnvcodec --enable-nvenc --enable-nvdec --enable-cuvid --enable-d3d11va --enable-dxva2 \
    --enable-amf --enable-libvpl
for feature in H264_NVENC_ENCODER H264_QSV_ENCODER H264_AMF_ENCODER LIBX264_ENCODER HAP_ENCODER \
    LIBVPX_VP9_DECODER LIBVPX_VP8_DECODER LIBDAV1D_DECODER AAC_ENCODER LAVFI_INDEV MP4_MUXER; do
    grep -qx "#define CONFIG_$feature 1" config_components.h || { echo "Missing $feature"; exit 1; }
done
grep -qx '#define CONFIG_NONFREE 0' config.h
grep -qx '#define CONFIG_GPL 1' config.h
grep -qx '#define CONFIG_VERSION3 1' config.h
make -j"$jobs" ffmpeg.exe ffprobe.exe
for file in ffmpeg.exe ffprobe.exe; do
    if grep -aFq "$work" "$file" || grep -aFq 'mvstudio-build-' "$file"; then
        echo "Temporary build path found in $file"; exit 1
    fi
    "$cross"objdump -p "$file" | awk '/DLL Name:/ {print $3}' > "$out/$file.imports"
    if grep -Eiq '^(lib|avcodec|avformat|avfilter|swscale|vpl)' "$out/$file.imports"; then
        echo "Unexpected external dependency for $file"; cat "$out/$file.imports"; exit 1
    fi
    cp "$file" "$out/"
done
( cd "$out" && sha256sum ffmpeg.exe ffprobe.exe | tee binaries.sha256 )
echo "Built $out. Intermediate files are in $work."
