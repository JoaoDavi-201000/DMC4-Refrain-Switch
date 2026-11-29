#!/bin/bash
set -euo pipefail
src="$(cd "$(dirname "$0")/.." && pwd)"
work="${DMC4_SAVE_TEST_WORK:?Project-local fixture directory}"
rustc="${DMC4_SAVE_TEST_RUSTC:?Matching compiler}"
mkdir -p "$work"
gcc -O2 -Wall -Wextra -Werror -c "$src/scripts/test-save100-exclusive.c" -o "$work/exclusive.o"
args=(-C "link-arg=$work/exclusive.o" -C link-arg=-Wl,--wrap=open,--wrap=open64,--wrap=close,--wrap=stat64,--wrap=lstat64)
"$rustc" --edition=2021 -Awarnings "$src/scripts/test-save100-exclusive.rs" "${args[@]}" -o "$work/save-fixture"
"$work/save-fixture" "$work/fresh" fresh "${1:-fixed}"
"$work/save-fixture" "$work/resume" resume "${1:-fixed}"
if [[ "${1:-fixed}" != expect-eio ]];then
 "$rustc" --edition=2021 -Awarnings --test "$src/scripts/test-save100-exclusive.rs" "${args[@]}" -o "$work/save-tests"
 TMPDIR="$work" "$work/save-tests" --test-threads=1
fi
