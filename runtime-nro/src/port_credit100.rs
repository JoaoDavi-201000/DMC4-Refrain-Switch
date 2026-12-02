// SPDX-License-Identifier: MPL-2.0
// Nintendo Switch port-specific contributions by JJ(João).
//! Factual attribution only. No gameplay, account data or filesystem policy.
use std::sync::atomic::{AtomicBool, Ordering};
pub const PORT_CREDIT: &str = "Devil May Cry 4 Refrain — Nintendo Switch port by JJ(João); Runtime based on touchHLE; Lead developer: JJ(João)";
pub const SESSION_HEADER: [&str; 5] = [
    "PORT_PROJECT: Devil May Cry 4 Refrain — Nintendo Switch Port",
    "PORT_PUBLISHER: JJ(João)",
    "LEAD_DEVELOPER: JJ(João)",
    "RUNTIME_BASE: touchHLE",
    "VERSION: 1.0.0",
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
        assert!(PORT_CREDIT.contains("JJ(João)") && PORT_CREDIT.contains("touchHLE") && PORT_CREDIT.contains("JJ(João)"));
    }
}
