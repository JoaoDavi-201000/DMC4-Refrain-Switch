# THIRD-PARTY NOTICES

This file maps the principal third-party components found in the supplied
1.0.0 source tree. Component-specific license texts are preserved under
`LICENSES/` and in their original source directories.

## touchHLE

Pinned base commit:

`570af14c80ddc75f2c2f2fcd81df639bfdd17297`

- Source: `MPL-2.0`
- touchHLE executable distribution: `GPL-3.0-or-later`
- Upstream attribution: touchHLE project contributors

Existing touchHLE notices must remain intact.

## Dynarmic

Pinned revision:

`e0f6bd9d0b48ed6e536672c0c9abbe87961be861`

- Dynarmic: `0BSD`
- Copyright notice in the included license:
  `Copyright (C) 2017 merryhime <git@mary.rs>`

### Selected Dynarmic externals

| Component | License |
|---|---|
| biscuit | MIT |
| Catch | BSL-1.0 |
| fmt | MIT |
| mcl | MIT |
| Oaknut | MIT |
| robin-map | MIT |
| Xbyak | BSD-3-Clause-style |
| Zycore | MIT |
| Zydis | MIT |

The Switch patch modifies both Dynarmic and Oaknut files, so the license follows
the affected file rather than the `.patch` filename as a whole.

## SDL2

Pinned source revision recorded by the project:

`07d0f51fa292895443f563f0cbde4cb3802d87fa`

The public vendor/SDL tree at that revision is SDL2 2.26.4. The actual Switch
archive is compiled from patched SDL2 2.28.5, whose exact source snapshot is
third-party-source/SDL2-2.28.5-switch-source.tar.gz. It is included separately
to preserve upstream provenance and provide the actual corresponding source.

Primary SDL2 license: **Zlib**.

The source tree also contains nested third-party materials under separate terms,
including:

- HIDAPI, which offers upstream alternative licensing choices including a
  BSD-style license, original HIDAPI terms, or GPLv3;
- `src/video/yuv2rgb/` under BSD-3-Clause terms;
- Xcode/iOS demo bitmap-font material under its bundled CPL-1.0 notice.

Those nested notices must remain with the redistributed source.

## OpenAL Soft

Pinned revision:

`23c8a35505fe6ab7a5c87754911a133b23ac75cf`

Build source version: OpenAL Soft 1.21.1.

Core source files expressly state **GNU Library GPL version 2 or any later
version** (`LGPL-2.0-or-later`).

Some utilities in the OpenAL source tree carry separate
`GPL-2.0-or-later` notices.

The project carries a Switch-specific source patch; upstream notices and the
applicable copyleft requirements remain in force.

## libnx

Project build metadata records libnx `4.12.0-1`.

License: **ISC**.

The source is supplied externally by devkitPro rather than vendored in this
archive; the project already carries a copy of the libnx ISC notice.

## Sphaira / nx-hbloader forwarder components

Pinned Sphaira commit:

`72a94b905816de24817594109fb012a8f7107d8c`

### Loader

The `hbl` loader carries the specific nx-hbloader **ISC** license.

`source/main.c` is a modified loader file and `source/trampoline.s` matches the
pinned upstream file. Preserve the nx-hbloader copyright and ISC notice.

### Packer/reference source

Sphaira's repository is licensed under GPL v3. The pinned source does not
contain an explicit "or later" grant for the Sphaira GPL-covered files that
were inspected, so the Sphaira-derived packer/reference component is mapped
conservatively as **GPL-3.0-only**.

Exact upstream copies preserved in the supplied tree:

- `forwarder-nsp/upstream/nro.cpp`
- `forwarder-nsp/upstream/owo.cpp`
- `forwarder-nsp/upstream/nca.hpp`

`forwarder-nsp/build_nsp.py` declares that its format routines were adapted
from Sphaira `owo.cpp` and should therefore be `GPL-3.0-only` absent a separate
later-version grant.

## switch-corosensei

`corosensei` 0.3.2 local Switch/Horizon fork.

License expression: **MIT OR Apache-2.0**.

The local modifications do not replace the upstream license.

## switch-libc

`libc` 0.2.189 local Switch/Horizon fork.

License expression: **MIT OR Apache-2.0**.

The local modifications do not replace the upstream license.

## PVRTDecompress

MIT license, copyright notice belonging to Imagination Technologies as
preserved in the upstream license file.

## stb

The included stb source retains its upstream permissive licensing choices
described in its bundled license file.

## touchHLE support dylibs

Preserve the bundled `touchHLE_dylibs/README.md` and all `COPYING.*` files.
The directory contains support libraries such as libgcc, libstdc++, zlib,
SQLite, and libxml2, each under its own upstream terms and exceptions.

## touchHLE fonts

Preserve:

- Liberation font license: SIL Open Font License 1.1
- Noto font license: SIL Open Font License 1.1
- the bundled font README

## Rust runtime dependencies

The inspected 1.0.0 NRO contained a generated dependency-license inventory.
The normalized inventory is delivered separately in
`provenance/RUST_RUNTIME_DEPENDENCIES.csv` (88 entries in the audited binary
inventory). The full Cargo.switch.lock closure contains131 registry crates;
all131 exact checksum-verified source archives and their bundled license
files are included under third-party-source/Rust and LICENSES/Rust. Build-only
crates in that closure are not asserted to be linked into the final executable.

Notable expressions include MIT, Apache-2.0, 0BSD, Zlib, Unlicense,
BSD-3-Clause, Unicode-DFS-2016, and MPL-2.0.

## External linked SDK/portlib components

The exact build uses externally installed static libraries whose hashes are
recorded in `runtime-nro/SOURCE_REVISION.json`, including Mesa-related
EGL/GLES/glapi/nouveau components, libnx, newlib, libstdc++, and GCC runtime
components.

Their exact source archives, pinned package recipes, patches, notices and
source/exception information have been collected for this build. See
provenance/LINKED_ARCHIVES.json, SDK_SOURCE_PATCHES.json and
CORRESPONDING_THIRD_PARTY_SOURCE.json. LICENSES/ includes full newlib/libgloss
notices, libnx ISC, Mesa package header notices, drm MIT, and GCC/libstdc++
GPLv3 with GCC Runtime Library Exception3.1. These notices are component-specific,
not a blanket license for the toolchain. GCC eligibility requirements still apply.

## Capcom content

No open-source component license grants permission to distribute Capcom game
content. `game.ipa` and extracted proprietary game content are intentionally
external to the source tree and must remain so.

The current Switch icon is separately flagged for replacement because no
permission for the recognizable Devil May Cry artwork was supplied.

## Retained icon — explicit user decision

The supplied audit recommends replacing the current DMC4-derived icon.
The user explicitly elected to preserve it unchanged.
**ICON_RIGHTS_STATUS = UNRESOLVED / USER_ACCEPTED_RISK**
**WARN_ICON_RIGHTS_UNRESOLVED**
The artwork remains Capcom/respective-owner material; no software license
licenses it, and this task established no permission to redistribute it.
This exception does not allow inclusion of game.ipa or extracted game data.

## Completed exact-build inventory

The final archive includes131 registry crates plus the2 exact Git dependencies
rust-sdl2/sdl2-sys at b67f98fe6a147773b6f05d50ae775d9fe16561e7. Their grants
are MIT and MIT AND Zlib respectively; the Git source archive and its example
asset notices are retained. Every registry package has a corresponding notice
file or exact upstream declaration plus the full declared license. There is no
invented copyright assignment. See RUST_ADDITIONAL_NOTICES.json for the few
upstream packages whose published crates omitted a standalone license file.

18 archive/crt records are identified by exact linker-map paths or bundled
native-object hashes. SDL2/SDL2main native members match the final sdl2_sys rlib.
Exact Boost1.81.0 headers (BSL-1.0), GCC16.1.0 source/platform patch/buildscripts,
owned Rust library source, libnx, newlib+patch, Mesa+patches and drm source are
included. The stdlib COPYRIGHT-library.html and license texts are retained.
Build/compiler-only material is distinguished from code linked at runtime.

Permissive Rust choices and MPL2.0 secondary-license provisions are preserved.
OpenAL's version2-or-later grant permits the compatible later LGPL terms needed
with the GPLv3 binary; its full modified source and rebuild materials accompany
the NRO. No GPL2-only grant is silently treated as GPL3. GCC's exception is
component-specific and carries its own eligibility conditions. All applicable
copyright, attribution and notice requirements remain in force.

## OpenAL compatible later-version selection

For the combined GPLv3 NRO, the compatible LGPLv3 terms are selected under
OpenAL's explicit version2-or-any-later-version grant. The full LGPL3 text is
provided as LICENSES/LGPL-3.0-selected-compatible-OpenAL-terms.txt, alongside
the GPL3 text and the original LGPL2 base text. Original source notices/grants
are preserved; this selection does not erase their later-version permission.
Full modified OpenAL source and rebuild materials are supplied for relinking.
See https://www.gnu.org/licenses/gpl-faq.en.html and
https://www.gnu.org/licenses/lgpl-3.0.txt.
