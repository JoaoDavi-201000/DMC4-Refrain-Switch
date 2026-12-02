# Guest memory and process-exit compatibility

Confirmed hardware tuple `total3343908864, used3339825152, resource0, native_heap3312275456` is now handled as an already-committed loader heap. The old physical-only expectation rejected it before IPA. New mapping contract uses the provided real process handle and code-memory SVCs; it never resizes the loader heap.

Native mapping state must be ModuleCodeMutable/AliasCodeData with exact RW permissions. Aligned backing is retained until a successful unmap. Failed rollback poisons further guest accesses and retains reservation/ownership until cleanup/process termination. Standalone physical memory is preserved.

Process exit now terminates the title after runtime/error-console scope cleanup. It does not automatically reload the homebrew menu. This avoids reentering the Sphaira startup path identified by the crash; its internal source cause remains unknown.

See ../MANUAL.md for architecture and regression risks; SOURCE_REVISION.json and ../RELEASE_BUILD.json identify the current release.
