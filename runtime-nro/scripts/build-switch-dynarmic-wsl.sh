#!/usr/bin/env bash
# SPDX-License-Identifier: MPL-2.0
# Nintendo Switch port-specific source; developed under the LunarX Studios project identity.
set -euo pipefail
src="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)"
out="${DMC4_DYNARMIC_BUILD:-$(dirname "$src")/.build/dynarmic-out}"
source "$src/scripts/enter-switch-env-wsl.sh"
export CMAKE_BUILD_PARALLEL_LEVEL=1
cmake -S "$src/vendor/dynarmic" -B "$out/build" \
 -DCMAKE_BUILD_TYPE=RelWithDebInfo -DCMAKE_INSTALL_PREFIX="$out" \
 -DCMAKE_SYSTEM_NAME=Generic -DCMAKE_TRY_COMPILE_TARGET_TYPE=STATIC_LIBRARY \
 -DCMAKE_C_COMPILER=aarch64-none-elf-gcc -DCMAKE_CXX_COMPILER=aarch64-none-elf-g++ \
 -DCMAKE_AR=/opt/devkitpro/devkitA64/bin/aarch64-none-elf-ar \
 -DCMAKE_RANLIB=/opt/devkitpro/devkitA64/bin/aarch64-none-elf-ranlib \
 -DCMAKE_POSITION_INDEPENDENT_CODE=ON -DCMAKE_POLICY_VERSION_MINIMUM=3.5 \
 '-DCMAKE_CXX_FLAGS=-D__SWITCH__ -D_POSIX_C_SOURCE=200809L -DFMT_USE_FALLBACK_FILE=1 -I/opt/devkitpro/libnx/include -mcpu=cortex-a57' \
 -DBoost_INCLUDE_DIR="${DMC4_SWITCH_BOOST_INCLUDE:-$DMC4_WORK/third_party/boost_1_81_0}" \
 -DDYNARMIC_FRONTENDS=A32 -DDYNARMIC_WARNINGS_AS_ERRORS=OFF \
 -DDYNARMIC_TESTS=OFF -DDYNARMIC_USE_BUNDLED_EXTERNALS=ON
cmake --build "$out/build" --target install -j1
