# Third-party components in the Switch candidate

The source tree retains the upstream touchHLE MPL-2.0 `LICENSE` and notices in
its vendored submodules and runtime support directories. The NRO embeds
touchHLE's guest support libraries and fonts with their bundled license files.

The native Switch link also uses:

| Component | Build version/source | Notice |
|---|---|---|
| SDL2 | 2.28.5, patched Switch source from Phase 1 | `SDL2-2.28.5-LICENSE.txt`; exact source patch in `../patches/` |
| OpenAL Soft | 1.21.1, Switch build from Phase 1 | `OpenAL-Soft-1.21.1-COPYING.txt` |
| libnx | 4.12.0-1 installed devkitPro package | `libnx-LICENSE.md` ([upstream](https://github.com/switchbrew/libnx/blob/master/LICENSE.md)) |
| Mesa Switch EGL/GLES1 | Installed devkitPro Switch portlib, 20.1 series | [Mesa licensing](https://docs.mesa3d.org/license.html); package components retain their own notices |
| devkitA64/newlib/libstdc++ | r30-1 / GCC 16.1.0 installed devkitPro toolchain | Toolchain runtime licenses supplied by the toolchain distribution |
| Rust standard library source overrides | Nightly `d080e7dff` (2026-09-27) | `Rust-LICENSE-MIT` and `Rust-LICENSE-APACHE` |

The exact installed static-library SHA-256 values used for this build are
recorded in the Phase 3 build manifest. Proprietary game code/assets are not
part of this source tree or NRO.
