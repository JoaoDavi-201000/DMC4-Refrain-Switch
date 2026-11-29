# Candidate003 →004: filesystem startup correction

## Evidence

Fresh read-only MTP confirms installed003 SHA2569f2b244d08d94992037da1c85797af90476afdb950f2dbcfd55de3c772988291. Sphaira playlog stores the exact003 launch path at2026-09-30T23:06:06Z. User observed closure only. No PREHW-003 run log or matching new Atmosphere fatal report was available; the latest historical002 report was re-copied and remained byte-identical. Current003 last marker/PC/LR/exception remain unavailable. Required game.ipa is absent at its expected SD path.

Cross-compiling actual003 libc metadata against SDK headers confirms a filesystem ABI defect: SDK ino/dev16-bit; Rust32-bit. dirent type/name offsets SDK2/3, Rust4/5. stat mode/size offsets SDK4/16, Rust8/24. SDK byte fixtures decode through003 as type117, truncated run name'n-...', mode0 and wrong IPA size123. The directory stat fixture is also misread as mode1, so the exact003 std create_dir_all EEXIST/is_dir check can reject the existing logs directory even before read_dir. The software defect is CONFIRMED; its role in this observed prelogger closure is STRONGLY_SUPPORTED, not a hardware-recorded error.

## Changes

| Files / function | Previous behavior |004 behavior / reason | Regression risk / verification |
|---|---|---|---|
| vendor/switch-libc/src/unix/newlib/mod.rs | Generic newlib dev/ino32-bit and block types32-bit selected for Switch | Shipped libc0.2.189 defines SDK16-bit dev/ino and LP64 block types only for Horizon+AArch64 | Narrow cfg leaves other architectures unchanged; exact built metadata compared against22 SDK layout facts and native byte fixtures |
| Cargo.switch.toml, Cargo.switch.lock | App libc0.2.180 from registry | Switch dependency and transitive patch use shipped SDK-compatible libc | Host Cargo.toml/lock retained; tests use original host dependency |
| scripts/patch-switch-std-libc.py, build-switch-wsl.sh | std used registry libc0.2.189 with wrong ABI | Isolated std Cargo dependency points to shipped libc; host manifest/lock restored after build | Refuse unexpected declaration; final gate reads actual std and app metadata;003 and global registry remain untouched |
| src/switch_early_log.c, build.rs | No independent logger before Rust read_dir/stat | SDK C exclusive startup-004-NNN.log, durable writes,8KiB/file and64-file cap; no existing file overwritten/deleted | Production native logger host test checks preexisting file preservation, exclusive creation, persistence, null input and byte cap; SDK static assertions and Rust ABI preflight |
| src/log.rs verify_switch_fs_abi / early_line | Rust logger initialization failures had no persisted destination | Verify SDK/app layouts before enumeration; independent native marker/error path | std layout independently build-gated; panic writer nonblocking; normal20-run logger retained |
| src/bin.rs main / run_switch | Panic hook after logger; startup errors displayed5 seconds and silently unlogged if init failed | Native marker and panic hook before Rust enumeration; R00_FS_ABI_READY/R01_LOG_READY recorded; errors displayed15 seconds, logged independently, same kernel exit | No skip or success-on-error; actual touchHLE/IPA/guest path retained; physical display and SD semantics pending |
| scripts/verify-switch-fs-abi.py | No SDK-vs-actual-Rust filesystem gate | Cross-compiled22-value layout gate plus SDK old-run and regular-IPA fixtures, negative003 mode | No Switch code execution; tests actual compiled metadata rather than a hand-written replacement libc |

Memory backend, JIT/Dynarmic logic, graphics, audio, input, HLE and game boot remain byte-preserved from003. Their physical success is not inferred from this preguest investigation.004 remains the real runtime. No proprietary IPA/assets are distributed.

Full test/build results and hashes are recorded in SOURCE_REVISION.json and the chronological Phase6 report after successful validation. Physical004 validation remains pending.
