// SPDX-License-Identifier: MPL-2.0
// Nintendo Switch port-specific contributions by JJ(João).
//! A launch-local host selector. No preferences, guest clock or frame limiter.
use crate::dmc4_input::{Snapshot,Point,A};
#[derive(Default,Clone,Copy,Debug,PartialEq,Eq)]
pub(crate) enum GameplayCadence {#[default] Hz13,Hz26}
pub(crate) const ROWS:[(f32,f32,f32,f32);2]=[(36.0,112.0,408.0,60.0),(36.0,198.0,408.0,60.0)];
/// Host screen is landscape even before the guest requests its orientation.
pub(crate) fn viewport((w,h):(u32,u32))->(u32,u32,u32,u32){let vw=w.min(h.saturating_mul(3)/2);let vh=h.min(w.saturating_mul(2)/3);((w-vw)/2,(h-vh)/2,vw,vh)}
pub(crate) fn choice(p:Point)->Option<GameplayCadence>{ROWS.iter().position(|&r|crate::dmc4_input::inside(p,r)).map(|i|if i==0{GameplayCadence::Hz13}else{GameplayCadence::Hz26})}
pub(crate) struct Selector {pub point:Point,pub selected:Option<GameplayCadence>,previous:u32,armed:bool}
impl Default for Selector {fn default()->Self{Self{point:(60.0,142.0),selected:None,previous:0,armed:false}}}
pub(crate) fn neutral(s:Snapshot)->bool{s.buttons==0&&crate::dmc4_input::deadzone(s.left,0.18)==(0.0,0.0)&&crate::dmc4_input::deadzone(s.right,0.18)==(0.0,0.0)}
impl Selector {
 pub fn sample(&mut self,s:Snapshot,dt:f32)->bool {
  if self.selected.is_some(){self.previous=s.buttons;return neutral(s);}
  if !self.armed{self.previous=s.buttons;self.armed=neutral(s);return false;}
  self.point=crate::frameworks::uikit::dmc4_input::cursor_motion200(self.point,s,dt);
  if s.buttons&A!=0&&self.previous&A==0{self.selected=choice(self.point);}
  self.previous=s.buttons;false
 }
}
/// Pre-rendered host-only high-resolution texture; input geometry remains 480x320.
#[cfg(target_os="horizon")]
pub(crate) fn image()->crate::image::Image {
    const W: usize = 1440;
    const H: usize = 960;
    let encoded=include_bytes!(concat!(env!("OUT_DIR"),"/cadence200.rle"));
    let mut pixels=Vec::<[u8;4]>::with_capacity(W*H);
    let mut runs=encoded.chunks_exact(6);
    for run in &mut runs {
        let count=u16::from_le_bytes([run[0],run[1]]) as usize;
        assert!(count>0 && count<=W*H-pixels.len());
        pixels.resize(pixels.len()+count,[run[2],run[3],run[4],run[5]]);
    }
    assert!(runs.remainder().is_empty() && pixels.len()==W*H);
    crate::image::Image::from_pixel_vec(pixels.into_flattened(),(W as u32,H as u32))
}
#[cfg(test)]mod tests {
 use super::*;use crate::dmc4_input::*;
 fn s(b:u32,left:Point)->Snapshot{Snapshot{instance:Some(1),buttons:b,left,..Default::default()}}
 #[test]fn landscape_host_viewport_is_independent_of_guest_rotation(){assert_eq!(viewport((1280,720)),(100,0,1080,720));assert_eq!(viewport((1920,1080)),(150,0,1620,1080));assert_eq!(viewport((480,320)),(0,0,480,320));}
 #[test]fn every_launch_default13_no_persistence(){let mut a=Selector::default();a.selected=Some(GameplayCadence::Hz26);let b=Selector::default();assert_eq!(b.selected,None);assert_eq!(choice(b.point),Some(GameplayCadence::Hz13));}
 #[test]fn dpad_and_analog_move_existing_cursor(){for input in[s(DOWN,(0.0,0.0)),s(0,(0.0,1.0))]{let mut st=Selector::default();st.sample(s(0,(0.0,0.0)),0.0);let start=st.point;st.sample(input,0.1);assert!(st.point.1>start.1);assert_eq!(st.selected,None);}}
 #[test]fn a_selects_current_row_13_and_26_not_highlight_shortcut(){for (p,v)in[((60.0,142.0),GameplayCadence::Hz13),((60.0,228.0),GameplayCadence::Hz26)]{let mut st=Selector::default();st.sample(s(0,(0.0,0.0)),0.0);st.point=p;assert!(!st.sample(s(A,(0.0,0.0)),0.1));assert_eq!(st.selected,Some(v));}assert_eq!(choice((10.0,10.0)),None);}
 #[test]fn ignored_buttons_do_not_choose_or_exit(){for b in[B,PLUS,MINUS,L,R,ZL,ZR]{let mut st=Selector::default();st.sample(s(0,(0.0,0.0)),0.0);for _ in 0..50{assert!(!st.sample(s(b,(0.0,0.0)),0.1));assert_eq!(st.selected,None);assert_eq!(st.point,(60.0,142.0));}}}
 #[test]fn handoff_requires_release_all_buttons_and_sticks(){let mut st=Selector::default();st.sample(s(A,(0.0,0.0)),0.0);assert_eq!(st.selected,None);st.sample(s(0,(0.0,0.0)),0.0);st.sample(s(A,(0.0,0.0)),0.0);for input in[s(A,(0.0,0.0)),s(B,(0.0,0.0)),s(DOWN,(0.0,0.0)),s(0,(1.0,0.0))]{assert!(!st.sample(input,0.1));}assert!(st.sample(s(0,(0.0,0.0)),0.1));assert_eq!(st.selected,Some(GameplayCadence::Hz13));}
}
