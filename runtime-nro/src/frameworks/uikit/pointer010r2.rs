// SPDX-License-Identifier: MPL-2.0
// Nintendo Switch port-specific source; developed under the LunarX Studios project identity.
/* MPL 2.0: https://mozilla.org/MPL/2.0/ */
//! One UI direction route: move the existing Mapper cursor, then send UIKit
//! VirtualCursor touches. Native menu models are only semantic B/+ helpers.
use crate::{Environment,dmc4_input::{self,Snapshot,Layout,Point,A,B,PLUS,UP,DOWN,LEFT,RIGHT},frameworks::core_graphics::{CGPoint,CGRect},objc::{id,msg,nil},window::{Event,FingerId}};
use super::{dmc4_input::{word,app_address},menu009,dialog010r1,options010r1};
use std::collections::HashMap;
#[derive(Default,Clone,Copy,Debug,PartialEq,Eq)]pub enum Mode{#[default]Gameplay,Ui,Modal,TouchFallback,Transient}
#[derive(Default)]pub struct State{pub mode:Mode,epoch:Option<u64>,last_us:Option<u64>,previous:u32,blocked:u32,pub held:Option<Point>,last_log_us:u64,stable_since:Option<(u64,u64)>,pub visible:bool,death_back_held:bool,instruction_up_pending:bool}
#[derive(Default,Debug)]pub struct Change{pub down:bool,pub moved:bool,pub up:Option<Point>,pub edges:u32,pub changed:bool}
pub fn motion(p:Point,s:Snapshot,elapsed:f32)->Point{
 let analog=dmc4_input::deadzone(s.left,0.18);
 let digital=(if s.buttons&RIGHT!=0{1.0f32}else{0.0}-if s.buttons&LEFT!=0{1.0f32}else{0.0},if s.buttons&DOWN!=0{1.0f32}else{0.0}-if s.buttons&UP!=0{1.0f32}else{0.0});
 let n=digital.0.hypot(digital.1);let v=if n>0.0{(digital.0/n*140.0,digital.1/n*140.0)}else{(analog.0*280.0,analog.1*280.0)};
 let dt=if elapsed.is_finite(){elapsed.clamp(0.0,0.10)}else{0.0};
 ((p.0+v.0*dt).clamp(0.0,479.999),(p.1+v.1*dt).clamp(0.0,319.999))
}
impl State{
 /// Presentation is separate from touch coordinates/ownership. Transient
 /// owners cannot flash a pointer, and one-action notices use semantic A/B.
 pub fn presentation(&mut self,eligible:bool,epoch:u64,us:u64)->bool{
  if !eligible{self.stable_since=None;self.visible=false;return false;}
  let start=match self.stable_since{Some((e,t))if e==epoch=>t,_=>{self.stable_since=Some((epoch,us));us}};
  self.visible=us.saturating_sub(start)>=120_000;self.visible
 }
 pub fn sample(&mut self,s:Snapshot,mode:Mode,epoch:u64,us:u64,p:&mut Point,clickable:bool,semantic:bool)->Change{
  let changed=self.epoch!=Some(epoch)||self.mode!=mode;let mut c=Change{changed,..Default::default()};
  if changed{c.up=self.held.take();self.blocked|=s.buttons&(A|B|PLUS);self.previous=s.buttons;self.last_us=Some(us);self.epoch=Some(epoch);self.mode=mode;}
  self.blocked&=s.buttons;c.edges=s.buttons&!self.previous&!self.blocked;self.previous=s.buttons;
  let elapsed=self.last_us.replace(us).map_or(0.0,|t|us.saturating_sub(t)as f32/1_000_000.0);
  if !matches!(mode,Mode::Ui|Mode::Modal){if c.up.is_none(){c.up=self.held.take();}return c;}
  let old=*p;*p=motion(*p,s,elapsed);
  if semantic{if c.up.is_none(){c.up=self.held.take();}self.blocked|=s.buttons&(A|B|PLUS);return c;}
  if s.buttons&A==0{if c.up.is_none(){c.up=self.held.take().map(|_|*p);}}
  else if self.blocked&A==0{
   if self.held.is_some(){if clickable{self.held=Some(*p);c.moved=old!=*p;}else{c.up=self.held.take();self.blocked|=A;}}
   else if c.edges&A!=0{if clickable{self.held=Some(*p);c.down=true;}else{self.blocked|=A;}}
  }c
 }
}
pub fn mode(controller:bool,combat:bool,interactive:bool,modal:bool)->Mode{if !controller{Mode::TouchFallback}else if modal{Mode::Modal}else if interactive&&!combat{Mode::Ui}else{Mode::Gameplay}}
/// ST_MissionLoop scene0x0b has SubContinueLoop and two original no-image
/// rectangles: slot1/key1 Continue, slot2/key2 Give Up. Read live shapes only.
/// SubContinueLoop selects on the first touch and confirms an already selected
/// option on a fresh touch; no host write bypasses that original behavior.
pub fn gameover150(env:&Environment,layout:&Layout)->Option<(bool,dmc4_input::Target)> {
 if env.framework_state.uikit.dmc4_input.bridge_original.is_none(){return None;}
 let app=app_address(env)?;
 if word(env,app+0x1bc)!=Some(0x17)||word(env,app+0x1c8)!=Some(0xb)||word(env,app+0xb0)!=Some(layout.token as u32){return None;}
 let cont=layout.get(1)?;let back=layout.get(2)?;
 if super::dmc4_input::target_key(env,layout,cont)!=Some(1)||super::dmc4_input::target_key(env,layout,back)!=Some(2){return None;}
 let ready=word(env,app+0x1288)==Some(2)&&word(env,app+0x2210)==Some(0)&&word(env,app+0x2220)==Some(200)&&(env.mem.get_bytes_fallible(crate::mem::ConstVoidPtr::from_bits(app+0x2c78),1)==Some(&[0][..])||word(env,app+0x174)==Some(1));
 Some((ready,back))
}
/// ST_LoadLoop scene0x14 owns a two-choice autosave modal. Its live
/// no-image keys and transition flag, rather than generic UI eligibility,
/// define readiness. Drawing/message progress must not reset its owner epoch.
pub fn autosave200(env:&Environment,layout:&Layout)->Option<bool>{
 if env.framework_state.uikit.dmc4_input.bridge_original.is_none(){return None;}
 let app=app_address(env)?;
 if word(env,app+0x1bc)!=Some(1)||word(env,app+0x1c8)!=Some(0x14)||word(env,app+0xb0)!=Some(layout.token as u32){return None;}
 let yes=layout.get(0)?;let no=layout.get(1)?;
 if super::dmc4_input::target_key(env,layout,yes)!=Some(0x80000)||super::dmc4_input::target_key(env,layout,no)!=Some(0x100000){return None;}
 Some(word(env,app+0x1378)==Some(0)&&word(env,app+0x2210)==Some(0)&&word(env,app+0x1d4).is_some_and(|v|v<2))
}
fn rotation(env:&Environment)->u8{use crate::window::DeviceOrientation::*;env.window.as_ref().map_or(2,|w|match w.current_rotation(){Portrait=>0,PortraitUpsideDown=>1,LandscapeLeft=>2,LandscapeRight=>3})}
fn screen_point(env:&mut Environment,window:id,view:id,p:Point)->Option<(Point,id,bool)>{
 let bounds:CGRect=msg![env;view bounds];
 let local=if (bounds.size.width-480.0).abs()<1.0&&(bounds.size.height-320.0).abs()<1.0{p}else{
  let rotation=rotation(env);
  let q=dmc4_input::host_to_guest(p,(480.0,320.0),(480.0,320.0),(0.0,0.0,480.0,320.0),rotation)?;
  (q.0/320.0*bounds.size.width,q.1/480.0*bounds.size.height)
 };
 let screen:CGPoint=msg![env;view convertPoint:(CGPoint{x:local.0,y:local.1}) toView:nil];
 let q:CGPoint=msg![env;window convertPoint:screen fromWindow:nil];
 let inside:bool=msg![env;window pointInside:q withEvent:nil];if !inside{return None;}
 let receiver:id=msg![env;window hitTest:q withEvent:nil];if receiver==nil{return None;}
 // The CPad belongs to the game view itself. An interactive child/modal
 // owns raw UIKit touches, but must not borrow underlying CPad hover/gameplay.
 let game_owner=receiver==view;
 Some(((screen.x,screen.y),receiver,game_owner))
}
/// Inverse of screen_point: UIKit screen -> the same guest landscape.
/// Only the proven controller pause rectangle is blocked, never global touch.
pub fn pause_touch_blocked150(env:&mut Environment,p:Point)->bool {
 if env.bundle.bundle_identifier()!="jp.co.capcom.devil4us"||env.framework_state.uikit.dmc4_input.bridge_original.is_none()||!env.framework_state.uikit.dmc4_input.hud_visibility.console(){return false;}
 let scene=super::dmc4_input::scene_info(env);
 if !super::console010r2::pause_hit_context(scene.0,scene.1){return false;}
 let Some((_,v))=env.framework_state.uikit.dmc4_input.target.or_else(||super::ui_view::dmc4_active_target(env))else{return false;};
 let q:CGPoint=msg![env;v convertPoint:(CGPoint{x:p.0,y:p.1}) fromView:nil];
 let bounds:CGRect=msg![env;v bounds];
 let landscape=if (bounds.size.width-480.0).abs()<1.0&&(bounds.size.height-320.0).abs()<1.0{(q.x,q.y)}else{
  if bounds.size.width<=0.0||bounds.size.height<=0.0{return false;}
  let (u,v)=(q.x/bounds.size.width,q.y/bounds.size.height);
  let (x,y)=match rotation(env){1=>(1.0-u,1.0-v),2=>(v,1.0-u),3=>(1.0-v,u),_=>(u,v)};(x*480.0,y*320.0)
 };
 if super::console010r2::hidden_point(scene.0,scene.1,landscape){return true;}
 let Some(l)=super::dmc4_input::live_layout(env)else{return false;};
 l.get(27).is_some_and(|target|contains(super::dmc4_input::focus_visual(env,&l,target,false),landscape))
}
pub fn contains(f:crate::dmc4_input::FocusVisual,p:Point)->bool{if f.circular{let x=(p.0-f.center.0)/f.half.0.max(1.0);let y=(p.1-f.center.1)/f.half.1.max(1.0);x*x+y*y<=1.0}else{(p.0-f.center.0).abs()<=f.half.0&&(p.1-f.center.1).abs()<=f.half.1}}
#[cfg(test)]
pub fn hover(env:&Environment,app:u32,l:&Layout,p:Point,pressed:bool,console:bool)->(Option<crate::dmc4_input::FocusVisual>,Option<dmc4_input::Target>,bool){
 let scene=super::dmc4_input::scene_info(env);let mut hidden=console&&(super::console010r2::hidden_point(scene.0,scene.1,p)||super::console010r2::soft_hidden_point(env,app,p));let mut found=None;
 for &t in &l.targets{let f=super::dmc4_input::focus_visual(env,l,t,pressed);if !contains(f,p){continue;}
  if console&&super::console010r2::hidden(env,app,l,t){hidden=true;continue;}
  if t.slot>=19||f.half.0>=240.0||f.half.1>=160.0||t.radius>=120.0{continue;}
  if f.center.0-f.half.0<0.0||f.center.1-f.half.1<0.0||f.center.0+f.half.0>480.0||f.center.1+f.half.1>320.0{continue;}
  if word(env,app+0x2210)!=Some(0){continue;}
  if found.as_ref().is_none_or(|(old,_) : &(crate::dmc4_input::FocusVisual,dmc4_input::Target)|f.half.0*f.half.1<old.half.0*old.half.1){found=Some((f,t));}
 }
 // A hidden frontmost region cannot be guessed through to another CPad item.
 if hidden{(None,None,true)}else{(found.map(|x|x.0),found.map(|x|x.1),false)}
}
fn release(env:&mut Environment){let tap=std::mem::take(&mut env.framework_state.uikit.dmc4_input.pointer.instruction_up_pending);let count=super::ui_touch::release_dmc4_synthetic(env);env.framework_state.uikit.dmc4_input.held_screen.clear();if tap{crate::log::write_line(&format!("UI100_TAP_DISMISS: phase=up released_touches={count} old_owner_preserved=true"));}}
pub fn handle(env:&mut Environment,snapshot:Snapshot,target:Option<(id,id)>,layout:&Layout)->bool{
 if env.framework_state.uikit.dmc4_input.pointer.instruction_up_pending{release(env);}
 let scene=super::dmc4_input::scene_info(env);let app=app_address(env).unwrap_or(0);
 let target=target.or_else(||super::ui_view::dmc4_pointer_window(env));
 let raw_epoch=menu009::epoch(env,layout.token as u32);let dialog=dialog010r1::model(env,layout);
 let native=menu009::model(env);let center_hit=target.and_then(|(w,v)|screen_point(env,w,v,(240.0,160.0)));let center_owner=center_hit.is_some_and(|x|x.2);
 let combat=scene.0==0x17&&matches!(scene.1,0|1)&&layout.get(29).is_some()&&dialog.is_none()&&native.is_none()&&center_owner;
 let autosave_context=(scene.0,scene.1)==(1,0x14);
 let autosave_ready=autosave200(env,layout)==Some(true)&&center_owner;
 let death_context=(scene.0,scene.1)==(0x17,0xb);
 let death=gameover150(env,layout).filter(|_|center_owner);
 let death_ready=death.is_some_and(|d|d.0);
 let loading=if autosave_context{!autosave_ready}else if death_context{!death_ready}else{(matches!(scene.0,0|1|0x16|0x1f|0x20|u32::MAX)&&!menu009::actionable_state(scene.0,scene.1))||(scene.0==0x17&&!matches!(scene.1,0|1|4|7|8|0xd)&&dialog.is_none()&&native.is_none())};
 let current=if snapshot.instance.is_some()&&loading{Mode::Transient}else if snapshot.instance.is_some()&&autosave_ready{Mode::Ui}else{mode(snapshot.instance.is_some(),combat,target.is_some()&&!loading,dialog.is_some())};
 if current==Mode::Gameplay{
  if env.framework_state.uikit.dmc4_input.pointer.mode!=Mode::Gameplay{
   release(env);let st=&mut env.framework_state.uikit.dmc4_input;st.pointer.held=None;st.pointer.mode=Mode::Gameplay;st.pointer.epoch=None;st.pointer.last_us=None;st.pointer.presentation(false,0,0);st.dialog.consume(snapshot);
  }
  if let Some(w)=env.window.as_mut(){w.set_dmc4_pointer(None);w.set_dmc4_menu_focus(None);}return false;
 }
 let us=env.startup_time.elapsed().as_micros()as u64;
 let owner=target.map_or(0,|(w,v)|u64::from(w.to_bits())^u64::from(v.to_bits()).rotate_left(32));
 // Avoid epochs based on pointer position, selection, timing or transient draw
 // geometry. Only screen/page/owner/live bindings change touch ownership.
 let mut epoch=owner^u64::from(scene.0).rotate_left(11)^u64::from(scene.1).rotate_left(17)^u64::from(snapshot.instance.unwrap_or(u32::MAX)).rotate_left(29)^layout.token^u64::from(rotation(env))^center_hit.map_or(0,|r|u64::from(r.1.to_bits()).rotate_left(37));
 if !autosave_context{for off in[0x1368,0x136c,0x11c0,0x1d2c,0x29a8]{if scene.0==5&&off==0x1368{continue;}epoch=epoch.rotate_left(7)^u64::from(word(env,app+off).unwrap_or(0));}}
 for t in &layout.targets{epoch=epoch.rotate_left(7)^u64::from(t.slot)^u64::from(super::dmc4_input::target_key(env,layout,*t).unwrap_or(0));}
 if let Some(entries)=word(env,layout.token as u32+0x30){for t in &layout.targets{let e=entries+u32::from(t.slot)*0x44;for off in[0x30,0x40]{epoch=epoch.rotate_left(11)^u64::from(word(env,e+off).unwrap_or(0));}}}
 let console=snapshot.instance.is_some()||env.framework_state.uikit.dmc4_input.hud_visibility.console();
 let mut point=env.framework_state.uikit.dmc4_input.mapper.pointer_position();
 let elapsed=env.framework_state.uikit.dmc4_input.pointer.last_us.map_or(0.0,|t|us.saturating_sub(t)as f32/1_000_000.0);
 let next=motion(point,snapshot,elapsed);
 let receiver=target.and_then(|(w,v)|screen_point(env,w,v,next));
 // Raw touch needs a receiver, never a recognized option/region. Only proven
 // hidden controls are exceptions; no host hover or selection visualization.
 // The initial Yes key aliases the generic hidden Back key. Only the two
 // verified live autosave choices own this exception; other roles stay hidden.
 let hidden=console&&(super::console010r2::hidden_point(scene.0,scene.1,next)||super::console010r2::soft_hidden_point(env,app,next)||super::console010r2::buttons_hidden_point(env,app,next)||layout.targets.iter().any(|t|!(autosave_ready&&matches!(t.slot,0|1))&&super::console010r2::hidden(env,app,layout,*t)&&contains(super::dmc4_input::focus_visual(env,layout,*t,false),next)));
 let instruction=dialog.is_some_and(|d|d.class==dialog010r1::Class::TapDismissInstruction);
 let simple_modal=dialog.is_some_and(|d|matches!(d.class,dialog010r1::Class::Information|dialog010r1::Class::TapDismissInstruction));
 let was_visible=env.framework_state.uikit.dmc4_input.pointer.visible;
 let visible=env.framework_state.uikit.dmc4_input.pointer.presentation(matches!(current,Mode::Ui|Mode::Modal)&&!simple_modal&&!loading,epoch,us);
 if was_visible!=visible{crate::log::write_line(&format!("POINTER100_VISIBILITY: visible={visible} state={} scene={} stable_gate_ms=120",scene.0,scene.1));}
 let pointer_edges=snapshot.buttons&!env.framework_state.uikit.dmc4_input.pointer.previous&!env.framework_state.uikit.dmc4_input.pointer.blocked;
 let mut semantic=None;
 if let Some(d)=dialog{let edges=env.framework_state.uikit.dmc4_input.dialog.sample(snapshot,epoch,us/1000);semantic=dialog010r1::command(d,edges);}
 let model_ready=(native.is_some()||word(env,app+0x2210)==Some(0))&&(!autosave_context||autosave_ready);
 let mut write=None;
 if !death_context&&semantic.is_none()&&pointer_edges&(B|PLUS)!=0&&model_ready{
  if let Some((a,kind,_,_,_,_))=native{
   let(field,_)=kind.cursor_fields();let selected=if kind==menu009::Native::OptionRows{word(env,a+0x27d4).unwrap_or(0).saturating_sub(word(env,a+0x27cc).unwrap_or(0))}else{word(env,a+field).unwrap_or(0)};
   if let Some(c)=options010r1::command(env,a,kind,layout,layout,selected,None,pointer_edges&(B|PLUS),console){semantic=Some((c.key,c.source,c.action));write=c.write;}
  }else if pointer_edges&B!=0&&(scene.0,scene.1)==(1,20)&&word(env,app+0x1378)==Some(0)&&word(env,app+0x1d4).is_some_and(|v|v<2)&&layout.targets.iter().any(|t|super::dmc4_input::target_key(env,layout,*t)==Some(0x100000)){
   // ST_LoadLoop scene20: selected1 declines AutoSaveLoadStart. Its live
   // right choice key confirms only when already selected; B chooses No.
   semantic=Some((0x100000,"B","startup_save_no"));write=Some((0x1d4,1));
  }else if pointer_edges&B!=0{
   let back=if scene.0==3&&word(env,app+0x128c)==Some(0){word(env,app+0xdd8).unwrap_or(0)}else if scene.0==0x13&&scene.1==8{0x80000}else{word(env,app+0xdd4).unwrap_or(0)};
   if back!=0&&layout.targets.iter().any(|t|super::dmc4_input::target_key(env,layout,*t)==Some(back)){semantic=Some((back,"B","back"));}
  }
 }
 if !death_context&&semantic.is_none()&&pointer_edges&PLUS!=0&&model_ready{if let Some(key)=super::console010r2::context_shortcut(env,app,layout){semantic=Some((key,"PLUS","hidden_context_shortcut"));}}
 if env.framework_state.uikit.dmc4_input.pointer.epoch!=Some(epoch){let st=&mut env.framework_state.uikit.dmc4_input;st.menu_pending=None;st.menu_pending_epoch=None;st.menu_pending_write=None;semantic=None;release(env);}
 let death_back=death_ready&&snapshot.buttons&B!=0;
 let shortcut=death_back||semantic.is_some()||dialog.is_some_and(|d|!d.advance||!d.ready)&&pointer_edges&(A|B)!=0;
 let change=env.framework_state.uikit.dmc4_input.pointer.sample(snapshot,current,epoch,us,&mut point,receiver.is_some()&&!hidden&&!loading,shortcut);
 // B uses the proven live Give Up rectangle, without moving the cursor or
 // changing the guest selection/confirmation. Each physical press is one
 // original UIKit lifecycle, and holding never creates a second press.
 if change.changed||!death_back {
  if env.framework_state.uikit.dmc4_input.pointer.death_back_held{release(env);env.framework_state.uikit.dmc4_input.pointer.death_back_held=false;}
 }
 if death_back&&!change.changed&&change.up.is_none()&&change.edges&B!=0 {
  if let Some((_,back))=death {if let Some((p,_,true))=target.and_then(|(w,v)|screen_point(env,w,v,back.center)) {
   release(env);env.framework_state.uikit.dmc4_input.dialog.consume(snapshot);
   env.framework_state.uikit.dmc4_input.pointer.death_back_held=true;
   let touches=HashMap::from([(FingerId::Dmc4(61),p)]);
   env.framework_state.uikit.dmc4_input.held_screen=touches.clone();
   super::ui_touch::handle_event(env,Event::TouchesDown(touches));
   crate::log::write_line("INPUT150_GAMEOVER_BACK: route=live_slot2_UIKit original_selection_and_confirmation=true held_repeats=false");
  }}
 }
 if !matches!(current,Mode::Gameplay|Mode::TouchFallback){env.framework_state.uikit.dmc4_input.dialog.consume(snapshot);}

 if change.changed{crate::log::write_line(&format!("POINTER100_STATE: mode={current:?} state={} scene={} owner={target:?} route=pointer_only",scene.0,scene.1));}
 if scene.0==5&&(change.changed||receiver.is_none()&&us.saturating_sub(env.framework_state.uikit.dmc4_input.pointer.last_log_us)>2_000_000){
  crate::log::write_line(&format!("RESULT100_INPUT_STATE: scene={} owner={target:?} receiver={:?} held={} blocked={:#x} epoch={epoch:#x} changed={} automatic_action=false",scene.1,receiver.map(|x|x.1),env.framework_state.uikit.dmc4_input.held_screen.len(),env.framework_state.uikit.dmc4_input.pointer.blocked,change.changed));
  env.framework_state.uikit.dmc4_input.pointer.last_log_us=us;
 }
 env.framework_state.uikit.dmc4_input.mapper.set_pointer_position(point);
 env.framework_state.uikit.dmc4_input.target=target;env.framework_state.uikit.dmc4_input.snapshot=Snapshot{left:(0.0,0.0),buttons:0,..snapshot};env.framework_state.uikit.dmc4_input.bridge_active=false;
 if instruction {
  // Consume before guest callbacks: reentrant/next gameplay cannot borrow A/B.
  let ready=dialog.is_some_and(|d|d.ready);
  if !change.changed&&ready&&pointer_edges&(A|B)!=0 {
   release(env);
   env.framework_state.uikit.dmc4_input.dialog.consume(snapshot);
   env.framework_state.uikit.dmc4_input.pointer.blocked|=snapshot.buttons&(A|B);
   if let Some((p,owner,true))=center_hit {
    env.framework_state.uikit.dmc4_input.pointer.held=None;
    let tap=HashMap::from([(FingerId::VirtualCursor,p)]);
    env.framework_state.uikit.dmc4_input.held_screen=tap.clone();
    env.framework_state.uikit.dmc4_input.pointer.instruction_up_pending=true;
    super::ui_touch::handle_event(env,Event::TouchesDown(tap));
    crate::log::write_line(&format!("UI100_TAP_DISMISS: class=TapDismissInstruction source={} scene={} owner={owner:?} point={p:?} down=1 up=next_poll consumed=true rearm=release",if pointer_edges&A!=0{"A"}else{"B"},scene.1));
   }
  }
  env.framework_state.uikit.dmc4_input.pointer.held=None;
  if let Some(w)=env.window.as_mut(){w.set_dmc4_pointer(None);w.set_dmc4_menu_focus(None);}
  crate::hang010::wait_class(if ready{1}else{0});return true;
 }
 if let Some((key,source,action))=semantic{if env.framework_state.uikit.dmc4_input.bridge_original.is_some(){super::dmc4_input::queue_native(&mut env.framework_state.uikit.dmc4_input,(app,scene.0,scene.1,key),raw_epoch,write);env.framework_state.uikit.dmc4_input.dialog.consume(snapshot);crate::log::write_line(&format!("DIALOG100_ACTION: state={} scene={} source={source} action={action} key={key:#x} touch=false consumed=true",scene.0,scene.1));}}
 if change.up.is_some(){
  if !change.changed&&!shortcut&&!hidden&&matches!(current,Mode::Ui|Mode::Modal){if let Some((p,_,_))=receiver{if !env.framework_state.uikit.dmc4_input.held_screen.is_empty(){env.framework_state.uikit.dmc4_input.held_screen=HashMap::from([(FingerId::VirtualCursor,p)]);}}}
  release(env);
 }
 if current!=Mode::TouchFallback{
  if let Some((p,view,_))=receiver{
   if change.down||change.moved{let points=HashMap::from([(FingerId::VirtualCursor,p)]);env.framework_state.uikit.dmc4_input.held_screen=points.clone();super::ui_touch::handle_event(env,if change.down{Event::TouchesDown(points)}else{Event::TouchesMove(points)});if change.down{crate::log::write_line(&format!("POINTER100_CLICK: state={} scene={} point={point:?} owner={view:?} phase=down native_confirm=false raw_touch=true",scene.0,scene.1));}}
  }
  if change.up.is_some(){crate::log::write_line("POINTER100_CLICK: phase=up");}
 }
 if hidden&&pointer_edges&A!=0{crate::log::write_line("POINTER100_CLICK: blocked=suppressed_role touch=false");}
 if let Some(w)=env.window.as_mut(){w.set_dmc4_pointer(visible.then_some((point.0,point.1,env.framework_state.uikit.dmc4_input.pointer.held.is_some())));w.set_dmc4_menu_focus(None);}
 crate::hang010::wait_class(if dialog.is_some_and(|d|d.ready&&d.advance){1}else if current==Mode::Ui&&model_ready{2}else{0});
 let st=&mut env.framework_state.uikit.dmc4_input;if us.saturating_sub(st.pointer.last_log_us)>2_000_000&&snapshot.left!=(0.0,0.0){crate::log::write_line(&format!("POINTER100_MOVE: point={point:?} state={} scene={} dt_based=true",scene.0,scene.1));st.pointer.last_log_us=us;}
 true
}
#[cfg(test)]mod tests{use super::*;
 fn s(buttons:u32,left:Point)->Snapshot{Snapshot{instance:Some(1),buttons,left,..Default::default()}}
 #[test]fn analog_deadzone_radial_speed_clamp_and_nonfinite(){let p=(240.0,160.0);assert_eq!(motion(p,s(0,(0.05,-0.03)),0.1),p);assert_eq!(motion(p,s(0,(f32::NAN,0.0)),0.1),p);assert!(motion(p,s(0,(1.0,0.0)),0.1).0>motion(p,s(0,(0.5,0.0)),0.1).0);assert_eq!(motion((479.0,319.0),s(0,(1.0,1.0)),0.1),(479.999,319.999));}
 #[test]fn time_based_18_60hz_and_dpad_only_move(){for input in[s(RIGHT,(0.0,0.0)),s(0,(0.7,0.1))]{let run=|hz:u32|{let mut p=(10.0,30.0);for _ in 0..hz{p=motion(p,input,1.0/hz as f32);}p};let a=run(18);let b=run(60);assert!((a.0-b.0).abs()<0.01&&(a.1-b.1).abs()<0.01);}assert_eq!(motion((240.0,160.0),s(LEFT|RIGHT|UP|DOWN,(0.0,0.0)),0.1),(240.0,160.0));}
 #[test]fn one_down_hold_drag_and_one_up(){let mut st=State::default();let mut p=(240.0,160.0);st.sample(s(0,(0.0,0.0)),Mode::Ui,1,0,&mut p,true,false);assert!(st.sample(s(A,(0.0,0.0)),Mode::Ui,1,10,&mut p,true,false).down);let c=st.sample(s(A|RIGHT,(0.0,0.0)),Mode::Ui,1,100010,&mut p,true,false);assert!(!c.down&&c.moved&&st.held.is_some());assert!(st.sample(s(0,(0.0,0.0)),Mode::Ui,1,100020,&mut p,true,false).up.is_some());assert!(st.sample(s(0,(0.0,0.0)),Mode::Ui,1,100030,&mut p,true,false).up.is_none());}
 #[test]fn transition_release_rearm_hidden_and_semantic_priority(){let mut st=State::default();let mut p=(240.0,160.0);st.sample(s(0,(0.0,0.0)),Mode::Ui,1,0,&mut p,true,false);assert!(st.sample(s(A,(0.0,0.0)),Mode::Ui,1,1,&mut p,true,false).down);assert!(st.sample(s(A,(0.0,0.0)),Mode::Modal,2,2,&mut p,true,false).up.is_some());assert!(!st.sample(s(A,(0.0,0.0)),Mode::Modal,2,3,&mut p,true,false).down);st.sample(s(0,(0.0,0.0)),Mode::Modal,2,4,&mut p,true,false);assert!(!st.sample(s(A,(0.0,0.0)),Mode::Modal,2,5,&mut p,false,false).down);st.sample(s(0,(0.0,0.0)),Mode::Modal,2,6,&mut p,true,false);assert!(!st.sample(s(A,(0.0,0.0)),Mode::Modal,2,7,&mut p,true,true).down);assert!(st.held.is_none());}
 #[test]fn gameplay_modal_pause_loading_and_touch_modes(){assert_eq!(mode(true,true,true,false),Mode::Gameplay);assert_eq!(mode(true,true,true,true),Mode::Modal);assert_eq!(mode(true,false,true,false),Mode::Ui);assert_eq!(mode(true,false,false,false),Mode::Gameplay);assert_eq!(mode(false,false,true,false),Mode::TouchFallback);}
 #[test]fn direction_never_clicks_one_button(){let mut st=State::default();let mut p=(240.0,160.0);for i in 0..100{let c=st.sample(s(DOWN,(0.0,0.0)),Mode::Ui,1,i*16667,&mut p,true,false);assert!(!c.down&&st.held.is_none());}assert_eq!(p.1,319.999);}
 #[test]fn hover_shape_geometry_and_empty_space(){let f=dmc4_input::FocusVisual{center:(30.0,30.0),half:(10.0,10.0),circular:true,pressed:false};assert!(contains(f,(30.0,30.0)));assert!(!contains(f,(39.0,39.0)));assert!(contains(dmc4_input::FocusVisual{circular:false,..f},(39.0,39.0)));assert!(!contains(f,(100.0,100.0)));}
 #[test]fn release_uses_final_pointer_position_when_direction_and_up_share_sample(){let mut st=State::default();let mut p=(240.0,160.0);st.sample(s(0,(0.0,0.0)),Mode::Ui,1,0,&mut p,true,false);st.sample(s(A,(0.0,0.0)),Mode::Ui,1,1,&mut p,true,false);let c=st.sample(s(RIGHT,(0.0,0.0)),Mode::Ui,1,100001,&mut p,true,false);assert_eq!(c.up,Some(p));assert_eq!(p,(254.0,160.0));assert!(st.held.is_none());}

 #[test]fn release100_epochs_and_modes_never_recenter_pointer(){let mut st=State::default();let mut p=(31.0,91.0);st.sample(s(0,(0.0,0.0)),Mode::Ui,1,0,&mut p,true,false);assert!(st.sample(s(A,(0.0,0.0)),Mode::Ui,1,1,&mut p,true,false).down);let c=st.sample(s(A,(0.0,0.0)),Mode::Modal,2,2,&mut p,true,false);assert!(c.up.is_some());assert_eq!(p,(31.0,91.0));assert!(!st.sample(s(A,(0.0,0.0)),Mode::Ui,3,3,&mut p,true,false).down);st.sample(s(0,(0.0,0.0)),Mode::Gameplay,4,4,&mut p,true,false);assert_eq!(p,(31.0,91.0));}
 #[test]fn release100_visibility_uses_monotonic_stable_owner_and_transient_hides(){let mut st=State::default();assert!(!st.presentation(true,1,0));assert!(!st.presentation(true,1,119999));assert!(st.presentation(true,1,120000));assert!(!st.presentation(false,2,120001));assert!(!st.presentation(true,3,130000));assert!(!st.presentation(true,4,249999));assert!(st.presentation(true,4,369999));assert!(!st.presentation(false,4,370000));}
 #[test]fn release100_unknown_valid_point_clicks_and_transient_never_clicks(){let mut st=State::default();let mut p=(127.0,77.0);st.sample(s(0,(0.0,0.0)),Mode::Ui,1,0,&mut p,true,false);assert!(st.sample(s(A,(0.0,0.0)),Mode::Ui,1,1,&mut p,true,false).down);assert!(st.sample(s(A,(0.0,0.0)),Mode::Transient,2,2,&mut p,true,false).up.is_some());assert!(!st.sample(s(A|DOWN,(0.0,0.0)),Mode::Transient,2,3,&mut p,true,false).down);assert_eq!(p,(127.0,77.0));}

}
