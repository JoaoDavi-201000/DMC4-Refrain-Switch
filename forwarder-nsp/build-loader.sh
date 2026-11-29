#!/usr/bin/env bash
set -euo pipefail
src="$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)"
out="${DMC4_FORWARDER_BUILD:-$src/../../.build/forwarder}"
export DEVKITPRO="${DEVKITPRO:-/opt/devkitpro}"
export DEVKITA64="$DEVKITPRO/devkitA64"
export PATH="$DEVKITA64/bin:$DEVKITPRO/tools/bin:$PATH"
export TMPDIR="$out/tmp";mkdir -p "$TMPDIR" "$out/exefs" "$out/control"
flags=(-march=armv8-a -mtune=cortex-a57 -mtp=soft -fPIE -g -O2 -ffunction-sections -D__SWITCH__ -DVERSION='"2.0.0"' -I"$DEVKITPRO/libnx/include")
aarch64-none-elf-gcc "${flags[@]}" -std=gnu17 -c "$src/source/main.c" -o "$out/main.o"
aarch64-none-elf-gcc "${flags[@]}" -c "$src/source/trampoline.s" -o "$out/trampoline.o"
aarch64-none-elf-gcc "${flags[@]}" -specs="$DEVKITPRO/libnx/switch.specs" -Wl,-wrap,exit -Wl,--gc-sections -Wl,-Map,"$out/loader.map" -L"$DEVKITPRO/libnx/lib" "$out/main.o" "$out/trampoline.o" -lnx -o "$out/loader.elf"
elf2nso "$out/loader.elf" "$out/exefs/main"
npdmtool "$src/hbl.json" "$out/exefs/main.npdm"
nacptool --create "Devil May Cry 4 Refrain" "LunarX Studios" "2.0.0" "$out/control/control.nacp" --titleid=0522F0E08930C000
