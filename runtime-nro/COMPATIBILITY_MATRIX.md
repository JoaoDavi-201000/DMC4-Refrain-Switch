# Guest memory / loader compatibility

| Environment | Guest backing | Accounting | Validation |
|---|---|---|---|
| Switch application with override heap, real process handle and code-memory SVCs | Aligned malloc pages → AliasCodeData RW | Existing heap is already charged to UsedMemorySize; no separate physical headroom requirement | Production policy/transaction host regression; AArch64 build; SVC preflight and sustained load pending hardware |
| Switch standalone with SystemResourceSizeTotal, physical SVCs and ≥128MiB headroom | Existing sparse physical backend | Native heap bounded; guest physical commitment on demand | AArch64 compile; physical validation pending |
| Album/library applet | Rejected | Insufficient application resources | Existing runtime applet check retained |
| Linux host tests | Existing test-only mmap/MAP_NORESERVE | Unchanged host backend | Full library suite required after final changes |
| Other upstream hosts | Existing native backend | Unchanged | Not newly tested on Windows/Android/macOS |

No4GiB physical allocation is introduced. Guest pointers remain32bit and the4GiB virtual reservation remains contiguous for HLE slices. Dynarmic uses existing memory callbacks; native AArch64 JIT uses separate RW/RX aliases.
