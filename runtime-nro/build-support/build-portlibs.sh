#!/usr/bin/env bash
# Rebuild the exact included external SDL/OpenAL sources; no global SDK writes.
set -euo pipefail
support="$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)"
: "${DMC4_WORK_ROOT:?Set the project-owned build root}"
export DEVKITPRO="${DEVKITPRO:-/opt/devkitpro}"
export DEVKITA64="$DEVKITPRO/devkitA64"
export PORTLIBS_PREFIX="$DMC4_WORK_ROOT/third_party/switch-portlibs"
export PORTLIBS_BASE="$DEVKITPRO/portlibs/switch"
export PATH="$DEVKITA64/bin:$DEVKITPRO/tools/bin:$PORTLIBS_BASE/bin:$PORTLIBS_PREFIX/bin:$PATH"
export CC=aarch64-none-elf-gcc CXX=aarch64-none-elf-g++
export AR=aarch64-none-elf-gcc-ar RANLIB=aarch64-none-elf-gcc-ranlib
export ARCH='-march=armv8-a+crc+crypto -mtune=cortex-a57 -mtp=soft -fPIC -ftls-model=local-exec'
export CFLAGS="$ARCH -O2 -ffunction-sections -fdata-sections"
export CXXFLAGS="$CFLAGS"
export CPPFLAGS="-D__SWITCH__ -I$PORTLIBS_PREFIX/include -I$PORTLIBS_BASE/include -isystem $DEVKITPRO/libnx/include"
export LDFLAGS="$ARCH -L$PORTLIBS_PREFIX/lib -L$PORTLIBS_BASE/lib -L$DEVKITPRO/libnx/lib"
export LIBS=-lnx CMAKE_POLICY_VERSION_MINIMUM=3.5
export TMPDIR="$DMC4_WORK_ROOT/tmp"
work="$DMC4_WORK_ROOT/portlib-sources"
mkdir -p "$TMPDIR" "$work" "$PORTLIBS_PREFIX/include" "$PORTLIBS_PREFIX/lib"
# These trees already contain the original applied Switch patches.
for name in SDL2-2.28.5 openal-soft-1.21.1; do
    [[ ! -e "$work/$name" ]] || { echo "Use a fresh portlib-sources directory to prevent source mixing" >&2;exit 1; }
    cp -a "$support/native-sources/$name" "$work/"
done
cd "$work/SDL2-2.28.5"
bash ./configure --prefix="$PORTLIBS_PREFIX" --host=aarch64-none-elf \
    --disable-shared --enable-static --enable-audio --enable-joystick \
    --disable-power --disable-filesystem --enable-cpuinfo --enable-pthreads \
    --enable-timers --enable-video
make -j1
make -j1 install
mkdir -p "$work/openal-soft-1.21.1/build"
cd "$work/openal-soft-1.21.1/build"
aarch64-none-elf-cmake -G 'Unix Makefiles' \
    -DUSE_SWITCH=ON -DALSOFT_UTILS=OFF -DLIBTYPE=STATIC -DALSOFT_EXAMPLES=OFF \
    -DALSOFT_REQUIRE_SDL2=ON -DALSOFT_BACKEND_SDL2=ON \
    -DSDL2_INCLUDE_DIR="$PORTLIBS_PREFIX/include/SDL2" \
    -DSDL2_LIBRARY="$PORTLIBS_PREFIX/lib/libSDL2.a" \
    -DCMAKE_INSTALL_PREFIX="$PORTLIBS_PREFIX" ..
make -j1
make -j1 install
