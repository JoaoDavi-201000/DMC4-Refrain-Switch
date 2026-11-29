// SPDX-License-Identifier: MPL-2.0
// Nintendo Switch port-specific source; developed under the LunarX Studios project identity.
//! Factual attribution only. No gameplay, account data or filesystem policy.
use std::sync::atomic::{AtomicBool, Ordering};
pub const PORT_CREDIT: &str = "Devil May Cry 4 Refrain — Nintendo Switch port by LunarX Studios; Runtime based on touchHLE; Lead developer: João Davi";
pub const SESSION_HEADER: [&str; 5] = [
    "PORT_PROJECT: Devil May Cry 4 Refrain — Nintendo Switch Port",
    "PORT_PUBLISHER: LunarX Studios",
    "LEAD_DEVELOPER: João Davi",
    "RUNTIME_BASE: touchHLE",
    "VERSION: 2.0.0",
];
pub fn emit_once(guard: &AtomicBool, mut write: impl FnMut(&str)) {
    if guard.swap(true, Ordering::Relaxed) { return; }
    // Referenced inert credit remains in the binary without a new screen.
    std::hint::black_box(PORT_CREDIT);
    for line in SESSION_HEADER { write(line); }
}
#[cfg(test)] mod tests {
    use super::*;
    #[test] fn attribution_header_is_once_and_contains_no_account_data() {
        let guard=AtomicBool::new(false); let mut lines=Vec::new();
        emit_once(&guard, |s| lines.push(s.to_owned()));
        emit_once(&guard, |s| lines.push(s.to_owned()));
        assert_eq!(lines, SESSION_HEADER);
        assert!(PORT_CREDIT.contains("LunarX Studios") && PORT_CREDIT.contains("touchHLE") && PORT_CREDIT.contains("João Davi"));
    }
}
