// SPDX-License-Identifier: MPL-2.0
// Nintendo Switch port-specific source; developed under the LunarX Studios project identity.
/* MPL 2.0: https://mozilla.org/MPL/2.0/ */
//! One semantic registry for draw and navigation. Unknown controls are retained.
use crate::{Environment,dmc4_input::{Layout,Target},mem::{ConstVoidPtr,MutPtr}};
use super::{dmc4_input::word,menu009};
#[derive(Clone,Copy,Debug,PartialEq,Eq)]pub enum Role{Back,TouchButtonEditor,Help,OptionsShortcut}
pub fn role(env:&Environment,app:u32,layout:&Layout,t:Target)->Option<Role>{
 if env.framework_state.uikit.dmc4_input.bridge_original.is_none(){return None;}
 let state=word(env,app+0x1bc)?;let scene=word(env,app+0x1c8)?;let key=menu009::key(env,layout,t)?;let options=word(env,app+0x11c0)?;
 if matches!((state,scene),(9,_)|(0x17,8))&&options==0&&word(env,app+0x136c)!=Some(4)&&t.slot>=2&&t.slot<=5&&key==(1<<(t.slot-2))&&word(env,app+0x27cc).is_some_and(|base|base.checked_add(u32::from(t.slot-2))==Some(2))&&word(env,0xfaf40)==Some(2){return Some(Role::TouchButtonEditor);}
 if state==7&&matches!(scene,2..=5){if t.slot==3&&key==4{return Some(Role::Help);}if t.slot==1&&key==2{return Some(Role::OptionsShortcut);}}
 if state==0xd&&scene==0{if key==8{return Some(Role::Help);}if key!=0&&word(env,app+0xdd8)==Some(key){return Some(Role::OptionsShortcut);}}
 let audited=matches!((state,scene),(0xd,0)|(0x11,1)|(0x13,1)|(0x13,8)|(9,_)|(0x17,8));
 let back=if state==0x13&&scene==8{0x80000}else{word(env,app+0xdd4)?};
 if audited&&key!=0&&key==back{return Some(Role::Back);}None
}
pub fn hidden(env:&Environment,app:u32,layout:&Layout,t:Target)->bool{role(env,app,layout,t).is_some()}
pub fn begin_draw(env:&mut Environment,app:u32)->Vec<(u32,Vec<u8>)>{
 if !env.framework_state.uikit.dmc4_input.hud_visibility.console(){return Vec::new();}
 let Some(layout)=super::dmc4_input::live_layout(env)else{return Vec::new();};
 let mut roles=Vec::new();for t in &layout.targets{if let Some(r)=role(env,app,&layout,*t){if !roles.contains(&r){roles.push(r);}}}
 let Some(table)=word(env,app+0x2e50)else{return Vec::new();};let mut arts=Vec::new();
 if roles.contains(&Role::TouchButtonEditor){arts.push(0x2ad);}
 if roles.contains(&Role::Help){
  // ST_TitleDraw36f24 and ST_ModeSelectDraw use the same _PictData+1c.
  for i in 0..8 {let address=0xf39be+0x1c+i*2;let Some(raw)=env.mem.get_bytes_fallible(ConstVoidPtr::from_bits(address),2)else{break;};let art=i16::from_le_bytes(raw.try_into().unwrap());if art<0{break;}if art<1017{arts.push(art as u32);}}
 }
 // Width/height of a verified sprite become zero only during PaintTask.
 // All source rectangles, pointers, flags, bindings and game state survive.
 let mut saved=Vec::new();arts.sort_unstable();arts.dedup();
 for art in arts{if let Some(shape)=word(env,table.saturating_add(art*4)){if let Some(bytes)=env.mem.get_bytes_fallible(ConstVoidPtr::from_bits(shape.saturating_add(4)),4){saved.push((shape+4,bytes.to_vec()));env.mem.bytes_at_mut(MutPtr::<u8>::from_bits(shape+4),4).fill(0);}}}
 let signature=menu009::epoch(env,layout.token as u32)^roles.iter().fold(0,|v,r|v^(1u64<<(*r as u32)));
 if env.framework_state.uikit.dmc4_input.suppression_log!=Some(signature){crate::log::write_line(&format!("UI010R1_SUPPRESS: state={:?} scene={:?} roles={roles:?} visual_scope=PaintTask restored_after_draw=true fade_independent=true focus_excluded=true",word(env,app+0x1bc),word(env,app+0x1c8)));env.framework_state.uikit.dmc4_input.suppression_log=Some(signature);}saved
}
pub fn end_draw(env:&mut Environment,saved:Vec<(u32,Vec<u8>)>){for(addr,bytes)in saved{env.mem.bytes_at_mut(MutPtr::<u8>::from_bits(addr),bytes.len() as u32).copy_from_slice(&bytes);}}
