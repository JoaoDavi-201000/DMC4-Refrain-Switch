# Candidate009 to010

* Preserve exact native26Hz mission branch, clock1.0, audio, sparse_jit=0,
  CodeMemory range publication, LDAR32, FS ABI/TLS and all native009 sources.
* Implement NSMutableString replacement using UTF-16 ranges and count semantics;
  CloudiaXMLReader uses options0 with a refreshed whole-string range.
* Latch console presentation through controller churn/layout/loading transitions;
  real touch while disconnected enters touch fallback. No timed automatic flash.
* Navigation row keys never reselect the selected row, including one unlocked item.
* Draw-only Back texture/soft-icon suppression for audited native screens, restored
  immediately. All hit-testing/control fields, content and highlights retained.
* Bound DMC4 SDL event draining to256 events per poll; Horizon hotplug opens are
  redundant with libnx default pad and are bypassed. No event wait or title restart.
* Post-first-swap milestones plus independent atomic watchdog after15s without
  draw/timer progress. Run25 root cause is not established by the truncated log.
  Bridge begin/end remains recorded if installation occurs before first swap.
* Application-local sysconf page-size query and verified Horizon pthread_attr_t
  SDK layout (24 bytes/alignment8) enable std thread creation. Shared toolchains
  are untouched; both current built libc feature variants are checked.
* Explicit fsync remains mandatory; only a redundant close-after-successful-fsync
  is avoided, and subsequent write/truncate marks the descriptor dirty again.

Foundation behavior reference:
https://developer.apple.com/documentation/foundation/nsmutablestring/replaceoccurrences(of:with:options:range:)?language=objc
Unsupported numeric/locale/regex flags remain explicit errors; project Foundation
uses controlled Rust assertions for invalid ranges (guest exceptions not implemented).
Physical010 validation required; no claim that every freeze/cold stall is resolved.
