# Compatibility validation plan and executed evidence

- Production C++ selection/transaction regression: observed R02 tuple, missing hints/handle/heap resources, invalid totals, allocation failure, map failure, permission failure, query failure, rollback failure and decommit failure.
- Full inherited Rust library suite after final code: memory boundaries and1,000,000operations, private IPA identity/malformed paths, CPU ARM/Thumb/self-modifying code, TLS, SDL error and bounded log retention.
- AArch64 wrapper/standard-library/game runtime compile/link; ELF64 PIE with no DT_NEEDED; zero read-only relocations; direct TLS instruction gate; NRO/RomFS structural and exact payload checks.
- Immutable original sources and entire unchanged Dynarmic/support/decoder payload comparison;12external native archive hashes and host Dynarmic provenance.
- ZIP CRC/per-file payload digests, source revision and delivered binary checksum correlation.

These are regression test categories, not an assertion that every historical fixture was rerun. The current 1.0.0 NRO was built and checked offline; the developer confirmed the game and NSP function on real Switch hardware. See ../RELEASE_BUILD.json for artifact hashes and validation provenance.
