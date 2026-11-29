# Platform limitations

Candidate003 has not been run on a physical Nintendo Switch. No playable-game or first-frame claim is made. Kernel code-memory mapping and table resources,4GiB virtual address availability, JIT, SDL/GLES/FBOs, audio, input, saves, performance and gameplay remain hardware gates.

Host fault injection validates production transaction ownership and the real memory-accounting invariant. It does not emulate Horizon. One-page preflight may succeed while a later page allocation reaches a resource limit; failure is logged/returned and backing is never freed while mapped. The backing index costs8MiB plus128KiB bitmap; mapped pages also consume malloc allocator overhead.

Ordinary process termination replaces automatic launcher reload. The user must reopen the homebrew menu for a later test. Only one test is requested, preserving logs and reports. The current device's expected game.ipa was missing from the DMC4 directory at evidence collection; supply a privately owned copy manually, preserving existing saves.

No IPA/assets or personal Switch files are packaged. MTP evidence collection was read-only. The standalone backend still requires its actual physical-memory resources and will be rejected if absent.
