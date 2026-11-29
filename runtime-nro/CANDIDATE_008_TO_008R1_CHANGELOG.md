# 008→008R1 boot recovery

Evidence: installed008 matches SHA256281c2a7781aed0cf54a6026c00f0ba91728b27814185322b20eabe926dd621de. Two runs18/19 end after R80_GUEST_STARTED; R90_FIRST_FRAME missing. Two matching Atmosphère DataAbort reports put PC/LR in anonymous generated JIT code +0x22fc. X27 equals ExceptionInfo.Address and is4 modulo8 in both reports.

Root cause classification: ROOT_CAUSE_STRONGLY_SUPPORTED. The old AArch64 EmitA32CheckMemoryAbort performed LDAR Xscratch0 from the4-byte HaltReason atomic. The sparse per-access fallback invokes this helper, while the callback-only load/store path does not. Exact faulting generated instructions and ESR were not preserved. Static backtrace returns symbolicate to DynarmicWrapper::run_or_step and Rust Cpu::run_or_step; they are not the JIT instruction itself.

Changes:

- Correct LDAR halt load width to Wscratch0.
- Default production CPU uses Cpu::new(None), matching007 callback behavior; no direct sparse table allocation/publication in Horizon memory unless developer gate is enabled.
- Shared C++ header defines six gates; build.rs generates equivalent Rust constants and one effective startup line.
- Independent compile/cache telemetry, ChangeFrame, HUD, menu and performance gates. Sparse OFF, other gates ON. Hardware failure preceded those UI hooks; compile telemetry does not dereference halt/guest structures and has no dynamic initialization/TLS.
- Fixed first CPU/run/compile milestones and PREHW-008R1/startup-008r1 identity.
- Fixed a separate deterministic startup-audit overflow: invalid pApp=0xfffffff0 could overflow scene offsets before bounded reads. app_address now rejects values outside word()'s guest-data range. Synthetic negative fixture reproduced the old panic; no evidence this was the physical008 crash.
- Test conservative CPU construction, null table rejection, callback MemoryError, LDREX/STREX, callback/sparse ARMv7 smoke with stack mapping/invalidation/removal/exceptions, optional guest hooks disabled leaving original bytes unchanged, and gate defaults.
- Fresh optimized Cortex-A57 native core and fresh Switch target output. External debug ELF retained. SourceZIP exact-byte/CRC verification.

Preserved: known007 input bridge, touch coexistence/reconnect cleanup,008 menu/A/B/+ semantics, gameplay-only control HUD suppression, timer deadline correction, existing graphics/audio/clock/protection/TLS/filesystem contracts. No performance experiment or physical boot claim.

Private analysis/evidence remain under Work/phase13_candidate008r1. No IPA/assets/SD/logs/crash reports are packaged. Baselines007 and failed008 remain untouched in their original history/source trees.
