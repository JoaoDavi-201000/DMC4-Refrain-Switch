// SPDX-License-Identifier: MPL-2.0
// Nintendo Switch port-specific source; developed under the LunarX Studios project identity.
/* This Source Code Form is subject to the terms of the Mozilla Public
 * License, v. 2.0. https://mozilla.org/MPL/2.0/. */
//! Switch-only adapter: read the guest's live CPad targets, use its EAGL view
//! ownership and UIKit transforms. Never writes guest control configuration.
use crate::dmc4_input::{self, Layout, Mapper, Snapshot, Target};
use crate::frameworks::core_graphics::{CGPoint,CGRect};
use crate::mem::ConstVoidPtr;
use crate::objc::{id,msg,nil};
use crate::window::{Event,FingerId};
use crate::Environment;
use std::collections::HashMap;
use std::time::{Instant,Duration};
#[derive(Default)]
pub struct State { pub(crate) cadence:crate::cadence200::GameplayCadence, root_b_blocked:bool, pub(super) normal_original:Option<crate::abi::GuestFunction>, pub(super) prefs_original:Option<crate::abi::GuestFunction>, pub(super) option_original:Option<crate::abi::GuestFunction>, pub(super) action_layout_log:Option<u64>, pub(super) render_hooks:Vec<super::console010r2::RenderHook>, pub(super) draw_logs:std::collections::HashSet<u64>, pub(super) pointer:super::pointer010r2::State, pub(super) rect_original:Option<crate::abi::GuestFunction>, pub(super) pict_original:Option<crate::abi::GuestFunction>, pub(super) sprite_original:Option<crate::abi::GuestFunction>, pub(super) draw_app:Option<u32>, pub(super) dialog:super::dialog010r1::Gate, pub(super) menu_pending_write:Option<(u32,u32)>, pub(super) paint_original:Option<crate::abi::GuestFunction>, pub(super) suppression_log:Option<u64>, pub(super) mapper:Mapper, last_log:Option<Instant>, pub(super) target:Option<(id,id)>, pub(super) held_screen:HashMap<FingerId,(f32,f32)>,
    pub(super) bridge_attempted:bool, pub(super) bridge_original:Option<crate::abi::GuestFunction>, pub(super) bridge_active:bool,
    pub(super) snapshot:Snapshot, pub(super) menu_pending:Option<(u32,u32,u32,u32)>, pub(super) menu_buttons:u32, pub(super) menu_pending_epoch:Option<u64>, menu_context:Option<u64>,
    pub(super) draw_original:Option<crate::abi::GuestFunction>,
    pub(super) soft_draw_original:Option<crate::abi::GuestFunction>,pub(super) frame_original:Option<crate::abi::GuestFunction>, pub(super) cadence_log:Option<(i32,u32,u32,u32)>, pub(super) hud_hidden:bool, pub(super) hud_visibility:super::hud009::Visibility, native_input:super::menu009::Input, native_log:Option<(u64,u32,u32)>, move_active:bool, layout_signature:u64, last_move_log:Option<Instant> }
/// A queued native action and its guarded field write are one operation.
/// Later navigation cannot erase Cancel while waiting for the guest CPad poll.
pub(super) fn queue_native(state:&mut State,pending:(u32,u32,u32,u32),epoch:u64,write:Option<(u32,u32)>)->bool{
    if state.menu_pending.is_some(){return false;}
    state.menu_pending=Some(pending);state.menu_pending_epoch=Some(epoch);state.menu_pending_write=write;true
}
pub(super) fn word(env:&Environment,addr:u32)->Option<u32> {
    if addr<0x1000 || addr>0xefffffff{return None;}
    let bytes=env.mem.get_bytes_fallible(ConstVoidPtr::from_bits(addr),4)?;
    Some(u32::from_le_bytes(bytes.try_into().ok()?))
}
pub(super) fn app_address(env:&Environment)->Option<u32>{
    let symbol=*env.bins.first()?.exported_symbols.get("__ZN7AppMain4pAppE")?;
    // Reject an uninitialized/corrupt pointer before scene offset arithmetic.
    // word() uses the same bounded guest-data range.
    word(env,symbol).filter(|p|(0x1000..=0xefffffff).contains(p))
}
pub(crate) fn scene_info(env:&Environment)->(u32,u32,u32){
    let Some(app)=app_address(env)else{return (u32::MAX,u32::MAX,u32::MAX)};
    (word(env,app+0x1bc).unwrap_or(u32::MAX),word(env,app+0x1c8).unwrap_or(u32::MAX),word(env,app+0x7c).unwrap_or(u32::MAX))
}
pub(super) fn target_key(env:&Environment,layout:&Layout,target:Target)->Option<u32>{
    let pad=layout.token as u32;let entries=word(env,pad+0x30)?;word(env,entries+u32::from(target.slot)*0x44)
}
pub(crate) fn live_layout(env:&Environment)->Option<Layout> {
    let app_symbol=*env.bins.first()?.exported_symbols.get("__ZN7AppMain4pAppE")?;
    let app=word(env,app_symbol)?;
    if app<0x1000{return None;}
    let pad=word(env,app.checked_add(0xb0)?)?;
    if pad<0x1000{return None;}
    let count=word(env,pad)?;
    if count==0 || count>32{return None;}
    let enabled=word(env,pad.checked_add(8)?)?;
    let entries=word(env,pad.checked_add(0x30)?)?;
    if entries<0x1000{return None;}
    let mut layout=Layout {token:u64::from(pad),..Default::default()};
    for slot in 0..count {
        if enabled&(1<<slot)==0 {continue;}
        let entry=entries.checked_add(slot*0x44)?;
        let key=word(env,entry)?;
        if key==0 {continue;}
        let kind=word(env,entry+4)?&15;
        let x=word(env,entry+8)? as i32 as f32;
        let y=word(env,entry+12)? as i32 as f32;
        let shape=word(env,entry+0x30)?;
        if shape<0x1000 || !(1..=3).contains(&kind){continue;}
        let raw=env.mem.get_bytes_fallible(ConstVoidPtr::from_bits(shape),8)?;
        let s:[f32;4]=std::array::from_fn(|i|i16::from_le_bytes([raw[i*2],raw[i*2+1]]) as f32);
        let (cx,cy,radius)=if kind==1 {(x+s[0]+s[2]/2.0,y+s[1]+s[3]/2.0,s[2].abs().min(s[3].abs())/2.0)} else {(x+s[0],y+s[1],s[2].abs())};
        if !dmc4_input::inside((cx,cy),(0.0,0.0,480.0,320.0)) || radius<=0.0 || radius>480.0{continue;}
        // Binding IDs are verified by AppMain::setGamePad. Require matching
        // guest key flags so a different scene's slot cannot masquerade as one.
        if slot>=19 {
            let expected=match slot {19=>0x40000,21=>0x10000,22=>1,23=>8,24=>4,25=>2,26=>0x80000,27=>0x1000000,29=>0x200000,_=>continue};
            if key!=expected {continue;}
        }
        layout.targets.push(Target{slot:slot as u8,center:(cx,cy),radius});
    }
    Some(layout)
}

pub(super) fn focus_visual(env:&Environment,layout:&Layout,t:Target,pressed:bool)->crate::dmc4_input::FocusVisual {
    let mut v=crate::dmc4_input::FocusVisual{center:t.center,half:(t.radius,t.radius),circular:true,pressed};
    if let Some(entries)=word(env,layout.token as u32+0x30){let entry=entries+u32::from(t.slot)*0x44;
        if word(env,entry+4).is_some_and(|k|k&15==1){
            if let Some(shape)=word(env,entry+0x30){if let Some(bytes)=env.mem.get_bytes_fallible(ConstVoidPtr::from_bits(shape),8){let w=(i16::from_le_bytes([bytes[4],bytes[5]]) as f32).abs();let h=(i16::from_le_bytes([bytes[6],bytes[7]]) as f32).abs();if w>0.0&&h>0.0{v.half=(w/2.0,h/2.0);v.circular=false;}}}
        }
    }v
}
fn screen_points(env:&mut Environment,view:id,window:id,map:std::collections::BTreeMap<u8,(f32,f32)>)->HashMap<FingerId,(f32,f32)> {
    let mut result=HashMap::new();
    for (slot,(x,y)) in map {
        let local=CGPoint{x,y};
        let screen:CGPoint=msg![env; view convertPoint:local toView:nil];
        let in_window:CGPoint=msg![env; window convertPoint:screen fromWindow:nil];
        let valid:bool=msg![env; window pointInside:in_window withEvent:nil];
        // Respect the real frontmost UIKit receiver, including modal overlays.
        let mut receiver:id=if valid {msg![env; window hitTest:in_window withEvent:nil]} else {nil};
        let mut owns=false;
        for _ in 0..16 {
            if receiver==view {owns=true;break;}
            if receiver==nil {break;}
            receiver=msg![env; receiver superview];
        }
        if owns {result.insert(FingerId::Dmc4(slot),(screen.x,screen.y));}
    }
    result
}
pub(crate) fn set_cadence200(env:&mut Environment,c:crate::cadence200::GameplayCadence){env.framework_state.uikit.dmc4_input.cadence=c;}
pub(super) fn root_title200(bridge:bool,state:u32,scene:u32)->bool{bridge&&(state,scene)==(7,4)}
pub(crate) fn cursor_motion200(p:dmc4_input::Point,s:Snapshot,dt:f32)->dmc4_input::Point {super::pointer010r2::motion(p,s,dt)}
/// Only the identity-guarded root title loop loses its B command. A press
/// remains consumed across a scene change until its physical release.
pub(super) fn root_b200(blocked:&mut bool,root:bool,mut s:Snapshot)->Snapshot {
    *blocked=s.buttons&dmc4_input::B!=0&&(*blocked||root);
    if *blocked{s.buttons&=!dmc4_input::B;}s
}
pub fn handle(env:&mut Environment,snapshot:Snapshot) {
    if env.bundle.bundle_identifier()!="jp.co.capcom.devil4us" || env.bundle.bundle_version()!="1.05.01" {return;}
    super::dmc4_bridge::install(env);
    super::dmc4_bridge::enforce100(env);
    let target=super::ui_view::dmc4_active_target(env);
    let mut layout=live_layout(env).unwrap_or_default();
    // Mission subscenes 7/8 are pause/options, not active gameplay.
    let current_scene=scene_info(env);
    let root=root_title200(env.framework_state.uikit.dmc4_input.bridge_original.is_some(),current_scene.0,current_scene.1);
    let snapshot=root_b200(&mut env.framework_state.uikit.dmc4_input.root_b_blocked,root,snapshot);
    if current_scene.0==0x17 && matches!(current_scene.1,7|8){layout.targets.retain(|t|t.slot<19);}
    if super::pointer010r2::handle(env,snapshot,target,&layout){return;}
    let raw_layout_token=layout.token;
    let semantic_layout=Layout{token:layout.token,targets:layout.targets.clone()};
    let mut dialog=super::dialog010r1::model(env,&layout);
    let native_owner=if let Some((window,view))=target{let bounds:CGRect=msg![env; view bounds];(bounds.size.width-480.0).abs()<1.0&&(bounds.size.height-320.0).abs()<1.0&&!screen_points(env,view,window,std::collections::BTreeMap::from([(0,(240.0,160.0))])).is_empty()}else{false};
    if !native_owner{dialog=None;}
    let raw_snapshot=snapshot;
    let snapshot=env.framework_state.uikit.dmc4_input.dialog.gameplay(snapshot);
    let console=env.framework_state.uikit.dmc4_input.hud_visibility.console()||snapshot.instance.is_some();
    if console{let original=Layout{token:layout.token,targets:layout.targets.clone()};let app=app_address(env).unwrap_or(0);layout.targets.retain(|t|!super::console010r2::hidden(env,app,&original,*t));}
    let native_model=if native_owner{super::menu009::model(env)}else{None};
    if layout.get(29).is_none() {
        if !super::menu009::actionable_state(current_scene.0,current_scene.1) || app_address(env).and_then(|a|word(env,a+0x2210))!=Some(0) {layout.targets.clear();}
        else if let Some((window,view))=target {
            // Validate frontmost owner BEFORE constructing/navigating candidates.
            let mut approved=Vec::new();
            for t in layout.targets.iter().copied() {
                let start=current_scene.0==7 && current_scene.1<=2 && target_key(env,&layout,t)==Some(0x10000);
                if t.slot>=19 || t.radius>=120.0 && !start {continue;}
                let geometry=focus_visual(env,&layout,t,false);
                if geometry.center.0-geometry.half.0<0.0 || geometry.center.1-geometry.half.1<0.0 || geometry.center.0+geometry.half.0>480.0 || geometry.center.1+geometry.half.1>320.0 {continue;}
                let points=std::collections::BTreeMap::from([(t.slot,t.center)]);
                if !screen_points(env,view,window,points).is_empty(){approved.push(t);}
            }
            layout.targets=approved;
        }else{layout.targets.clear();}
    }
    if let Some((window,view))=target {
        let bounds:CGRect=msg![env; view bounds];
        // CPad is in the game's 480x320 EAGL coordinate system, not the
        // host's 1280x720 pixels or the portrait UIKit screen.
        if (bounds.size.width-480.0).abs()>1.0 || (bounds.size.height-320.0).abs()>1.0 {layout.targets.clear();}
        layout.token^=u64::from(view.to_bits())<<32;
        layout.token^=u64::from(window.to_bits()).rotate_left(13);
        layout.token^=env.window().current_rotation() as u64;
    let now=Instant::now();
        let state=&mut env.framework_state.uikit.dmc4_input;
        if state.target!=target && state.last_log.is_none_or(|t|now.duration_since(t)>=Duration::from_secs(5)) {
            crate::log::write_line(&format!("INPUT: guest_bounds={bounds:?} window={window:?} EAGL={view:?} targets={}",layout.targets.len()));state.last_log=Some(now);
        }
    }
    let internal=app_address(env).map(|a|[0x1368,0x136c,0x1370,0x11c0,0x27dc].map(|o|word(env,a+o).unwrap_or(u32::MAX))).unwrap_or([u32::MAX;5]);
    for value in [current_scene.0,current_scene.1].into_iter().chain(internal){layout.token=layout.token.rotate_left(9)^u64::from(value);}
    let raw=semantic_layout;
    for t in &layout.targets {layout.token=layout.token.rotate_left(7)^u64::from(t.slot)^u64::from(t.center.0.to_bits())^u64::from(t.center.1.to_bits())^u64::from(t.radius.to_bits())^u64::from(target_key(env,&raw,*t).unwrap_or(0));if let Some(entries)=word(env,raw_layout_token as u32+0x30){for off in[0x30,0x40]{layout.token=layout.token.rotate_left(11)^u64::from(word(env,entries+u32::from(t.slot)*0x44+off).unwrap_or(0));}}}
    // Keep old view/window alive through already-retained UITouch references.
    // End old touches before re-arming on a different window/controller.
    let active=target.is_some() && snapshot.instance.is_some() && (!layout.targets.is_empty()||dialog.is_some()||native_model.is_some()) && (layout.get(29).is_some() || crate::hotfix008r1::MENU_CONTROLS);
    let gameplay=layout.get(29).is_some()&&dialog.is_none();let bridge=env.framework_state.uikit.dmc4_input.bridge_original.is_some();
    let now=Instant::now();
    let norm=dmc4_input::deadzone(snapshot.left,0.18);let moving=active && norm!=(0.0,0.0);
    let state=&mut env.framework_state.uikit.dmc4_input;
    state.snapshot=snapshot;state.bridge_active=active && gameplay;
    if dialog.is_some(){state.snapshot.left=(0.0,0.0);state.snapshot.buttons=0;}
    if moving!=state.move_active {if state.last_move_log.is_none_or(|t|now.duration_since(t)>=Duration::from_millis(500)){crate::log::write_line(&format!("INPUT_GAMEPLAY_MOVE: raw={:?} norm={norm:?} route={} target={} key=0x200000 active={moving}",snapshot.left,if gameplay && bridge{"CPad_return_bridge"}else if gameplay{"UIKit_analog"}else{"menu_navigation"},if gameplay{"29"}else{"none"}));state.last_move_log=Some(now);}state.move_active=moving;}
    let signature=layout.targets.iter().fold(layout.token,|s,t|s.rotate_left(7)^u64::from(t.slot)^u64::from(t.center.0.to_bits())^u64::from(t.center.1.to_bits()));
    let should_log=signature!=state.layout_signature && state.last_log.is_none_or(|t|now.duration_since(t)>=Duration::from_secs(2));
    let presentation=if should_log{Some(env.window().dmc4_layout_info())}else{None};
    let state=&mut env.framework_state.uikit.dmc4_input;
    if let Some(presentation)=presentation {crate::log::write_line(&format!("INPUT_CPAD_LAYOUT: mode={} entries={:?}; {presentation}",if gameplay{"gameplay"}else{"menu"},layout.targets));state.layout_signature=signature;state.last_log=Some(now);}
    if snapshot.buttons!=0 && !active {
        let now=Instant::now();let state=&mut env.framework_state.uikit.dmc4_input;
        if state.last_log.is_none_or(|t|now.duration_since(t)>=Duration::from_secs(5)) {
            crate::log::write_line(&format!("INPUT: target_unavailable window={} live_targets={} mask={:#x}; retry bounded",target.is_some(),layout.targets.len(),snapshot.buttons));state.last_log=Some(now);
        }
    }
    let touch_snapshot=if bridge && gameplay {Snapshot{left:(0.0,0.0),buttons:snapshot.buttons&dmc4_input::TAP,..snapshot}}else{snapshot};
    let back_key=app_address(env).and_then(|a|word(env,a+0xdd4)).unwrap_or(0);
    let back=layout.targets.iter().copied().find(|t|target_key(env,&raw,*t)==Some(back_key) && back_key!=0);
    // ST_ModeSelectLoop (state 0x0d) consumes +0xdd8 to enter options.
    // Require its live region too; the same field has other meanings elsewhere.
    let options_key=if current_scene.0==7&&current_scene.1==4{2}else{app_address(env).filter(|_|scene_info(env).0==0x0d).and_then(|a|word(env,a+0xdd8)).unwrap_or(0)};
    let options=layout.targets.iter().copied().find(|t|target_key(env,&raw,*t)==Some(options_key) && options_key!=0);
    env.framework_state.uikit.dmc4_input.mapper.menu_actions(back,options);
    let native=if active && !gameplay && dialog.is_none(){native_model}else{None};
    let context=layout.token^dialog.map_or(0,|d|d.epoch)^u64::from(snapshot.instance.unwrap_or(u32::MAX)).rotate_left(31);
    let context_changed=env.framework_state.uikit.dmc4_input.menu_context!=Some(context);
    if !gameplay && (context_changed || native.is_some()||dialog.is_some()){env.framework_state.uikit.dmc4_input.mapper.menu_disarm(snapshot.buttons);}
    if context_changed{let st=&mut env.framework_state.uikit.dmc4_input;st.menu_pending=None;st.menu_pending_epoch=None;st.menu_pending_write=None;}
    env.framework_state.uikit.dmc4_input.menu_context=Some(context);
    let mut delta=env.framework_state.uikit.dmc4_input.mapper.update(touch_snapshot,&layout,active && native.is_none()&&dialog.is_none());
    if let Some((app,kind,scene,subscene,mode,options))=native {
        let ms=env.startup_time.elapsed().as_millis() as u64;
        let (direction,edges)=env.framework_state.uikit.dmc4_input.native_input.sample(snapshot,context,ms);
        let (cursor_field,count_field)=kind.cursor_fields();
        let selected=if kind==super::menu009::Native::OptionRows{word(env,app+0x27d4).unwrap_or(u32::MAX).checked_sub(word(env,app+0x27cc).unwrap_or(0)).unwrap_or(u32::MAX)}else{word(env,app+cursor_field).unwrap_or(u32::MAX)};let sub=word(env,app+0x1e0).unwrap_or(u32::MAX);
        let mut key=0;let mut pending_write=None;
        let mut action="navigate";let mut source="direction";
        let command=super::options010r1::command(env,app,kind,&layout,&raw,selected,direction,edges,console);
        if let Some(c)=command{key=c.key;action=c.action;source=c.source;pending_write=c.write;}
        let signature=(layout.token,selected,sub);
        if env.framework_state.uikit.dmc4_input.native_log!=Some(signature){crate::log::write_line(&format!("MENU010R1_FOCUS: route=native_game_selection kind={kind:?} state={scene} subscene={subscene} menu={mode} options={options} selected={selected} secondary={sub} native_visual=retained"));env.framework_state.uikit.dmc4_input.native_log=Some(signature);}
        if (key!=0||pending_write.is_some()) && env.framework_state.uikit.dmc4_input.menu_pending.is_none(){let epoch=super::menu009::epoch(env,raw_layout_token as u32);queue_native(&mut env.framework_state.uikit.dmc4_input,(app,scene,subscene,key),epoch,pending_write);crate::log::write_line(&format!("MENU010R1_ACTION: source_button={source} action_type={action} navigate={:?} confirms={:?} route=native_key_only state={scene} subscene={subscene} selected={selected} key={key:#x} touch_injected=false",action=="navigate_row",action=="confirm"));}
    }
    if bridge && active && !gameplay && native.is_none()&&dialog.is_none() {
        let app=app_address(env).unwrap();let scene=word(env,app+0x1bc).unwrap_or(u32::MAX);
        let mut key=0;
        if let Some(t)=env.framework_state.uikit.dmc4_input.mapper.focused(){
            let target_key=target_key(env,&raw,t).unwrap_or(0);let signature=(layout.token,u32::from(t.slot),target_key);
            if env.framework_state.uikit.dmc4_input.native_log!=Some(signature){
                crate::log::write_line(&format!("MENU010R1_FOCUS: route=validated_region state={scene} slot={} key={target_key:#x} center={:?} outline=high_contrast",t.slot,t.center));
                env.framework_state.uikit.dmc4_input.native_log=Some(signature);
            }
        }
        // Keep A's real UIKit target touch: CPad::GetButtonNumber queries the
        // live UITouch to distinguish equal-key regions in mission selection.
        // Send only that target's key. OR-ing confirm can activate a second action.
        if delta.down.contains_key(&60){
            if let Some(t)=env.framework_state.uikit.dmc4_input.mapper.focused(){key=target_key(env,&raw,t).unwrap_or(0);}
        }
        if delta.down.remove(&61).is_some(){key=back_key;}
        if delta.down.remove(&63).is_some(){key=options_key;}
        // The semantic cancel mask is consumed directly even when it has no
        // touch rectangle (pause/settings). No arbitrary final target.
        let previous=env.framework_state.uikit.dmc4_input.menu_buttons;
        if snapshot.buttons&dmc4_input::B!=0 && previous&dmc4_input::B==0 && !delta.up.contains_key(&60) && !context_changed {key=back_key;}
        if key!=0 && env.framework_state.uikit.dmc4_input.menu_pending.is_none(){
            env.framework_state.uikit.dmc4_input.menu_pending=Some((app,scene,word(env,app+0x1c8).unwrap_or(u32::MAX),key));
            env.framework_state.uikit.dmc4_input.menu_pending_epoch=Some(super::menu009::epoch(env,raw_layout_token as u32));
            crate::log::write_line(&format!("MENU010R1_ACTION: source_button={} action_type={} touch_injected={} route=validated_region_exact_key state={scene} key={key:#x} focus={:?} route=guarded_CPad_semantic",if snapshot.buttons&dmc4_input::PLUS!=0{"PLUS"}else if snapshot.buttons&dmc4_input::B!=0{"B"}else{"A"},if snapshot.buttons&dmc4_input::PLUS!=0{"pause_or_options"}else if snapshot.buttons&dmc4_input::B!=0{"back"}else{"confirm"},delta.down.contains_key(&60),env.framework_state.uikit.dmc4_input.mapper.focused()));
        }
        for id in [61,63] {delta.down.remove(&id);delta.moved.remove(&id);delta.up.remove(&id);}
    }
    if let Some(model)=dialog {
        let ms=env.startup_time.elapsed().as_millis() as u64;
        let epoch=model.epoch^u64::from(snapshot.instance.unwrap_or(u32::MAX)).rotate_left(31)^target.map_or(0,|(w,v)|u64::from(w.to_bits())^u64::from(v.to_bits()).rotate_left(32));
        let state=&mut env.framework_state.uikit.dmc4_input;
        let edges=state.dialog.sample(raw_snapshot,epoch,ms);
        let signature=epoch^u64::from(model.advance)^u64::from(model.ready).rotate_left(5);
        if state.dialog.signature!=Some(signature){crate::log::write_line(&format!("DIALOG010R1_STATE: class={:?} state={} scene={} ready={} advance={} skip={:#x} route=native_key_only frontmost_owner=true",model.class,current_scene.0,current_scene.1,model.ready,model.advance,model.skip));state.dialog.signature=Some(signature);}
        if let Some((key,source,action))=super::dialog010r1::command(model,edges){if state.menu_pending.is_none(){state.menu_pending=Some((model.app,current_scene.0,current_scene.1,key));state.dialog.consume(raw_snapshot);state.menu_pending_epoch=Some(model.epoch);crate::log::write_line(&format!("DIALOG010R1_ACTION: state={} scene={} source_button={source} class={:?} action={action} key={key:#x} consumed=true rearmed=after_release touch_injected=false",current_scene.0,current_scene.1,model.class));}}
    }else{env.framework_state.uikit.dmc4_input.dialog.signature=None;}
    crate::hang010::wait_class(if dialog.is_some_and(|d|d.ready&&d.advance){1}else if native.is_some(){2}else{0});
    env.framework_state.uikit.dmc4_input.menu_buttons=snapshot.buttons;
    if !active || gameplay {env.framework_state.uikit.dmc4_input.menu_pending=None;}
    let focus=if bridge && active && !gameplay && native.is_none()&&dialog.is_none() {env.framework_state.uikit.dmc4_input.mapper.focused().map(|t|focus_visual(env,&raw,t,snapshot.buttons&dmc4_input::A!=0))}else{None};
    if let Some(window)=env.window.as_mut(){window.set_dmc4_menu_focus(None);}
    env.framework_state.uikit.dmc4_input.target=target;
    let mut up=HashMap::new();
    for (slot,_) in delta.up {
        let id=FingerId::Dmc4(slot);
        if let Some(point)=env.framework_state.uikit.dmc4_input.held_screen.remove(&id) {up.insert(id,point);}
    }
    if !up.is_empty(){
        let now=Instant::now();let state=&mut env.framework_state.uikit.dmc4_input;
        if state.last_log.is_none_or(|t|now.duration_since(t)>=Duration::from_secs(1)) {
            crate::log::write_line(&format!("INPUT: touch_end ids={:?}",up.keys()));state.last_log=Some(now);
        }
        super::ui_touch::handle_event(env,Event::TouchesUp(up));
    }
    if let Some((window,view))=target {
        for (down,map) in [(true,delta.down),(false,delta.moved)] {
            let requested:Vec<u8>=map.keys().copied().collect();
            let points=screen_points(env,view,window,map);
            let mut rejected_up=HashMap::new();
            for slot in requested {
                let id=FingerId::Dmc4(slot);
                if !points.contains_key(&id) {
                    let state=&mut env.framework_state.uikit.dmc4_input;
                    state.mapper.forget(slot);
                    if let Some(point)=state.held_screen.remove(&id) {rejected_up.insert(id,point);}
                }
            }
            if !rejected_up.is_empty(){super::ui_touch::handle_event(env,Event::TouchesUp(rejected_up));}
            if points.is_empty(){continue;}
            env.framework_state.uikit.dmc4_input.held_screen.extend(points.iter().map(|(id,p)|(*id,*p)));
            let now=Instant::now();let state=&mut env.framework_state.uikit.dmc4_input;
            if down && state.last_log.is_none_or(|t|now.duration_since(t)>=Duration::from_secs(1)) {
                crate::log::write_line(&format!("INPUT: touch_begin mask={:#x} verified_CPad={points:?}",snapshot.buttons));state.last_log=Some(now);
            }
            super::ui_touch::handle_event(env,if down{Event::TouchesDown(points)}else{Event::TouchesMove(points)});
        }
    }
}

#[cfg(test)]mod pending010r1_tests{
 use super::*;
 #[test]fn cancel_write_survives_later_navigation_until_cpad_consumes(){
  let mut state=State::default();let cancel=(1,0x13,0x11,0x10000);
  assert!(queue_native(&mut state,cancel,7,Some((0x1e0,1))));
  for key in[0x200,0x400,0x10000]{assert!(!queue_native(&mut state,(1,0x13,0x11,key),7,None));assert_eq!(state.menu_pending,Some(cancel));assert_eq!(state.menu_pending_write,Some((0x1e0,1)));assert_eq!(state.menu_pending_epoch,Some(7));}
  state.menu_pending.take();state.menu_pending_write.take();state.menu_pending_epoch.take();
  assert!(queue_native(&mut state,(1,0x13,0x11,0x200),8,None));assert_eq!(state.menu_pending_write,None);assert_eq!(state.menu_pending_epoch,Some(8));
 }
}

#[cfg(test)]mod root200_tests{use super::*;
 #[test]fn exact_root_b_consumed_across_context_until_release(){let mut blocked=false;let s=Snapshot{instance:Some(1),buttons:dmc4_input::B,left:(0.0,0.0),..Default::default()};assert_eq!(root_b200(&mut blocked,true,s).buttons,0);assert_eq!(root_b200(&mut blocked,false,s).buttons,0);assert_eq!(root_b200(&mut blocked,false,Snapshot{buttons:0,..s}).buttons,0);assert_eq!(root_b200(&mut blocked,false,s).buttons,dmc4_input::B);}
 #[test]fn submenu_options_death_and_gameplay_b_remain(){assert!(root_title200(true,7,4));assert!(!root_title200(false,7,4));for (state,scene)in[(7,5),(9,0),(23,11),(23,0),(1,20)]{assert!(!root_title200(true,state,scene));let mut blocked=false;let s=Snapshot{instance:Some(1),buttons:dmc4_input::B|dmc4_input::Y,..Default::default()};assert_eq!(root_b200(&mut blocked,false,s),s);}let mut blocked=false;let s=Snapshot{instance:Some(1),buttons:dmc4_input::B|dmc4_input::A,left:(0.3,0.2),..Default::default()};let filtered=root_b200(&mut blocked,true,s);assert_eq!(filtered.buttons,dmc4_input::A);assert_eq!(filtered.left,s.left);}
}
