# Candidate 007 local runtime observability

The only sink is the existing per-run local logger under the project SD
directory. No network export, remote alerts, contents of files, screenshots,
or user saves are collected by this instrumentation.

## Measurements and bounds

- Monotonic runtime swap intervals: frames, elapsed time, average FPS,
  mean/p50/p95/max frame time; fixed 4096-bin histogram, 0.5 ms upper bounds.
- `PERF_DETAIL`: exclusive measured CPU/JIT, HLE dispatch, files, IPA opening,
  image/PVRTC decode, presentation, major GL submissions, SDL swap, input
  events, audio queue handling, actual scheduler sleep and logger writes.
- Scopes charge only their active parent/child partition. Open scopes are
  split across swap/window boundaries. Scope tokens tolerate out-of-order
  completion when guest coroutines yield. HLE is an aggregate residual;
  coroutine handoff is not a per-guest-thread CPU accounting system.
- At most 64 live scope records, 8 queued operation records and 8 frame
  outlier records per window. Counters count frames above 100/250/500/1000 ms.
  Output drains at the existing approximately five-second swap boundary;
  no profiler file write occurs on every frame or every memory callback.
- Nested `STALL_OP` duration is inclusive and must not be added to the
  exclusive bucket totals. File read details contain only a bounded basename
  and requested length. No private bytes are emitted.
- Atomic aggregate counts: CPU run calls, cache invalidation calls, guest
  memory read/write callbacks, sparse range lookups, cross-page ranges,
  newly committed pages, and readback presentation requests. The first two
  are **not** compiled/executed basic block counts. Code cache capacity/use
  and separate compilation time are unavailable in the preserved Dynarmic
  API; CPU/JIT wall time combines compilation and execution.
- `R_FATAL_CONTEXT` uses a nonblocking borrow and bounded selector storage;
  it retains the last significant completed operation even after a window
  drains. Existing panic logging uses `try_lock` and persists available data.
- A never-returning operation cannot produce a completed duration. A run
  that never swaps again cannot drain queued ordinary telemetry. The panic
  context can preserve pending records when the failure hook runs.
- Logger retains the existing 1 MiB limit and reserved critical tail. Old
  device logs remain preserved. Activation is restricted to the Horizon
  runtime, after guest execution initialization.

## Validation and interpretation

Host tests cover nested exclusivity, open-scope swaps, bounded queue growth,
threshold counts and monotonic windows. The 100,000-scope benchmark measures
host Rust bookkeeping only; it does not predict Horizon overhead or FPS.
Memory callbacks add no per-access `Instant` call. Sparse mapping policy,
guest timer cadence and clock conversion remain unchanged.

No physical 007 profiler data exists before the user runs the new NRO.
The006 logs prove episodic stalls (including 22,348.40 ms) but do not identify
their measured hot subsystem. SQLite alone cannot explain run 00012.

## Primary implementation references

- [libnx 4.12 fs device reader](https://github.com/switchbrew/libnx/blob/v4.12.0/nx/source/runtime/devices/fs_dev.c)
- [SQLite file locking](https://www.sqlite.org/lockingv3.html)
- [POSIX fcntl](https://pubs.opengroup.org/onlinepubs/009695399/functions/fcntl.html)
