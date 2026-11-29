# Candidate008R1 →009

Parent hardware baseline:008R1 NRO SHA256 e8919ed1d2c71aed56479885909889de48e493bff66c3f44a7d11ee16cbe45fd.

## Evidence and decisions

Recovered runs20/21/22 and startup008r1 001–003. Draw cadence~13Hz; large activeCPU/JIT stalls. No cache clears reported. Original privateIPA unchanged.

## Source changes

- Exact guarded runtimeST_MissionInit2-byte branch33b1→06e0 at0x446aa selects existing38ms/26Hz path; profile flag and other branches retained.
- Native model used where exact key semantics and drawselection are audited; validated/outlined touch regions elsewhere. Shared-key mission grids retain realUIKit touch. Remove extra10000 from fallbackconfirm. Full menu/geometry/context identity and pending-command expiry.
- Explicit phone-art visibility lifecycle through confirmed gameplay/loading/map transitions; actualmenus/dialogs restore visibility; controller disconnect restores fallback.
- CodeMemory range publication keeps initial transition and every changed-range Dcache clean/Icache invalidation; avoids repeated full-buffer transition. SetProcessMemory fallback unchanged.
- Fixed boundedJIT descriptor/PC/histogram/phase/invalidation telemetry. Sparse productionOFF, LDAR W halt fix, TLS/FS/decoder/render/audio/control/save behavior preserved.
- Nativepublication/mock, actualguest branch/cursor/guard/epoch, menu/HUD/focus fixtures; full baseline regressions.

## Physical limits

009 has not been run on a physicalSwitch. Native menu coverage is partial by design: scripted/shared-key/editor screens use validated fallback. Mock publication proves operation/byte reduction, not A57timing. Per-phase diagnostics still groupfrontend withIRpasses and register allocation with emission. An008R1 module-matched later crash and run20 commit error remain preserved; no speculativeguest-memory change.
