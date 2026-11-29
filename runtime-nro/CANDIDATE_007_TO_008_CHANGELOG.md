# Candidate 007 to 008 — implementation and validation contract

Baseline: exact source007 ZIP and working hardware NRO preserved externally.
No game executable, asset, IPA, SD evidence, save or CFW config is distributed.
The file manifest records the final byte hashes and every changed file.

## Sparse JIT data access

Evidence: repeated007 CPU/JIT dominated stalls and millions of memory callbacks
and range checks. No007 measurement separates pure execution from compilation.
Old Horizon CPU used a callback for every data access, including committed pages.
`src/mem/{host,sparse_table}.rs`, `src/mem.rs`, `src/cpu.rs`, `src/environment.rs`
and `src/cpu/dynarmic_wrapper/{lib.cpp,lib.rs}` publish an owned stable C++ page
table only after mapping/zero-fill. Clear before decommit; poison clears all rows.
CPU retains a shared lease; protected/null/missing/cross-page accesses fall back.
No whole-window unsafe direct-memory mode or extra 4 GiB physical allocation.
Risk: stale page pointers and backend-specific emitter behavior. Fixtures execute
8/16/32/64-bit aligned, unaligned and cross-page accesses, removal, null protection,
ownership and code invalidation. Actual Horizon mapping needs physical validation.
Quantum32768/50000/100000 benchmarks are HOST ONLY; default100000 is retained.

## CPU/JIT forensic boundary

`vendor/dynarmic/src/dynarmic/backend/arm64/address_space.cpp` measures GetOrEmit
cache misses around GenerateIR/Emit and counts full cache clears only on Switch.
`src/cpu/dynarmic_wrapper/build.rs` tracks the changed core file. The008 optimized
A57 archive must be rebuilt, not the unchanged006 archive reused by007.
`src/cpu.rs` records bounded100ms+ operations: PC/CPSR, quantum/remaining ticks,
return reason, memory counters, native compile counters, HLE boundary and timer.
Compile time is a subset of combined CPU/JIT, never a second additive bucket.
Pure execution/cache occupancy remain unknown. Host x86 core reports unsupported
for the ARM64 compile hook, not a false measured zero.
Risk: telemetry overhead; bounded event queue and buffered window logging.

## Timer scheduling and frame semantics

Static private guest evidence: ChangeFrame0x2f98c computes1/integerHz; initial28,
loading50, menus18. Mission init requests1000/38=26 or1000/76=13 from the model
flag, not a measured-cost adaptive governor. UIDevice platformType maps current
hw.machine=iPhone1,1 to the old-device branch. No unvalidated profile override.
`src/frameworks/foundation/ns_timer.rs` now advances repeat timers strictly into
the future on their phase grid, including exact overdue multiples; no drift,
catch-up burst, unit multiplier or clock-rate change. Deterministic tests cover
13/18/28/50Hz and long317s waits. Generic timer boundary correction is intentional.
The guarded ChangeFrame hook relocates the PC-relative literal load correctly;
an executable Thumb fixture proves its literal, original-PC ADD and stack.

`src/performance{,008}.rs`, `src/libc/time.rs`, Foundation timers/run loop and
AudioQueue count present, actual draw callback, guest gettimeofday clock and
guest audio callback separately. Pixel-identity and simulation progress are
unknown. Wait-dominated1s+ events are scheduler sleep, not assumed inactive.
Active frame distributions exclude them; full-session statistics remain.
Risk: measurement boundaries and scene transitions; tests cover clock jumps,
classification and sleep exclusion. Real008 pacing is untested until hardware.

## Console menus and semantic actions

`src/dmc4_input.rs`: half-plane spatial nearest-direction navigation, stable tie
break, dominant-axis deadzone0.55,350/120ms repeat, dynamic focus resolution and
background-region filtering. A retains one touch per press. No arbitrary last
region for B. `src/window.rs` renders existing focus feedback at selected target;
aspect-fit viewport and UIKit transforms remain intact.
`src/frameworks/uikit/dmc4_input.rs` uses the live exact-version CPad geometry,
native AppMain+0xdd4 cancel mask and app/state/subscene token. A keeps UIKit
touches because GetButtonNumber0x767dc queries live touch region; semantic
confirmation merges with its key once. B cancels directly, even without focusing
a back rectangle. Mode-select state0x0d accepts +0xdd8 options only with a matching
live region; that field is not assumed to mean options in other states.
Mission+ maps verified pause0x1000000; minus retains secondarykey1. Gameplay
movement/action bridge remains007 otherwise. Pause subscenes7/8 navigate menus.
Risk: menu-specific native handling, fast taps, modal ownership and duplicate
activation. Automated spatial/lifecycle/guest hook tests pass as recorded; every
ordinary physical menu, settings screen and pause must be checked on console.

## Gameplay phone control visuals

`src/frameworks/uikit/dmc4_bridge.rs` intercepts CPad::draw0x76c38 and
SubSoftButtonDraw0x50c20 only with exact bundle/version/executable/prologues,
active physical bridge, connected controller and live gameplay geometry.
Mission pause subscenes7/8 and menus call originals. PaintTask (informational HUD)
and touchscreen/hit regions are untouched. No asset deletion or resizing.
Risk: scene-specific render separation. State fixtures prove guards and input
retention; screenshot/HUD appearance requires physical validation.

## Build, preservation and delivery

Identity/log filenames008; visible title/icon/NRO name unchanged; versiondev008.
Rustrelease opt3/debug1/debug-assertionsfalse and A57C++O2/DNDEBUG preserved.
Source manifest/package, native provenance, ABI/TLS, decoder, RomFS and regression
results are linked in SOURCE_REVISION and the external build report.007 native
archives, graphics/assets/audio implementation, POSIX/SQLite/timezone fixes and
unrelated behavior are byte-preserved except listed additive timing counters.
No intentional write operation was performed against the Nintendo Switch MTP storage.
