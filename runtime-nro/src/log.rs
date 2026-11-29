/*
 * This Source Code Form is subject to the terms of the Mozilla Public
 * License, v. 2.0. If a copy of the MPL was not distributed with this
 * file, You can obtain one at https://mozilla.org/MPL/2.0/.
 */
//! Logging and terminal output macros.

use std::fs::{File, OpenOptions};
use std::io::{Write, BufWriter};
use std::time::{Instant,Duration};
use std::path::{Path, PathBuf};
use std::sync::{LazyLock, Mutex, OnceLock};
#[cfg(target_os = "horizon")]
use std::mem::size_of;

const MAX_RUN_BYTES: usize = 1024 * 1024;
const KEEP_RUNS: usize = 20;
struct RunLog { file: BufWriter<File>, bytes: usize, last_flush:Instant }
static RUN_LOG: OnceLock<Mutex<RunLog>> = OnceLock::new();
static RUN_PATH: OnceLock<PathBuf> = OnceLock::new();
static PORT_CREDIT_WRITTEN: std::sync::atomic::AtomicBool = std::sync::atomic::AtomicBool::new(false);

/// Independent SDK C diagnostics survive failure of Rust filesystem startup.
#[cfg(target_os = "horizon")]
pub fn early_line(message: &str) -> i32 {
    unsafe extern "C" { fn touchHLE_switch_early_log(message: *const core::ffi::c_char) -> i32; }
    // Fixed stack buffer: the crash breadcrumb path does not allocate.
    let mut bytes = [0u8; 2049];
    for (index, byte) in message.bytes().filter(|b| *b != 0).take(2048).enumerate() {
        bytes[index] = byte;
    }
    unsafe { touchHLE_switch_early_log(bytes.as_ptr().cast()) }
}

/// Bounded static breadcrumbs persisted by both SDK and Rust loggers.
/// Only called around initialization; native logger never waits for its guard.
pub fn switch_step(message: &str) {
    #[cfg(target_os = "horizon")]
    { early_line(message); write_line(message); }
    #[cfg(not(target_os = "horizon"))]
    { let _ = message; }
}

#[cfg(target_os = "horizon")]
pub fn verify_switch_fs_abi() -> Result<(), String> {
    const RUST: [u64;9] = [
        size_of::<libc::ino_t>() as u64, size_of::<libc::dev_t>() as u64,
        size_of::<libc::dirent>() as u64, std::mem::offset_of!(libc::dirent,d_type) as u64,
        std::mem::offset_of!(libc::dirent,d_name) as u64, size_of::<libc::stat>() as u64,
        std::mem::offset_of!(libc::stat,st_mode) as u64,
        std::mem::offset_of!(libc::stat,st_size) as u64, size_of::<libc::off_t>() as u64
    ];
    unsafe extern "C" { static DMC4_SDK_FS_ABI: [u64;9]; }
    if RUST != unsafe { DMC4_SDK_FS_ABI } {
        return Err("R00_FS_ABI_REJECTED: Rust filesystem layout does not match SDK".into());
    }
    early_line("R00_FS_ABI_READY: SDK and Rust layouts match; begin durable Rust logger");
    Ok(())
}

/// A fresh file is created exclusively. Older last_run.log is never opened.
pub fn create_run_log(directory: &Path) -> std::io::Result<(File, PathBuf)> {
    std::fs::create_dir_all(directory)?;
    let mut runs = Vec::new();
    for entry in std::fs::read_dir(directory)? {
        let entry = entry?;
        if !entry.file_type()?.is_file() { continue; }
        let name = entry.file_name();
        let Some(name) = name.to_str() else { continue };
        if name.len() != 28 { continue; }
        if let Some(id) = name.strip_prefix("run-").and_then(|s| s.strip_suffix(".log"))
            .filter(|s| s.len() == 20 && s.bytes().all(|b| b.is_ascii_digit()))
            .and_then(|s| s.parse::<u64>().ok()) {
            runs.push((id, entry.path()));
        }
    }
    runs.sort_by_key(|r| r.0);
    let id = runs.last().map_or(Some(1), |r| r.0.checked_add(1))
        .ok_or_else(|| std::io::Error::other("Run log sequence exhausted"))?;
    let path = directory.join(format!("run-{id:020}.log"));
    let file = OpenOptions::new().write(true).create_new(true).open(&path)?;
    // Host fixtures retain 20 run files; Horizon preserves all existing device logs.
    let retire = runs.len().saturating_sub(KEEP_RUNS - 1);
    #[cfg(not(target_os="horizon"))]
    for (_, old) in runs.into_iter().take(retire) { let _ = std::fs::remove_file(old); }
    #[cfg(target_os="horizon")]
    let _ = retire; // This build preserves existing device logs.
    Ok((file, path))
}

pub fn initialize_switch_log(directory: &Path) -> Result<PathBuf, String> {
    let path=directory.join("latest.log");
    #[cfg(target_os="horizon")]
    {
        // Native startup owns this file for the whole session. Horizon can
        // reject a second writable handle even though the first writer works.
        // Do not create an unused Rust BufWriter on the same SD file.
        let result=session_line_checked("R00_START: DMC4R-SW-2.0.0 durable logger initialization",true);
        if result!=0 {return Err(format!("Cannot persist native startup log: SDK errno={result}"));}
        let result=session_line_checked("R01_LOG_NATIVE_HANDOFF: one native writer; Rust append ready",true);
        if result!=0 {return Err(format!("Cannot persist native log handoff: SDK errno={result}"));}
        RUN_PATH.set(path.clone()).map_err(|_| "Run log already initialized")?;
        crate::port_credit100::emit_once(&PORT_CREDIT_WRITTEN, |line| session_line(line, true));
        Ok(path)
    }
    #[cfg(not(target_os="horizon"))]
    {
    let mut file=OpenOptions::new().append(true).open(&path).map_err(|e|format!("Cannot append latest.log: {e}"))?;
    let initial=file.metadata().map_err(|e|e.to_string())?.len() as usize;
    let header = b"R00_START: DMC4R-SW-2.0.0 durable logger initialization\n";
    file.write_all(header).and_then(|_| file.flush()).and_then(|_| file.sync_data())
        .map_err(|e| format!("Cannot persist startup log: {e}"))?;
    RUN_LOG.set(Mutex::new(RunLog { file:BufWriter::with_capacity(8192,file), bytes: initial+header.len(),last_flush:Instant::now() })).map_err(|_| "Run log already initialized")?;
    let _ = RUN_PATH.set(path.clone());
    crate::port_credit100::emit_once(&PORT_CREDIT_WRITTEN, |line| {
        if let Some(log)=RUN_LOG.get() { append_bounded(&mut log.lock().unwrap(), line); }
    });
    Ok(path)
    }
}

fn append_bounded(log: &mut RunLog, message: &str) {
    // Reserve the final 16 KiB for milestones / panic after verbose output fills.
    let critical = (message.starts_with("PERF:") || message.starts_with("PERF_DETAIL:") || message.starts_with("STALL_")) || message.contains("R_ERROR") || message.contains("R_FATAL") || (message.contains("R") && (message.contains("R0") || message.contains("R1")
        || message.contains("R2") || message.contains("R3") || message.contains("R4")
        || message.contains("R5") || message.contains("R6") || message.contains("R7")
        || message.contains("R8") || message.contains("R9") || message.contains("R_ERROR")
        || message.contains("R_FATAL") || message.contains("R_EXIT_PROCESS")));
    let cap = if critical { MAX_RUN_BYTES } else { MAX_RUN_BYTES - 16384 };
    let remaining = cap.saturating_sub(log.bytes);
    if remaining <= 1 { return; }
    let mut end = message.len().min(remaining - 1);
    while !message.is_char_boundary(end) { end -= 1; }
    if log.file.write_all(message[..end].as_bytes()).is_ok() {
        let _ = log.file.write_all(b"\n");
        log.bytes += end + 1;
        if critical || log.last_flush.elapsed()>=Duration::from_secs(2) {
            let _=log.file.flush();log.last_flush=Instant::now();
            if critical {let _=log.file.get_ref().sync_data();}
        }
    }
}

pub fn write_line(message: &str) {
    let _profile=crate::performance::scope(crate::performance::Bucket::Logger,"write_line");
    #[cfg(target_os="horizon")]
    { session_line(message,message.starts_with("R")||message.contains("R_FATAL")||message.starts_with("STALL")||message.starts_with("PERF")); }
    #[cfg(not(target_os = "horizon"))]
    { let mut file = get_log_file(); let _ = writeln!(file, "{message}"); }
}

/// SDK writer has its own nonblocking guard; watchdog never takes RUN_LOG.
pub fn session_line(message:&str,critical:bool) {
    #[cfg(target_os="horizon")]
    {let _=session_line_checked(message,critical);}
    #[cfg(not(target_os="horizon"))]{let _=(message,critical);}
}

/// Initialization checks the native result; normal diagnostics remain bounded
/// and nonblocking. All Horizon writers share the original SDK descriptor.
#[cfg(target_os="horizon")]
fn session_line_checked(message:&str,critical:bool)->i32 {
        unsafe extern "C"{fn dmc4_session_log100(message:*const core::ffi::c_char,critical:i32)->i32;}
        let mut bytes=[0u8;2049];let mut n=message.len().min(2048);while !message.is_char_boundary(n){n-=1;}
        for(i,b)in message.as_bytes()[..n].iter().enumerate(){bytes[i]=if *b==0{b' '}else{*b};}
        unsafe{dmc4_session_log100(bytes.as_ptr().cast(),critical as i32)}
}

/// The abort panic hook must not wait on a logger held by the failing thread.
pub fn panic_line(message: &str) {
    let context=crate::performance::panic_context();
    #[cfg(target_os="horizon")]
    {session_line(&context,true);session_line(message,true);return;}
    #[cfg(not(target_os="horizon"))]
    if let Some(log) = RUN_LOG.get() {
        if let Ok(mut log) = log.try_lock() { if !context.is_empty(){append_bounded(&mut log,&context);} append_bounded(&mut log, message); let _=log.file.flush();let _=log.file.get_ref().sync_data(); }
    }
}

pub fn switch_jit_preflight() -> Result<(), String> {
    #[cfg(target_os = "horizon")]
    {
        unsafe extern "C" { fn touchHLE_switch_jit_preflight() -> u32; }
        write_line("R10_JIT_ALLOCATION_BEGIN");
        let rc = unsafe { touchHLE_switch_jit_preflight() };
        if rc != 0 { return Err(format!("JIT permission preflight failed: {rc:#x}")); }
        write_line("R13_JIT_EXEC_PERMISSION_READY: no native test code executed");
    }
    Ok(())
}

#[cfg(not(target_os = "horizon"))]
pub fn get_log_file() -> &'static File {
    static LOG_FILE: LazyLock<File> = LazyLock::new(|| {
        File::create(crate::paths::user_data_base_path().join("touchHLE_log.txt")).unwrap()
    });
    &LOG_FILE
}

#[cfg(test)]
mod recovery_log_tests {
    use super::*;
    #[test]
    fn repeated_runs_keep_previous_evidence_and_bound_storage() {
        let directory = std::env::temp_dir().join(format!("dmc4-log-test-{}", std::process::id()));
        std::fs::create_dir_all(&directory).unwrap();
        let previous = directory.join("last_run.log");
        std::fs::write(&previous, b"candidate001 evidence").unwrap();
        let unrelated = directory.join("user-note.log");
        std::fs::write(&unrelated, b"preserve").unwrap();
        let mut last = PathBuf::new();
        for _ in 0..25 {
            let (file, path) = create_run_log(&directory).unwrap();
            assert_ne!(path, last);
            let mut log = RunLog { file:BufWriter::with_capacity(8192,file), bytes: 0,last_flush:Instant::now() };
            append_bounded(&mut log, &"verbose".repeat(MAX_RUN_BYTES));
            append_bounded(&mut log, "R_FATAL: retained after verbose cap");
            assert!(log.file.get_ref().metadata().unwrap().len() <= MAX_RUN_BYTES as u64);
            assert!(std::fs::read_to_string(&path).unwrap().contains("R_FATAL"));
            last = path;
        }
        assert_eq!(std::fs::read(&previous).unwrap(), b"candidate001 evidence");
        assert_eq!(std::fs::read(&unrelated).unwrap(), b"preserve");
        assert_eq!(std::fs::read_dir(&directory).unwrap().count(), KEEP_RUNS + 2);
        std::fs::remove_dir_all(directory).unwrap();
    }
    #[test]
    fn rust_tls_is_isolated_for_host_worker_threads() {
        thread_local! { static VALUE: std::cell::Cell<u32> = const { std::cell::Cell::new(7) }; }
        VALUE.with(|v| v.set(11));
        let worker = std::thread::spawn(|| { VALUE.with(|v| { assert_eq!(v.get(), 7); v.set(22); }); });
        worker.join().unwrap();
        VALUE.with(|v| assert_eq!(v.get(), 11));
    }
}

/// Prints a log message unconditionally. Use this for errors or warnings.
///
/// The message is prefixed with the module path, so it is clear where it comes
/// from.
macro_rules! log {
    ($($arg:tt)+) => {
        echo!("{}: {}", module_path!(), format_args!($($arg)+));
    }
}

/// Same as [log], but silently fails on panic instead of
/// panicking.
macro_rules! log_no_panic {
    ($($arg:tt)+) => {
        echo_no_panic!("{}: {}", module_path!(), format_args!($($arg)+));
    }
}

/// Like [log], but prints the message only if debugging is enabled for the
/// module where it is used. This can be used for verbose things only needed
/// when debugging.
macro_rules! log_dbg {
    ($($arg:tt)+) => {
        if $crate::log::ENABLED_MODULES.contains(&module_path!()) {
            log!($($arg)*);
        }
    }
}

/// Like [log], but messages only log once and cannot have formatting.
/// To be used for log messages that are known to spam the log file (like those
/// logged every frame).
macro_rules! log_once {
    ($msg:literal) => {{
        static LOG_ONCE: std::sync::Once = std::sync::Once::new();
        LOG_ONCE.call_once(|| {
            log!("{} [this log will only be shown once]", $msg);
        });
    }};
}

/// Print a message (with implicit newline). This should be used for all
/// touchHLE output that isn't coming from the app itself.
///
/// Prefer use [log] or [log_dbg] for errors and warnings during emulation.
macro_rules! echo {
    ($($arg:tt)+) => {
        {
            let formatted_str = format!($($arg)+);

            #[cfg(target_os = "android")]
            {
                sdl2::log::log(&formatted_str);
            }
            #[cfg(not(target_os = "android"))]
            eprintln!("{}", formatted_str);

            $crate::log::write_line(&formatted_str);
        }
    };
    () => {
        {
            #[cfg(target_os = "android")]
            {
                sdl2::log::log("");
            }
            #[cfg(not(target_os = "android"))]
            eprintln!("");

            $crate::log::write_line("");
        }
    }
}

/// Same as [echo], but silently fails on panic instead of
/// panicking.
macro_rules! echo_no_panic {
    ($($arg:tt)*) => {
        {
            let _ = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
                echo!($($arg)*);
            }));
        }
    }
}

/// Put modules to enable [log_dbg] for here, e.g. "touchHLE::mem" to see when
/// memory is allocated and freed.
pub const ENABLED_MODULES: &[&str] = &[];

#[cfg(target_os = "horizon")]
#[unsafe(no_mangle)]
pub unsafe extern "C" fn touchHLE_switch_log(message: *const core::ffi::c_char) {
    if message.is_null() { return; }
    if let Ok(message) = unsafe { std::ffi::CStr::from_ptr(message) }.to_str() { if message=="R81_FIRST_COMPILE_BEGIN"{crate::hang010::jit(true);}else if message=="R81_FIRST_COMPILE_READY"{crate::hang010::jit(false);}write_line(message); }
}
