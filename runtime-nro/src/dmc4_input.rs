// SPDX-License-Identifier: MPL-2.0
// Nintendo Switch port-specific source; developed under the LunarX Studios project identity.
/* This Source Code Form is subject to the terms of the Mozilla Public
 * License, v. 2.0. https://mozilla.org/MPL/2.0/. */
//! DMC4 1.05.01 input data and deterministic touch lifecycle. No action names
//! are inferred: slot identities come from the game's CPad implementation.
use std::collections::BTreeMap;
pub type Point = (f32, f32);
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Snapshot { pub instance: Option<u32>, pub buttons: u32, pub left: Point, pub right: Point }
#[cfg(target_os="horizon")]
pub fn read_physical()->Snapshot {
    #[repr(C)] #[derive(Default)] struct Raw {connected:u32,generation:u32,buttons:u32,style:u32,lx:i32,ly:i32,rx:i32,ry:i32}
    unsafe extern "C" {fn touchHLE_switch_input_read(out:*mut Raw);}
    let mut raw=Raw::default();unsafe {touchHLE_switch_input_read(&mut raw);}
    let axis=|x:i32|(x as f32/32767.0).clamp(-1.0,1.0);
    Snapshot{instance:(raw.connected!=0).then_some(raw.generation),buttons:raw.buttons,left:(axis(raw.lx),axis(raw.ly)),right:(axis(raw.rx),axis(raw.ry))}
}
pub const A:u32=1; pub const B:u32=2; pub const X:u32=4; pub const Y:u32=8;
pub const L:u32=16; pub const R:u32=32; pub const ZL:u32=64; pub const ZR:u32=128;
pub const PLUS:u32=256; pub const MINUS:u32=512; pub const TAP:u32=1024;
pub const UP:u32=2048; pub const DOWN:u32=4096; pub const LEFT:u32=8192; pub const RIGHT:u32=16384;
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Target { pub slot:u8, pub center:Point, pub radius:f32 }
#[derive(Clone,Copy,Debug,Default)]
pub struct FocusVisual { pub center:Point,pub half:Point,pub circular:bool,pub pressed:bool }
#[derive(Default)]
pub struct Layout { pub targets:Vec<Target>, pub token:u64 }
impl Layout { pub fn get(&self, slot:u8)->Option<Target> { self.targets.iter().copied().find(|t|t.slot==slot) } }
#[derive(Default,Debug)]
pub struct Delta { pub down:BTreeMap<u8,Point>, pub moved:BTreeMap<u8,Point>, pub up:BTreeMap<u8,Point> }
#[derive(Default)]
pub struct Mapper {
    held:BTreeMap<u8,Point>, token:Option<(u64,u32)>,
    focus:Option<Target>, nav_direction:Option<(i8,i8)>, repeat_at:u64,
    started:Option<std::time::Instant>, last_buttons:u32, back:Option<Target>, options:Option<Target>, cursor:Point, cursor_initialized:bool,
}
pub fn deadzone(p:Point, dz:f32)->Point {
    if !p.0.is_finite() || !p.1.is_finite() {return (0.0,0.0);}
    let m=p.0.hypot(p.1).min(1.0); let dz=dz.clamp(0.0,0.95);
    if m<=dz || !m.is_finite() { return (0.0,0.0); }
    let raw=p.0.hypot(p.1); let scale=(m-dz)/(1.0-dz)/raw;
    (p.0*scale,p.1*scale)
}
pub fn inside(p:Point, bounds:(f32,f32,f32,f32))->bool {
    let (x,y,w,h)=bounds; p.0.is_finite()&&p.1.is_finite()&&w>0.0&&h>0.0&&p.0>=x&&p.1>=y&&p.0<x+w&&p.1<y+h
}
/// SDL mouse window coordinates -> drawable viewport -> unrotated UIKit
/// screen. Normalized touch coordinates must first use drawable dimensions.
pub fn host_to_guest(p:Point, window:Point, drawable:Point, viewport:(f32,f32,f32,f32), rotation:u8)->Option<Point> {
    if window.0<=0.0||window.1<=0.0{return None;}
    let p=(p.0*drawable.0/window.0,p.1*drawable.1/window.1);
    if !inside(p,viewport){return None;}
    let (x,y,w,h)=viewport; let (u,v)=((p.0-x)/w,(p.1-y)/h);
    let (u,v)=match rotation {1=>(1.0-u,1.0-v),2=>(1.0-v,u),3=>(v,1.0-u),_=>(u,v)};
    Some(((u*320.0).clamp(0.0,319.999),(v*480.0).clamp(0.0,479.999)))
}
/// Prefer actionable regions over full-screen background/start catch-alls.
pub fn menu_targets(layout:&Layout)->Vec<Target>{
    let small=layout.targets.iter().any(|t|t.slot<19 && t.radius<120.0);
    layout.targets.iter().copied().filter(|t|t.slot<19 && (!small || t.radius<120.0)).collect()
}
fn resolve_focus(old:Option<Target>,targets:&[Target])->Target {
    if let Some(old)=old {
        if let Some(t)=targets.iter().find(|t|t.slot==old.slot && (t.center.0-old.center.0).hypot(t.center.1-old.center.1)<48.0){return *t;}
        return *targets.iter().min_by(|a,b|((a.center.0-old.center.0).hypot(a.center.1-old.center.1)).total_cmp(&((b.center.0-old.center.0).hypot(b.center.1-old.center.1))).then(a.slot.cmp(&b.slot))).unwrap();
    }
    *targets.iter().min_by(|a,b|a.center.1.total_cmp(&b.center.1).then(a.center.0.total_cmp(&b.center.0)).then(a.slot.cmp(&b.slot))).unwrap()
}
fn navigation(s:Snapshot)->Option<(i8,i8)>{
    let (x,y)=((s.buttons&RIGHT!=0) as i8-(s.buttons&LEFT!=0) as i8,(s.buttons&DOWN!=0) as i8-(s.buttons&UP!=0) as i8);
    if x!=0 || y!=0 {return Some(if x!=0{(x,0)}else{(0,y)});}
    if !s.left.0.is_finite()||!s.left.1.is_finite(){return None;}
    if s.left.0.abs().max(s.left.1.abs())<0.55{return None;}
    Some(if s.left.0.abs()>s.left.1.abs(){(if s.left.0>0.0{1}else{-1},0)}else{(0,if s.left.1>0.0{1}else{-1})})
}
fn spatial(from:Target,targets:&[Target],dir:(i8,i8))->Target{
    let score=|t:&Target|{let(x,y)=(t.center.0-from.center.0,t.center.1-from.center.1);let forward=x*dir.0 as f32+y*dir.1 as f32;let cross=(x*dir.1 as f32-y*dir.0 as f32).abs();(forward>1.0).then(||x.hypot(y)*(1.0+3.0*cross/forward))};
    targets.iter().filter_map(|t|score(t).map(|s|(*t,s))).min_by(|(a,x),(b,y)|x.total_cmp(y).then(a.slot.cmp(&b.slot))).map_or(from,|(t,_)|t)
}
impl Mapper {
    pub(crate) fn pointer_position(&self)->Point {if !self.cursor_initialized{(240.0,160.0)}else{self.cursor}}
    pub(crate) fn set_pointer_position(&mut self,p:Point){self.cursor=p;self.cursor_initialized=true;}

    pub fn menu_disarm(&mut self,buttons:u32){self.last_buttons=buttons;}
    pub fn forget(&mut self,id:u8) { self.held.remove(&id); }
    pub fn clear(&mut self)->Delta {
        self.token=None; self.nav_direction=None; self.focus=None;
        Delta { up:std::mem::take(&mut self.held),..Delta::default() }
    }
    pub fn focused(&self)->Option<Target>{self.focus}
    pub fn menu_actions(&mut self,back:Option<Target>,options:Option<Target>){self.back=back;self.options=options;}
    pub fn update(&mut self, input:Snapshot, layout:&Layout, active:bool)->Delta {
        let now=std::time::Instant::now();let start=*self.started.get_or_insert(now);
        self.update_at(input,layout,active,now.duration_since(start).as_millis() as u64)
    }
    pub fn update_at(&mut self, input:Snapshot, layout:&Layout, active:bool,ms:u64)->Delta {
        let Some(instance)=input.instance.filter(|_|active) else{return self.clear();};
        let token=(layout.token,instance);
        if self.token.is_some_and(|old|old!=token) {
            // End on the old target first; re-arm on the next sample.
            self.last_buttons=input.buttons;
            return self.clear();
        }
        self.token=Some(token);
        let mut wanted=BTreeMap::new();
        let left=deadzone(input.left,0.18);
        if let Some(t)=layout.get(29) {
            if left!=(0.0,0.0) { wanted.insert(19,(t.center.0+left.0*t.radius*0.7,t.center.1+left.1*t.radius*0.7)); }
            for (mask,slot) in [(X,21),(A,25),(B|ZR,24),(Y|ZL,23),(L|R,26),(PLUS,27),(MINUS,22)] {
                if input.buttons&mask!=0 { if let Some(t)=layout.get(slot){wanted.insert(slot,t.center);} }
            }
        } else {
            let menu:Vec<Target>=menu_targets(layout);
            if !menu.is_empty() {
                self.focus=Some(resolve_focus(self.focus,&menu));
                let direction=navigation(input);
                if let Some(dir)=direction {
                    if self.nav_direction!=Some(dir) || ms>=self.repeat_at {
                        self.focus=Some(spatial(self.focus.unwrap(),&menu,dir));
                        self.repeat_at=ms+if self.nav_direction!=Some(dir){350}else{120};
                    }
                }
                self.nav_direction=direction;
                // One activation per press. Holding a button retains the same
                // touch until release, so slow guest polling cannot miss it.
                if input.buttons&A!=0 {
                    if self.last_buttons&A==0 {wanted.insert(60,self.focus.unwrap().center);}
                    else if let Some(p)=self.held.get(&60){wanted.insert(60,*p);}
                }
                for(mask,id,target)in [(B,61,self.back),(PLUS,63,self.options)] {
                    if input.buttons&mask!=0 {
                        if self.last_buttons&mask==0 {if let Some(t)=target{wanted.insert(id,t.center);}}
                        else if let Some(p)=self.held.get(&id){wanted.insert(id,*p);}
                    }
                }
            } else {self.nav_direction=None;}
        }
        self.last_buttons=input.buttons;
        // Optional right-stick absolute touch/drag. This is not a camera claim.
        let right=deadzone(input.right,0.18);
        if right!=(0.0,0.0) { self.cursor=((240.0+right.0*239.0).clamp(1.0,479.0),(160.0+right.1*159.0).clamp(1.0,319.0)); self.cursor_initialized=true; }
        else if !self.cursor_initialized {self.cursor=(240.0,160.0);self.cursor_initialized=true;}
        if input.buttons&TAP!=0 {wanted.insert(62,self.cursor);}
        wanted.retain(|_,p|inside(*p,(0.0,0.0,480.0,320.0)));
        let mut result=Delta::default();
        for (&id,&point) in &self.held { if !wanted.contains_key(&id){result.up.insert(id,point);} }
        for (&id,&point) in &wanted { match self.held.get(&id) {None=>{result.down.insert(id,if id==19{layout.get(29).map_or(point,|t|t.center)}else{point});},Some(old) if old!=&point=>{result.moved.insert(id,point);},_=>{}} }
        // The UIKit fallback starts the analog touch at its real center,
        // then moves on the following poll. ID 19 represents CPad slot 29.
        for (&id,&point) in &result.down {if id==19{wanted.insert(id,point);}}
        self.held=wanted; result
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    fn layout()->Layout {Layout{token:1,targets:[29,21,22,23,24,25,26,27].into_iter().map(|slot|Target{slot,center:(if slot==29{80.0}else{360.0},240.0),radius:40.0}).collect()}}
    #[test] fn simultaneous_movement_actions_edges_and_aliases(){let mut m=Mapper::default();let mut s=Snapshot{instance:Some(7),buttons:X|L,left:(0.8,0.2),..Default::default()};let d=m.update(s,&layout(),true);assert_eq!(d.down.len(),3);assert_eq!(m.update(s,&layout(),true).down.len(),0);s.buttons=X|R;assert!(m.update(s,&layout(),true).up.is_empty());s.buttons=0;assert_eq!(m.update(s,&layout(),true).up.len(),2);s.left=(0.0,0.0);assert_eq!(m.update(s,&layout(),true).up.len(),1);assert!(m.clear().up.is_empty());}
    #[test] fn focus_disconnect_window_and_orientation_transition(){let mut m=Mapper::default();let s=Snapshot{instance:Some(7),buttons:A,..Default::default()};assert_eq!(m.update(s,&layout(),true).down.len(),1);let mut l=layout();l.token=2;assert_eq!(m.update(s,&l,true).up.len(),1);assert_eq!(m.update(s,&l,true).down.len(),1);assert_eq!(m.update(s,&l,false).up.len(),1);assert!(m.update(s,&l,false).down.is_empty());assert_eq!(m.update(s,&l,true).down.len(),1);assert_eq!(m.update(Snapshot::default(),&l,true).up.len(),1);}
    #[test] fn deadzone_magnitude_and_nan(){assert_eq!(deadzone((0.1,0.0),0.18),(0.0,0.0));assert!((deadzone((0.59,0.0),0.18).0-0.5).abs()<0.0001);assert_eq!(deadzone((f32::NAN,0.0),0.18),(0.0,0.0));assert!(deadzone((1.0,1.0),0.18).0.hypot(deadzone((1.0,1.0),0.18).1)<=1.00001);}
    #[test] fn viewport_corners_center_hidpi_and_all_targets(){let vp=(100.0,0.0,1080.0,720.0);for p in [(100.0,0.0),(1179.0,0.0),(100.0,719.0),(1179.0,719.0),(640.0,360.0)]{let q=host_to_guest(p,(1280.0,720.0),(1280.0,720.0),vp,2).unwrap();assert!(inside(q,(0.0,0.0,320.0,480.0)));assert_eq!(Some(q),host_to_guest((p.0/2.0,p.1/2.0),(640.0,360.0),(1280.0,720.0),vp,2));}assert_eq!(host_to_guest((640.0,360.0),(1280.0,720.0),(1280.0,720.0),vp,2),Some((160.0,240.0)));assert!(host_to_guest((99.0,0.0),(1280.0,720.0),(1280.0,720.0),vp,2).is_none());for t in layout().targets {let p=(100.0+t.center.0/480.0*1080.0,t.center.1/320.0*720.0);assert!(inside(host_to_guest(p,(1280.0,720.0),(1280.0,720.0),vp,2).unwrap(),(0.0,0.0,320.0,480.0)));}}
    #[test] fn menu_navigation_and_press_release(){let mut m=Mapper::default();let l=Layout{token:1,targets:vec![Target{slot:0,center:(50.0,50.0),radius:10.0},Target{slot:1,center:(100.0,100.0),radius:10.0}]};let mut s=Snapshot{instance:Some(1),buttons:DOWN,..Default::default()};m.update(s,&l,true);s.buttons=A;assert_eq!(m.update(s,&l,true).down.get(&60),Some(&(100.0,100.0)));assert!(m.update(s,&l,true).down.is_empty());s.buttons=0;assert_eq!(m.update(s,&l,true).up.len(),1);}
}

#[cfg(test)]mod single_target010{use super::*;
 #[test]fn directions_and_repeat_never_generate_touch_then_a_once(){
  let mut m=Mapper::default();let l=Layout{token:91,targets:vec![Target{slot:0,center:(240.0,160.0),radius:20.0}]};let mut s=Snapshot{instance:Some(1),..Default::default()};m.update(s,&l,true);
  for buttons in[UP,DOWN,LEFT,RIGHT]{s.buttons=buttons;let d=m.update(s,&l,true);assert!(d.down.is_empty()&&d.moved.is_empty()&&d.up.is_empty());}
  s.buttons=0;s.left=(0.0,1.0);for _ in 0..100{m.repeat_at=0;assert!(m.update(s,&l,true).down.is_empty());}
  let l2=Layout{token:92,targets:l.targets.clone()};m.menu_disarm(s.buttons);assert!(m.update(s,&l2,true).down.is_empty());
  s.left=(0.0,0.0);s.buttons=A;assert_eq!(m.update(s,&l2,true).down.len(),1);assert!(m.update(s,&l2,true).down.is_empty());s.buttons=0;assert_eq!(m.update(s,&l2,true).up.len(),1);
 }
}

#[cfg(test)]mod pointer_position100_tests {
 use super::*;
 #[test]fn release100_valid_zero_corner_survives_reset_and_epoch(){
 let mut m=Mapper::default();assert_eq!(m.pointer_position(),(240.0,160.0));m.set_pointer_position((0.0,0.0));assert_eq!(m.pointer_position(),(0.0,0.0));m.menu_disarm(A);m.clear();assert_eq!(m.pointer_position(),(0.0,0.0));
 }
}

#[cfg(test)]mod release150_tests {
 use super::*;
 fn l()->Layout{Layout{token:150,targets:[21,23,24,25,26,27,29].into_iter().map(|slot|Target{slot,center:(if slot==26{100.0}else{300.0},100.0),radius:20.0}).collect()}}
 #[test]fn move_each_function_and_single_aggregated_special_lifecycle(){
  for(button,slot)in[(B,24),(Y,23),(X,21),(A,25),(L,26),(R,26),(L|R,26)]{
   let mut m=Mapper::default();let mut s=Snapshot{instance:Some(1),buttons:button,left:(0.9,0.1),..Default::default()};
   let d=m.update(s,&l(),true);assert_eq!(d.down.len(),2);assert!(d.down.contains_key(&slot));
   for _ in 0..50{assert!(m.update(s,&l(),true).down.is_empty());}
   s.buttons=0;assert_eq!(m.update(s,&l(),true).up.len(),1);s.left=(0.0,0.0);assert_eq!(m.update(s,&l(),true).up.len(),1);
  }
 }
 #[test]fn sword_accelerator_alias_transfer_disconnect_and_disabled_target(){
  let mut m=Mapper::default();let mut s=Snapshot{instance:Some(1),buttons:X|L,..Default::default()};let d=m.update(s,&l(),true);assert_eq!(d.down.len(),2);assert!(d.down.contains_key(&21)&&d.down.contains_key(&26));
  s.buttons=X|R;let d=m.update(s,&l(),true);assert!(d.down.is_empty()&&d.up.is_empty());
  s.buttons=X|L|R;assert!(m.update(s,&l(),true).down.is_empty());assert_eq!(m.update(Snapshot::default(),&l(),true).up.len(),2);
  let mut no=l();no.targets.retain(|t|t.slot!=26);assert!(!m.update(s,&no,true).down.contains_key(&26));
 }
}
