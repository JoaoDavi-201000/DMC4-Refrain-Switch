<div align="center">

<img src="assets/dmc4-refrain-logo.png" alt="Devil May Cry 4 Refrain - Nintendo Switch Port artwork" width="240" />

# Devil May Cry 4 Refrain

### NINTENDO SWITCH · UNOFFICIAL PORT

[![Animated project introduction](https://readme-typing-svg.demolab.com/?font=Cinzel&weight=700&size=25&duration=3200&pause=1000&color=D64A55&center=true&vCenter=true&width=700&height=65&lines=From+iOS+to+Nintendo+Switch%3BA+dedicated+touchHLE+runtime%3BBuilt+for+the+homebrew+community)](https://github.com/DenverCoder1/readme-typing-svg)

**Developed by JJ(João)**

[![Download release](https://img.shields.io/badge/DOWNLOAD-RELEASES-B91C2D?style=for-the-badge&logo=github&logoColor=white)](../../releases)
[![Installation](https://img.shields.io/badge/INSTALLATION-GUIDE-343A46?style=for-the-badge)](#installation)
[![Build guide](https://img.shields.io/badge/BUILD-FROM_SOURCE-343A46?style=for-the-badge)](#building-from-source)

![Version 1.0.0](https://img.shields.io/badge/version-1.0.0-B91C2D?style=flat-square)
![Platform Nintendo Switch](https://img.shields.io/badge/platform-Nintendo_Switch-E60012?style=flat-square)
![Runtime touchHLE](https://img.shields.io/badge/runtime-touchHLE-4C566A?style=flat-square)
![Rust](https://img.shields.io/badge/language-Rust-B7410E?style=flat-square&logo=rust&logoColor=white)
![Hardware validation](https://img.shields.io/badge/hardware-developer_validated-238636?style=flat-square)
![Game not included](https://img.shields.io/badge/game_data-not_included-4C566A?style=flat-square)

*An iOS-to-Horizon compatibility port built around the original mobile game, adapted for console controls.*

[Overview](#about) · [Features](#features) · [Gameplay modes](#gameplay-modes) · [Installation](#installation) · [Controls](#controls) · [Architecture](#architecture) · [Credits](#credits-and-licensing)

</div>

---

## About

This project brings the iOS edition of *Devil May Cry 4 Refrain* (version **1.05.01**) to the Nintendo Switch homebrew environment through a customized [touchHLE](https://github.com/touchHLE/touchHLE)-based runtime.

The port combines high-level iOS API emulation, ARMv7 guest execution through Dynarmic, a Switch-specific AArch64 host runtime, and game-specific input and interface adaptations. It is designed to make the original mobile game playable using console controls while preserving its original gameplay and save behavior.

This is not a native recompilation of Capcom's game source, a port of the PC/console edition of Devil May Cry 4, or a general-purpose iOS emulator release. The original game executable and data are supplied separately by the user.

> [!IMPORTANT]
> **The game is not included.** Obtain and supply your own lawfully acquired, compatible copy of the original iOS application as `game.ipa`. Do not upload or share the IPA, extracted game content, keys, saves or private logs in this repository or its Releases.

## Features

- Dedicated Nintendo Switch homebrew runtime (`.nro`) and optional HOME Menu forwarder (`.nsp`).
- Physical controller support for movement, combat and menu navigation, including Nero and Dante's original special-control behavior.
- Controller-driven cursor for original touch-oriented interfaces, with touchscreen support retained in guest menus.
- Context-aware input handling for menus, dialogues, tutorials, pause and Game Over screens.
- Mobile combat HUD suppression when using a controller, with the original touch fallback preserved.
- Per-user save handling and selected-user support through the forwarder.
- Launch-local gameplay speed selection and persistent diagnostic log output.

## Gameplay modes

| Feature | Behavior |
| --- | --- |
| Gameplay speed selector | Choose **13 Hz — Original** or **26 Hz — Fast** at every launch. The default is 13 Hz; the choice is not saved. |
| Title menu protection | B is consumed only at the root title menu, without removing Back/Cancel from submenus. |
| Initial autosave dialogue | A clicks the current cursor position; B follows the original No/Back action. Input is guarded during transitions. |
| Input handoff | Guest execution starts after controls return to neutral, reducing unintended input across screens. |

The 13/26 Hz setting refers to the mission update interval (approximately 76/38 ms), **not rendering FPS**, global guest clocks or audio speed. The selector does not alter menu timers.

---

## Downloads

<div align="center">

[![Get the latest port release](https://img.shields.io/badge/GET_THE_PORT-GitHub_Releases-B91C2D?style=for-the-badge&logo=github&logoColor=white)](../../releases)

</div>

Use the **Assets** section of the appropriate version in [GitHub Releases](../../releases) to obtain the distributed port files: the NRO runtime, the optional NSP forwarder and any accompanying documentation or archives. The repository itself contains the corresponding source code.

| File | Purpose |
| --- | --- |
| `Devil_May_Cry_4_Refrain.nro` | Required runtime |
| `Devil May Cry 4 Refrain [0522F0E08930C000][v0][Base].nsp` | Optional HOME Menu forwarder |
| `game.ipa` | Original iOS game — **not provided** |

The runtime and forwarder may be inside a release ZIP. Extract the ZIP before copying the files to the SD card.

## Installation

### 1. Requirements

- A Nintendo Switch with an existing homebrew-capable environment and application-mode access.
- An SD card and the port runtime package from the project's Releases.
- Your own lawfully acquired, runtime-compatible copy of *Devil May Cry 4 Refrain* for iOS, version **1.05.01**. Other versions are not supported by the game-specific compatibility checks.

### 2. Prepare the SD card

1. Back up your saves and any previous installation.
2. Open [Releases](../../releases), select the intended port version and download the runtime package from its Assets section.
3. Extract the package on your computer. Copy the **contents** of the `SD Card` directory to the root of your Switch SD card, not the enclosing directory. The optional NSP is at the root of the ZIP.
4. Ensure that `Devil_May_Cry_4_Refrain.nro` is located in `/switch/dmc4-refrain/`.
5. Place your own lawfully acquired, compatible iOS copy (version **1.05.01**) in the same directory with the exact filename `game.ipa`.

Your SD card should contain the following:

```text
SD card root (sdmc:/)
└── switch/
    └── dmc4-refrain/
        ├── Devil_May_Cry_4_Refrain.nro   # from GitHub Releases
        └── game.ipa                    # supplied privately by you
```

> [!IMPORTANT]
> Do not rename the NRO or change its directory if you use the forwarder. The forwarder targets this exact path. The game is never part of the public download.

### 3. Launch the game

**Option A — Homebrew application mode**

Open the homebrew menu in application mode (title override) and launch `Devil_May_Cry_4_Refrain.nro`.

**Option B — HOME Menu forwarder (optional)**

In an existing compatible homebrew environment, install the port's supplied NSP using your usual supported installation method. This creates a HOME Menu launcher for the NRO at the path shown above. The forwarder contains neither the NRO nor the original game. Launch from HOME and select the user account when prompted.

<details>
<summary><strong>Forwarder technical information</strong></summary>

- Title ID: `0522F0E08930C000`
- Display version: `1.0.0`
- Content version: `0` (the `[v0][Base]` filename is intentional)
- Target: `sdmc:/switch/dmc4-refrain/Devil_May_Cry_4_Refrain.nro`

</details>

### 4. Select gameplay speed

At each launch, choose **13 Hz — Original** or **26 Hz — Fast**. Move the cursor with the D-pad or left stick, press A on the desired option, then release the controls and return the sticks to neutral. The choice is not saved between launches. These values are gameplay update rates, not a rendering FPS guarantee.

### 5. Updating an existing installation

Back up the current installation and per-user saves, then replace the port runtime with the intended release. If using the optional forwarder, install the matching version. Preserve your own `game.ipa`, saves, configuration and global homebrew menu settings. Do not overwrite Atmosphère or other system files.

### Troubleshooting

| Problem | What to check |
| --- | --- |
| Game does not start / `R03_IPA_MISSING` | Ensure `game.ipa` exists at the exact path above. |
| Unsupported IPA / `R04_IPA_UNSUPPORTED` | Confirm the original iOS edition is version 1.05.01 and compatible with the runtime. |
| Forwarder does not open the runtime | Confirm the original NRO name and canonical SD card path. |
| Game-specific controls do not activate | Check the diagnostic log for `INPUT_BRIDGE_REJECTED`; the game-specific bridge requires the supported executable identity. |
| Other launch or gameplay problems | Inspect `sdmc:/switch/dmc4-refrain/logs/latest.log` and report a sanitized excerpt with reproduction steps. |

See the [Brazilian Portuguese installation and validation guide](README_INSTALL_PT-BR.md) for the full physical test checklist.

---

## Controls

| Nintendo Switch input | Gameplay action |
| --- | --- |
| Left stick / directional controls | Movement (according to the game's input context) |
| B / ZR | Jump |
| Y / ZL | Gun |
| X | Sword |
| A | Original fourth action / character style attack |
| L or R | Nero's accelerator control or Dante's style cycle |
| PLUS | Pause / options in supported contexts |

In menus, use the D-pad or left analog stick to move the cursor, A to click, and B for Back/Cancel where supported. At the root title menu, B is intentionally ignored. L and R are aliases for a single original special control, not separate actions. The startup speed selector is controller-only; original guest interfaces retain touch support.

## Architecture

```mermaid
flowchart TD
    F[Optional HOME Menu forwarder] --> N[Switch AArch64 NRO]
    H[Homebrew application mode] --> N
    I[User-supplied iOS game.ipa] --> E[touchHLE compatibility runtime]
    N --> E
    E --> D[Dynarmic ARMv7 guest execution]
    E --> A[iOS API and game-specific bridges]
    A --> S[Switch input, graphics, audio and filesystem]
```

The Switch runtime uses Rust, native C/C++ dependencies, Dynarmic, SDL2, OpenGL ES and OpenAL Soft. The forwarder and packaging tools are maintained separately from the runtime.

## Repository layout

```text
runtime-nro/          touchHLE-based runtime, Switch adaptations and tests
forwarder-nsp/        Forwarder loader, packaging and verification tools
third-party-source/  Pinned corresponding dependency sources and archives
provenance/          Build provenance and dependency inventories
LICENSES/            Component-specific license texts and notices
scripts/             Release and compliance utilities
```

## Building from source

See [BUILD_README.md](BUILD_README.md) for the detailed build procedure, environment variables, patched native libraries and isolated toolchain setup.

The pinned build environment uses Linux/WSL, Rust 1.101.0-nightly (`d080e7dff`, 2026-09-27), devkitA64 r30 / GCC 16.1.0, libnx 4.12.0 and switch-tools 1.13.1. The Switch native libraries use the pinned SDL2 2.28.5 and OpenAL Soft 1.21.1 sources; the separately retained SDL2 vendor baseline is not the compiled Switch SDL source.

Keep exact dependency sources and notices available with binary distributions. Game-specific host tests require a privately supplied compatible IPA; never commit that input. The current NRO was compiled and checked offline; the developer also validated version 1.0.0 and the forwarder on a physical Switch. Rebuild and regression checks apply to future code changes.

## Release status and known limits

| Item | Status |
| --- | --- |
| Port version | 1.0.0 |
| Target game | iOS 1.05.01 |
| Physical operation of the port | Tested and validated by the developer on real Nintendo Switch hardware (2026-12-02) |
| Current NRO | Built, offline-verified and validated by the developer |
| HOME Menu forwarder | Functional according to developer validation; included in the installation ZIP |
| Other game versions and platforms | Not certified |

The validation of this release is complete according to the developer. No universal compatibility, full-game completion, rendering FPS or performance guarantee is claimed. See [RELEASE_BUILD.json](RELEASE_BUILD.json) and the [installation guide](README_INSTALL_PT-BR.md) for release identity and the physical test checklist.

### Reporting problems

When opening an issue, include the port version, console model, launch method, selected gameplay speed, steps to reproduce and expected versus actual behavior. Relevant sanitized excerpts from `sdmc:/switch/dmc4-refrain/logs/latest.log` may help. Never attach game files, keys, account information or private saves.

## Documentation

| Document | Contents |
| --- | --- |
| [BUILD_README.md](BUILD_README.md) | Exact build environment and instructions |
| [MANUAL.md](MANUAL.md) | Architecture and full reconstruction guide (Portuguese) |
| [README_INSTALL_PT-BR.md](README_INSTALL_PT-BR.md) | Installation, controls and physical test checklist in Brazilian Portuguese |
| [PATCHES.md](PATCHES.md) | Native patches and source provenance |
| [RELEASE_BUILD.json](RELEASE_BUILD.json) | Recorded build identity and artifact hashes |
| [PORT_NOTICE.md](PORT_NOTICE.md) | Attribution and intellectual-property notices |
| [THIRD_PARTY_NOTICES.md](THIRD_PARTY_NOTICES.md) | Third-party components and obligations |
| [LICENSE.md](LICENSE.md) | Component-based licensing |

---

## Credits and licensing

**Port developer:** JJ(João)

This project builds on the work of the [touchHLE](https://github.com/touchHLE/touchHLE) contributors, Dynarmic and Oaknut contributors, SDL and OpenAL Soft developers, the devkitPro/libnx community, and Sphaira/nx-hbloader contributors. See the third-party notices for component-specific credits.

This is a **multi-license repository**, not a single-license project. The touchHLE-derived runtime source is covered by MPL-2.0, touchHLE-based binaries by GPL-3.0-or-later, Sphaira-derived packer code by GPL-3.0-only, nx-hbloader-derived loader code by ISC, and Dynarmic by 0BSD. Other components retain their applicable licenses and exceptions. Refer to [LICENSE.md](LICENSE.md), [PORT_NOTICE.md](PORT_NOTICE.md), [THIRD_PARTY_NOTICES.md](THIRD_PARTY_NOTICES.md) and the [LICENSES directory](LICENSES/) for the authoritative component-level terms.

Contributions and forks are welcome subject to applicable component licenses. Preserve upstream notices and distinguish modified versions from this project’s official port releases.

The retained game-derived artwork and icon have unresolved redistribution rights. **WARN_ICON_RIGHTS_UNRESOLVED**. No software license grants permission to redistribute that artwork; public packages should use original or appropriately authorized replacement artwork, and corresponding source/build metadata should be updated accordingly.

*Devil May Cry*, *Devil May Cry 4 Refrain*, the original game, characters, assets and related trademarks belong to CAPCOM CO., LTD. and/or their respective rights holders. Nintendo Switch and related marks belong to their respective owners. This unofficial interoperability project is not affiliated with, sponsored by, approved by or endorsed by Capcom or Nintendo. No rights to the original game or its assets are granted by this repository.

---

<div align="center">

**Devil May Cry 4 Refrain — Nintendo Switch Port**

**JJ(João)**

[Download](../../releases) · [Installation](#installation) · [Back to top](#devil-may-cry-4-refrain)

<sub>Unofficial fan-made interoperability project. Original game content is not included.</sub>

</div>
