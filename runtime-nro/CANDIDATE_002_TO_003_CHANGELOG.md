# Candidate002 to003 changes

Human identity DMC4R-SW-PREHW-003; exact parent ZIP SHA25650cf3a3d532c5d5f2168a91abc1e6de9c70e3e1c941cf34026cfcaeb9a781705. Hardware003 is untested.

| Change | Evidence / old behavior | New behavior / reason | Risk / validation |
|---|---|---|---|
| lib.cpp environment; switch_guest_policy.hpp | R02 resource0, physical headroom4,083,712, loader heap3,312,275,456; physical-only check rejected an application launch | Choose loader-heap backend with real process handle and0x73/77/78hints. Preserve override heap allocation and loader ownership; physical backend retained for actual resources | SVC operations and kernel limits require hardware; exact tuple/capability/OOM tests |
| lib.cpp LoaderHeapPageOps and reserve_guest | MapPhysicalMemory cannot use an ordinary loader heap/resource0 | Reserve4GiB in code-compatible ASLR space; allocate aligned4KiB pages from malloc; MapProcessCodeMemory then SetProcessMemoryPermission RW, query state/permissions; unmap before freeing backing | Does not resize heap or commit4GiB. No native execution/RWX. First-page preflight; deterministic injected OOM/map/protect/query/unmap failures |
| mem/host.rs | Only physical mapping bits, no backing ownership | Track malloc backing per page; after failed rollback retain mapping/reservation and poison further accesses. On unmap failure do not free backing |8MiB backing index overhead; host memory/CPU suite and native compilation; SVC gate pending |
| bin.rs main | Startup error showed console then returned; latest report has Sphaira startup zero-fill abort | After scoped runtime cleanup/error display log R_EXIT_PROCESS, terminate title via svcExitProcess | Normal exit closes whole process rather than reload launcher. Prevents entry to observed failed return path; exact launcher internal cause unknown |
| log.rs | Identity002; R_EXIT not critical | Identity003 and critical durable exit marker; preserve existing20run/1MiB logging policy | Log retention/cap tests rerun |
| wrapper build.rs | Only lib.cpp rerun tracked | Track new policy header to avoid stale wrapper objects | AArch64 compile/link and host wrapper compile |
| build script/README/revision |002paths and metadata |003isolated paths, NACPtest003, explicit physical test protocol and missing IPA note | TLS/textrels/ELF/NRO/RomFS/ZIP/checksum gates |

The game runtime, HLE frameworks, guest execution/JIT, graphics/audio, input and supplied originals remain present. No placeholder/probe replaces the main NRO. The unchanged Dynarmic native archive from002 may be reused only after its hash and the entire underlying source subtree match.

Regression command: g++ -std=c++17 -Wall -Wextra -Werror scripts/test-switch-guest-policy.cpp -o /path/to/local/test && /path/to/local/test. The header under test is the actual production selection/transaction implementation. Fault injection proves backing is never released while an alias is live and captures the real R02 accounting invariant. It does not pretend to emulate the kernel.
