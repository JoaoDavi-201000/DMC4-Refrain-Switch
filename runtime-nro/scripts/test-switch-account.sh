#!/usr/bin/env bash
# SPDX-License-Identifier: MPL-2.0
# Nintendo Switch port-specific source; developed under the LunarX Studios project identity.
set -euo pipefail
src="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)"
: "${DMC4_NATIVE_TEST_WORK:?Set a project-owned native test output directory}"
mkdir -p "$DMC4_NATIVE_TEST_WORK"
gcc -std=gnu17 -O2 -Wall -Wextra -Werror -I"$src/scripts/mock-account100" "$src/scripts/test-switch-account.c" "$src/src/switch_account100.c" -o "$DMC4_NATIVE_TEST_WORK/account100-driver"
"$DMC4_NATIVE_TEST_WORK/account100-driver"
