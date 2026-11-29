// SPDX-License-Identifier: MPL-2.0
// Nintendo Switch port-specific source; developed under the LunarX Studios project identity.
/* MPL-2.0. Normal Horizon shutdown uses libnx's applet-manager protocol. */
unsafe extern "C" {
    static mut __nx_applet_exit_mode: u32;
    fn __libnx_exit(result_code: i32) -> !;
}

/// Force libnx's application/library-applet exit commands for an NRO too.
/// The SDK replaces the loader return callback with its own exit handler;
/// it therefore notifies the parent without reloading Sphaira. Runtime locals
/// must already be dropped. A panic still uses its existing emergency path.
pub fn normal_exit() -> ! {
    unsafe {
        __nx_applet_exit_mode = 1;
        __libnx_exit(0)
    }
}
