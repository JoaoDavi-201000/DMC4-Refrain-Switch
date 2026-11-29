// SPDX-License-Identifier: MPL-2.0
// Nintendo Switch port-specific source; developed under the LunarX Studios project identity.
/* MPL 2.0: https://mozilla.org/MPL/2.0/ */
//! Complete draw decisions, shared by hover and click filtering. No alpha
//! reduction or permanent guest field mutation. Unknown essential art stays.
use crate::{Environment,dmc4_input::{Layout,Target},mem::ConstVoidPtr};
use super::{dmc4_input::{word,app_address},menu009};
#[derive(Clone,Copy,Debug,PartialEq,Eq)]pub enum Role{Back,TouchButtonEditor,Help,OptionsShortcut,GetMore,MobileSettingsShortcut,MobileDocumentShortcut,MissionCrossedSwords,UnusedHudSideControl,GameplayJoystick,GameplayActionButton,GameplayPauseShortcut}
pub fn role(env:&Environment,app:u32,l:&Layout,t:Target)->Option<Role>{
 if env.framework_state.uikit.dmc4_input.bridge_original.is_none(){return None;}
 if word(env,app+0x1bc)==Some(0x17)&&matches!(word(env,app+0x1c8),Some(0|1)){
  if t.slot==27&&menu009::key(env,l,t)==Some(0x1000000){return Some(Role::GameplayPauseShortcut);}
  // HUD power is not the identically bound SoftButton Back command.
  if t.slot==26&&menu009::key(env,l,t)==Some(0x80000){return None;}
 }
 if buttons_target(env,app,l,t){return Some(Role::TouchButtonEditor);}
 if let Some(r)=super::console010r1::role(env,app,l,t).filter(|r|*r!=super::console010r1::Role::TouchButtonEditor){return Some(match r{super::console010r1::Role::Back=>Role::Back,super::console010r1::Role::TouchButtonEditor=>Role::TouchButtonEditor,super::console010r1::Role::Help=>Role::Help,super::console010r1::Role::OptionsShortcut=>Role::OptionsShortcut});}
 let state=word(env,app+0x1bc)?;let scene=word(env,app+0x1c8)?;let key=menu009::key(env,l,t)?;
 // ST_SettingSubInit selects ST3, SetSoftButton(0,-1). Its loop tests
 // dd8 (not dd4) to return to the previous ST: this is the Combos Back.
 if state==3&&word(env,app+0x128c)==Some(0)&&key!=0&&word(env,app+0xdd8)==Some(key){return Some(Role::Back);}
 // Exact TitleLoop slot4/key100000 opens external iTunes service in scene10.
 if state==7&&matches!(scene,2..=5)&&t.slot==4&&key==0x100000{return Some(Role::GetMore);}
 // The combined gear/document icon is PictData art3. Mission swords art5
 // opens the audited mission preparation subpage. PLUS retains the same key.
 if key!=0&&key==word(env,app+0xdd8)?{
  if word(env,app+0x1290)==Some(3){return Some(Role::MobileDocumentShortcut);}
  if state==0x13&&scene==1&&word(env,app+0x1290)==Some(5){return Some(Role::MissionCrossedSwords);}
 }
 // Back can be established before fade via the current SoftButton art0 and
 // live semantic dd4 binding. This adds current pointer screens to old audit.
 if key!=0&&key==word(env,app+0xdd4)?&&(word(env,app+0x128c)==Some(0)||word(env,app+0x1290)==Some(0)){return Some(Role::Back);}
 None
}
pub fn hidden(env:&Environment,app:u32,l:&Layout,t:Target)->bool{role(env,app,l,t).is_some()}
// CockpitDraw calls only these two draws for the independent pause composite.
// The exact executable identity and PC-free trampoline guards remain mandatory.
// ST_MissionDraw defaults plus scenes10/11 call this same CockpitDraw.
// Exact return PCs suppress only its redundant pause composite during fades.
pub fn pause_hit_context(state:u32,scene:u32)->bool{state==0x17&&matches!(scene,0..=3|5|0xd|0xe|0x10..=0x12)}
pub fn pause_rect(state:u32,_scene:u32,caller:u32)->bool{state==0x17&&(caller&!1)==0x55eda}
pub fn pause_pict(state:u32,_scene:u32,caller:u32)->bool{state==0x17&&(caller&!1)==0x55ef8}
pub fn rect_help(state:u32,scene:u32,caller:u32)->bool{matches!((state,scene,caller&!1),(7,2..=5,0x36f0e)|(0xd,0,0x2e1ea))}
pub fn pict_help(state:u32,scene:u32,caller:u32)->bool{matches!((state,scene,caller&!1),(7,2..=5,0x36f28)|(0xd,0,0x2e208))}
pub fn draw_role(env:&Environment,app:u32,shape:u32)->Option<Role>{
 let state=word(env,app+0x1bc)?;let scene=word(env,app+0x1c8)?;let table=word(env,app+0x2e50)?;
 let options=buttons_context(env,app);
 for art in if options{vec![0x2ab,0x2b8,0x2b9]}else{Vec::new()}{if word(env,table+art*4)==Some(shape){return Some(Role::TouchButtonEditor);}}
 if options&&word(env,app+0x27d4)==Some(0){for art in[0x2b0,0x2b1]{if word(env,table+art*4)==Some(shape){return Some(Role::TouchButtonEditor);}}}
 if state==7&&matches!(scene,2..=5)&&word(env,table+0x2c5*4)==Some(shape){return Some(Role::GetMore);}None
}
pub fn buttons_context(env:&Environment,app:u32)->bool {
 matches!((word(env,app+0x1bc),word(env,app+0x1c8)),(Some(9),_)|(Some(0x17),Some(8)))&&word(env,app+0x11c0).is_some_and(|p|p<3)&&super::options010r1::row_type(env,word(env,app+0x11c0).unwrap(),0)==Some(1)
}
pub fn buttons_target(env:&Environment,app:u32,l:&Layout,t:Target)->bool {
 if !buttons_context(env,app)||word(env,app+0x136c)==Some(4){return false;}
 let key=menu009::key(env,l,t);
 (matches!(t.slot,2..=5)&&key==Some(1<<(t.slot-2))&&word(env,app+0x27cc).is_some_and(|b|b+u32::from(t.slot-2)==0))||(t.slot==6&&key==Some(0x40)&&word(env,app+0x27d4)==Some(0))
}
pub fn buttons_hidden_point(env:&Environment,app:u32,p:crate::dmc4_input::Point)->bool {
 buttons_context(env,app)&&word(env,app+0x27cc)==Some(0)&&p.0>=55.0&&p.0<=380.0&&p.1>=55.0&&p.1<=94.0
}

pub fn log(env:&mut Environment,app:u32,role:Role,component:&str,count:u32){
 // Once per role/component/screen, never every sprite/frame.
 let signature=u64::from(app)^u64::from(word(env,app+0x1bc).unwrap_or(0)).rotate_left(8)^u64::from(word(env,app+0x1c8).unwrap_or(0)).rotate_left(16)^(role as u64).rotate_left(24)^component.bytes().fold(0u64,|x,b|x.rotate_left(3)^u64::from(b));
 let logs=&mut env.framework_state.uikit.dmc4_input.draw_logs;
 if logs.len()>128{logs.clear();}if logs.insert(signature){crate::log::write_line(&format!("UI100_SUPPRESS: role={role:?} state={:?} scene={:?} components={count} draw={component} method=skip_entire_draw alpha_reduction=false hover_click_excluded=true",word(env,app+0x1bc),word(env,app+0x1c8)));}
}
pub fn soft_roles(env:&Environment,app:u32)->Vec<(u32,u32,Role)>{
 let l=super::dmc4_input::live_layout(env).unwrap_or_default();let scene=super::dmc4_input::scene_info(env);let mut result=Vec::new();
 for off in[0x128c,0x1290]{let Some(art)=word(env,app+off)else{continue;};
  if scene.0==3&&off==0x128c&&art==0&&word(env,app+0xdd8).is_some_and(|k|k!=0){result.push((off,art,Role::Back));continue;}
  if art==0&&(matches!((scene.0,scene.1),(0xd,0)|(0x11,1)|(0x13,1)|(0x13,8)|(9,_)|(0x17,8))&&word(env,app+0xdd4).is_some_and(|k|k!=0)||l.targets.iter().any(|t|role(env,app,&l,*t)==Some(Role::Back))){result.push((off,art,Role::Back));}
  if art==3&&matches!((scene.0,scene.1),(7,2..=5)|(0xd,0)){result.push((off,art,Role::OptionsShortcut));}
  if off==0x1290&&art==3&&word(env,app+0xdd8).is_some_and(|k|k!=0){result.push((off,art,Role::MobileDocumentShortcut));}
  if off==0x1290&&art==5&&scene.0==0x13&&scene.1==1&&word(env,app+0xdd8).is_some_and(|k|k!=0){result.push((off,art,Role::MissionCrossedSwords));}
 }result
}
pub fn soft_hidden_point(env:&Environment,app:u32,p:crate::dmc4_input::Point)->bool{soft_roles(env,app).iter().any(|(off,_,_)|{let x=if *off==0x128c{3.0}else{437.0};p.0>=x&&p.0<=x+40.0&&p.1>=3.0&&p.1<=43.0})}
pub fn context_shortcut(env:&Environment,app:u32,l:&Layout)->Option<u32>{
 let state=word(env,app+0x1bc)?;let scene=word(env,app+0x1c8)?;let art=word(env,app+0x1290)?;
 if art!=3&&!matches!((state,scene,art),(0x13,1,5)){return None;}
 let key=word(env,app+0xdd8)?;(key!=0&&l.targets.iter().any(|t|menu009::key(env,l,*t)==Some(key))).then_some(key)
}
pub fn hidden_point(state:u32,scene:u32,p:crate::dmc4_input::Point)->bool{
 let rect=if state==7&&matches!(scene,2..=5){Some((3.0,3.0,43.0,43.0))}else if state==0xd&&scene==0{Some((385.0,3.0,425.0,43.0))}else if pause_hit_context(state,scene){Some((437.0,3.0,477.0,43.0))}else{None};
 rect.is_some_and(|(x,y,r,b)|p.0>=x&&p.0<=r&&p.1>=y&&p.1<=b)||(state==7&&matches!(scene,2..=5)&&p.0>=324.0&&p.0<=477.0&&p.1>=286.0&&p.1<=317.0)
}
/// Exactly 8 PC-free bytes per trampoline. Hooks are enabled only on audited
/// drawing callers; every draw keeps its exact role/scene/caller predicate.
pub fn update_draw_hooks(env:&mut Environment,app:u32){
 let enabled=env.framework_state.uikit.dmc4_input.hud_visibility.console();
 let hooks=env.framework_state.uikit.dmc4_input.render_hooks.clone();
 for h in hooks{if h.active==enabled{continue;}let wanted=if enabled{&h.jump}else{&h.original};let current=if h.active{&h.jump}else{&h.original};
  if env.mem.get_bytes_fallible(ConstVoidPtr::from_bits(h.address),8)!=Some(current.as_slice()){crate::log::write_line("UI100_REJECTED: draw hook bytes changed; preserve unknown code");continue;}
  env.mem.bytes_at_mut(crate::mem::MutPtr::<u8>::from_bits(h.address),8).copy_from_slice(wanted);env.cpu.invalidate_cache_range(h.address,8);
  if let Some(stored)=env.framework_state.uikit.dmc4_input.render_hooks.iter_mut().find(|x|x.address==h.address){stored.active=enabled;}
 }let _=app_address(env)==Some(app);
}
#[derive(Clone)]pub struct RenderHook{pub address:u32,pub original:[u8;8],pub jump:[u8;8],pub active:bool}
#[cfg(test)]mod tests{use super::*;
 #[test]fn composite_help_skips_plate_and_all_glyph_records_only_at_exact_draws(){assert!(rect_help(7,4,0x36f0f));assert!(pict_help(7,4,0x36f29));assert!(rect_help(0xd,0,0x2e1eb));assert!(pict_help(0xd,0,0x2e209));for lr in[0x50c58,0x36e76,0x50d98,0x4c252]{assert!(!rect_help(7,4,lr)&&!pict_help(7,4,lr));}assert!(!rect_help(0x17,0,0x36f0f));}
 #[test]fn role_registry_does_not_equate_unknown_essential_controls(){assert_ne!(Role::MissionCrossedSwords,Role::GameplayActionButton);assert_ne!(Role::MobileDocumentShortcut,Role::OptionsShortcut);}
}
