// SPDX-License-Identifier: MPL-2.0
// Nintendo Switch port-specific source; developed under the LunarX Studios project identity.
/* MPL 2.0: https://mozilla.org/MPL/2.0/ */
//! Commands established from the exact 1.05.01 ARMv7 loops. No synthetic touch.
use crate::{Environment,dmc4_input::{Layout,A,B,PLUS,X}};
use super::{dmc4_input::word,menu009::{self,Native}};
#[derive(Clone,Copy,Debug,PartialEq,Eq)]pub struct Command{pub key:u32,pub action:&'static str,pub source:&'static str,pub write:Option<(u32,u32)>}
fn c(key:u32,action:&'static str,source:&'static str)->Option<Command>{(key!=0&&!(source=="direction"&&key==0x10000)).then_some(Command{key,action,source,write:None})}
const TYPES:[[u32;6];3]=[[1,8,2,9,0,0],[1,3,4,0,0,0],[1,4,0,0,0,0]];
pub fn row_type(env:&Environment,options:u32,row:u32)->Option<u32>{let expected=*TYPES.get(options as usize)?.get(row as usize)?;(expected!=0&&word(env,0xfaf38+(options*6+row)*4)==Some(expected)).then_some(expected)}
pub fn option_key(ty:u32,direction:Option<(i8,i8)>,confirm:bool)->u32{if direction.is_some_and(|(x,y)|x!=0&&y==0)&&matches!(ty,1|8){0x40}else if confirm&&matches!(ty,2|3|4|9){0x10000}else{0}}
pub fn command(env:&Environment,app:u32,kind:Native,layout:&Layout,raw:&Layout,selected:u32,direction:Option<(i8,i8)>,edges:u32,console:bool)->Option<Command>{
 let state=word(env,app+0x1bc)?;let scene=word(env,app+0x1c8)?;let options=word(env,app+0x11c0)?;let mode=word(env,app+0x1368)?;
 let has=|key|raw.targets.iter().any(|t|menu009::key(env,raw,*t)==Some(key));
 let back=if state==0x13&&scene==8{0x80000}else{word(env,app+0xdd4).unwrap_or(0)};
 if kind==Native::OptionDialog&&selected>2{return None;}
 if kind==Native::DialogCursor&&state==0x13&&scene==0x11&&(selected>1||word(env,app+0x1e8)!=Some(2)){return None;}
 if edges&B!=0{
  if kind==Native::OptionDialog{let mut v=c(0x10000,"back","B")?;if selected!=2{v.write=Some((0x27f4,1));}return Some(v);}
  if kind==Native::DialogCursor&&state==0x13&&scene==0x11{let mut v=c(0x10000,"back","B")?;v.write=Some((0x1e0,1));return Some(v);}
  return c(back,"back","B");
 }
 if edges&PLUS!=0{if state==7&&scene==4&&has(2){return c(2,"options","PLUS");}if state==0xd{return c(word(env,app+0xdd8).unwrap_or(0),"options","PLUS");}}
 if kind==Native::OptionDialog{
  if selected>2{return None;}if edges&A!=0{return c(if selected<2{1<<selected}else{0x10000},"confirm","A");}
  if selected<2{if let Some(d)=direction{let next=menu009::navigation_row(&[0,1],selected,d)?;return c(1<<next,"navigate_row","direction");}}return None;
 }
 let (field,count_field)=kind.cursor_fields();let _=field;let count=word(env,app+count_field).unwrap_or(0);
 match kind{
 Native::OptionRows=>{
  let base=word(env,app+0x27cc)?;let mut rows:Vec<u32>=(0..count.min(4)).filter(|row|base.checked_add(*row).is_some_and(|absolute|row_type(env,options,absolute).is_some()&&!(console&&options<3&&absolute==0))&&has(1<<row)).collect();rows.sort_unstable();
  if edges&A!=0&&rows.contains(&selected){return c(option_key(row_type(env,options,word(env,app+0x27d4)?)?,None,true),"confirm","A");}
  if let Some(d)=direction{if d.0!=0{if !rows.contains(&selected){return None;}return c(option_key(row_type(env,options,word(env,app+0x27d4)?)?,Some(d),false),if d.0<0{"decrement_value"}else{"increment_value"},"direction");}let row=menu009::navigation_row(&rows,selected,d)?;return c(1<<row,"navigate_row","direction");}
 }
 Native::ModeList=>{
  let secondary=word(env,app+0x1e0)?;
  if edges&X!=0&&secondary<2{let key=if secondary==0{2}else{1};if has(key){return c(key,"change_character","X");}}
  let rows:Vec<u32>=(0..3).filter(|i|has(1<<(i+4))&&menu009::eligible_mode(env,app,mode,*i)).collect();
  if edges&A!=0&&rows.contains(&selected){return c(0x10000,"confirm","A");}
  if let Some(d)=direction{if d.0!=0{if mode==0&&secondary<2&&has(4)&&word(env,app+0xec0).is_some_and(|f|f&(1<<(secondary+10))!=0){return c(4,if d.0<0{"decrement_value"}else{"increment_value"},"direction");}return None;}let row=menu009::navigation_row(&rows,selected,d)?;return c(1<<(row+4),"navigate_row","direction");}
 }
 Native::CursorKeys|Native::DialogCursor|Native::Language|Native::SettingGrid=>{
  if count==0||count>32||selected>=count{return None;}
  if edges&A!=0{
   if kind==Native::SettingGrid&&selected>=4{return None;}
   return c(if kind==Native::Language{1<<selected}else{0x10000},"confirm","A");
  }
  if let Some(d)=direction{
   if kind==Native::Language&&d.0!=0{return None;}
   if d.0==0&&count<=1{return None;}
   if kind==Native::SettingGrid&&d.0==0&&word(env,app+0x22ec)!=Some(0){return None;}
   return c(word(env,app+kind.direction_field(d.0,d.1)).unwrap_or(0),if kind==Native::SettingGrid&&d.0!=0{if d.0<0{"decrement_value"}else{"increment_value"}}else{"navigate_row"},"direction");
  }
 }
 Native::OptionDialog=>{}
 }None
}
#[cfg(test)]mod tests{use super::*;
 #[test]fn toggle_submenu_horizontal_and_direction_never_confirm(){for ty in[1,8]{for x in[-1,1]{assert_eq!(option_key(ty,Some((x,0)),false),0x40);}assert_eq!(option_key(ty,None,true),0);}for ty in[2,3,4,9]{assert_eq!(option_key(ty,Some((-1,0)),false),0);assert_eq!(option_key(ty,None,true),0x10000);}for ty in[0,5,6,7]{assert_eq!(option_key(ty,Some((1,0)),false),0);}}
 #[test]fn three_rows_hidden_editor_safe_row_wrap_and_single_row(){let rows=[0,1,3];assert_eq!(menu009::navigation_row(&rows,0,(0,1)),Some(1));assert_eq!(menu009::navigation_row(&rows,1,(0,1)),Some(3));assert_eq!(menu009::navigation_row(&rows,3,(0,1)),Some(0));assert_eq!(menu009::navigation_row(&[0],0,(0,1)),None);}
}
