# Candidate 001 → 002: evidence-linked changes

Human build ID: **DMC4R-SW-PREHW-002**. Hardware validation remains pending.

The parent is the exact Candidate001 source ZIP, SHA-256
`e19d29dbf2b9e18afd501fd2d88a6494fbddc1cd2d61cad820ff3e99c83b9772`.
The failed NRO, source ZIP and exact ELF are preserved in the phase4 history.

| Fix | Evidence / affected function | Change | Risk and verification |
|---|---|---|---|
| Rust TLS ABI | Both crashes: PC offset 0xc55864, caller 0xc20cd4 reads TPIDR_EL0=0; `.cargo/config.toml` | Disable native LLVM TLS; std uses pthread/newlib OS-key TLS | Pre-main fix. ELF verifier rejects direct TPIDR_EL0 reads/writes and unreviewed TLS owners; SDK native TLS accessed through the validated libnx helper is retained. Exact001 must fail this verifier; 002 must pass. Host worker test exercises isolation, but cannot establish Switch pthread behavior. |
| Native decoder TLS ABI | First002 ELF gate found nine remaining TPIDR_EL0 reads, all symbolized to stb image code | `stb_image_wrapper/build.rs` adds devkitA64 `-mtp=soft` for Horizon; original decoder C/header are restored unchanged | GCC uses `__aarch64_read_tp`, whose linked instructions read TPIDRRO_EL0 and ThreadVars.tls_tp at +0x1f8. Decoder per-thread settings/API are preserved. Default/soft cross-compiled probe objects distinguish the unsafe and SDK-compatible routes; probes are not linked or executed on Switch. SDK-owned ELF TLS is initialized by libnx; the final ELF gate checks the helper and reviewed owners. |
| Guest mapping region | libnx virtmem excludes alias; Atmosphere physical-memory SVC requires alias | `lib.cpp::touchHLE_switch_reserve_guest` obtains alias bounds, scans actual free mappings, reserves checked 4 GiB **virtual** window with guards, probes one map/write/read/unmap | Still uses a contiguous guest window to preserve stable HLE slices. Inadequate VA/resources causes explicit refusal; there is no unverified segmented fallback. No 4 GiB physical allocation. Physical map/unmap requires hardware validation. |
| Heap budget and applet gate | Default libnx heap consumes nearly all process physical memory | Bounded adaptive heap, at most 512 MiB and one quarter of initial available memory; preserve loader override. Reject applet, missing physical-memory SVC hints, no system-resource pool or <128 MiB free | Emergency 2 MiB static heap only supports early error path after failed native heap setup. Early libnx service failures still precede Rust logger. Verify strong heap override symbol in ELF. |
| JIT preflight | 001 executed MOV/RET twice and invalidated RX before transition | Permission-only 4 KiB preflight after IPA identity validation; checks create, aliases, writable transition, executable transition, RX permissions, close | No native test function execution. Actual Dynarmic guest execution remains enabled. Returned failure stops startup. Hardware mapping/permission behavior pending. |
| JIT alias/cache lifecycle | Cache uses different RW/RX alias objects; legacy RX may be unmapped | Oaknut integer offset/bounds checks; clean RW; invalidate RX only while mapped; invalidate legacy RX after permission transition. Check/report jitClose | Native archive rebuilt with modified Oaknut header. Failed close leaves kernel-owned mappings for process exit; never manually free a live alias. Legacy full-cache invalidation may have a performance cost. |
| C++ exception boundary | Emission/invalidation may throw through Rust FFI | Catch Switch run and invalidate exceptions, return existing memory-error code, stop failed CPU, contain constructor unknown exception | No exception unwinds into Rust. Unsupported exclusive widths/interpreter callback halt as CPU errors on Switch; host behavior is preserved. |
| Exclusive-store mismatch | Existing wrapper aborts when 32-bit exclusive expected value differs | Return false on comparison loss, matching exclusive store failure | Retains public ABI. On Switch, unsupported exclusive widths, interpreter fallback and unknown exceptions halt as UndefinedInstruction instead of aborting across the runtime boundary. These instructions remain unsupported; host behavior is preserved. |
| Durable per-run logs | 001 `File::create(last_run.log)` truncates previous evidence | Exclusive monotonically numbered run logs, 1 MiB cap with critical reserve, 20 retained own run files, preserve last_run.log and unrelated files; critical flush+sync, nonblocking panic hook | Startup must persist initial marker before proceeding. Subsequent storage errors cannot guarantee durable output. Tests cover repeated launches, cap, retention and preserved prior evidence. |
| SDL/GL startup | Window::new unwraps setup failures; driver description dereferences null | New fallible try_new used by Environment; SDL failures propagate; explicit make-current and essential-symbol checks; fallible GL strategy; null-safe GLES driver strings | Existing new API retained for other callers. No context fallback silently substitutes a mock renderer. Late context loss still follows existing panic contract. |
| OpenAL cleanup | Opened device leaked if owned context creation failed | Close owned device on failed OpenALContext::new | Externally supplied guest devices retain existing ownership. Audio rendering hardware pending. |
| Milestone visibility | 001 P tags are coarse and no pre-main logger existed | R00/01/02/03/04/05, R10–13, R20–22, R30/31, R40/41, R50, R60, R70, R80, R90, R100, error and fatal markers | Tags describe real completed stages. Graphics occurs before guest-memory creation in this architecture; numeric tags are stage identifiers, not a claim of strictly numeric execution order. Audio is lazy and R50 may appear after guest start. R90/R100 count runtime swaps, not proof of a playable frame. |
| Resource teardown | Repeated explicit cleanup branches and unsafe reservation removal after failed unmap | Scoped CSRNG/RomFS guards, ordinary-return teardown before error console; preserve guest reservation on unmap failure | Rust panic hook logs then calls kernel ExitProcess, ending all threads; it does not attempt unsafe graphics cleanup or return to hbloader with live threads. Absent/failed logger can limit evidence. Saves are not recovered by a fatal exit. |
| Build isolation / identity | 001 must remain untouched | New build paths, isolated std toolchain, NACP test002, human ID, ELF TLS release gate and source revision manifest | Source ZIP excludes game IPA and build products; runtime support dylibs/fonts retain licenses. Final file hashes are recorded after all edits. |

## Validation evidence

See the phase4 `analysis` JSON/text reports and `logs` directory, and the final
`SOURCE_REVISION.json` for exact built state. Source audits alone are not runtime
tests. Host tests are not Switch service/JIT/graphics tests. The 002 is an actual
touchHLE ARMv7 Mach-O/HLE/Dynarmic runtime, with unchanged user-owned IPA path,
physical touch and generic cursor controls; there are no invented game-specific
button coordinates.

## Recovery prerequisite

Restore stable CFW boot and verify the SD backup **before** testing 002.
No SD repair or CFW replacement is performed by the build. No intentional write
operation by this task to D:.
