# Candidate004 →005

005 corrects the captured native PNG decoder TLS fault and keeps the actual runtime path.

| File/function | Evidence / previous behavior |005 change | Risk / validation |
|---|---|---|---|
| src/image/stb_image_wrapper/lib.c and build.rs | Exact004 ELF PC0x66f100 doubles thread pointer while reading CgBI TLS flag | Switch-only STBI_NO_THREAD_LOCALS; original decoder serialized with pthread mutex; failure reason copied while locked; success pixels retain stbi ownership | Shared state protected for concurrent callers; normalPNG/CgBI, malformed/recovery,4-thread and private icon/splash host probes; AArch64 object has no TLS references |
| src/image/stb_image_wrapper/lib.rs and src/image.rs | Caller was stbi_load_from_memory at image.rs57 | Narrow target FFI decode API, bounded copied error buffer; host platforms keep original APIs/TLS | Pointer/size types remain C int/uchar/size_t; ownership unchanged, each Image Drop frees once; native/host builds |
| src/log.rs | Old native message adapter allocated a Vec | Fixed2049-byte stack buffer; switch_step persists both SDK/Rust logs | No heap allocation in static native adapter; preserves cap/NUL behavior and old retention; native log regression/host suite |
| src/environment.rs, src/bundle.rs, src/window.rs | Gap after device-family print hid image load/decode/window call | Static BEGIN/RETURN/OK around actual sequence; no operation removed/reordered; first two image decodes only | Additional bounded file sync overhead during startup; source preservation review, host suite, cross build |
| scripts/verify-switch-tls.py |004 allowed stb TLS owners as long as helper/TPIDR check passed | Reject all stb TLS storage while retaining legitimate SDK TLS | Negative exact004 gate and positive exact005 ELF gate |
| src/bin.rs, src/log.rs, src/switch_early_log.c, scripts/test-switch-early-log.c | Human004/startup004 identity | Human005/startup005 identity | Verify NRO/native log strings and early logger tests |
| scripts/build-switch-wsl.sh, scripts/test-host-wsl.sh |004 default output/log/package paths |005 build paths/NACP version/test log paths | Isolated005 toolchain and target;004/toolchains preserved |
| scripts/test-switch-image-decoder.c | No reproduction of native TLS-free CgBI path/concurrency | Original synthetic1x1 PNG/CgBI and4-thread regression; no Capcom bytes | Correct rounded unpremultiply formula, bounded owned error strings, bad input then recovery, C ownership/free |
| README_TESTE_005_PT-BR.md, SOURCE_REVISION.json, CANDIDATE_004_TO_005_FILE_MANIFEST.json | Historical004 manifest remains in original tree | Matching005 documentation/provenance | Payload hash, source ZIP CRC and every source file compared |

No semantic changes to guest memory, JIT, Dynarmic, Mach-O, ObjC/HLE, SDL/GLES/audio/input or save formats. Diagnostics wrap their original flow. Canonical IPA lookup unchanged. Original vendored stb header remains byte-identical. No IPA/assets/MTP logs in the output package. No diagnostic-only stop after IPA validation.

R90_FIRST_FRAME in inherited code denotes a runtime display swap; it must not be represented as a visible DMC4 guest frame without matching physical observation. Physical005 validation is pending.

The preservation audit rejected an unrelated debug-string encoding change introduced by the breadcrumb editing tool. The three instrumented files were restored from exact004 and the tool was corrected to read UTF-8 explicitly. The runtime was rebuilt and all41 host tests passed again after restoration; rejected source snapshots remain outside the release ZIP.
