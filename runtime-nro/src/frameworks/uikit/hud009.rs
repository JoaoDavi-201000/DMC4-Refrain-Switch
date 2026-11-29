// SPDX-License-Identifier: MPL-2.0
// Nintendo Switch port-specific source; developed under the LunarX Studios project identity.
/* MPL 2.0: https://mozilla.org/MPL/2.0/ */
//! Presentation is independent of synthetic input and temporary CPad geometry.
//! After a controller has been seen, only deliberate real touch restores phone
//! art during disconnection. Thus there is no time-only transient fallback.
#[derive(Default,Clone,Copy,Debug,PartialEq,Eq)]pub enum Mode{ConsolePhysicalMode,ConsoleTransitionMode,MenuMode,#[default]TouchFallbackMode}
#[derive(Default,Debug)]pub struct Visibility{pub mode:Mode,console_latched:bool,touch_requested:bool,absent_since:Option<u64>,pub warning:bool}
pub static CONTROLLER_WARNING:std::sync::atomic::AtomicBool=std::sync::atomic::AtomicBool::new(false);
impl Visibility{
 pub fn real_touch(&mut self){self.touch_requested=true;}
 pub fn console(&self)->bool{self.console_latched && self.mode!=Mode::TouchFallbackMode}
 pub fn update(&mut self,bridge:bool,controller:bool,live:bool,state:u32,scene:u32)->bool{self.update_at(bridge,controller,live,state,scene,0)}
 pub fn update_at(&mut self,bridge:bool,controller:bool,live:bool,state:u32,scene:u32,ms:u64)->bool{
  if controller{self.absent_since=None;}else{self.absent_since.get_or_insert(ms);}
  if !bridge{self.mode=Mode::TouchFallbackMode;self.warning=false;return false;}
  if controller{self.console_latched=true;self.touch_requested=false;}
  else if self.touch_requested{self.console_latched=false;self.touch_requested=false;}
  if !self.console_latched{self.mode=Mode::TouchFallbackMode;self.warning=false;return false;}
  self.warning=self.absent_since.is_some_and(|since|ms.saturating_sub(since)>=3000);
  let menu=state==0x17 && matches!(scene,4|7|8|0x13|0x14) || matches!((state,scene),(1,0x14)|(0x20,0x0d)) || !matches!(state,0|1|0x16|0x17|0x1f|0x20|u32::MAX);
  self.mode=if menu{Mode::MenuMode}else if controller && live && state==0x17{Mode::ConsolePhysicalMode}else{Mode::ConsoleTransitionMode};
  !menu
 }
}
#[cfg(test)]mod tests{use super::*;
 #[test]fn transient_disconnect_layout_map_loading_pause_and_persistent_touch(){let mut v=Visibility::default();assert!(!v.update(true,false,true,0x17,1));assert!(v.update(true,true,true,0x17,1));for _ in 0..1000{assert!(v.update(true,false,false,0x17,1));}assert!(v.update(true,true,false,0x17,1));for(state,scene)in[(0x17,9),(1,0),(0x20,3),(0x16,0),(u32::MAX,u32::MAX)]{assert!(v.update(true,true,false,state,scene));}assert!(!v.update(true,false,false,0x17,7));assert!(v.console());assert!(v.update(true,false,false,0x17,1));v.real_touch();assert!(!v.update(true,false,true,0x17,1));assert_eq!(v.mode,Mode::TouchFallbackMode);assert!(v.update(true,true,true,0x17,1));v.real_touch();assert!(v.update(true,true,true,0x17,1));assert!(!v.update(false,true,true,0x17,1));}
 #[test]fn all_menus_keep_content(){let mut v=Visibility::default();for(state,scene)in[(7,4),(7,5),(9,0),(0xd,0),(0x11,1),(0x17,7),(0x17,8),(0x17,0x13),(1,0x14),(0x20,0x0d)]{assert!(!v.update(true,true,false,state,scene));assert_eq!(v.mode,Mode::MenuMode);}}
}

#[cfg(test)]mod warning010_tests{use super::*;
 #[test]fn disconnect_indicator_after_reported_churn_window_and_touch(){let mut v=Visibility::default();assert!(v.update_at(true,true,true,0x17,1,0));assert!(v.update_at(true,false,false,0x17,1,100));assert!(v.update_at(true,false,false,0x17,1,3099));assert!(!v.warning);assert!(v.update_at(true,false,false,0x17,1,3100));assert!(v.warning);v.real_touch();assert!(!v.update_at(true,false,true,0x17,1,3101));assert!(!v.warning);assert!(v.update_at(true,true,true,0x17,1,3102));assert!(!v.warning);}
}
