# Port-specific contribution map

This map distinguishes **provenance**, not legal ownership by assumption.

The files below were verified as absent from the pinned touchHLE base tree and
are therefore port-specific additions in the supplied source. They are strong
candidates for original port contributions, subject to confirmation that no
individual file copied third-party material.

## Recommended license for new runtime source

For original port source inside `runtime-nro/`, use:

`SPDX-License-Identifier: MPL-2.0`

This aligns with touchHLE's source license and preserves file-level copyleft.

## Port-specific files absent from pinned touchHLE baseline

- `runtime-nro/build-support/cadence-texture.rs`
- `runtime-nro/Cargo.switch.toml`
- `runtime-nro/Cargo.switch.lock`
- `runtime-nro/SOURCE_REVISION.json`
- `runtime-nro/SWITCH_PORT_README.md`
- `runtime-nro/targets/aarch64-nintendo-switch-dmc4.json`
- `runtime-nro/patches/dynarmic-switch.patch`
- `runtime-nro/patches/switch-avoid-readlink.patch`
- `runtime-nro/scripts/build-switch-dynarmic-wsl.sh`
- `runtime-nro/scripts/build-switch-wsl.sh`
- `runtime-nro/scripts/native-tls-probe.c`
- `runtime-nro/scripts/patch-switch-std-libc.py`
- `runtime-nro/scripts/test-host-wsl.sh`
- `runtime-nro/scripts/test-switch-account.c`
- `runtime-nro/scripts/test-switch-account.sh`
- `runtime-nro/scripts/test-switch-early-log.c`
- `runtime-nro/scripts/test-switch-guest-policy.cpp`
- `runtime-nro/scripts/test-switch-image-decoder.c`
- `runtime-nro/scripts/test-switch-input.c`
- `runtime-nro/scripts/test-switch-latest.py`
- `runtime-nro/scripts/test-switch-log-handoff.c`
- `runtime-nro/scripts/test-switch-log-handoff.rs`
- `runtime-nro/scripts/test-switch-log-handoff.sh`
- `runtime-nro/scripts/test-switch-memory100.py`
- `runtime-nro/scripts/test-switch-normal-exit.rs`
- `runtime-nro/scripts/test-switch-normal-exit.sh`
- `runtime-nro/scripts/test-switch-thread-compat.c`
- `runtime-nro/scripts/verify-switch-fs-abi.py`
- `runtime-nro/scripts/verify-switch-thread-abi.py`
- `runtime-nro/scripts/verify-switch-tls.py`
- `runtime-nro/src/cpu/dynarmic_wrapper/hotfix008r1_features.hpp`
- `runtime-nro/src/cpu/dynarmic_wrapper/jit009_metrics.hpp`
- `runtime-nro/src/cpu/dynarmic_wrapper/switch_guest_policy.hpp`
- `runtime-nro/src/cpu/hotfix008r1_tests.rs`
- `runtime-nro/src/cpu/sparse008_tests.rs`
- `runtime-nro/src/dmc4_input.rs`
- `runtime-nro/src/frameworks/uikit/console010r1.rs`
- `runtime-nro/src/frameworks/uikit/console010r2.rs`
- `runtime-nro/src/frameworks/uikit/dialog010r1.rs`
- `runtime-nro/src/frameworks/uikit/dmc4_bridge.rs`
- `runtime-nro/src/frameworks/uikit/dmc4_input.rs`
- `runtime-nro/src/frameworks/uikit/hud009.rs`
- `runtime-nro/src/frameworks/uikit/menu009.rs`
- `runtime-nro/src/frameworks/uikit/options010r1.rs`
- `runtime-nro/src/frameworks/uikit/pointer010r2.rs`
- `runtime-nro/src/hang010.rs`
- `runtime-nro/src/hotfix008r1.rs`
- `runtime-nro/src/menu008_tests.rs`
- `runtime-nro/src/performance008.rs`
- `runtime-nro/src/saves100.rs`
- `runtime-nro/src/switch_account100.c`
- `runtime-nro/src/switch_early_log.c`
- `runtime-nro/src/switch_exit100.rs`
- `runtime-nro/src/switch_input.c`

## Existing touchHLE files modified by the port

The following files remain touchHLE-derived MPL-2.0 files. JJ(João)/port
contributors may add accurate modification notices, but must preserve
upstream notices and must not present the files as originally authored by
JJ(João):

- `runtime-nro/.cargo/config.toml`
- `runtime-nro/build.rs`
- `runtime-nro/src/abi.rs`
- `runtime-nro/src/audio/openal.rs`
- `runtime-nro/src/bin.rs`
- `runtime-nro/src/bundle.rs`
- `runtime-nro/src/cpu.rs`
- `runtime-nro/src/cpu/dynarmic_wrapper/build.rs`
- `runtime-nro/src/cpu/dynarmic_wrapper/lib.cpp`
- `runtime-nro/src/cpu/dynarmic_wrapper/lib.rs`
- `runtime-nro/src/environment.rs`
- `runtime-nro/src/frameworks/audio_toolbox/audio_queue.rs`
- `runtime-nro/src/frameworks/core_animation/ca_eagl_layer.rs`
- `runtime-nro/src/frameworks/core_animation/composition.rs`
- `runtime-nro/src/frameworks/foundation/ns_date_formatter.rs`
- `runtime-nro/src/frameworks/foundation/ns_run_loop.rs`
- `runtime-nro/src/frameworks/foundation/ns_string.rs`
- `runtime-nro/src/frameworks/foundation/ns_string/replacement.rs`
- `runtime-nro/src/frameworks/foundation/ns_time_zone.rs`
- `runtime-nro/src/frameworks/foundation/ns_timer.rs`
- `runtime-nro/src/frameworks/opengles/eagl.rs`
- `runtime-nro/src/frameworks/opengles/gles_guest.rs`
- `runtime-nro/src/frameworks/uikit.rs`
- `runtime-nro/src/frameworks/uikit/ui_touch.rs`
- `runtime-nro/src/frameworks/uikit/ui_view.rs`
- `runtime-nro/src/fs/bundle.rs`
- `runtime-nro/src/gles.rs`
- `runtime-nro/src/gles/gles1_native.rs`
- `runtime-nro/src/gles/present.rs`
- `runtime-nro/src/image.rs`
- `runtime-nro/src/image/stb_image_wrapper/build.rs`
- `runtime-nro/src/image/stb_image_wrapper/lib.c`
- `runtime-nro/src/image/stb_image_wrapper/lib.rs`
- `runtime-nro/src/lib.rs`
- `runtime-nro/src/libc/posix_io.rs`
- `runtime-nro/src/libc/posix_io/record_locks.rs`
- `runtime-nro/src/libc/posix_io/stat.rs`
- `runtime-nro/src/libc/time.rs`
- `runtime-nro/src/log.rs`
- `runtime-nro/src/mem.rs`
- `runtime-nro/src/mem/host.rs`
- `runtime-nro/src/mem/sparse_table.rs`
- `runtime-nro/src/objc/messages.rs`
- `runtime-nro/src/performance.rs`
- `runtime-nro/src/window.rs`

## Vendored projects modified for Switch

These are not port-original codebases and keep upstream licenses:

- Dynarmic:
  - `vendor/dynarmic/src/dynarmic/backend/arm64/address_space.cpp` — 0BSD
  - `vendor/dynarmic/src/dynarmic/backend/arm64/address_space.h` — 0BSD
- Oaknut:
  - `vendor/dynarmic/externals/oaknut/include/oaknut/code_block.hpp` — MIT
- SDL2 patched source — Zlib, with nested file-specific exceptions
- OpenAL Soft patched source — LGPL-2.0-or-later for the affected core source
- `vendor/switch-corosensei` — MIT OR Apache-2.0
- `vendor/switch-libc` — MIT OR Apache-2.0

## Forwarder provenance

- `forwarder-nsp/source/main.c` — modified Sphaira hbl / nx-hbloader, ISC
- `forwarder-nsp/source/trampoline.s` — exact pinned hbl source, ISC
- `forwarder-nsp/hbl.json` — hbl-derived configuration, ISC
- `forwarder-nsp/upstream/nro.cpp` — exact Sphaira copy, GPL-3.0-only
- `forwarder-nsp/upstream/owo.cpp` — exact Sphaira copy, GPL-3.0-only
- `forwarder-nsp/upstream/nca.hpp` — exact Sphaira copy, GPL-3.0-only
- `forwarder-nsp/build_nsp.py` — adapted from Sphaira `owo.cpp`,
  GPL-3.0-only
- other original forwarder scripts/configuration — licenseable by their
  actual copyright holder; MPL-2.0 is recommended for new original files,
  unless an existing valid SPDX grant is deliberately retained.

## Asset warning

`runtime-nro/switch/assets/icon.jpg` is a new file relative to touchHLE, but
"new in the port" does not mean "owned by the port authors." Its provenance
metadata identifies an external DMC4 cover source, and the image depicts
recognizable Devil May Cry character artwork. It must not be marked as a
port-owned original asset without proof of rights.
