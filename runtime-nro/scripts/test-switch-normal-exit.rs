// SPDX-License-Identifier: MPL-2.0
// Nintendo Switch port-specific source; developed under the LunarX Studios project identity.
// MPL-2.0. Exercise the exact production shutdown helper with SDK call stubs.
#[path="../src/switch_exit100.rs"] mod actual_exit;
#[unsafe(no_mangle)] pub static mut __nx_applet_exit_mode:u32=0;
#[unsafe(no_mangle)] pub extern "C" fn __libnx_exit(result:i32)->! {
    if result!=0 || unsafe{__nx_applet_exit_mode}!=1 {
        eprintln!("FAIL: normal exit must force SDK mode1 before result0 cleanup");
        std::process::exit(2)
    }
    println!("PASS: actual normal-exit helper forces SDK commands before __libnx_exit(0)");
    std::process::exit(0)
}
fn main(){
    unsafe{__nx_applet_exit_mode=std::env::args().nth(1).unwrap().parse().unwrap()};
    actual_exit::normal_exit()
}
