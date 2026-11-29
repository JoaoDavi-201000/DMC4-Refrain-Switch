/*
 * This Source Code Form is subject to the terms of the Mozilla Public
 * License, v. 2.0. If a copy of the MPL was not distributed with this
 * file, You can obtain one at https://mozilla.org/MPL/2.0/.
 */
// Allow the crate to have a non-snake-case name (touchHLE).
// This also allows items in the crate to have non-snake-case names.
#![allow(non_snake_case)]

#[cfg(target_os = "horizon")]
fn switch_getrandom(dest: &mut [u8]) -> Result<(), getrandom::Error> {
    unsafe extern "C" {
        fn csrngGetRandomBytes(out: *mut core::ffi::c_void, size: usize) -> u32;
    }
    let result = unsafe { csrngGetRandomBytes(dest.as_mut_ptr().cast(), dest.len()) };
    if result == 0 {
        Ok(())
    } else {
        Err(getrandom::Error::UNSUPPORTED)
    }
}

#[cfg(target_os = "horizon")]
getrandom::register_custom_getrandom!(switch_getrandom);

#[cfg(not(target_os = "horizon"))]
fn main() -> Result<(), String> {
    touchHLE::main(std::env::args())
}

#[cfg(target_os = "horizon")]
fn main() {
    touchHLE::log::early_line("R00_NATIVE_START: DMC4R-SW-2.0.0; before Rust directory enumeration");
    std::panic::set_hook(Box::new(|info| {
        let message = format!("R_FATAL: {info}");
        touchHLE::log::early_line(&message);
        touchHLE::log::panic_line(&message);
        unsafe extern "C" { fn svcExitProcess() -> !; }
        unsafe { svcExitProcess() }
    }));
    let result = run_switch();
    if let Err(message) = result {
        touchHLE::log::early_line(&format!("R_ERROR: {message}"));
        touchHLE::log::write_line(&format!("R_ERROR: {message}"));
        unsafe extern "C" {
            fn consoleInit(console: *mut core::ffi::c_void) -> *mut core::ffi::c_void;
            fn consoleUpdate(console: *mut core::ffi::c_void);
            fn consoleExit(console: *mut core::ffi::c_void);
            fn svcSleepThread(nanoseconds: i64);
        }
        // Runtime locals have been dropped before this independent error console.
        let console = unsafe { consoleInit(std::ptr::null_mut()) };
        if !console.is_null() {
            eprintln!("DMC4R-SW-2.0.0\n{message}\nLogs: sdmc:/switch/dmc4-refrain/logs/latest.log");
            for _ in 0..900 { unsafe { consoleUpdate(console); svcSleepThread(16_666_667); } }
            unsafe { consoleExit(console); }
        }
    }
    touchHLE::log::write_line("R_EXIT_SDK: runtime stopped; notify applet manager without loader reload");
    touchHLE::log::early_line("R_EXIT_SDK: runtime stopped; notify applet manager without loader reload");
    // Direct kernel termination skips the SDK's normal exit notification.
    // Force SDK exit commands for the NRO and its SDK-owned return handler.
    touchHLE::switch_exit100::normal_exit()
}

#[cfg(target_os = "horizon")]
fn run_switch() -> Result<(), String> {
    use std::path::Path;
    unsafe extern "C" {
        fn csrngInitialize() -> u32;
        fn csrngExit();
        fn romfsMountSelf(name: *const core::ffi::c_char) -> u32;
        fn romfsUnmount(name: *const core::ffi::c_char) -> u32;
        fn touchHLE_switch_environment() -> u32;
    }
    const ROOT: &str = "sdmc:/switch/dmc4-refrain";
    let root = Path::new(ROOT);
    touchHLE::log::verify_switch_fs_abi()?;
    let path = touchHLE::log::initialize_switch_log(&root.join("logs"))?;
    touchHLE::log::early_line("R01_LOG_READY: Rust run log persisted; filesystem startup completed");
    touchHLE::log::write_line("R00_START: DMC4R-SW-2.0.0");
    touchHLE::log::write_line(&format!("R01_LOG_READY: {}", path.display()));
    touchHLE::log::early_line(touchHLE::hotfix008r1::FEATURE_LINE);
    touchHLE::log::write_line(touchHLE::hotfix008r1::FEATURE_LINE);
    let environment = unsafe { touchHLE_switch_environment() };
    if environment != 0 { return Err(format!("R02_ENV_REJECTED: {environment:#x}; check R02_BACKEND/memory/capabilities; full title override required")); }
    touchHLE::log::write_line("R02_ENV_READY: application mode, loader and memory resources checked");
    touchHLE::saves100::initialize();
    for directory in ["config", "data", "saves"] {
        std::fs::create_dir_all(root.join(directory)).map_err(|e| format!("Cannot create {directory}: {e}"))?;
    }
    let ipa = root.join("game.ipa");
    if !ipa.is_file() { return Err(format!("R03_IPA_MISSING: copy your own game.ipa to {}", ipa.display())); }
    touchHLE::log::write_line("R03_IPA_FOUND");
    let rc = unsafe { csrngInitialize() };
    if rc != 0 { return Err(format!("CSRNG initialization: {rc:#x}")); }
    struct Csrng;
    impl Drop for Csrng { fn drop(&mut self) { unsafe { csrngExit(); } } }
    let _csrng = Csrng;
    let rc = unsafe { romfsMountSelf(c"romfs".as_ptr()) };
    if rc != 0 { return Err(format!("RomFS mount: {rc:#x}")); }
    struct Romfs;
    impl Drop for Romfs { fn drop(&mut self) {
        let rc = unsafe { romfsUnmount(c"romfs".as_ptr()) };
        if rc != 0 { touchHLE::log::write_line(&format!("R_ERROR_ROMFS_UNMOUNT: {rc:#x}")); }
    } }
    let _romfs = Romfs;
    touchHLE::log::write_line("R05_ROMFS_READY");
    let result = touchHLE::main(["touchHLE".to_string(), ipa.to_string_lossy().into_owned()].into_iter());
    if result.is_ok() { touchHLE::log::write_line("R_END: runtime returned normally"); }
    result
}
