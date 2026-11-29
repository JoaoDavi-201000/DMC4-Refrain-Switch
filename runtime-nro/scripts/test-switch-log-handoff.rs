// SPDX-License-Identifier: MPL-2.0
// Nintendo Switch port-specific source; developed under the LunarX Studios project identity.
// MPL-2.0. Compile actual Horizon logger branch against a host exclusive-writer fixture.
#[path = "../src/log.rs"] mod actual_log;
#[path = "../src/port_credit100.rs"] mod port_credit100;
mod performance {
    pub enum Bucket { Logger }
    pub fn scope(_:Bucket,_:&str) {}
    pub fn panic_context()->String { String::new() }
}
mod paths { pub fn user_data_base_path()->std::path::PathBuf { std::env::temp_dir() } }
mod hang010 { pub fn jit(_:bool) {} }
unsafe extern "C" {
    fn touchHLE_switch_early_log(message:*const core::ffi::c_char)->i32;
    fn dmc4_test_writer_opens()->i32;
    fn dmc4_test_sync_fail(enabled:i32);
}
fn main() {
    let directory=std::path::PathBuf::from(std::env::args().nth(1).unwrap());
    assert_eq!(unsafe{touchHLE_switch_early_log(c"R00_NATIVE_FIXTURE: owner remains open".as_ptr())},0);
    if std::env::args().nth(2).as_deref()==Some("failure") {
        unsafe{dmc4_test_sync_fail(1)};
        let result=actual_log::initialize_switch_log(&directory);
        assert!(result.is_err(),"Native durability error must propagate");
        assert_eq!(unsafe{dmc4_test_writer_opens()},1,"Rust must not reopen native-owned latest.log");
        println!("PASS: actual Horizon initialization propagates native fsync failure without second writer");
        return;
    }
    actual_log::initialize_switch_log(&directory).expect("Horizon handoff must reuse native writer");
    actual_log::write_line("R01_RUST_FIXTURE: native owner append");
    actual_log::session_line("HANG100: independent same-owner fixture",true);
    assert_eq!(unsafe{dmc4_test_writer_opens()},1,"Exactly one file writer for the whole session");
    let text=std::fs::read_to_string(directory.join("latest.log")).unwrap();
    for line in port_credit100::SESSION_HEADER { assert_eq!(text.lines().filter(|x|*x==line).count(),1); }
    assert!(actual_log::initialize_switch_log(&directory).is_err());
    let text_again=std::fs::read_to_string(directory.join("latest.log")).unwrap();
    for line in port_credit100::SESSION_HEADER { assert_eq!(text_again.lines().filter(|x|*x==line).count(),1); }
    for message in ["R00_NATIVE_FIXTURE","R00_START: DMC4R-SW-2.0.0","R01_RUST_FIXTURE","HANG100"]{assert!(text.contains(message),"Missing {message}");}
    println!("PASS: actual Horizon Rust/native/watchdog handoff retains startup; one writer; no reopen");
}
