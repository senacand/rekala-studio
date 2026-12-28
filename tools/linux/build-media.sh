#!/usr/bin/env bash
# SPDX-License-Identifier: GPL-3.0-or-later
# Build the independent native tools from the same verified archives as Windows.
set -euo pipefail
here=$(cd "$(dirname "$0")" && pwd)
recipe="$here/../media/ffmpeg"
src=$(realpath "${1:?Pass the verified source directory}")
dest=$(realpath -m "${2:?Pass a new output directory}")
jobs=${JOBS:-4}
[[ ! -e "$dest" ]] || { echo "Choose a new media output directory" >&2; exit 1; }
(cd "$src" && sha256sum -c "$recipe/sources.sha256")
work=$(mktemp -d "${TMPDIR:-/tmp}/rekala-media-XXXXXXXX")
echo "Working in $work"
cd "$work"
while read -r digest archive; do
    if [[ "$archive" == *.tar.xz ]]; then
        tar xf "$src/$archive" --no-same-owner
    fi
done < "$recipe/sources.sha256"
prefix="$work/prefix"
mkdir -p "$prefix/lib/pkgconfig" "$prefix/include"
export PKG_CONFIG_PATH="$prefix/lib/pkgconfig${PKG_CONFIG_PATH:+:$PKG_CONFIG_PATH}"
flags="-ffile-prefix-map=$work=. -fdebug-prefix-map=$work=. -fPIC"
cmake_static() {
    cmake -S "$1" -B "$1/build" -G Ninja -DCMAKE_INSTALL_PREFIX="$prefix" \
        -DCMAKE_INSTALL_LIBDIR=lib -DCMAKE_BUILD_TYPE=Release -DBUILD_SHARED_LIBS=OFF \
        -DCMAKE_C_FLAGS="$flags" -DCMAKE_CXX_FLAGS="$flags" "${@:2}"
    cmake --build "$1/build" --parallel "$jobs"
    cmake --install "$1/build"
}
(
    cd zlib-1.4
    CFLAGS="$flags -O3" ./configure --prefix="$prefix" --static
    make -j"$jobs" install
)
cmake_static snappy-1.3.1 -DSNAPPY_BUILD_TESTS=OFF -DSNAPPY_BUILD_BENCHMARKS=OFF
# Resolve Intel driver modules on the user's machine, never in the build prefix.
cmake_static libvpl-2.17.0 -DBUILD_TESTS=OFF -DMFX_MODULES_DIR=/usr/lib/x86_64-linux-gnu
# The static dispatcher needs the C++ runtime even for a C consumer.
sed -i '/^Libs.private:/s/$/ -lstdc++/' "$prefix/lib/pkgconfig/vpl.pc"
make -C nv-codec-headers-12.2.72.0 PREFIX="$prefix" install
cp -R AMF-1.5.3/amf/public/include "$prefix/include/AMF"
(
    cd dav1d-1.5.5
    CFLAGS="$flags" meson setup build --prefix "$prefix" --libdir=lib --buildtype=release \
        --default-library static --wrap-mode=nodownload -Denable_tests=false \
        -Denable_tools=false -Denable_examples=false -Denable_docs=false
    ninja -C build -j "$jobs" install
)
(
    cd x264-b35605a
    ./configure --prefix="$prefix" --enable-static --enable-pic --disable-cli --disable-opencl \
        --disable-avs --disable-lavf --disable-ffms --disable-gpac --disable-lsmash --extra-cflags="$flags"
    make -j"$jobs"
    make install
)
(
    cd libvpx-1.17.0
    CFLAGS="$flags" ./configure --target=x86_64-linux-gcc --prefix=/rekala-media --as=nasm \
        --disable-examples --disable-unit-tests --disable-docs --disable-tools --disable-webm-io \
        --disable-libyuv --enable-pic --enable-vp9-highbitdepth
    make -j"$jobs" PREFIX="$prefix"
    make install PREFIX="$prefix" DIST_DIR="$prefix"
)
cd ffmpeg-8.1.4
export CFLAGS="$flags -I$prefix/include" CXXFLAGS="$flags -I$prefix/include" LDFLAGS="-L$prefix/lib"
./configure --prefix=/rekala-media --arch=x86_64 --pkg-config-flags=--static \
    --disable-autodetect --disable-network --disable-debug --disable-doc --disable-ffplay \
    --enable-static --disable-shared --enable-gpl --enable-version3 --disable-nonfree \
    --disable-devices --enable-indev=lavfi --enable-pthreads --enable-zlib --enable-libx264 \
    --enable-libvpx --enable-libdav1d --enable-libsnappy --enable-ffnvcodec --enable-nvenc \
    --enable-nvdec --enable-cuvid --enable-amf --enable-libvpl --enable-vaapi --enable-libdrm
for feature in H264_NVENC_ENCODER H264_QSV_ENCODER H264_AMF_ENCODER H264_VAAPI_ENCODER \
    LIBX264_ENCODER HAP_ENCODER LIBVPX_VP9_DECODER LIBVPX_VP8_DECODER LIBDAV1D_DECODER \
    AAC_ENCODER LAVFI_INDEV MP4_MUXER; do
    grep -qx "#define CONFIG_$feature 1" config_components.h || { echo "Missing $feature" >&2; exit 1; }
done
for flag in 'NONFREE 0' 'GPL 1' 'VERSION3 1' 'NETWORK 0'; do
    grep -qx "#define CONFIG_$flag" config.h
done
make -j"$jobs" ffmpeg ffprobe
mkdir -p "$dest"
for bin in ffmpeg ffprobe; do
    if grep -aFq "$work" "$bin"; then
        echo "Temporary build path in $bin" >&2
        exit 1
    fi
    install -m755 "$bin" "$dest/$bin"
    "$dest/$bin" -version | sed -n '1p'
done
(cd "$dest" && sha256sum ffmpeg ffprobe > binaries.sha256)
