#!/bin/bash
# SPDX-License-Identifier: MPL-2.0
# Nintendo Switch port-specific source; developed under the LunarX Studios project identity.
set -euo pipefail
src="$(cd "$(dirname "$0")/.." && pwd)"
work="${DMC4_HANDOFF_TEST_WORK:?Set project-local test work path}"
compiler="${DMC4_HANDOFF_RUSTC:?Set matching Rust compiler}"
libc="${DMC4_HANDOFF_LIBC:?Set host libc rlib from matching compiler}"
mkdir -p "$work/session/logs" "$work/failure/logs"
gcc -O2 -c "-DDMC4_LOG_ROOT=\"$work/session\"" "$src/src/switch_early_log.c" -o "$work/native.o"
gcc -O2 -c "$src/scripts/test-switch-log-handoff.c" -o "$work/exclusive.o"
"$compiler" --edition=2021 --cfg 'target_os="horizon"' -Aexplicit_builtin_cfgs_in_flags -Awarnings --extern "libc=$libc" -L "dependency=$(dirname "$libc")" "$src/scripts/test-switch-log-handoff.rs" -C "link-arg=$work/native.o" -C "link-arg=$work/exclusive.o" -C link-arg=-Wl,--wrap=open,--wrap=open64,--wrap=fsync -o "$work/handoff"
"$work/handoff" "$work/session/logs"
"$work/handoff" "$work/session/logs" failure
echo 'PASS: 2 real Horizon-branch handoff cases; no Switch execution'
