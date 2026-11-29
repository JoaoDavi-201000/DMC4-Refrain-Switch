// SPDX-License-Identifier: MPL-2.0
// Nintendo Switch port-specific source; developed under the LunarX Studios project identity.
/* MPL 2.0: https://mozilla.org/MPL/2.0/ */
//! Exact DMC4 1.05.01 native waits. Enabled only after executable bridge guards.
use crate::{Environment,dmc4_input::{Snapshot,A,B,PLUS,Layout}};
use super::{dmc4_input::{word,app_address},menu009};
#[derive(Clone,Copy,Debug,PartialEq,Eq)]
pub enum Class { Information, Story, SkipEnabledStory, TapDismissInstruction }
#[derive(Clone,Copy,Debug)]
pub struct Model {pub app:u32,pub class:Class,pub ready:bool,pub advance:bool,pub skip:u32,pub epoch:u64}
fn script_command(env:&Environment,app:u32,state:u32)->Option<(i32,u32,u32)> {
    let character=word(env,app+0x125c)?;let index=word(env,app+0x1d2c)?;
    if character>1||index>65535{return None;}
    let base=word(env,app+if state==0x15{0x2ea8}else{0x2ea4})?;
    let mut script=word(env,base.checked_add(character*4)?)?;
    if state==0x17 {let scene=word(env,app+0x1cec)?;if scene>32{return None;}script=word(env,script.checked_add(scene*4)?)?;}
    let position=script.checked_add(index*4)?;
    Some((word(env,position.checked_add(4)?)? as i32,word(env,position)?,script))
}
pub fn model(env:&Environment,layout:&Layout)->Option<Model> {
    if env.framework_state.uikit.dmc4_input.bridge_original.is_none(){return None;}
    let app=app_address(env)?;let state=word(env,app+0x1bc)?;let scene=word(env,app+0x1c8)?;
    let pad=layout.token as u32;
    if word(env,app+0xb0)!=Some(pad){return None;}
    let count=word(env,pad)?;let enabled=word(env,pad+8)?;let entries=word(env,pad+0x30)?;
    if count==0||count>32{return None;}
    // setDemoPad creates slot0/key10000 as a no-image full-screen catch-all.
    // This is a semantic action, never a fallback focus rectangle.
    let demo=enabled&1!=0&&word(env,entries)==Some(0x10000);
    if !demo&&!(state==0x13&&scene==9){return None;}
    let fade=word(env,app+0x2210)?;
    let (class,advance,skip,script_id)=if state==0x17&&scene==15&&word(env,app+0x1280)==Some(0)&&script_command(env,app,state).is_some_and(|(op,_,_)|op==-0x23) {
        // ST_MissionDraw selects SubWindowTutorialMessageDraw for mission 0
        // scene 15. SubDemoWindowExec's reached -0x23 waits on the full-screen
        // demo-pad key10000. Reject choices, absent text and timed animation.
        let message=word(env,app+0x29a8)?;
        if !demo||enabled&!(1|(1<<27))!=0||message<0x1000||word(env,app+0x1d18)?&0x800!=0{return None;}
        let (op,time,script)=script_command(env,app,state)?;
        if op!=-0x23||time>word(env,app+0x1cf4)?{return None;}
        if env.mem.get_bytes_fallible(crate::mem::ConstVoidPtr::from_bits(message),2).is_none(){return None;}
        (Class::TapDismissInstruction,true,0,script)
    }else if state==0x17&&scene==4 || state==0x13&&scene==9{
        (Class::Information,true,0,0)
    }else if state==0x15||state==0x17&&matches!(scene,0xd|15) {
        let command=script_command(env,app,state);
        let flags=word(env,app+0x1d18)?;
        if flags&0x800!=0{return None;}
        let advance=command.is_some_and(|(op,time,_)| time<=word(env,app+0x1cf4).unwrap_or(0) && (op==-0x23 || state==0x17&&op==-0x1c&&word(env,app+0x1280)==Some(0)))||state==0x17&&flags&0x400!=0;
        let skip=if state==0x17 {if command.is_some_and(|(op,_,_)|op!=-0x1c)&&count>27&&enabled&(1<<27)!=0&&word(env,entries+27*0x44)==Some(0x1000000) {0x1000000}else{0}}
          else {let binding=word(env,app+0xdd8).unwrap_or(0);if binding!=0&&layout.targets.iter().any(|t|menu009::key(env,layout,*t)==Some(binding)){binding}else{0}};
        (if skip!=0{Class::SkipEnabledStory}else{Class::Story},advance,skip,command.map_or(0,|(_,_,script)|script))
    }else{return None;};
    let epoch=menu009::epoch(env,pad);
    let _=script_id;
    Some(Model{app,class,ready:fade==0,advance,skip,epoch})
}
pub fn command(model:Model,edges:u32)->Option<(u32,&'static str,&'static str)> {
    if model.class==Class::TapDismissInstruction{return None;}
    if !model.ready{return None;}
    if edges&PLUS!=0&&model.skip!=0{return Some((model.skip,"PLUS","skip"));}
    if model.advance&&edges&(A|B)!=0{return Some((0x10000,if edges&A!=0{"A"}else{"B"},"continue"));}
    None
}
/// Consumed dialog presses stay blocked until physical release, including
/// after the guest closes the modal or changes page. Direction never confirms.
#[derive(Default)]
pub struct Gate {pub input:menu009::Input,pub blocked:u32,pub signature:Option<u64>}
impl Gate {
    pub fn sample(&mut self,s:Snapshot,epoch:u64,ms:u64)->u32 {
        self.blocked&=s.buttons;let(_,edges)=self.input.sample(s,epoch,ms);edges&!self.blocked
    }
    pub fn consume(&mut self,s:Snapshot){self.blocked|=s.buttons&(A|B|PLUS|crate::dmc4_input::X|crate::dmc4_input::Y|crate::dmc4_input::L|crate::dmc4_input::R|crate::dmc4_input::ZL|crate::dmc4_input::ZR);}
    pub fn gameplay(&mut self,mut s:Snapshot)->Snapshot{self.blocked&=s.buttons;s.buttons&=!self.blocked;s}
}
#[cfg(test)]mod tests{use super::*;
 fn m()->Model{Model{app:1,class:Class::Information,ready:true,advance:true,skip:0,epoch:1}}
 #[test]fn informational_edges_hold_release_gameplay_and_epoch(){for button in[A,B]{let mut g=Gate::default();let mut s=Snapshot{instance:Some(1),..Default::default()};g.sample(s,1,0);s.buttons=button;let e=g.sample(s,1,1);assert_eq!(command(m(),e).unwrap().0,0x10000);g.consume(s);for ms in[2,50,1000]{assert_eq!(command(m(),g.sample(s,1,ms)),None);assert_eq!(g.gameplay(s).buttons&button,0);}assert_eq!(command(m(),g.sample(s,2,1001)),None);s.buttons=0;g.sample(s,2,1002);g.gameplay(s);s.buttons=button;assert_eq!(command(m(),g.sample(s,2,1003)).unwrap().0,0x10000);}}
 #[test]fn directions_animation_and_scoped_skip(){for button in[crate::dmc4_input::UP,crate::dmc4_input::DOWN,crate::dmc4_input::LEFT,crate::dmc4_input::RIGHT]{assert_eq!(command(m(),button),None);}let mut v=m();v.advance=false;assert_eq!(command(v,A),None);v.skip=0x1000000;assert_eq!(command(v,PLUS).unwrap().0,0x1000000);v.ready=false;assert_eq!(command(v,PLUS|A|B),None);assert_eq!(command(m(),PLUS),None);}
}
