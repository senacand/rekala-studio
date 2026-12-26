# Rebuild the media programs for Windows x64

This folder contains the source and build instructions for the two independent
command-line programs supplied with Rekala Studio, FFmpeg and ffprobe 8.1.4. Each
program is distributed under the GNU General Public License, version 3 or any
later version. The build scripts here have the same license. See COPYING.GPLv3
and Notices. The source kit doesn't require Unity, Rekala Studio or a user account.

## Build from the supplied files

Extract the entire ZIP to a writable folder. Use Bash on x86-64 Linux. The
release was built on Ubuntu 24.04 x86-64 under WSL 2. Work in a Linux filesystem
with several GB free, such as your Linux home directory. Keep the source files
together. The source archives already contain the upstream build systems.

1. Install the general build tools if your machine lacks them. On Ubuntu 24.04
   you can use the following command. Skip this step on a prepared machine.

   ~~~sh
   sudo apt-get install build-essential cmake pkg-config make perl git xz-utils python3 \
     nasm ninja-build meson gcc-mingw-w64-x86-64-posix g++-mingw-w64-x86-64-posix \
     mingw-w64-x86-64-dev binutils-mingw-w64-x86-64
   ~~~

2. From this folder, verify the source archives and run the build. This step
   works offline with the compiler and utilities installed. The release used
   ten jobs. Reduce JOBS on machines with fewer cores. Use a new output folder
   for each attempt.

   ~~~sh
   (cd sources && sha256sum -c ../sources.sha256)
   JOBS=10 bash build.sh "$PWD/out"
   ~~~

3. Find ffmpeg.exe and ffprobe.exe in out. To compare them with the shipped
   programs, run the following command from this folder.

   ~~~sh
   (cd out && sha256sum -c ../reference/binaries.sha256)
   ~~~

   If a different compiler, assembler or build environment produces a different
   hash, compare out/tools.txt with reference/tools.txt. The hashes describe
   the release binaries. They do not prevent running modified programs.

## Use the exact cross compiler

The release build used the Ubuntu packages listed in toolchain.lock. The
optional toolchain.sh unpacks them into a private directory using dpkg-deb
and verifies each package's SHA-256 sum before extraction. It needs curl
for missing packages. It does not install system packages. Use a new Linux
path without spaces. For an offline build, prefill the second directory with
the .deb files named in the lock file. You still need the host build tools
in step 1. With this option you may omit the MinGW packages, NASM, Meson and
Ninja from step 1. Empty temporary folders under /tmp may be cleared by WSL.

~~~sh
compiler="$HOME/mv-ffmpeg-toolchain"
bash toolchain.sh "$compiler" "$HOME/mv-ffmpeg-cache"
MV_TOOLCHAIN="$compiler" JOBS=10 bash build.sh "$PWD/pinned"
(cd pinned && sha256sum -c ../reference/binaries.sha256)
~~~

The build prints the name of its Linux working folder before unpacking.
The generated files there include the full compiler checks in
ffmpeg-8.1.4/ffbuild/config.log. Keep the folder for diagnostics or remove
that specific working folder after a successful build.

## Modify or replace a program

To modify a component, extract its source tarball, make your changes and
repack it with the same top-level directory. Update the corresponding entry
of sources.sha256 with the new tarball hash. You may also change build.sh.
Use a fresh output folder. The comparison with the original binaries will
then differ by design.

Close your own Rekala Studio instance. Keep a backup of the two installed
executables. Put the rebuilt files beside Rekala Studio.exe, replacing the two
originals. Run each one with -version and -L, then test a short local import
and export. A reinstall or upgrade may restore the packaged versions. You can
also use these programs separately. No license key or signing key is needed.

## Sources and configuration

- FFmpeg 8.1.4 comes from https://ffmpeg.org/releases/ffmpeg-8.1.4.tar.xz.
  The original tarball, detached signature and public key are in sources.
  The verified FFmpeg release key fingerprint is
  FCF986EA15E6E293A5644F10B4322F04D67658D8. Confirm it independently at
  https://ffmpeg.org/download.html before trusting a new download.
- fetch.py records the upstream repositories, exact tags or commits and
  the Git archive procedure for all eight other source archives. It is
  optional and is never called by build.sh. Upstream annotated tags and
  their target commits have different IDs. The archive hashes are pinned.
- No FFmpeg source files were changed. This build enables GPL and version 3,
  disables nonfree components and network input, and uses the local media
  pipeline. The two command-line tools share a configuration. See
  reference/ffmpeg-buildconf.txt for the complete configure options.
- x264 supplies software H.264, dav1d decodes AV1, libvpx supports VP8/VP9
  including alpha, zlib handles compressed data, and Snappy enables the HAP
  encoder used in previews. Intel VPL supplies the dispatcher for Quick Sync.
  The build sets the static C++ runtime dependency in the generated vpl.pc
  package metadata. The VPL source files are unchanged.
- The NVIDIA codec headers and AMD AMF public headers allow driver calls.
  No GPU drivers, proprietary GPU runtimes or vendor SDK binaries are
  included. An installed, compatible driver is required for hardware use.
- The source tree for each library retains its own notices. The GCC runtime
  library exception and MinGW runtime notices are included in Notices.
  This software is based in part on the work of the Independent JPEG Group.
  The three IJG-derived files in FFmpeg, libavcodec/jfdctfst.c,
  libavcodec/jfdctint_template.c and libavcodec/jrevdct.c, are unchanged
  from the indicated FFmpeg release. See Notices/IJG-README.txt and the
  notices at the start of those files.

The two programs are provided without warranty, including any implied
warranty of merchantability or fitness for a particular purpose, to the
extent permitted by law. See the complete license text for details.
