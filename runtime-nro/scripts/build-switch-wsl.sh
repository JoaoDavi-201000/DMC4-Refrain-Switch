#!/usr/bin/env bash
# SPDX-License-Identifier: MPL-2.0
# Nintendo Switch port-specific source; developed under the LunarX Studios project identity.
# Rebuild the Horizon binary from the source tree shipped for DMC4 Refrain 2.0.0.
set -euo pipefail

source_dir="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)"
work_root="${DMC4_WORK_ROOT:-$(dirname "$source_dir")/.build}"
source "${DMC4_ENV_SCRIPT:-$source_dir/scripts/enter-switch-env-wsl.sh}"
if [[ -n "${DMC4_LINK_WRAPPER_DIR:-}" ]]; then
    export PATH="$DMC4_LINK_WRAPPER_DIR:$PATH"
fi

export DEVKITPRO="${DEVKITPRO:-/opt/devkitpro}"
export DEVKITA64="${DEVKITA64:-$DEVKITPRO/devkitA64}"
export CARGO_TARGET_DIR="${DMC4_CARGO_TARGET_DIR:-$work_root/cargo-target}"
export DMC4_SWITCH_PORTLIBS="${DMC4_SWITCH_PORTLIBS:-$work_root/third_party/switch-portlibs}"
export DMC4_SWITCH_BOOST_INCLUDE="${DMC4_SWITCH_BOOST_INCLUDE:-$work_root/third_party/boost_1_81_0}"
export CMAKE_POLICY_VERSION_MINIMUM=3.5
export TMPDIR="${DMC4_LINK_TMPDIR:-$work_root/link-tmp}"
export TMP="$TMPDIR" TEMP="$TMPDIR"
mkdir -p "$TMPDIR"

isolated_toolchain="${DMC4_RUST_TOOLCHAIN:-$work_root/rust-toolchain-isolated}"
if [[ ! -x "$isolated_toolchain/bin/rustc" ]]; then
    cp -a "$RUSTUP_HOME/toolchains/nightly-x86_64-unknown-linux-gnu" "$isolated_toolchain"
fi
std_root="$isolated_toolchain/lib/rustlib/src/rust/library/std"
cmp -s "$source_dir/scripts/rust-std-overrides/build.rs" "$std_root/build.rs" ||
    cp "$source_dir/scripts/rust-std-overrides/build.rs" "$std_root/build.rs"
cmp -s "$source_dir/scripts/rust-std-overrides/random.rs" "$std_root/src/hash/random.rs" ||
    cp "$source_dir/scripts/rust-std-overrides/random.rs" "$std_root/src/hash/random.rs"
python3 "$source_dir/scripts/patch-switch-std-libc.py" "$std_root/Cargo.toml" "$source_dir/vendor/switch-libc"
export RUSTC="$isolated_toolchain/bin/rustc"

[[ -d "$DMC4_SWITCH_BOOST_INCLUDE/boost" ]] || {
    echo "Boost headers missing: $DMC4_SWITCH_BOOST_INCLUDE" >&2
    exit 1
}
[[ -f "$DMC4_SWITCH_PORTLIBS/lib/libSDL2.a" ]] || {
    echo "Switch SDL2 portlib missing: $DMC4_SWITCH_PORTLIBS" >&2
    exit 1
}

manifest_backup="$(mktemp "$TMPDIR/Cargo.toml.XXXXXX")"
cp "$source_dir/Cargo.toml" "$manifest_backup"
lock_backup="$(mktemp "$TMPDIR/Cargo.lock.XXXXXX")"
cp "$source_dir/Cargo.lock" "$lock_backup"
restore_manifest() {
    cp "$manifest_backup" "$source_dir/Cargo.toml"
    cp "$lock_backup" "$source_dir/Cargo.lock"
    rm -f "$manifest_backup" "$lock_backup"
}
trap restore_manifest EXIT
cp "$source_dir/Cargo.switch.toml" "$source_dir/Cargo.toml"
cp "$source_dir/Cargo.switch.lock" "$source_dir/Cargo.lock"

export LIBRARY_PATH="$DMC4_SWITCH_PORTLIBS/lib${LIBRARY_PATH:+:$LIBRARY_PATH}"
# Apply the same portable archive search path to every Rust dependency (including
# sdl2-sys), while retaining all target configuration flags and their ordering.
export CARGO_ENCODED_RUSTFLAGS="$(python3 - "$source_dir/.cargo/config.toml" "$DMC4_SWITCH_PORTLIBS/lib" <<'PY'
import os, sys, tomllib
with open(sys.argv[1], 'rb') as stream:
    flags = tomllib.load(stream)['target']['aarch64-nintendo-switch-dmc4']['rustflags']
assert not os.environ.get('RUSTFLAGS'), 'Use the established target flags, not a replacement RUSTFLAGS'
print('\x1f'.join(flags + ['-L', 'native=' + sys.argv[2]]), end='')
PY
)"
cd "$source_dir"
"$isolated_toolchain/bin/cargo" build -Zjson-target-spec -Zbuild-std=std,panic_abort \
    --target "$source_dir/targets/aarch64-nintendo-switch-dmc4.json" \
    --release --no-default-features --bin touchHLE --locked -j1

elf="$CARGO_TARGET_DIR/aarch64-nintendo-switch-dmc4/release/touchHLE"
[[ -f "$elf" ]] || { echo "Build completed without the expected ELF: $elf" >&2; exit 1; }
printf 'ELF: %s\n' "$elf"
sha256sum "$elf"
python3 "$source_dir/scripts/verify-switch-tls.py" "$elf"

romfs_dir="$work_root/packages/switch-sd-data"
mkdir -p "$romfs_dir"
cp -a "$source_dir/touchHLE_dylibs" "$romfs_dir/"
cp -a "$source_dir/touchHLE_fonts" "$romfs_dir/"
cp "$source_dir/touchHLE_default_options.txt" "$romfs_dir/"
printf '\n# DMC4 Refrain 1.05.01: IPA-verified landscape orientation; Switch input uses verified live CPad targets.\n' >> "$romfs_dir/touchHLE_default_options.txt"
printf 'jp.co.capcom.devil4us: --landscape-left --fullscreen --disable-analog-stick-tilt-controls\n' >> "$romfs_dir/touchHLE_default_options.txt"
nacp="$CARGO_TARGET_DIR/aarch64-nintendo-switch-dmc4/release/dmc4-refrain.nacp"
nro="$CARGO_TARGET_DIR/aarch64-nintendo-switch-dmc4/release/dmc4-refrain.nro"
nacptool --create "Devil May Cry 4 Refrain" "LunarX Studios / touchHLE contributors" "2.0.0" "$nacp"
elf2nro "$elf" "$nro" --icon="$source_dir/switch/assets/icon.jpg" --nacp="$nacp" --romfsdir="$romfs_dir"
printf 'NRO: %s\n' "$nro"
sha256sum "$nro"
