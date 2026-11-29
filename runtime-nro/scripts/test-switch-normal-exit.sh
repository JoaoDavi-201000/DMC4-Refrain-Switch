#!/bin/bash
# SPDX-License-Identifier: MPL-2.0
# Nintendo Switch port-specific source; developed under the LunarX Studios project identity.
set -euo pipefail
src="$(cd "$(dirname "$0")/.." && pwd)"
work="${DMC4_EXIT_TEST_WORK:?Set project-local exit fixture work path}"
compiler="${DMC4_EXIT_RUSTC:?Set Rust compiler}"
mkdir -p "$work"
"$compiler" --edition=2021 "$src/scripts/test-switch-normal-exit.rs" -o "$work/normal-exit"
for initial in 0 1 2; do "$work/normal-exit" "$initial"; done
echo 'PASS: 3 actual shutdown-helper fixtures; SDK/console execution NOT_RUN'
