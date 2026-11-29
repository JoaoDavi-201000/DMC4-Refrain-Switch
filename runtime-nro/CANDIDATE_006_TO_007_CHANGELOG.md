# Candidate 006 to 007

Baseline: exact 006 source ZIP, SHA256
`ade2de5a6c2f0e95abcb9e8bca655e3422ffcdde0958b38ef259fa7cc8ffee4e`.
The old NRO/source/ELF and four current 006 hardware logs are preserved on N:.
No IPA or proprietary guest assets are added to this archive.

## Direct gameplay input

Evidence: user reports unusable selector-style gameplay. Actual006 source
maps synthetic finger ID19 to CPad slot29; missing log ID29 is not proof
that slot29 was absent. Logs do not isolate the original failed capture.

`frameworks/uikit/dmc4_bridge.rs` installs a runtime-only hook at Thumb
CPad::caller at 0x76e60, requiring bundle ID, version, exact executable length
3,276,848 and SHA-1 `1f47d64f26d239478fb33451bc619b3573347f37`, plus an exact
three complete instructions (8 bytes) prologue. A trampoline preserves those instructions
and original touch processing. Physical flags are ORed into the return and
flash state; slot29 angle uses the original guest OglMath_ATanEx0x141c0
Thumb routine. Enabled, key-matching live regions gate every binding.
No IPA is patched on disk. Unsupported identity safely falls back to UIKit.

`uikit/dmc4_input.rs` separates gameplay bridge and menu selection, zeros
synthetic gameplay actions when the bridge is present, resets from fresh
controller snapshots and records bounded deadzone/CPad/layout changes.
`src/dmc4_input.rs` starts fallback analog capture at the real center before
the following move. Existing independent real touch IDs remain intact.

Risks: narrow guest-version contract, original game angular/digital movement,
physical scene semantics, modal lifecycle and real controller behavior.
Tests execute Thumb->ARM host hook->Thumb trampoline through Dynarmic,
verify stack preservation, guards, original angle routine, combined movement
and actions, hold/release/disconnect, live keys, aliases and UIKit ownership.
Physical acceptance remains pending.

## Foundation crash

Evidence: run 00011 panics on NSDateFormatter`setTimeZone:`. The private
CloudiaDB caller uses `yyyyMMddHHmmss`, `UTC`, then stringFromDate.

`ns_date_formatter.rs` owns copied format/zone values, releases replacements
and deallocation, defaults/reset through NSTimeZone, and applies the fixed
offset with quoted-literal numeric formatting. `ns_time_zone.rs` implements
coherent fixed-offset/default/name/seconds methods and validates names;
unsupported IANA/DST zones return nil instead of fabricated offsets.

Tests cover assignment/self-assignment/reset/default, replacement ownership,
UTC and day rollover, negative half-hour names, format output, and execute
the actual private ARM CloudiaDB date caller through the host JIT. This is
a coherent numeric/fixed-zone subset, not a complete locale/ICU formatter.

## POSIX and SQLite

Evidence: run 00011 contains 161 ignored F_SETLK requests and 12 backend EIO
reads. Run00012 has severe stalls without this burst; SQLite is not proven
to be their sole cause. libnx 4.12 fsdev_read_safe can loop without advancing
on a successful zero-byte read after an unsupported-memory-buffer fallback.

`posix_io.rs` stores descriptor flags, rejects invalid/closed FDs, normalizes
SEEK_SET/CUR/END lock ranges and uses a path-keyed single-process lock model.
`record_locks.rs` tracks overlapping/split/upgraded/unlocked ranges and
close releases the process locks for that file. Foreign-owner contention
is modeled in tests; no true cross-process or blocking-wait claim is made.

`posix_io/stat.rs` reports regular size through host metadata without changing
the position and preserves errors. The compatibility struct remains partial.
Horizon regular reads use an 8192-byte native bounce buffer, accepting valid
partial reads and EOF. EIO is normalized only for an independently verified
readable regular file at/past its end; interior errors remain errors.
Read/write/truncate access and invalid arguments receive coherent errors.

Tests cover descriptor CLOEXEC state, invalid/closed descriptors, locks,
relative ranges, fstat type/size/unchanged position, journal-shaped truncation
and EOF, bounded bounce reads/error preservation, and actual guest SQLite
in-memory create/insert/commit/rollback. The file fixture does not establish
physical SD transaction durability or explain the 006 EIO offsets, which were
not recorded by that build.

## Performance and presentation

`performance.rs` extends monotonic swap windows with exclusive bounded
subsystem scopes, counters, outlier thresholds and nested long-operation
records. Instrumented files/functions are enumerated in the accompanying
file manifest. Memory callbacks have no timer per access. A whole telemetry
window uses one durable logger write, avoiding a sync for each outlier line.
`log.rs` retains panic safety and includes last API/selector/stall context.

The original Rust opt3/Dynarmic RelWithDebInfo Cortex-A57 profiles, core archive,
guest clock, requested timer cadence, mapping policy and audio are preserved.
Compiled/executed block counts and cache usage are unavailable in the reused
core API and are not relabeled CPU call counts. Host instrumentation overhead
does not predict Switch FPS. See OBSERVABILITY_SPEC.md for bounds/limitations.

`window.rs` reports actual SDL window/drawable/viewport/orientation data with
the active CPad layout. Existing aspect-fit is already correct in source;
there is no verified independent overlay scale defect or physical screenshot
to justify resizing guest assets. HUD/touch graphics remain visible. Existing
corner/center/pillarbox/HiDPI/UIKit-window tests continue to pass. Physical
HUD size and hit alignment require the new test.

## Identity, build and archive

Diagnostic identity changes to PREHW007/startup007 and NACP versiondev007.
Visible title/filename and exact supplied icon remain unchanged. Build paths
are isolated to phase11, retaining all006 files. Full host regressions and
native decoder/logger/input/policy gates are run; final ELF/TLS/FS ABI/NACP/
RomFS/archive gates are recorded in Work/build_manifest.json.

The final file manifest records every changed/added/removed source path with
before/after hashes and category-specific evidence/test/risk. Generated host
logs are excluded from source packaging. Original IPA, cover, old candidates,
unrelated SDK archives, saves and CFW configuration remain preserved.
