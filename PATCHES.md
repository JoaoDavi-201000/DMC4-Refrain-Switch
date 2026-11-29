# Release 2.0.0 — focused startup/menu polish

Baseline: exact final1.5.0 source archive SHA256
705de3ce9ddad284d9993d1ef8ecba53a5f360f12c589efc2e773deb7a0552dd.
Every launch asks13Hz(original76ms mission branch) or26Hz(existing38ms patch).
No persisted preference, guest clock/audio/menu timer changes. The host-only
screen uses the existing font, cursor motion and GLES arrow, then drains input
and waits for neutral controls before guest execution. Root title B is consumed
only at state7/scene4. Initial autosave state1/scene20 owns a guarded Ui
pointer; fade/transition disable it, message/draw progress no longer invalidates
its cursor epoch. A remains raw UIKit cursor click; existing B No route remains.
See README_INSTALL_2.0.0_PT-BR.md. Physical validation pending.

# Native patches and exact source provenance

Release2.0.0. Existing patch bytes/order are preserved, except the documented session-local13/26 branch choice. Patched source is an altered version of the upstream component. No patch is relabeled as blanket MPL.

## dynarmic-switch.patch

Component: Dynarmic + Oaknut. Revision/version: e0f6bd9d0b48ed6e536672c0c9abbe87961be861. License: 0BSD for Dynarmic paths; MIT for Oaknut paths.

SHA-256: `254f93d7f34583a99599e0e53de112fa94f2026ea3519da70e3a825b2254ad59`.

Affected paths:

- `externals/oaknut/include/oaknut/code_block.hpp`
- `src/dynarmic/backend/arm64/address_space.cpp`
- `src/dynarmic/backend/arm64/address_space.h`

Purpose: Switch platform mapping/cache/host integration; path-level license follows the upstream file.

## SDL2-2.28.5.patch

Component: SDL2. Revision/version: 2.28.5 exact Switch build source; retained vendor base2.26.4 is separate. License: Zlib; nested notices remain.

SHA-256: `eb2da665a014dc540ad3dfeb62b3f7c5e15ae090ebdd631fe8b78c1f272c7aa0`.

Affected paths:

- `.github/workflows/switch.yml`
- `CMakeLists.txt`
- `configure`
- `configure.ac`
- `include/SDL_config.h`
- `include/SDL_config.h.cmake`
- `include/SDL_config.h.in`
- `sdl2-config.cmake.in`
- `src/audio/SDL_audio.c`
- `src/audio/SDL_sysaudio.h`
- `src/audio/switch/SDL_switchaudio.c`
- `src/audio/switch/SDL_switchaudio.h`
- `src/cpuinfo/SDL_cpuinfo.c`
- `src/dynapi/SDL_dynapi.h`
- `src/filesystem/switch/SDL_sysfilesystem.c`
- `src/joystick/SDL_gamecontrollerdb.h`
- `src/joystick/SDL_joystick.c`
- `src/joystick/SDL_sysjoystick.h`
- `src/joystick/switch/SDL_sysjoystick.c`
- `src/power/SDL_power.c`
- `src/power/SDL_syspower.h`
- `src/power/switch/SDL_syspower.c`
- `src/thread/SDL_thread_c.h`
- `src/thread/pthread/SDL_systhread.c`
- `src/timer/switch/SDL_systimer.c`
- `src/video/SDL_sysvideo.h`
- `src/video/SDL_video.c`
- `src/video/khronos/EGL/eglplatform.h`
- `src/video/switch/SDL_switchkeyboard.c`
- `src/video/switch/SDL_switchkeyboard.h`
- `src/video/switch/SDL_switchmouse.c`
- `src/video/switch/SDL_switchmouse_c.h`
- `src/video/switch/SDL_switchopengles.c`
- `src/video/switch/SDL_switchopengles.h`
- `src/video/switch/SDL_switchswkb.c`
- `src/video/switch/SDL_switchswkb.h`
- `src/video/switch/SDL_switchtouch.c`
- `src/video/switch/SDL_switchtouch.h`
- `src/video/switch/SDL_switchvideo.c`
- `src/video/switch/SDL_switchvideo.h`
- `test/testswitch.c`

Purpose: Nintendo Switch SDL platform support; altered source plainly identified here and by retained patch.

## switch-avoid-readlink.patch

Component: OpenAL Soft. Revision/version: 1.21.1 /23c8a35505fe6ab7a5c87754911a133b23ac75cf. License: LGPL-2.0-or-later.

SHA-256: `7dcacf0ce7179276aee5c07e7b18ead1e1c23933b11506ccb74ce3513983ec9a`.

Affected paths:

- `alc/helpers.cpp`

Purpose: Switch/newlib-compatible executable-path handling in OpenAL; upstream LGPL grant and full modified source retained.

Exact compiled SDL/OpenAL source snapshots are included in third-party-source/. These include the complete upstream source plus retained project/platform changes, not only project-written code. Local source snapshots exclude generated build outputs. The mixed Dynarmic/Oaknut patch is kept intact for reproducibility; the adjacent path map is authoritative for its parts.
