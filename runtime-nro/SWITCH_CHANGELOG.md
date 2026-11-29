# Switch port change log

## Candidate 002 crash recovery

The user's two Candidate001 launches crashed before main. Exact ELF mapping
confirmed native Rust TLS reads from TPIDR_EL0=0. Candidate002 disables native
TLS and uses pthread/newlib OS-key TLS; adds an ELF regression gate, bounded
per-run durable logs, application-mode and resource checks, alias-region guest
mapping, permission-only JIT preflight, checked cache/alias lifecycle and
fallible SDL/GL startup. See `CANDIDATE_001_TO_002_CHANGELOG.md` and
`README_TESTE_002_PT-BR.md` for evidence, tests and remaining limits.

CFW boot recovery must precede another hardware test. Neither successful game
execution nor recovery of the physical console is claimed.

## Candidate 001 development

- Isolated the touchHLE `570af14c80ddc75f2c2f2fcd81df639bfdd17297` baseline from the original checkout and game IPA.
- Added a custom AArch64 Horizon Rust target and a project-local build script. The upstream freestanding target's linker script conflicted with libnx, so the custom target delegates final ELF layout to `switch.specs`/`switch.ld`.
- Added project-local Rust standard-library overrides needed for the nightly/newlib target. The installed toolchain source stays unchanged.
- Added SD startup, RomFS resources, CSRNG, persistent milestone log, IPA identity checks, and a visible early-error screen.
- Added archive path and size validation. The verified IPA contains one `CodeResources` symbolic link, accepted only with its exact internal target.
- Added 4 KiB on-demand physical guest pages under a 4 GiB virtual reservation, plus Dynarmic callback access and host-side boundary/stress tests.
- Adapted Dynarmic's AArch64 code-memory path to libnx writable/executable aliases and an early rewrite/execute preflight.
- Added a Switch coroutine stack implementation, SDL2/OpenAL static integration, GLES1 milestone reporting, and SDL multi-touch/controller event preservation.
- Added target-specific fullscreen/landscape default options to the NRO's RomFS while leaving the desktop default options untouched.

See the Phase 3 report and the private historical build records (not distributed) for exact build results and unresolved hardware gates. This file does not assert that the NRO ran on a physical Switch.
