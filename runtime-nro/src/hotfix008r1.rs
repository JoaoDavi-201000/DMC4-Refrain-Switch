// SPDX-License-Identifier: MPL-2.0
// Nintendo Switch port-specific source; developed under the LunarX Studios project identity.
/* MPL 2.0: https://mozilla.org/MPL/2.0/ */
//! Compiled boot-recovery defaults, shared with the native core.
include!(concat!(env!("OUT_DIR"),"/hotfix008r1_features.rs"));
#[cfg(test)] mod tests {
    use super::*;
    #[test] fn delivered_feature_defaults_match_boot_recovery_contract(){
        assert!(!SPARSE_JIT);assert!(JIT_COMPILE_HOOK && CHANGEFRAME_HOOK && HUD_HIDE && MENU_CONTROLS && PERF008_SAFE);
        assert_eq!(FEATURE_LINE,"HOTFIX008R1_FEATURES: sparse_jit=0 jit_compile_hook=1 changeframe_hook=1 hud_hide=1 menu_controls=1 perf008_safe=1");
    }
}
