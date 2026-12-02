# Build the Nintendo Switch port — 1.0.0

Port project/publisher: JJ(João). Lead developer: João Davi.
Runtime base: touchHLE. This is port source, not Capcom's original game source.

## Environment

Use Linux/WSL, Rust1.101.0-nightly(d080e7dff2026-09-27), devkitA64r30/GCC16.1.0,
libnx4.12.0 and switch-tools1.13.1. Exact package metadata/recipes and license
notices are in provenance/ and LICENSES/. Native sources are retained in
runtime-nro/vendor and third-party-source/; registry crates have exact checksum
source archives in third-party-source/Rust/. Do not update dependencies silently.

Configure DMC4_WORK_ROOT on your chosen build drive, DMC4_RUST_TOOLCHAIN for an
owned Rust compiler/std tree, DMC4_SWITCH_PORTLIBS for the patched SDL/OpenAL
install prefix, and DMC4_SWITCH_BOOST_INCLUDE for Boost1.81 headers. Never mutate
a shared Rust std tree: scripts/patch-switch-std-libc.py adjusts the owned copy.
All build/cache/temp directories can remain outside the public source tree.

```bash
export DMC4_WORK_ROOT="$PWD/.build"
# Set DMC4_RUST_INSTALLED to the pinned private installation from MANUAL.md.
export DMC4_SWITCH_PORTLIBS="$DMC4_WORK_ROOT/switch-portlibs"
export DMC4_SWITCH_BOOST_INCLUDE="$DMC4_WORK_ROOT/boost_1_81_0"
mkdir -p "$DMC4_SWITCH_BOOST_INCLUDE"
tar -xzf third-party-source/boost-1.81.0-exact-headers.tar.gz -C "$DMC4_SWITCH_BOOST_INCLUDE"
export DMC4_RUST_TOOLCHAIN="$DMC4_WORK_ROOT/rust-toolchain-isolated"
python3 runtime-nro/scripts/prepare-owned-rust.py \
  --installed "${DMC4_RUST_INSTALLED:-$RUSTUP_HOME/toolchains/nightly-x86_64-unknown-linux-gnu}" \
  --destination "$DMC4_RUST_TOOLCHAIN"
export DMC4_SWITCH_PORTLIBS="$DMC4_WORK_ROOT/third_party/switch-portlibs"
bash runtime-nro/build-support/build-portlibs.sh
export DMC4_DYNARMIC_BUILD="$DMC4_WORK_ROOT/dynarmic-out"
bash runtime-nro/scripts/build-switch-dynarmic-wsl.sh
export DMC4_SWITCH_DYNARMIC_PREBUILT="$DMC4_WORK_ROOT/dynarmic-out"
export DMC4_LINK_TMPDIR="$DMC4_WORK_ROOT/link-tmp"
export DMC4_LINK_WRAPPER_DIR="$PWD/runtime-nro/scripts/link-wrapper"
bash runtime-nro/scripts/build-switch-wsl.sh
```

Build the native portlibs from the exact patched SDL2-2.28.5/OpenAL1.21.1
archives and record hashes. The ordinary touchHLE vendor/SDL tree is2.26.4;
it is not the source used for the Switch SDL archive. See PATCHES.md and
provenance/CORRESPONDING_THIRD_PARTY_SOURCE.json. Native archive hashes and
source provenance are retained; the optimized Dynarmic core uses Cortex-A57,
O2, the existing LDAR32 fix and sparse JIT OFF. Rebuild it with
runtime-nro/scripts/build-switch-dynarmic-wsl.sh when a prebuilt matching core
is unavailable. Do not change the established performance/profile controls.

## Forwarder

```bash
export DMC4_FORWARDER_BUILD="$DMC4_WORK_ROOT/forwarder"
bash forwarder-nsp/build-loader.sh
python3 forwarder-nsp/build_nsp.py --build-dir "$DMC4_FORWARDER_BUILD" --keys "$DMC4_LOCAL_KEYS" --output "$DMC4_WORK_ROOT/forwarder.nsp"
```

Keep keys private. Title ID0522F0E08930C000, version1.0.0, selected-account
behavior and target sdmc:/switch/dmc4-refrain/Devil_May_Cry_4_Refrain.nro remain
fixed. Loader source is ISC; Sphaira-derived packer/reference code is
GPL-3.0-only; independently original utilities retain their declared grants.
Cryptography is a packer build dependency and is not embedded in the NSP.
The packer provenance is recorded in forwarder-nsp/PROVENANCE.json. Install Python cryptography in a private build environment before invoking the packer. The supplied release NSP is preserved byte-for-byte; it was not rebuilt during packaging.

## Tests and publication

Run the full runtime Rust suite with a privately supplied DMC4_TEST_IPA,
native logger/account/handoff/SDK-exit/save/decoder/JIT/memory suites, NRO/NSP
readers and scripts/validate-public-compliance.py before packaging. The private
IPA must not enter any artifact. Run the consistency validator against the
source ZIP; use the website LICENSE.md comparison only when a website copy exists. Source manifest and exact
binary/archive hashes are in the external release manifest, avoiding an
impossible self-referential ZIP hash.

The Sphaira Hide metadata is keyed by the unchanged canonical NRO path.
Preserve the existing per-entry playlog; use Hide manually for a fresh entry.
Show Hidden may reveal it. No global Sphaira configuration is included.

See LICENSE.md, PORT_NOTICE.md, THIRD_PARTY_NOTICES.md and LICENSES/.
WARN_ICON_RIGHTS_UNRESOLVED: the user elected to retain the existing icon;
software licenses grant no artwork permission. No Capcom affiliation/approval
is asserted. Release 1.0.0 was tested and validated on real Nintendo Switch hardware by the developer, JJ(João), on 2026-12-02. The developer confirmed the game works and the supplied NSP forwarder is functional. The NRO and NSP are delivered in the installation ZIP. The source archive contains the corresponding runtime source and retained forwarder build sources, not the compiled NSP. Future changes should receive their own regression checks.

## Exact external sources

The exact SDL/OpenAL source archives are verified and materialized by build-support/build-portlibs.sh into the external build directory. The source archives are the single authoritative copy;
the vendor/SDL2.26.4 tree is preserved independently. GCC16.1.0 (including
libgcc/libstdc++) and the exact owned Rust library snapshot are included in
third-party-source/, with hashes in COMPILER_RUNTIME_SOURCES.json. devkitPro
newlib/Mesa patches and pinned recipes accompany the upstream archives. The
stdlib archive changes only the private libc dependency path to a relative
path; patch-switch-std-libc.py configures that path for the owned build tree.
The shipped runtime/std modifications are therefore available for rebuilding.
