# Platform limitations

Release 1.0.0 was tested and validated by the developer on real Nintendo Switch hardware, including game operation and the supplied forwarder. Supported game version: iOS 1.05.01. This does not certify every hardware configuration, standalone resource mode, other platform or game version.

Host fault injection validates production transaction ownership and the real memory-accounting invariant. It does not emulate Horizon. One-page preflight may succeed while a later page allocation reaches a resource limit; failure is logged/returned and backing is never freed while mapped. The backing index costs8MiB plus128KiB bitmap; mapped pages also consume malloc allocator overhead.

Ordinary process termination returns control to the system rather than automatically reloading the launcher. Supply a privately owned game.ipa manually, preserving existing saves. For troubleshooting, preserve sanitized logs and reports.

No IPA/assets or personal Switch files are packaged. MTP evidence collection was read-only. The standalone backend still requires its actual physical-memory resources and will be rejected if absent.
