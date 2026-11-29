// SPDX-License-Identifier: MPL-2.0
// Nintendo Switch port-specific source; developed under the LunarX Studios project identity.
/* This Source Code Form is subject to the terms of the Mozilla Public
 * License, v. 2.0. https://mozilla.org/MPL/2.0/. */
//! Exact DMC4 native menu fields, guarded by the bridge executable identity.
use crate::{Environment,dmc4_input::{Layout,Target,Snapshot,UP,DOWN,LEFT,RIGHT,A,B,PLUS}};
use super::dmc4_input::{word,app_address};
#[derive(Clone,Copy,Debug,PartialEq)]
pub enum Native { CursorKeys, DialogCursor, ModeList, OptionRows, SettingGrid, Language, OptionDialog }
impl Native {
    pub fn cursor_fields(self)->(u32,u32){
        if self==Self::DialogCursor {(0x1e0,0x1e8)}else if self==Self::OptionDialog{(0x27f4,0x1e8)}else{(0x1d4,0x1dc)}
    }
    pub fn direction_field(self,x:i8,y:i8)->u32{
        if self==Self::DialogCursor {if x+y<0{0xdc4}else{0xdc8}}
        else if y<0{0xdc4}else if y>0{0xdc8}else if x<0{0xdcc}else{0xdd0}
    }
}
pub fn kind(state:u32,scene:u32,mode:u32,options:u32)->Option<Native>{
    match (state,scene) {
        (7,4)|(0x13,1)=>Some(Native::CursorKeys),
        (0x11,1)=>Some(Native::SettingGrid),
        (7,5)|(0x13,8)|(0x13,0x11)=>Some(Native::DialogCursor),
        (9,_)|(0x17,8) if options==3=>Some(Native::Language),
        (9,_)|(0x17,8) if options<3=>Some(Native::OptionRows),
        (0x0d,0) if mode<3=>Some(Native::ModeList),
        _=>None,
    }
}
pub fn actionable_state(state:u32,scene:u32)->bool {
    matches!(state,3|5|7|9|0x0b|0x0d|0x0f|0x11|0x13|0x15|0x1b|0x1d)
      || state==0x17 && matches!(scene,4|7|8|0x13|0x14)
      || matches!((state,scene),(1,0x14)|(0x20,0x0d))
}
pub fn model(env:&Environment)->Option<(u32,Native,u32,u32,u32,u32)> {
    if env.framework_state.uikit.dmc4_input.bridge_original.is_none(){return None;}
    let app=app_address(env)?;let state=word(env,app+0x1bc)?;let scene=word(env,app+0x1c8)?;
    let mode=word(env,app+0x1368)?;let options=word(env,app+0x11c0)?;
    let mut kind=kind(state,scene,mode,options)?;
    if kind==Native::OptionRows&&word(env,app+0x136c)==Some(4){kind=Native::OptionDialog;}
    // Fade/menu animation must finish before accepting semantic commands.
    if word(env,app+0x2210)?!=0{return None;}
    if matches!(kind,Native::OptionRows|Native::OptionDialog) && word(env,app+0x2220)?!=200{return None;}
    if kind==Native::SettingGrid&&word(env,app+0x11b0)?!=0{return None;}
    if matches!(kind,Native::ModeList) && (word(env,app+0x136c)?==4 || (word(env,app+0x1370)? as i32)>=0){return None;}
    Some((app,kind,state,scene,mode,options))
}
pub fn key(env:&Environment,layout:&Layout,t:Target)->Option<u32>{
    let entries=word(env,layout.token as u32+0x30)?;
    word(env,entries+u32::from(t.slot)*0x44)
}
pub fn eligible_mode(env:&Environment,app:u32,mode:u32,index:u32)->bool {
    let flags=word(env,app+0xec0).unwrap_or(0);let sub=word(env,app+0x1e0).unwrap_or(32);
    match (mode,index) {
      (_,0)=>true,
      (0,1)=>sub<2 && flags&(1<<(sub+7))!=0,
      (0,2)=>flags&0x200!=0,
      (1,1)=>sub<2 && word(env,app+0xf10+sub*0xac).unwrap_or(0)!=0,
      (2,1)=>flags&0x18==0x18,
      (2,2)=>flags&0x60==0x60,
      _=>false,
    }
}
pub fn mode_targets(env:&Environment,layout:&Layout,app:u32,mode:u32)->Vec<Target>{
    layout.targets.iter().copied().filter(|t| {
        let Some(k)=key(env,layout,*t)else{return false;};
        [0x10,0x20,0x40].iter().position(|v|*v==k).is_some_and(|i|eligible_mode(env,app,mode,i as u32))
    }).collect()
}
#[derive(Default)]
pub struct Input { token:Option<u64>,buttons:u32,direction:Option<(i8,i8)>,repeat:u64 }
impl Input {
    pub fn sample(&mut self,s:Snapshot,token:u64,ms:u64)->(Option<(i8,i8)>,u32){
        if self.token!=Some(token){self.token=Some(token);self.buttons=s.buttons;self.direction=None;self.repeat=ms+350;return(None,0);}
        let edges=s.buttons&!self.buttons;self.buttons=s.buttons;
        let x=(s.buttons&RIGHT!=0) as i8-(s.buttons&LEFT!=0) as i8;
        let y=(s.buttons&DOWN!=0) as i8-(s.buttons&UP!=0) as i8;
        let dir=if x!=0||y!=0{Some(if x!=0{(x,0)}else{(0,y)})}else if s.left.0.is_finite()&&s.left.1.is_finite()&&s.left.0.abs().max(s.left.1.abs())>=0.55{Some(if s.left.0.abs()>s.left.1.abs(){(s.left.0.signum() as i8,0)}else{(0,s.left.1.signum() as i8)})}else{None};
        let step=dir.filter(|d|self.direction!=Some(*d)||ms>=self.repeat);
        if step.is_some(){self.repeat=ms+if self.direction==dir{120}else{350};}
        self.direction=dir;(step,edges&(A|B|PLUS|crate::dmc4_input::X))
    }
}
/// Pending commands expire if the actual menu, modal, bindings or layout changes.
pub fn epoch(env:&Environment,pad:u32)->u64 {
    let Some(app)=app_address(env)else{return 0;};let mut value=u64::from(app)^u64::from(pad).rotate_left(32);
    for off in [0x1bc,0x1c8,0x1368,0x136c,0x1370,0x11c0,0x27dc,0x27f4,0x1378,0x29a8,0x1d2c,0x1cec,0x2ea4,0x2ea8]{value=value.rotate_left(9)^u64::from(word(env,app+off).unwrap_or(u32::MAX));}
    let count=word(env,pad).unwrap_or(0).min(32);let bits=word(env,pad+8).unwrap_or(0);let entries=word(env,pad+0x30).unwrap_or(0);
    value=value.rotate_left(7)^u64::from(bits);
    if entries>=0x1000 && entries<0xeffff000 {for i in 0..count{if bits&(1<<i)==0{continue;}for off in [0,4,8,12,0x30,0x40]{value=value.rotate_left(7)^u64::from(word(env,entries+i*0x44+off).unwrap_or(u32::MAX));}}}
    value
}
#[cfg(test)] mod tests {
 use super::*;
 #[test] fn native_screen_guards(){assert_eq!(kind(0xd,0,0,0),Some(Native::ModeList));assert_eq!(kind(0xd,0,3,0),None);assert_eq!(kind(0x17,8,0,0),Some(Native::OptionRows));assert_eq!(kind(0x17,1,0,0),None);assert!(!actionable_state(0x17,1));assert!(!actionable_state(0x16,0));}
 #[test] fn title_dialog_uses_actual_secondary_cursor(){let k=kind(7,5,0,0).unwrap();assert_eq!(k,Native::DialogCursor);assert_eq!(k.cursor_fields(),(0x1e0,0x1e8));for (x,y) in [(-1,0),(0,-1)]{assert_eq!(k.direction_field(x,y),0xdc4);}for (x,y) in [(1,0),(0,1)]{assert_eq!(k.direction_field(x,y),0xdc8);}assert_eq!(kind(7,4,0,0).unwrap().cursor_fields(),(0x1d4,0x1dc));}
 #[test] fn native_repeat_and_cross_scene_edges(){let mut i=Input::default();let mut s=Snapshot{instance:Some(1),buttons:A,..Default::default()};assert_eq!(i.sample(s,1,0).1,0);assert_eq!(i.sample(s,1,1).1,0);s.buttons=0;i.sample(s,1,2);s.buttons=A;assert_eq!(i.sample(s,1,3).1,A);assert_eq!(i.sample(s,2,4).1,0);s.buttons=DOWN;assert_eq!(i.sample(s,2,5).0,Some((0,1)));assert_eq!(i.sample(s,2,354).0,None);assert_eq!(i.sample(s,2,355).0,Some((0,1)));assert_eq!(i.sample(s,2,474).0,None);assert_eq!(i.sample(s,2,475).0,Some((0,1)));}
}

/// A row key already selected may mean confirm in the original game. Never
/// emit it from navigation, including one unlocked row and wraparound.
pub fn navigation_row(indexes:&[u32],selected:u32,direction:(i8,i8))->Option<u32>{
 if indexes.len()<=1{return None;}
 let pos=indexes.iter().position(|v|*v==selected);
 let next=match pos{None=>0,Some(p) if direction.0+direction.1>0=>(p+1)%indexes.len(),Some(p)=>(p+indexes.len()-1)%indexes.len()};
 (indexes[next]!=selected).then_some(indexes[next])
}
/// Audited native loops consume AppMain+DD4 independently from activation.
/// Title's confirm-dialog (7,5) and unaudited menus remain fully visible.
pub fn hide_back(state:u32,scene:u32,kind:Native,console:bool,back:u32,key:u32)->bool{
 console && back!=0 && key==back && match(state,scene,kind){(0xd,0,Native::ModeList)|(9,_,Native::OptionRows)|(0x17,8,Native::OptionRows)|(0x11,1,Native::CursorKeys)=>true,_=>false}
}
#[cfg(test)]mod tests010{use super::*;
 #[test]fn one_row_directions_analog_repeat_transition_and_a(){let mut input=Input::default();let mut s=Snapshot{instance:Some(1),..Default::default()};input.sample(s,1,0);for button in [UP,DOWN,LEFT,RIGHT]{s.buttons=button;let(d,e)=input.sample(s,1,10);assert_eq!(e&A,0);if let Some(d)=d{assert_eq!(navigation_row(&[0],0,d),None);}}s.buttons=0;s.left=(0.0,1.0);for ms in [20,370,490,610,2000]{let(d,e)=input.sample(s,1,ms);assert_eq!(e&A,0);if let Some(d)=d{assert_eq!(navigation_row(&[0],0,d),None);}}assert_eq!(input.sample(s,2,2001).1,0);s.left=(0.0,0.0);s.buttons=A;assert_eq!(input.sample(s,2,2002).1,A);assert_eq!(input.sample(s,2,2003).1,0);assert_eq!(navigation_row(&[0,1],0,(0,1)),Some(1));}
 #[test]fn audited_back_matrix_does_not_hide_content_or_fallback(){for(state,scene,kind)in[(0xd,0,Native::ModeList),(9,0,Native::OptionRows),(0x17,8,Native::OptionRows),(0x11,1,Native::CursorKeys)]{assert!(hide_back(state,scene,kind,true,0x80,0x80));assert!(!hide_back(state,scene,kind,false,0x80,0x80));assert!(!hide_back(state,scene,kind,true,0x80,0x10000));}assert!(!hide_back(7,5,Native::DialogCursor,true,0x80,0x80));assert!(!hide_back(1,0,Native::CursorKeys,true,0x80,0x80));}
}
