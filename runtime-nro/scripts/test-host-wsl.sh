#!/usr/bin/env bash
# SPDX-License-Identifier: MPL-2.0
# Nintendo Switch port-specific source; developed under the LunarX Studios project identity.
set -euo pipefail
ulimit -c 0
source "$(dirname "${BASH_SOURCE[0]}")/enter-switch-env-wsl.sh"
export BOOST_ROOT="${BOOST_ROOT:-$DMC4_WORK/third_party/boost_1_81_0}"
export CMAKE_PREFIX_PATH="$BOOST_ROOT" CMAKE_POLICY_VERSION_MINIMUM=3.5
export CARGO_BUILD_JOBS=1 CMAKE_BUILD_PARALLEL_LEVEL=1 CARGO_INCREMENTAL=0
export CARGO_PROFILE_DEV_DEBUG=0 RUSTFLAGS=-Cdebuginfo=0
export CFLAGS=-std=gnu17 CXXFLAGS='-std=gnu++17 -include cstdint'
: "${DMC4_TEST_IPA:?Set DMC4_TEST_IPA to your privately owned IPA for the full suite}"
: "${DMC4_HOST_DYNARMIC_PREBUILT:=}"
export LIBRARY_PATH="$DMC4_WORK/third_party/host-libs/sndio/usr/lib/x86_64-linux-gnu:${LIBRARY_PATH:-}"
export LD_LIBRARY_PATH="$DMC4_WORK/third_party/host-libs/sndio/usr/lib/x86_64-linux-gnu:${LD_LIBRARY_PATH:-}"
cd "$(dirname "${BASH_SOURCE[0]}")/.."
mkdir -p ../posix_sqlite
cargo test --locked --lib -j1 ${DMC4_TEST_FILTER:-} -- --nocapture --test-threads=1 > "${DMC4_HOST_LOG:-$DMC4_WORK/cargo-host.log}" 2>&1
tail -30 "${DMC4_HOST_LOG:-$DMC4_WORK/cargo-host.log}"
