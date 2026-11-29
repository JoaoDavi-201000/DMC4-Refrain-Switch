// SPDX-License-Identifier: MPL-2.0
// Nintendo Switch port-specific source; developed under the LunarX Studios project identity.
/* This Source Code Form is subject to the terms of the Mozilla Public
 * License, v. 2.0. https://mozilla.org/MPL/2.0/. */
//! Runtime-only DMC4 interoperability; original guest touch caller is retained.
use crate::abi::{CallFromHost, GuestFunction};
use crate::dmc4_input::{self, Snapshot, Layout};
use crate::mem::{ConstVoidPtr, MutPtr};
use crate::Environment;
use digest::Digest;
const CALLER:u32=0x76e60;
// Three complete Thumb instructions, no PC-relative operands (8 bytes).
const PROLOGUE:[u8;8]=[0xf0,0xb5,0x03,0xaf,0x2d,0xe9,0x00,0x0d];
const EXECUTABLE_SHA1:[u8;20]=[0x1f,0x47,0xd6,0x4f,0x26,0xd2,0x39,0x47,0x8f,0xb3,0x34,0x51,0xbc,0x61,0x9b,0x35,0x73,0x34,0x7f,0x37];
pub(super) fn install(env:&mut Environment) {
    install_with_flags(env,crate::hotfix008r1::CHANGEFRAME_HOOK,crate::hotfix008r1::HUD_HIDE);
}
fn install_with_flags(env:&mut Environment,frame_enabled:bool,hud_enabled:bool) {
    if env.framework_state.uikit.dmc4_input.bridge_attempted {return;}
    env.framework_state.uikit.dmc4_input.bridge_attempted=true;
    if !(cfg!(target_os="horizon")||cfg!(test)) || env.bundle.bundle_identifier()!="jp.co.capcom.devil4us" || env.bundle.bundle_version()!="1.05.01" {return;}
    #[cfg(target_os="horizon")]
    crate::log::early_line("R82_BRIDGE_INSTALL_BEGIN");
    crate::hang010::milestone(95,"R95_DMC4_BRIDGE_INSTALL_BEGIN");
    let path=env.bundle.executable_path();
    let valid=env.fs.read(&path).is_ok_and(|bytes|bytes.len()==3276848 && sha1::Sha1::digest(bytes).as_slice()==EXECUTABLE_SHA1);
    if !valid || env.mem.get_bytes_fallible(ConstVoidPtr::from_bits(CALLER),8)!=Some(PROLOGUE.as_slice()) {
        crate::log::write_line("INPUT_BRIDGE_REJECTED: executable identity/signature mismatch; safe UIKit fallback");return;
    }
    if hud_enabled && env.mem.get_bytes_fallible(ConstVoidPtr::from_bits(0x76c38),8)!=Some(PROLOGUE.as_slice()) {
        crate::log::write_line("INPUT_BRIDGE_REJECTED: CPad draw signature mismatch");return;
    }
    let soft_signature=[0xf0,0xb5,0x03,0xaf,0x4d,0xf8,0x04,0x8d];
    let frame_signature=[0x90,0xb5,0x01,0xaf,0x0c,0x46,0x0b,0x49];
    if (hud_enabled && env.mem.get_bytes_fallible(ConstVoidPtr::from_bits(0x50c20),8)!=Some(soft_signature.as_slice())) || (frame_enabled && env.mem.get_bytes_fallible(ConstVoidPtr::from_bits(0x2f98c),8)!=Some(frame_signature.as_slice())) {
        crate::log::write_line("INPUT_BRIDGE_REJECTED: soft-button/cadence signature mismatch");return;
    }
    // Exact ST_MissionInit CBZ r3 selects period38 (26Hz) instead of76 (13Hz).
    // Identity and both branch bodies are checked; global device flag untouched.
    let cadence_signature=[0xeb,0x5c,0x33,0xb1,0x4c,0x23,0xc5,0xf8,0x70,0x31,0x4b,0x3b,0xc5,0xf8,0x74,0x31,0x02,0xe0,0x26,0x23,0xc5,0xf8,0x70,0x31];
    if frame_enabled {
        if env.mem.get_bytes_fallible(ConstVoidPtr::from_bits(0x446a8),24)!=Some(cadence_signature.as_slice()){
            crate::log::write_line("CADENCE010_REJECTED: exact mission branch signature mismatch");return;
        }
        if env.framework_state.uikit.dmc4_input.cadence==crate::cadence200::GameplayCadence::Hz26 {
            env.mem.bytes_at_mut(MutPtr::<u8>::from_bits(0x446aa),2).copy_from_slice(&[0x06,0xe0]);
            env.cpu.invalidate_cache_range(0x446aa,2);
            crate::log::write_line("CADENCE010: mode=exact_runtime_mission_branch pc=0x446aa original=CBZ_r3 selected=B_0x446ba period_ms=38 requested_hz=26 device_flag_2c78=unchanged clock_multiplier=1.0");
        } else {
            crate::log::write_line("CADENCE200: original_CBZ_r3_preserved period_ms=76 device_flag_2c78=unchanged clock_multiplier=1.0");
        }
    }
    // Relocate ChangeFrame's PC-relative literal load, then return to the
    // original address before its ADD r1,pc. The 24-byte Thumb fixture tests
    // both literal value and stack balance; blindly copying it would be wrong.
    if frame_enabled {
    let frame_trampoline=env.mem.alloc(24).cast::<u8>();
    let literal=env.mem.read(MutPtr::<u32>::from_bits(0x2f9c0));
    env.mem.bytes_at_mut(frame_trampoline,24).copy_from_slice(&frame_relocation(frame_signature,0x2f995,literal));
    env.framework_state.uikit.dmc4_input.frame_original=Some(GuestFunction::from_addr_with_thumb_bit(frame_trampoline.to_bits()|1));
    let(_,frame_fn)=crate::export_c_func!(change_frame(_, _));let frame_hook=env.dyld.create_guest_function(&mut env.mem,"DMC4_ChangeFrame_evidence",frame_fn);
    thumb_jump(env,0x2f98c,frame_hook.addr_with_thumb_bit());env.cpu.invalidate_cache_range(0x2f98c,8);
    }
    if hud_enabled {
    if env.mem.get_bytes_fallible(ConstVoidPtr::from_bits(0x56190),8)==Some(&[0x80,0xb5,0x00,0xaf,0xd0,0xf8,0xbc,0x31]) {
        let trampoline=env.mem.alloc(16).cast::<u8>();env.mem.bytes_at_mut(trampoline,8).copy_from_slice(&[0x80,0xb5,0x00,0xaf,0xd0,0xf8,0xbc,0x31]);thumb_jump(env,trampoline.to_bits()+8,0x56199);
        env.framework_state.uikit.dmc4_input.paint_original=Some(GuestFunction::from_addr_with_thumb_bit(trampoline.to_bits()|1));
        let(_,f)=crate::export_c_func!(paint010r2(_));let f=env.dyld.create_guest_function(&mut env.mem,"DMC4_PaintTask_semantic_visuals",f);thumb_jump(env,0x56190,f.addr_with_thumb_bit());env.cpu.invalidate_cache_range(0x56190,8);
    }else{crate::log::write_line("UI010R1_REJECTED: PaintTask signature mismatch; visuals retained");}
    // UI-only draw trampolines, activated by PaintTask, restored in combat.
    for (address,signature,kind) in [(0x7b68,[0xf0,0xb5,0x03,0xaf,0x4d,0xf8,0x04,0x8d],0),(0x50b1c,PROLOGUE,1),(0x82fc,PROLOGUE,2)]{
        if env.mem.get_bytes_fallible(ConstVoidPtr::from_bits(address),8)!=Some(signature.as_slice()){crate::log::write_line("UI100_REJECTED: draw signature mismatch; preserve unknown code");continue;}
        let trampoline=env.mem.alloc(16).cast::<u8>();env.mem.bytes_at_mut(trampoline,8).copy_from_slice(&signature);thumb_jump(env,trampoline.to_bits()+8,address+8|1);
        let original=GuestFunction::from_addr_with_thumb_bit(trampoline.to_bits()|1);
        let hook=match kind{
            0=>{env.framework_state.uikit.dmc4_input.rect_original=Some(original);let(_,f)=crate::export_c_func!(rect010r2(_,_,_,_,_));env.dyld.create_guest_function(&mut env.mem,"DMC4_UI100_rect",f)},
            1=>{env.framework_state.uikit.dmc4_input.pict_original=Some(original);let(_,f)=crate::export_c_func!(pict010r2(_,_,_,_,_,_,_));env.dyld.create_guest_function(&mut env.mem,"DMC4_UI100_composite",f)},
            _=>{env.framework_state.uikit.dmc4_input.sprite_original=Some(original);let(_,f)=crate::export_c_func!(sprite010r2(_,_,_,_,_,_,_,_,_,_));env.dyld.create_guest_function(&mut env.mem,"DMC4_UI100_sprite",f)}
        };let mut jump=[0u8;8];jump[..4].copy_from_slice(&[0xdf,0xf8,0,0xf0]);jump[4..].copy_from_slice(&hook.addr_with_thumb_bit().to_le_bytes());
        env.framework_state.uikit.dmc4_input.render_hooks.push(super::console010r2::RenderHook{address,original:signature,jump,active:false});
    }
    let soft_trampoline=env.mem.alloc(16).cast::<u8>();env.mem.bytes_at_mut(soft_trampoline,8).copy_from_slice(&soft_signature);thumb_jump(env,soft_trampoline.to_bits()+8,0x50c29);
    env.framework_state.uikit.dmc4_input.soft_draw_original=Some(GuestFunction::from_addr_with_thumb_bit(soft_trampoline.to_bits()|1));
    let(_,soft_fn)=crate::export_c_func!(soft_draw(_));let soft_hook=env.dyld.create_guest_function(&mut env.mem,"DMC4_SoftButton_control_visuals",soft_fn);
    thumb_jump(env,0x50c20,soft_hook.addr_with_thumb_bit());env.cpu.invalidate_cache_range(0x50c20,8);
    let draw_trampoline=env.mem.alloc(16).cast::<u8>();
    env.mem.bytes_at_mut(draw_trampoline,8).copy_from_slice(&PROLOGUE);
    thumb_jump(env,draw_trampoline.to_bits()+8,0x76c41);
    env.framework_state.uikit.dmc4_input.draw_original=Some(GuestFunction::from_addr_with_thumb_bit(draw_trampoline.to_bits()|1));
    let(_,draw_fn)=crate::export_c_func!(cpad_draw(_));
    let draw_hook=env.dyld.create_guest_function(&mut env.mem,"DMC4_CPad_control_visuals",draw_fn);
    thumb_jump(env,0x76c38,draw_hook.addr_with_thumb_bit());env.cpu.invalidate_cache_range(0x76c38,8);
    }
    // Exact executable identity has already been checked. All three entry
    // prologues are eight complete PC-free bytes, with original code retained.
    for(address,signature,kind)in[(0x5078,PROLOGUE,0),(0x66c4,PROLOGUE,1),(0x32a9c,soft_signature,2)]{
        if env.mem.get_bytes_fallible(ConstVoidPtr::from_bits(address),8)!=Some(signature.as_slice()){crate::log::write_line("NORMAL100_REJECTED: exact entry signature mismatch");continue;}
        let trampoline=env.mem.alloc(16).cast::<u8>();env.mem.bytes_at_mut(trampoline,8).copy_from_slice(&signature);thumb_jump(env,trampoline.to_bits()+8,address+8|1);
        let original=GuestFunction::from_addr_with_thumb_bit(trampoline.to_bits()|1);
        let hook=match kind{
            0=>{env.framework_state.uikit.dmc4_input.normal_original=Some(original);let(_,f)=crate::export_c_func!(normal100(_));env.dyld.create_guest_function(&mut env.mem,"DMC4_Normal_layout",f)},
            1=>{env.framework_state.uikit.dmc4_input.prefs_original=Some(original);let(_,f)=crate::export_c_func!(prefs100(_));env.dyld.create_guest_function(&mut env.mem,"DMC4_Normal_loaded_preferences",f)},
            _=>{env.framework_state.uikit.dmc4_input.option_original=Some(original);let(_,f)=crate::export_c_func!(option100(_));env.dyld.create_guest_function(&mut env.mem,"DMC4_Console_options_without_Buttons",f)}
        };thumb_jump(env,address,hook.addr_with_thumb_bit());env.cpu.invalidate_cache_range(address,8);
    }
    let trampoline=env.mem.alloc(16).cast::<u8>(); assert_eq!(trampoline.to_bits()%4,0);
    env.mem.bytes_at_mut(trampoline,8).copy_from_slice(&PROLOGUE);
    thumb_jump(env,trampoline.to_bits()+8,(CALLER+8)|1);
    env.framework_state.uikit.dmc4_input.bridge_original=Some(GuestFunction::from_addr_with_thumb_bit(trampoline.to_bits()|1));
    let (_,function)=crate::export_c_func!(cpad_call(_));
    let hook=env.dyld.create_guest_function(&mut env.mem,"DMC4_CPad_caller_bridge",function);
    thumb_jump(env,CALLER,hook.addr_with_thumb_bit()); env.cpu.invalidate_cache_range(CALLER,8);
    crate::log::write_line("INPUT_BRIDGE_READY: DMC4 1.05.01 executable SHA1 matched; CPad caller=0x76e60; original touches retained");
    #[cfg(target_os="horizon")]
    crate::log::early_line("R82_BRIDGE_INSTALL_READY");
    crate::hang010::milestone(96,"R96_DMC4_BRIDGE_INSTALL_DONE");
}
pub(super) fn enforce100(env:&mut Environment){
    if env.framework_state.uikit.dmc4_input.normal_original.is_none(){return;}
    if let Some(app)=super::dmc4_input::app_address(env){
        let changed=normalize100(env,app);
        if changed&&super::dmc4_input::live_layout(env).is_some_and(|l|l.get(29).is_some()&&l.get(23).is_none()){normal100(env,app);}
    }
}
fn normalize100(env:&mut Environment,app:u32)->bool {
    let old=super::dmc4_input::word(env,app+0xdbc);
    let changed=old!=Some(1);
    if old.is_some(){env.mem.write(MutPtr::<u32>::from_bits(app+0xdbc),1);env.mem.write(MutPtr::<u32>::from_bits(app+0x11c8),1);}
    if changed{crate::log::write_line(&format!("NORMAL100: field=App+0xdbc preference_index=16 previous={old:?} Normal=1 mirror=App+0x11c8 unrelated_fields=unchanged"));}changed
}
fn prefs100(env:&mut Environment,app:u32)->u32 {
    let original=env.framework_state.uikit.dmc4_input.prefs_original.unwrap();let result:u32=original.call_from_host(env,(app,));
    if normalize100(env,app){let():()=GuestFunction::from_addr_with_thumb_bit(0x336e9).call_from_host(env,(app,1u32));}result
}
fn normal100(env:&mut Environment,app:u32)->u32 {
    normalize100(env,app);let original=env.framework_state.uikit.dmc4_input.normal_original.unwrap();let result:u32=original.call_from_host(env,(app,));
    if let Some(l)=super::dmc4_input::live_layout(env){let signature=l.targets.iter().fold(0u64,|v,t|v|(1u64<<t.slot));
        if env.framework_state.uikit.dmc4_input.action_layout_log!=Some(signature){env.framework_state.uikit.dmc4_input.action_layout_log=Some(signature);crate::log::write_line(&format!("INPUT100_LAYOUT: slot21={} slot23={} slot24={} slot25={} buttons_mode=1 signature={signature:#x}",l.get(21).is_some(),l.get(23).is_some(),l.get(24).is_some(),l.get(25).is_some()));crate::log::write_line("INPUT150_FACE_MAP: B=jump/slot24/key4 Y=gun/slot23/key8 X=sword/slot21/key10000 A=original_style_action/slot25/key2 ZL=gun ZR=jump");crate::log::write_line(&format!("INPUT150_HUD_POWER: slot26={} key80000 aggregated=L|R original_character_dispatch=true held_release_preserved=true",l.get(26).is_some()));}
    }result
}
fn console_option100(env:&mut Environment,app:u32){
    normalize100(env,app);
    if env.framework_state.uikit.dmc4_input.hud_visibility.console()&&super::console010r2::buttons_context(env,app)&&super::dmc4_input::word(env,app+0x27d4)==Some(0)&&super::dmc4_input::word(env,app+0x1dc).is_some_and(|n|n>1){
        env.mem.write(MutPtr::<u32>::from_bits(app+0x27d4),1);env.mem.write(MutPtr::<u32>::from_bits(app+0x1d4),1);
        // Exact original OptionSettingLoop moves the arrows with SetPadPosY(6,100).
        // Preserve its hitbox as well as its selected-row art. Do not rewrite other slots.
        let signature=[0x00,0x6b,0x8b,0x00,0x89,0x01,0x19,0x44,0x09,0x18,0xca,0x60,0x70,0x47];
        if env.mem.get_bytes_fallible(ConstVoidPtr::from_bits(0x76610),14)==Some(signature.as_slice()) {
            if let Some(pad)=super::dmc4_input::word(env,app+0xb0) {
                if super::dmc4_input::word(env,pad).is_some_and(|n|n>6&&n<=32) {
                    let():()=GuestFunction::from_addr_with_thumb_bit(0x76611).call_from_host(env,(pad,6u32,100u32));
                }
            }
        }
    }
}
fn option100(env:&mut Environment,app:u32)->u32{
    console_option100(env,app);let original=env.framework_state.uikit.dmc4_input.option_original.unwrap();let result:u32=original.call_from_host(env,(app,));console_option100(env,app);result
}
fn thumb_jump(env:&mut Environment,address:u32,destination:u32) {
    env.mem.bytes_at_mut(MutPtr::<u8>::from_bits(address),4).copy_from_slice(&[0xdf,0xf8,0x00,0xf0]);
    env.mem.write(MutPtr::<u32>::from_bits(address+4),destination);
}
fn frame_relocation(signature:[u8;8],resume:u32,literal:u32)->[u8;24] {
    let mut bytes=[0u8;24];bytes[..6].copy_from_slice(&signature[..6]);
    bytes[6..16].copy_from_slice(&[0x00,0xbf,0xdf,0xf8,0x08,0x10,0xdf,0xf8,0x00,0xf0]);
    bytes[16..20].copy_from_slice(&resume.to_le_bytes());bytes[20..24].copy_from_slice(&literal.to_le_bytes());bytes
}
pub(super) fn physical_keys(input:Snapshot,layout:&Layout)->u32 {
    let mut keys=0;
    for (mask,slot,key) in [(dmc4_input::X,21,0x10000),(dmc4_input::A,25,2),(dmc4_input::B|dmc4_input::ZR,24,4),(dmc4_input::Y|dmc4_input::ZL,23,8),(dmc4_input::L|dmc4_input::R,26,0x80000),(dmc4_input::PLUS,27,0x1000000),(dmc4_input::MINUS,22,1)] {
        if input.buttons&mask!=0 && layout.get(slot).is_some() {keys|=key;}
    } keys
}
fn cpad_call(env:&mut Environment,pad:u32)->u32 {
    let original=env.framework_state.uikit.dmc4_input.bridge_original.expect("installed CPad hook");
    let mut result:u32=original.call_from_host(env,(pad,));
    let state=&env.framework_state.uikit.dmc4_input;
    if !state.bridge_active {
        let pending=env.framework_state.uikit.dmc4_input.menu_pending.take();
        let epoch=env.framework_state.uikit.dmc4_input.menu_pending_epoch.take();
        let write=env.framework_state.uikit.dmc4_input.menu_pending_write.take();
        if let Some((expected_app,expected_scene,expected_subscene,key))=pending {
            if let Some(app)=super::dmc4_input::app_address(env) {
                if epoch.is_none_or(|e|e==super::menu009::epoch(env,pad)) && app==expected_app && super::dmc4_input::word(env,app+0x1bc)==Some(expected_scene) && super::dmc4_input::word(env,app+0x1c8)==Some(expected_subscene) && super::dmc4_input::word(env,app+0xb0)==Some(pad) {
                    if let Some((offset,value))=write{if matches!(offset,0x1d4|0x1e0|0x27f4){env.mem.write(MutPtr::<u32>::from_bits(app+offset),value);}}
                    let flash=env.mem.read(MutPtr::<u32>::from_bits(pad+0x4c));env.mem.write(MutPtr::<u32>::from_bits(pad+0x4c),flash|key);result|=key;
                }
            }
        }
        return result;
    }
    let input=state.snapshot;
    let Some(layout)=super::dmc4_input::live_layout(env) else{return result;};
    if layout.token!=u64::from(pad) || layout.get(29).is_none() || input.instance.is_none() {return result;}
    let mut keys=physical_keys(input,&layout);let norm=dmc4_input::deadzone(input.left,0.18);
    if norm!=(0.0,0.0) {
        // Preserve the game's angular convention. Native movement consumes
        // eight directions; no invented proportional speed/guest clock change.
        // Use the raw direction after the radial gate: rescaled magnitudes
        // immediately outside the deadzone can quantize both axes to zero.
        let angle:i32=GuestFunction::from_addr_with_thumb_bit(0x141c0|1).call_from_host(env,((-input.left.0*32767.0).round() as i32,(-input.left.1*32767.0).round() as i32));
        let entries=env.mem.read(MutPtr::<u32>::from_bits(pad+0x30));
        env.mem.write(MutPtr::<i32>::from_bits(entries+29*0x44+0x20),angle);keys|=0x200000;
    }
    if keys!=0 {let flash=env.mem.read(MutPtr::<u32>::from_bits(pad+0x4c));env.mem.write(MutPtr::<u32>::from_bits(pad+0x4c),flash|keys);result|=keys;}
    result
}
/// Only the CPad control renderer is intercepted. PaintTask renders health,
/// gauges and informational HUD separately before this function is entered.
fn hide_controls(bridge:bool,controller:bool,live_gameplay:bool,state:u32,scene:u32)->bool {
    bridge && controller && live_gameplay && state==0x17 && !matches!(scene,7|8)
}
fn change_frame(env:&mut Environment,app:u32,hz:i32){
    let lr=env.cpu.regs()[crate::cpu::Cpu::LR];let scene=super::dmc4_input::scene_info(env);
    let gameplay=super::dmc4_input::live_layout(env).is_some_and(|l|l.get(29).is_some());
    if hz>0 {
        let signature=(hz,scene.0,scene.1,lr);
        if env.framework_state.uikit.dmc4_input.cadence_log!=Some(signature){env.framework_state.uikit.dmc4_input.cadence_log=Some(signature);
        crate::log::write_line(&format!("CADENCE010_RATE: selected_hz={hz} state={} scene={} caller_pc={lr:#x} period_ms={:?} device_flag={:?} path=exact_mission_branch clock_multiplier=1.0",scene.0,scene.1,super::dmc4_input::word(env,app+0x170),env.mem.get_bytes_fallible(ConstVoidPtr::from_bits(app+0x2c78),1)));}
        crate::performance008::rate_change(1.0/f64::from(hz),0x2f98c,lr,scene,gameplay,env.startup_time.elapsed().as_micros());}
    let original=env.framework_state.uikit.dmc4_input.frame_original.expect("guarded cadence hook");let():()=original.call_from_host(env,(app,hz));
}
fn update_hud(env:&mut Environment,live:bool)->bool {
    let scene=super::dmc4_input::scene_info(env);let ms=env.startup_time.elapsed().as_millis()as u64;
    let s=&mut env.framework_state.uikit.dmc4_input;
    let old_mode=s.hud_visibility.mode;
    let hidden=s.hud_visibility.update_at(s.bridge_original.is_some(),s.snapshot.instance.is_some(),live,scene.0,scene.1,ms);
    super::hud009::CONTROLLER_WARNING.store(s.hud_visibility.warning,std::sync::atomic::Ordering::Relaxed);
    crate::hang010::scene(scene.0,scene.1,s.snapshot.instance.is_some(),s.hud_visibility.mode as u64,s.menu_pending.is_some());
    if hidden!=s.hud_hidden || old_mode!=s.hud_visibility.mode {crate::log::write_line(&format!("HUD010_VISIBILITY: hidden={hidden} lifecycle={:?} state={} scene={} live_geometry={live}; informational_HUD_and_touch_logic=retained",s.hud_visibility,scene.0,scene.1));s.hud_hidden=hidden;}hidden
}
/// Only exact native menu + live Back binding are eligible. Original menu
/// content/highlights and CPad hit-testing fields are never suppressed.
fn menu_back_regions(env:&Environment)->Option<(u32,Vec<crate::dmc4_input::Target>,Layout)> {
    let app=super::dmc4_input::app_address(env)?;let state=super::dmc4_input::word(env,app+0x1bc)?;let scene=super::dmc4_input::word(env,app+0x1c8)?;let kind=super::menu009::kind(state,scene,super::dmc4_input::word(env,app+0x1368)?,super::dmc4_input::word(env,app+0x11c0)?)?;
    let layout=super::dmc4_input::live_layout(env)?;let back=super::dmc4_input::word(env,app+0xdd4)?;
    let console=env.framework_state.uikit.dmc4_input.hud_visibility.console();
    let targets=layout.targets.iter().copied().filter(|t|super::menu009::hide_back(state,scene,kind,console,back,super::menu009::key(env,&layout,*t).unwrap_or(0)) || console&&super::console010r1::role(env,app,&layout,*t)==Some(super::console010r1::Role::Back)).collect();
    Some((app,targets,layout))
}
fn soft_draw(env:&mut Environment,app:u32){
    let valid=super::dmc4_input::app_address(env)==Some(app);
    let live=valid && super::dmc4_input::live_layout(env).is_some_and(|l|l.get(29).is_some());
    if valid && update_hud(env,live){return;}
    let mut saved=Vec::new();
    if valid&&env.framework_state.uikit.dmc4_input.hud_visibility.console(){
        for(off,art,role)in super::console010r2::soft_roles(env,app){saved.push((app+off,art));env.mem.write(MutPtr::<u32>::from_bits(app+off),u32::MAX);super::console010r2::log(env,app,role,"SoftButton entire plate and composite",4);}
    }
    let original=env.framework_state.uikit.dmc4_input.soft_draw_original.expect("guarded soft button hook");let():()=original.call_from_host(env,(app,));
    for(addr,value)in saved{env.mem.write(MutPtr::<u32>::from_bits(addr),value);}
}
fn cpad_draw(env:&mut Environment,pad:u32){
    let valid=super::dmc4_input::app_address(env).and_then(|a|super::dmc4_input::word(env,a+0xb0))==Some(pad);
    let live=valid && super::dmc4_input::live_layout(env).is_some_and(|l|l.get(29).is_some());
    if valid && update_hud(env,live){return;}
    let mut saved=Vec::new();
    if valid&&env.framework_state.uikit.dmc4_input.hud_visibility.console(){if let Some(app)=super::dmc4_input::app_address(env){if let Some(layout)=super::dmc4_input::live_layout(env){if layout.token==u64::from(pad){
        if let Some(entries)=super::dmc4_input::word(env,pad+0x30){for target in &layout.targets{
            if let Some(role)=super::console010r2::role(env,app,&layout,*target){let addr=entries+u32::from(target.slot)*0x44+0x40;
                if let Some(texture)=super::dmc4_input::word(env,addr){if texture!=0{saved.push((addr,texture));env.mem.write(MutPtr::<u32>::from_bits(addr),0);super::console010r2::log(env,app,role,"CPad complete texture draw",1);}}
            }
        }}
    }}}}
    // CPad::draw checks only each texture pointer before Sprite_Draw2. Restore
    // immediately, retaining all control flags, keys, hit shapes and ownership.
    let original=env.framework_state.uikit.dmc4_input.draw_original.expect("guarded draw hook");let():()=original.call_from_host(env,(pad,));
    for(addr,value)in saved{env.mem.write(MutPtr::<u32>::from_bits(addr),value);}
}
fn paint010r2(env:&mut Environment,app:u32){
    let valid=super::dmc4_input::app_address(env)==Some(app);
    if valid{console_option100(env,app);let live=super::dmc4_input::live_layout(env).is_some_and(|l|l.get(29).is_some());update_hud(env,live);super::console010r2::update_draw_hooks(env,app);}
    let old=env.framework_state.uikit.dmc4_input.draw_app.replace(app);
    let original=env.framework_state.uikit.dmc4_input.paint_original.expect("guarded PaintTask hook");let():()=original.call_from_host(env,(app,));
    env.framework_state.uikit.dmc4_input.draw_app=old;
}
fn rect010r2(env:&mut Environment,core:u32,rect:u32,color:u32,alpha:u32,mode:u32)->u32{
    let lr=env.cpu.regs()[crate::cpu::Cpu::LR];let scene=super::dmc4_input::scene_info(env);
    if let Some(app)=env.framework_state.uikit.dmc4_input.draw_app{if env.framework_state.uikit.dmc4_input.hud_visibility.console()&&super::console010r2::pause_rect(scene.0,scene.1,lr){super::console010r2::log(env,app,super::console010r2::Role::GameplayPauseShortcut,"CockpitDraw entire plate",1);return core;}if env.framework_state.uikit.dmc4_input.hud_visibility.console()&&super::console010r2::rect_help(scene.0,scene.1,lr){super::console010r2::log(env,app,super::console010r2::Role::Help,"Sprite_DrawRect2 whole plate",1);return core;}}
    env.framework_state.uikit.dmc4_input.rect_original.unwrap().call_from_host(env,(core,rect,color,alpha,mode))
}
fn pict010r2(env:&mut Environment,app:u32,texture:u32,arts:u32,x:u32,y:u32,alpha:u32,flags:u32)->u32{
    let lr=env.cpu.regs()[crate::cpu::Cpu::LR];let scene=super::dmc4_input::scene_info(env);
    if env.framework_state.uikit.dmc4_input.draw_app==Some(app)&&env.framework_state.uikit.dmc4_input.hud_visibility.console()&&super::console010r2::pause_pict(scene.0,scene.1,lr){super::console010r2::log(env,app,super::console010r2::Role::GameplayPauseShortcut,"CockpitDraw complete PictData3 composite",1);return app;}
    if env.framework_state.uikit.dmc4_input.draw_app==Some(app)&&env.framework_state.uikit.dmc4_input.hud_visibility.console()&&super::console010r2::pict_help(scene.0,scene.1,lr){super::console010r2::log(env,app,super::console010r2::Role::Help,"SubPictDrawImg 0x2a3 shadow 0x2a2 frame 0x2a6 question",3);return app;}
    env.framework_state.uikit.dmc4_input.pict_original.unwrap().call_from_host(env,(app,texture,arts,x,y,alpha,flags))
}
fn sprite010r2(env:&mut Environment,core:u32,texture:u32,shape:u32,x:u32,y:u32,alpha:u32,flags:u32,sx:u32,sy:u32,mode:u32)->u32{
    if let Some(app)=env.framework_state.uikit.dmc4_input.draw_app{if env.framework_state.uikit.dmc4_input.hud_visibility.console(){if let Some(role)=super::console010r2::draw_role(env,app,shape){super::console010r2::log(env,app,role,"Sprite_Draw2 entire control art",1);return core;}}}
    env.framework_state.uikit.dmc4_input.sprite_original.unwrap().call_from_host(env,(core,texture,shape,x,y,alpha,flags,sx,sy,mode))
}
#[cfg(test)] mod tests { use super::*;
    #[test] fn cadence009_exact_mission_branch_old_fast_guarded_and_other_rates_preserved(){
        let ipa=std::env::var("DMC4_TEST_IPA").unwrap();let data=crate::fs::BundleData::open_ipa(std::path::Path::new(&ipa)).unwrap();
        let(bundle,fs)=crate::bundle::Bundle::new_bundle_and_fs_from_host_path(data,true).unwrap();let mut options=crate::options::Options::default();options.headless=true;
        let mut env=Environment::new(bundle,fs,options,vec![]).unwrap();env.prepare_guest_fixture();
        let original=env.mem.bytes_at(MutPtr::<u8>::from_bits(0x446a4),44).to_vec();
        let unrelated=env.mem.bytes_at(MutPtr::<u8>::from_bits(0x2e7da),16).to_vec();
        let app=env.mem.calloc(0x3300).to_bits();
        env.mem.bytes_at_mut(MutPtr::<u8>::from_bits(0x446c8),4).copy_from_slice(&[0x77,0xdf,0x00,0xbf]);
        for (flag,period) in [(1u8,76u32),(0,38)]{
            env.mem.write(MutPtr::<u8>::from_bits(app+0x2c78),flag);
            env.mem.write(MutPtr::<u32>::from_bits(app+0x174),0);
            env.cpu.regs_mut()[5]=app;env.cpu.regs_mut()[3]=0x2e14;env.cpu.regs_mut()[4]=0;
            env.cpu.branch(GuestFunction::from_addr_with_thumb_bit(0x446a5));let mut ticks=100;
            assert!(matches!(env.cpu.run_or_step(&mut env.mem,Some(&mut ticks)),crate::cpu::CpuState::Svc(0x77)));
            assert_eq!(env.mem.read(MutPtr::<u32>::from_bits(app+0x170)),period);
        }
        // The branch signature ends before the fixture's SVC replacement.
        env.framework_state.uikit.dmc4_input.cadence=crate::cadence200::GameplayCadence::Hz26;
        install(&mut env);assert!(env.framework_state.uikit.dmc4_input.bridge_original.is_some());
        for flag in [0u8,1] {
            env.mem.write(MutPtr::<u8>::from_bits(app+0x2c78),flag);
            env.mem.write(MutPtr::<u32>::from_bits(app+0x174),0);
            env.cpu.regs_mut()[5]=app;env.cpu.regs_mut()[3]=0x2e14;env.cpu.regs_mut()[4]=0;
            env.cpu.branch(GuestFunction::from_addr_with_thumb_bit(0x446a5));let mut ticks=100;
            assert!(matches!(env.cpu.run_or_step(&mut env.mem,Some(&mut ticks)),crate::cpu::CpuState::Svc(0x77)));
            assert_eq!(env.mem.read(MutPtr::<u32>::from_bits(app+0x170)),38);
            assert_eq!(env.mem.read(MutPtr::<u8>::from_bits(app+0x2c78)),flag);
            assert_eq!(1000/env.mem.read(MutPtr::<u32>::from_bits(app+0x170)),26);
        }
        let after=env.mem.bytes_at(MutPtr::<u8>::from_bits(0x446a4),36);for i in 0..36{if i!=6&&i!=7{assert_eq!(after[i],original[i]);}}
        assert_eq!(env.mem.bytes_at(MutPtr::<u8>::from_bits(0x2e7da),16),unrelated);
        let stub=env.mem.alloc(4).to_bits();env.mem.bytes_at_mut(MutPtr::<u8>::from_bits(stub),4).copy_from_slice(&[0x01,0x60,0x70,0x47]);
        env.framework_state.uikit.dmc4_input.frame_original=Some(GuestFunction::from_addr_with_thumb_bit(stub|1));
        for hz in [18,28,50]{change_frame(&mut env,app,hz);assert_eq!(env.mem.read(MutPtr::<i32>::from_bits(app)),hz);}
    }

    #[test] fn menu009_native_cursor_eligibility_pending_epoch_and_signature_rejection(){
        let ipa=std::env::var("DMC4_TEST_IPA").unwrap();let data=crate::fs::BundleData::open_ipa(std::path::Path::new(&ipa)).unwrap();
        let(bundle,fs)=crate::bundle::Bundle::new_bundle_and_fs_from_host_path(data,true).unwrap();let mut options=crate::options::Options::default();options.headless=true;
        let mut env=Environment::new(bundle,fs,options,vec![]).unwrap();env.prepare_guest_fixture();
        let original=env.mem.bytes_at(MutPtr::<u8>::from_bits(CALLER),8).to_vec();
        env.mem.write(MutPtr::<u8>::from_bits(0x446aa),0);
        install(&mut env);assert!(env.framework_state.uikit.dmc4_input.bridge_original.is_none());
        assert_eq!(env.mem.bytes_at(MutPtr::<u8>::from_bits(CALLER),8),original);
        env.mem.bytes_at_mut(MutPtr::<u8>::from_bits(0x446aa),2).copy_from_slice(&[0x33,0xb1]);
        env.framework_state.uikit.dmc4_input.bridge_attempted=false;install(&mut env);
        let app=env.mem.calloc(0x3300).to_bits();let singleton=env.mem.calloc(4).to_bits();let pad=env.mem.calloc(0x80).to_bits();let entries=env.mem.calloc(3*0x44).to_bits();
        env.bins[0].exported_symbols.insert("__ZN7AppMain4pAppE".into(),singleton);
        for(addr,value)in[(singleton,app),(app+0xb0,pad),(pad,3),(pad+8,7),(pad+0x30,entries),(app+0x1dc,3),(app+0x1e8,2)]{env.mem.write(MutPtr::<u32>::from_bits(addr),value);}
        // Execute the game's real cursor helpers and native wraparound, with
        // state0 avoiding unrelated sound calls in this isolated fixture.
        let sp=env.cpu.regs()[crate::cpu::Cpu::SP];
        let _:()=GuestFunction::from_addr_with_thumb_bit(0x562bd).call_from_host(&mut env,(app,));assert_eq!(env.mem.read(MutPtr::<u32>::from_bits(app+0x1d4)),1);
        let _:()=GuestFunction::from_addr_with_thumb_bit(0x56289).call_from_host(&mut env,(app,));assert_eq!(env.mem.read(MutPtr::<u32>::from_bits(app+0x1d4)),0);
        let _:()=GuestFunction::from_addr_with_thumb_bit(0x56289).call_from_host(&mut env,(app,));assert_eq!(env.mem.read(MutPtr::<u32>::from_bits(app+0x1d4)),2);assert_eq!(env.cpu.regs()[crate::cpu::Cpu::SP],sp);
        env.mem.write(MutPtr::<u32>::from_bits(app+0x1bc),0xd);
        let layout=Layout{token:u64::from(pad),targets:(0..3).map(|slot|crate::dmc4_input::Target{slot,center:(150.0,75.0+slot as f32*45.0),radius:25.0}).collect()};
        for i in 0..3{env.mem.write(MutPtr::<u32>::from_bits(entries+i*0x44),0x10u32<<i);}
        assert_eq!(super::super::menu009::mode_targets(&env,&layout,app,0).len(),1);
        env.mem.write(MutPtr::<u32>::from_bits(app+0xec0),0x280);assert_eq!(super::super::menu009::mode_targets(&env,&layout,app,0).len(),3);
        assert_eq!(super::super::menu009::mode_targets(&env,&layout,app,1).len(),1);env.mem.write(MutPtr::<u32>::from_bits(app+0xf10),1);assert_eq!(super::super::menu009::mode_targets(&env,&layout,app,1).len(),2);
        env.mem.write(MutPtr::<u32>::from_bits(app+0xec0),0x78);assert_eq!(super::super::menu009::mode_targets(&env,&layout,app,2).len(),3);
        let stub=env.mem.alloc(4).to_bits();env.mem.bytes_at_mut(MutPtr::<u8>::from_bits(stub),4).copy_from_slice(&[0x2a,0x20,0x70,0x47]);env.framework_state.uikit.dmc4_input.bridge_original=Some(GuestFunction::from_addr_with_thumb_bit(stub|1));
        let epoch=super::super::menu009::epoch(&env,pad);
        env.framework_state.uikit.dmc4_input.menu_pending=Some((app,0xd,0,0x10000));env.framework_state.uikit.dmc4_input.menu_pending_epoch=Some(epoch);
        assert_eq!(cpad_call(&mut env,pad),42|0x10000);assert_eq!(cpad_call(&mut env,pad),42);
        env.mem.write(MutPtr::<u32>::from_bits(pad+0x4c),0);
        env.framework_state.uikit.dmc4_input.menu_pending=Some((app,0xd,0,0x10000));env.framework_state.uikit.dmc4_input.menu_pending_epoch=Some(epoch);
        env.mem.write(MutPtr::<u32>::from_bits(app+0x1368),1);
        assert_eq!(cpad_call(&mut env,pad),42);assert_eq!(env.mem.read(MutPtr::<u32>::from_bits(pad+0x4c)),0);
        assert!(env.framework_state.uikit.dmc4_input.menu_pending.is_none());
    }

    fn draw_probe010(env:&mut Environment,pad:u32){
        let entries=env.mem.read(MutPtr::<u32>::from_bits(pad+0x30));
        assert_eq!(env.mem.read(MutPtr::<u32>::from_bits(entries+0x40)),0);
        assert_eq!(env.mem.read(MutPtr::<u32>::from_bits(entries+0x44+0x40)),0xabcdef);
        assert_eq!(env.mem.read(MutPtr::<u32>::from_bits(pad+8)),3);
        assert_eq!(env.mem.read(MutPtr::<u32>::from_bits(entries)),0x80);
    }
    fn soft_probe010(env:&mut Environment,app:u32){assert_eq!(env.mem.read(MutPtr::<u32>::from_bits(app+0x128c)),u32::MAX);assert_eq!(env.mem.read(MutPtr::<u32>::from_bits(app+0x1290)),5);}
    #[test]fn selective_back_art_restores_texture_soft_fields_and_input(){
        let ipa=std::env::var("DMC4_TEST_IPA").unwrap();let data=crate::fs::BundleData::open_ipa(std::path::Path::new(&ipa)).unwrap();let(bundle,fs)=crate::bundle::Bundle::new_bundle_and_fs_from_host_path(data,true).unwrap();let mut options=crate::options::Options::default();options.headless=true;let mut env=Environment::new(bundle,fs,options,vec![]).unwrap();env.prepare_guest_fixture();
        let app=env.mem.calloc(0x3300).to_bits();let singleton=env.mem.calloc(4).to_bits();let pad=env.mem.calloc(0x80).to_bits();let entries=env.mem.calloc(0x88).to_bits();let shape=env.mem.calloc(8).to_bits();
        env.bins[0].exported_symbols.insert("__ZN7AppMain4pAppE".into(),singleton);
        for(addr,value)in[(singleton,app),(app+0xb0,pad),(pad,2),(pad+8,3),(pad+0x30,entries),(app+0x1bc,0xd),(app+0x1370,u32::MAX),(app+0xdd4,0x80),(app+0x1290,5),(entries,0x80),(entries+0x44,0x10),(entries+0x40,0x123456),(entries+0x44+0x40,0xabcdef)]{env.mem.write(MutPtr::<u32>::from_bits(addr),value);}
        for off in[0,0x44]{for(addr,value)in[(entries+off+4,2),(entries+off+8,30),(entries+off+12,30),(entries+off+0x30,shape)]{env.mem.write(MutPtr::<u32>::from_bits(addr),value);}}
        env.mem.bytes_at_mut(MutPtr::<u8>::from_bits(shape),8).copy_from_slice(&[0,0,0,0,30,0,30,0]);
        let(_,draw)=crate::export_c_func!(draw_probe010(_));let draw=env.dyld.create_guest_function(&mut env.mem,"fixture010_draw",draw);
        let(_,soft)=crate::export_c_func!(soft_probe010(_));let soft=env.dyld.create_guest_function(&mut env.mem,"fixture010_soft",soft);
        env.framework_state.uikit.dmc4_input.bridge_original=Some(draw);env.framework_state.uikit.dmc4_input.draw_original=Some(draw);env.framework_state.uikit.dmc4_input.soft_draw_original=Some(soft);env.framework_state.uikit.dmc4_input.snapshot.instance=Some(1);
        cpad_draw(&mut env,pad);assert_eq!(env.mem.read(MutPtr::<u32>::from_bits(entries+0x40)),0x123456);soft_draw(&mut env,app);assert_eq!(env.mem.read(MutPtr::<u32>::from_bits(app+0x128c)),0);
        env.framework_state.uikit.dmc4_input.hud_visibility.real_touch();env.framework_state.uikit.dmc4_input.snapshot.instance=None;update_hud(&mut env,false);assert!(menu_back_regions(&env).unwrap().1.is_empty());
    }

    #[test] fn disabled_optional_hooks_preserve_guest_prologues_and_startup_reads(){
        let ipa=std::env::var("DMC4_TEST_IPA").unwrap();let data=crate::fs::BundleData::open_ipa(std::path::Path::new(&ipa)).unwrap();
        let(bundle,fs)=crate::bundle::Bundle::new_bundle_and_fs_from_host_path(data,true).unwrap();let mut options=crate::options::Options::default();options.headless=true;
        let mut env=Environment::new(bundle,fs,options,vec![]).unwrap();env.prepare_guest_fixture();
        assert!(super::super::dmc4_input::live_layout(&env).is_none());
        let singleton=env.mem.calloc(4).to_bits();
        let prior=env.bins[0].exported_symbols.insert("__ZN7AppMain4pAppE".into(),singleton);
        env.mem.write(MutPtr::<u32>::from_bits(singleton),0xfffffff0);
        assert_eq!(super::super::dmc4_input::scene_info(&env),(u32::MAX,u32::MAX,u32::MAX));
        assert!(super::super::dmc4_input::live_layout(&env).is_none());
        if let Some(address)=prior {env.bins[0].exported_symbols.insert("__ZN7AppMain4pAppE".into(),address);} else {env.bins[0].exported_symbols.remove("__ZN7AppMain4pAppE");}
        let before:Vec<_>=[0x2f98c,0x76c38,0x50c20].into_iter().map(|a|env.mem.bytes_at(crate::mem::Ptr::<u8,false>::from_bits(a),8).to_vec()).collect();
        install_with_flags(&mut env,false,false);
        for(a,bytes)in [0x2f98c,0x76c38,0x50c20].into_iter().zip(before){assert_eq!(env.mem.bytes_at(crate::mem::Ptr::<u8,false>::from_bits(a),8),bytes);}
        assert!(env.framework_state.uikit.dmc4_input.bridge_original.is_some());
        assert!(env.framework_state.uikit.dmc4_input.frame_original.is_none());assert!(env.framework_state.uikit.dmc4_input.draw_original.is_none());
    }

    #[test] fn guarded_install_thumb_interworking_stack_and_guest_angles(){
        let ipa=std::env::var("DMC4_TEST_IPA").unwrap();let data=crate::fs::BundleData::open_ipa(std::path::Path::new(&ipa)).unwrap();
        let(bundle,fs)=crate::bundle::Bundle::new_bundle_and_fs_from_host_path(data,true).unwrap();let mut options=crate::options::Options::default();options.headless=true;
        let mut runtime=Environment::new(bundle,fs,options,vec![]).unwrap();let env=&mut runtime;env.prepare_guest_fixture();
        env.mem.write(MutPtr::<u8>::from_bits(CALLER),0u8);install(env);assert!(env.framework_state.uikit.dmc4_input.bridge_original.is_none());assert_eq!(env.mem.read(MutPtr::<u8>::from_bits(CALLER)),0);
        env.mem.bytes_at_mut(MutPtr::<u8>::from_bits(CALLER),8).copy_from_slice(&PROLOGUE);env.framework_state.uikit.dmc4_input.bridge_attempted=false;install(env);assert!(env.framework_state.uikit.dmc4_input.bridge_original.is_some());
        // Synthetic fixture preserves exactly the original three-instruction
        // prologue and balances both pushes before returning a known value.
        let entry=env.mem.alloc(24).to_bits();let trampoline=env.mem.alloc(16).to_bits();
        env.mem.bytes_at_mut(MutPtr::<u8>::from_bits(entry),8).copy_from_slice(&PROLOGUE);
        env.mem.bytes_at_mut(MutPtr::<u8>::from_bits(entry+8),8).copy_from_slice(&[0x2a,0x20,0xbd,0xe8,0x00,0x0d,0xf0,0xbd]);
        env.mem.bytes_at_mut(MutPtr::<u8>::from_bits(trampoline),8).copy_from_slice(&PROLOGUE);thumb_jump(env,trampoline+8,(entry+8)|1);
        env.framework_state.uikit.dmc4_input.bridge_original=Some(GuestFunction::from_addr_with_thumb_bit(trampoline|1));
        let(_,f)=crate::export_c_func!(cpad_call(_));let hook=env.dyld.create_guest_function(&mut env.mem,"fixture_CPad_bridge",f);thumb_jump(env,entry,hook.addr_with_thumb_bit());
        let sp=env.cpu.regs()[crate::cpu::Cpu::SP];for _ in 0..8{let value:u32=GuestFunction::from_addr_with_thumb_bit(entry|1).call_from_host(env,(0u32,));assert_eq!(value,42);assert_eq!(env.cpu.regs()[crate::cpu::Cpu::SP],sp);}
        // Execute the real PC-relative-load relocation shape. Resume at the
        // original address before ADD r1,pc; preserve r4/r7 and both arguments.
        let frame_entry=env.mem.alloc(16).to_bits();let relocated=env.mem.alloc(24).to_bits();
        env.mem.bytes_at_mut(MutPtr::<u8>::from_bits(frame_entry+8),8).copy_from_slice(&[0x79,0x44,0x08,0x46,0x90,0xbd,0x00,0xbf]);
        env.mem.bytes_at_mut(MutPtr::<u8>::from_bits(relocated),24).copy_from_slice(&frame_relocation([0x90,0xb5,0x01,0xaf,0x0c,0x46,0x0b,0x49],(frame_entry+8)|1,0x12345678));
        let r4=env.cpu.regs()[4];let r7=env.cpu.regs()[7];
        let value:u32=GuestFunction::from_addr_with_thumb_bit(relocated|1).call_from_host(env,(7u32,13u32));
        assert_eq!(value,0x12345678+frame_entry+12);assert_eq!(env.cpu.regs()[4],r4);assert_eq!(env.cpu.regs()[7],r7);assert_eq!(env.cpu.regs()[crate::cpu::Cpu::SP],sp);
        // Original guest angle routine (fixed-point angle: 180deg = 2048).
        let math=GuestFunction::from_addr_with_thumb_bit(0x141c1);
        let right:i32=math.call_from_host(env,(4096i32,0i32));let up:i32=math.call_from_host(env,(0i32,-4096i32));let down:i32=math.call_from_host(env,(0i32,4096i32));
        assert_eq!(right,0);assert!((up+1024).abs()<=1);assert!((down-1024).abs()<=1);
        let singleton=env.mem.calloc(4).to_bits();let app=env.mem.calloc(0xe00).to_bits();let pad=env.mem.calloc(0x54).to_bits();let entries=env.mem.calloc(32*0x44).to_bits();let shape=env.mem.calloc(8).to_bits();
        env.bins[0].exported_symbols.insert("__ZN7AppMain4pAppE".into(),singleton);
        let flags=[(21u32,0x10000u32),(22,1),(23,8),(24,4),(25,2),(27,0x1000000),(29,0x200000)];let enabled=flags.iter().fold(0u32,|m,(s,_)|m|(1<<s));
        for(addr,value)in [(singleton,app),(app+0xb0,pad),(pad,32),(pad+8,enabled),(pad+0x30,entries)]{env.mem.write(MutPtr::<u32>::from_bits(addr),value);}
        for(slot,key)in flags{for(offset,value)in [(0,key),(4,3),(8,80),(12,240),(0x30,shape)]{env.mem.write(MutPtr::<u32>::from_bits(entries+slot*0x44+offset),value);}}
        for(i,value)in [0i16,0,40,40].into_iter().enumerate(){env.mem.write(MutPtr::<i16>::from_bits(shape+i as u32*2),value);}
        let state=&mut env.framework_state.uikit.dmc4_input;state.bridge_active=true;state.snapshot=Snapshot{instance:Some(4),buttons:dmc4_input::X|dmc4_input::B|dmc4_input::Y,left:(0.8,0.2),..Default::default()};
        for _ in 0..2{env.mem.write(MutPtr::<u32>::from_bits(pad+0x4c),0u32);let result:u32=GuestFunction::from_addr_with_thumb_bit(entry|1).call_from_host(env,(pad,));assert_eq!(result&0x21000c,0x21000c);assert_eq!(env.mem.read(MutPtr::<u32>::from_bits(pad+0x4c)),0x21000c);}
        let expected:i32=math.call_from_host(env,(-26214i32,-6553i32));assert_eq!(env.mem.read(MutPtr::<i32>::from_bits(entries+29*0x44+0x20)),expected);
        env.framework_state.uikit.dmc4_input.snapshot=Snapshot{instance:Some(4),left:(0.0,-0.18001),..Default::default()};let result:u32=GuestFunction::from_addr_with_thumb_bit(entry|1).call_from_host(env,(pad,));assert_ne!(result&0x200000,0);assert_eq!(env.mem.read(MutPtr::<i32>::from_bits(entries+29*0x44+0x20)),1024);
        for input in [Snapshot{instance:Some(4),..Default::default()},Snapshot::default()]{env.framework_state.uikit.dmc4_input.snapshot=input;env.mem.write(MutPtr::<u32>::from_bits(pad+0x4c),0u32);let result:u32=GuestFunction::from_addr_with_thumb_bit(entry|1).call_from_host(env,(pad,));assert_eq!(result,42);assert_eq!(env.mem.read(MutPtr::<u32>::from_bits(pad+0x4c)),0);}
        // Pause uses the game's verified bit; B consumes its current semantic
        // cancel mask once, and a stale scene token can never activate a menu.
        env.framework_state.uikit.dmc4_input.snapshot=Snapshot{instance:Some(4),buttons:dmc4_input::PLUS,..Default::default()};
        let pause:u32=GuestFunction::from_addr_with_thumb_bit(entry|1).call_from_host(env,(pad,));assert_ne!(pause&0x1000000,0);
        env.framework_state.uikit.dmc4_input.bridge_active=false;env.mem.write(MutPtr::<u32>::from_bits(app+0x1bc),0x17);env.mem.write(MutPtr::<u32>::from_bits(app+0x1c8),8);
        env.framework_state.uikit.dmc4_input.menu_pending=Some((app,0x17,8,0x80000));
        let resume:u32=GuestFunction::from_addr_with_thumb_bit(entry|1).call_from_host(env,(pad,));assert_ne!(resume&0x80000,0);assert!(env.framework_state.uikit.dmc4_input.menu_pending.is_none());
        let again:u32=GuestFunction::from_addr_with_thumb_bit(entry|1).call_from_host(env,(pad,));assert_eq!(again,42);
        env.framework_state.uikit.dmc4_input.menu_pending=Some((app,0x17,8,0x10000));env.mem.write(MutPtr::<u32>::from_bits(app+0x1c8),9);
        let stale:u32=GuestFunction::from_addr_with_thumb_bit(entry|1).call_from_host(env,(pad,));assert_eq!(stale,42);
    }
    #[test] fn keys_require_live_regions_and_merge_aliases(){let l=Layout{token:1,targets:[21,24,25].into_iter().map(|slot|dmc4_input::Target{slot,center:(10.0,10.0),radius:10.0}).collect()};assert_eq!(physical_keys(Snapshot{buttons:dmc4_input::A|dmc4_input::R|dmc4_input::B|dmc4_input::X|dmc4_input::Y,..Default::default()},&l),0x10006);assert_eq!(physical_keys(Snapshot::default(),&l),0);}
    #[test] fn executable_identity_is_exact(){let ipa=std::env::var("DMC4_TEST_IPA").unwrap();let mut z=zip::ZipArchive::new(std::fs::File::open(ipa).unwrap()).unwrap();let mut raw=Vec::new();use std::io::Read;z.by_name("Payload/devil4us.app/devil4us").unwrap().read_to_end(&mut raw).unwrap();assert_eq!(sha1::Sha1::digest(&raw).as_slice(),EXECUTABLE_SHA1);}
    #[test] fn visual_suppression_is_gameplay_controller_only(){
        assert!(hide_controls(true,true,true,0x17,0));
        for args in [(false,true,true,0x17),(true,false,true,0x17),(true,true,false,0x17),(true,true,true,0x12)]{assert!(!hide_controls(args.0,args.1,args.2,args.3,0));}
        for pause in [7,8]{assert!(!hide_controls(true,true,true,0x17,pause));}
        // Predicate affects only control renderer hooks; no state/key mutation
        // and no informational PaintTask or UIKit hit-testing interception.
        let mut m=dmc4_input::Mapper::default();let l=Layout{token:1,targets:vec![dmc4_input::Target{slot:29,center:(80.0,240.0),radius:40.0},dmc4_input::Target{slot:21,center:(400.0,240.0),radius:40.0}]};
        assert_eq!(m.update(Snapshot{instance:Some(1),buttons:dmc4_input::X,left:(0.8,0.0),..Default::default()},&l,true).down.len(),2);
    }
}

#[cfg(test)]mod tests010r1 {
 use super::*;use super::super::{dialog010r1 as dialog,options010r1 as options,console010r1 as console,menu009};
 fn fixture()->(Environment,u32,u32,u32){
  let ipa=std::env::var("DMC4_TEST_IPA").unwrap();let data=crate::fs::BundleData::open_ipa(std::path::Path::new(&ipa)).unwrap();let(bundle,fs)=crate::bundle::Bundle::new_bundle_and_fs_from_host_path(data,true).unwrap();let mut opt=crate::options::Options::default();opt.headless=true;let mut env=Environment::new(bundle,fs,opt,vec![]).unwrap();env.prepare_guest_fixture();
  let app=env.mem.calloc(0x3300).to_bits();let singleton=env.mem.calloc(4).to_bits();let pad=env.mem.calloc(0x80).to_bits();let entries=env.mem.calloc(32*0x44).to_bits();let shape=env.mem.calloc(14).to_bits();
  env.bins[0].exported_symbols.insert("__ZN7AppMain4pAppE".into(),singleton);
  for(a,v)in[(singleton,app),(app+0xb0,pad),(pad,32),(pad+0x30,entries),(pad+8,0x7fffffff),(app+0x1dc,4),(app+0x1e8,2),(app+0xdc4,0x200),(app+0xdc8,0x400),(app+0xdcc,0x800),(app+0xdd0,0x1000),(app+0xdd4,0x80000),(app+0xdd8,0x100000),(app+0x1370,u32::MAX),(app+0x2220,200)]{put(&mut env,a,v);}
  for i in 0..32{for(a,v)in[(entries+i*0x44,1<<i),(entries+i*0x44+4,2),(entries+i*0x44+8,75),(entries+i*0x44+12,50+i*5),(entries+i*0x44+0x30,shape)]{put(&mut env,a,v);}}
  env.mem.bytes_at_mut(MutPtr::<u8>::from_bits(shape),14).copy_from_slice(&[0,0,0,0,20,0,20,0,0,0,0,0,92,0]);
  let stub=env.mem.alloc(4).to_bits();env.mem.bytes_at_mut(MutPtr::<u8>::from_bits(stub),4).copy_from_slice(&[0,0x20,0x70,0x47]);env.framework_state.uikit.dmc4_input.bridge_original=Some(GuestFunction::from_addr_with_thumb_bit(stub|1));
  env.framework_state.uikit.dmc4_input.snapshot.instance=Some(1);env.framework_state.uikit.dmc4_input.hud_visibility.update(true,true,false,9,0);
  (env,app,pad,entries)
 }
 fn put(env:&mut Environment,a:u32,v:u32){env.mem.write(MutPtr::<u32>::from_bits(a),v);}
 fn layout(env:&Environment)->Layout{super::super::dmc4_input::live_layout(env).unwrap()}
 #[test]fn modal_real_layout_exact_epoch_cpad_commit_release_and_stale(){
  let(mut env,app,pad,e)=fixture();put(&mut env,app+0x1bc,0x17);put(&mut env,app+0x1c8,4);put(&mut env,e,0x10000);
  let m=dialog::model(&env,&layout(&env)).unwrap();assert_eq!(m.class,dialog::Class::Information);
  for b in[dmc4_input::A,dmc4_input::B]{let key=dialog::command(m,b).unwrap().0;env.framework_state.uikit.dmc4_input.menu_pending=Some((app,0x17,4,key));env.framework_state.uikit.dmc4_input.menu_pending_epoch=Some(m.epoch);assert_eq!(cpad_call(&mut env,pad),0x10000);assert_eq!(cpad_call(&mut env,pad),0);}
  env.framework_state.uikit.dmc4_input.menu_pending=Some((app,0x17,4,0x10000));env.framework_state.uikit.dmc4_input.menu_pending_epoch=Some(m.epoch);put(&mut env,app+0x29a8,123);put(&mut env,pad+0x4c,0);assert_eq!(cpad_call(&mut env,pad),0);assert_eq!(super::super::dmc4_input::word(&env,pad+0x4c),Some(0));
  put(&mut env,app+0x2210,8);assert!(!dialog::model(&env,&layout(&env)).unwrap().ready);put(&mut env,pad+8,0);assert!(dialog::model(&env,&layout(&env)).is_none());
 }
 #[test]fn story_opcode_animation_scoped_skip_and_wrong_slot_rejected(){
  let(mut env,app,pad,e)=fixture();put(&mut env,app+0x1bc,0x17);put(&mut env,app+0x1c8,13);put(&mut env,e,0x10000);put(&mut env,e+27*0x44,0x1000000);
  let outer=env.mem.calloc(4).to_bits();let inner=env.mem.calloc(4).to_bits();let script=env.mem.calloc(16).to_bits();put(&mut env,app+0x2ea4,outer);put(&mut env,outer,inner);put(&mut env,inner,script);put(&mut env,script+4,(-0x23i32)as u32);
  let m=dialog::model(&env,&layout(&env)).unwrap();assert!(m.advance);assert_eq!(m.skip,0x1000000);assert_eq!(dialog::command(m,dmc4_input::PLUS).unwrap().0,0x1000000);
  put(&mut env,script+4,(-0x15i32)as u32);assert!(!dialog::model(&env,&layout(&env)).unwrap().advance);put(&mut env,script+4,(-0x1ci32)as u32);let m=dialog::model(&env,&layout(&env)).unwrap();assert!(m.advance);assert_eq!(m.skip,0);
  put(&mut env,script+4,(-0x23i32)as u32);put(&mut env,e+27*0x44,4);assert_eq!(dialog::model(&env,&layout(&env)).unwrap().skip,0);put(&mut env,app+0x1d18,0x800);assert!(dialog::model(&env,&layout(&env)).is_none());let _=pad;
 }
 #[test]fn native_option_commands_execute_real_guest_toggles_and_preserve_row(){
  let(mut env,app,_pad,e)=fixture();put(&mut env,app+0x1bc,9);for(i,k)in[0x80000,0x100000,1,2,4,8,0x40].into_iter().enumerate(){put(&mut env,e+i as u32*0x44,k);}
  // Isolate audio side effects only; run original OptionSettingLoop/ROM type table.
  for address in[0x14aac,0x14f38,0x14e48]{env.mem.bytes_at_mut(MutPtr::<u8>::from_bits(address),4).copy_from_slice(&[0,0x20,0x70,0x47]);env.cpu.invalidate_cache_range(address,4);}
  // GOT entries point to the key value itself, not a second allocated pointer.
  let key=0x1186e0;put(&mut env,key,0);put(&mut env,app+0x1dc,4);
  let sp=env.cpu.regs()[crate::cpu::Cpu::SP];
  for row in[0,1]{put(&mut env,app+0x27d4,row);put(&mut env,app+0x1d4,row);for d in[(-1,0),(1,0)]{let l=layout(&env);let cmd=options::command(&env,app,menu009::Native::OptionRows,&l,&l,row,Some(d),0,false).unwrap();assert_eq!(cmd.key,0x40);assert_eq!(cmd.write,None);let field=app+if row==0{0xdbc}else{0xdb8};let old=super::super::dmc4_input::word(&env,field).unwrap();put(&mut env,key,cmd.key);let _:u32=GuestFunction::from_addr_with_thumb_bit(0x32a9d).call_from_host(&mut env,(app,));assert_eq!(super::super::dmc4_input::word(&env,field),Some(u32::from(old==0)));assert_eq!(super::super::dmc4_input::word(&env,app+0x27d4),Some(row));assert_eq!(env.cpu.regs()[crate::cpu::Cpu::SP],sp);}}
  let l=layout(&env);assert!(options::command(&env,app,menu009::Native::OptionRows,&l,&l,1,None,dmc4_input::A,true).is_none());assert_eq!(options::command(&env,app,menu009::Native::OptionRows,&l,&l,1,Some((0,1)),0,true).unwrap().key,4);put(&mut env,app+0x27d4,3);put(&mut env,app+0x1d4,3);assert_eq!(options::command(&env,app,menu009::Native::OptionRows,&l,&l,3,None,dmc4_input::A,true).unwrap().key,0x10000);
 }
 #[test]fn fade_registry_restores_art_excludes_editor_and_keeps_unknown(){
  let(mut env,app,pad,e)=fixture();put(&mut env,app+0x1bc,9);put(&mut env,app+0x2210,80);for(i,k)in[0x80000,0x100000,1,2,4,8,0x40].into_iter().enumerate(){put(&mut env,e+i as u32*0x44,k);}
  let l=layout(&env);assert!(menu009::model(&env).is_none());assert_eq!(console::role(&env,app,&l,l.get(4).unwrap()),Some(console::Role::TouchButtonEditor));assert_eq!(console::role(&env,app,&l,l.get(0).unwrap()),Some(console::Role::Back));assert_eq!(console::role(&env,app,&l,l.get(5).unwrap()),None);
  let table=env.mem.calloc(1017*4).to_bits();let shape=env.mem.calloc(14).to_bits();put(&mut env,app+0x2e50,table);put(&mut env,table+0x2ad*4,shape);put(&mut env,shape+4,0x00120074);let saved=console::begin_draw(&mut env,app);assert_eq!(super::super::dmc4_input::word(&env,shape+4),Some(0));console::end_draw(&mut env,saved);assert_eq!(super::super::dmc4_input::word(&env,shape+4),Some(0x00120074));
  env.framework_state.uikit.dmc4_input.hud_visibility.real_touch();env.framework_state.uikit.dmc4_input.hud_visibility.update(true,false,false,9,0);assert!(console::begin_draw(&mut env,app).is_empty());put(&mut env,e+4*0x44,8);assert_eq!(console::role(&env,app,&layout(&env),l.get(4).unwrap()),None);let _=pad;
 }
 #[test]fn multichoice_cancel_native_cursor_language_enum_wrap_and_clamped_no_action(){
  let(mut env,app,pad,_)=fixture();put(&mut env,app+0x1bc,0x13);put(&mut env,app+0x1c8,0x11);let l=layout(&env);
  let c=options::command(&env,app,menu009::Native::DialogCursor,&l,&l,0,None,dmc4_input::B,true).unwrap();assert_eq!(c.write,Some((0x1e0,1)));assert_eq!(c.key,0x10000);
  env.framework_state.uikit.dmc4_input.menu_pending=Some((app,0x13,0x11,c.key));env.framework_state.uikit.dmc4_input.menu_pending_write=c.write;env.framework_state.uikit.dmc4_input.menu_pending_epoch=Some(menu009::epoch(&env,pad));cpad_call(&mut env,pad);assert_eq!(super::super::dmc4_input::word(&env,app+0x1e0),Some(1));
  put(&mut env,app+0x1bc,0);put(&mut env,app+0x1dc,6);put(&mut env,app+0x1d4,0);let _:()=GuestFunction::from_addr_with_thumb_bit(0x56289).call_from_host(&mut env,(app,));assert_eq!(super::super::dmc4_input::word(&env,app+0x1d4),Some(5));let _:()=GuestFunction::from_addr_with_thumb_bit(0x562bd).call_from_host(&mut env,(app,));assert_eq!(super::super::dmc4_input::word(&env,app+0x1d4),Some(0));
  put(&mut env,app+0x1dc,1);let _:()=GuestFunction::from_addr_with_thumb_bit(0x56289).call_from_host(&mut env,(app,));assert_eq!(super::super::dmc4_input::word(&env,app+0x1d4),Some(0));assert_eq!(options::option_key(0,Some((-1,0)),false),0);
 }
 #[test]fn paint_trampoline_real_thumb_prologue_pc_free_stack_balanced(){
  let(mut env,_,_,_)=fixture();let entry=env.mem.alloc(24).to_bits();let trampoline=env.mem.alloc(16).to_bits();let app=env.mem.calloc(0x200).to_bits();put(&mut env,app+0x1bc,0x17);
  let sig=[0x80,0xb5,0x00,0xaf,0xd0,0xf8,0xbc,0x31];env.mem.bytes_at_mut(MutPtr::<u8>::from_bits(entry),8).copy_from_slice(&sig);env.mem.bytes_at_mut(MutPtr::<u8>::from_bits(entry+8),6).copy_from_slice(&[0x18,0x46,0x80,0xbd,0,0xbf]);env.mem.bytes_at_mut(MutPtr::<u8>::from_bits(trampoline),8).copy_from_slice(&sig);thumb_jump(&mut env,trampoline+8,entry+8|1);let sp=env.cpu.regs()[crate::cpu::Cpu::SP];let r7=env.cpu.regs()[7];let v:u32=GuestFunction::from_addr_with_thumb_bit(trampoline|1).call_from_host(&mut env,(app,));assert_eq!(v,0x17);assert_eq!(env.cpu.regs()[crate::cpu::Cpu::SP],sp);assert_eq!(env.cpu.regs()[7],r7);
 }
 #[test]fn pointer_ui_real_uikit_no_cpad_drag_no_dual_route_and_synthetic_is_not_touchfallback(){
  use crate::objc::{id,msg,msg_class};use crate::frameworks::core_graphics::{CGPoint,CGRect,CGSize};use super::super::pointer010r2 as pointer;
  let(mut runtime,app,pad,_)=fixture();let env=&mut runtime;put(env,app+0x1bc,0x11);put(env,app+0x1c8,1);put(env,pad+8,0);
  let frame=CGRect{origin:CGPoint{x:0.0,y:0.0},size:CGSize{width:480.0,height:320.0}};
  let w:id=msg_class![env;UIWindow alloc];let w:id=msg![env;w initWithFrame:frame];let view:id=msg_class![env;UIControl alloc];let view:id=msg![env;view initWithFrame:frame];()=msg![env;w addSubview:view];()=msg![env;w makeKeyAndVisible];
  let empty=Layout::default();let mut s=Snapshot{instance:Some(1),..Default::default()};assert!(pointer::handle(env,s,Some((w,view)),&empty));s.buttons=dmc4_input::DOWN;assert!(pointer::handle(env,s,Some((w,view)),&empty));assert_eq!(super::super::dmc4_input::word(env,app+0x1d4),Some(0));assert!(env.framework_state.uikit.dmc4_input.menu_pending.is_none());assert!(env.framework_state.uikit.ui_touch.current_touches.is_empty());
  s.buttons=dmc4_input::A;assert!(pointer::handle(env,s,Some((w,view)),&empty));let touch=*env.framework_state.uikit.ui_touch.current_touches.get(&crate::window::FingerId::VirtualCursor).unwrap();let owner=env.objc.borrow::<super::super::ui_touch::UITouchHostObject>(touch);assert_eq!(owner.window,w);assert_eq!(owner.view,view);assert!(env.framework_state.uikit.dmc4_input.hud_visibility.console());assert!(!env.framework_state.uikit.dmc4_input.bridge_active);assert!(env.framework_state.uikit.dmc4_input.menu_pending.is_none());
  env.framework_state.uikit.dmc4_input.mapper.set_pointer_position((250.0,160.0));pointer::handle(env,s,Some((w,view)),&empty);assert_eq!(env.framework_state.uikit.ui_touch.current_touches.len(),1);assert_eq!(env.framework_state.uikit.ui_touch.current_touches[&crate::window::FingerId::VirtualCursor],touch);
  put(env,app+0x1c8,2);pointer::handle(env,s,Some((w,view)),&empty);assert!(env.framework_state.uikit.ui_touch.current_touches.is_empty());pointer::handle(env,s,Some((w,view)),&empty);assert!(env.framework_state.uikit.ui_touch.current_touches.is_empty());s.buttons=0;pointer::handle(env,s,Some((w,view)),&empty);s.buttons=dmc4_input::A;pointer::handle(env,s,Some((w,view)),&empty);assert_eq!(env.framework_state.uikit.ui_touch.current_touches.len(),1);s.buttons=0;pointer::handle(env,s,Some((w,view)),&empty);assert!(env.framework_state.uikit.ui_touch.current_touches.is_empty());
 }
 #[test]fn pointer_modal_priority_and_native_back_no_touch_or_direction(){
  use super::super::pointer010r2 as pointer;use crate::objc::{id,msg,msg_class};use crate::frameworks::core_graphics::{CGPoint,CGRect,CGSize};let(mut runtime,app,pad,e)=fixture();let env=&mut runtime;let frame=CGRect{origin:CGPoint{x:0.0,y:0.0},size:CGSize{width:480.0,height:320.0}};let w:id=msg_class![env;UIWindow alloc];let w:id=msg![env;w initWithFrame:frame];let view:id=msg_class![env;UIControl alloc];let view:id=msg![env;view initWithFrame:frame];()=msg![env;w addSubview:view];()=msg![env;w makeKeyAndVisible];put(env,app+0x1bc,0x17);put(env,app+0x1c8,4);put(env,e,0x10000);let l=layout(env);let mut s=Snapshot{instance:Some(1),..Default::default()};pointer::handle(env,s,Some((w,view)),&l);s.buttons=dmc4_input::A|dmc4_input::DOWN;pointer::handle(env,s,Some((w,view)),&l);assert_eq!(cpad_call(env,pad),0x10000);assert_eq!(cpad_call(env,pad),0);assert!(env.framework_state.uikit.ui_touch.current_touches.is_empty());s.buttons=0;pointer::handle(env,s,Some((w,view)),&l);s.buttons=dmc4_input::B;pointer::handle(env,s,Some((w,view)),&l);assert_eq!(cpad_call(env,pad),0x10000);
  put(env,app+0x1bc,0x13);put(env,app+0x1c8,0x11);s.buttons=0;pointer::handle(env,s,Some((w,view)),&l);s.buttons=dmc4_input::B;pointer::handle(env,s,Some((w,view)),&l);assert_eq!(cpad_call(env,pad),0x10000);assert_eq!(super::super::dmc4_input::word(env,app+0x1e0),Some(1));
 }
 #[test]fn pointer_hover_real_region_empty_hidden_and_fade(){
  use super::super::pointer010r2 as pointer;let(mut env,app,_pad,e)=fixture();put(&mut env,app+0x1bc,7);put(&mut env,app+0x1c8,4);put(&mut env,app+0x2210,80);put(&mut env,e+3*0x44,4);let l=layout(&env);let t=l.get(3).unwrap();let f=super::super::dmc4_input::focus_visual(&env,&l,t,false);let(v,hit,hidden)=pointer::hover(&env,app,&l,f.center,false,true);assert!(hidden&&v.is_none()&&hit.is_none());assert!(super::super::console010r2::hidden_point(7,4,(20.0,20.0)));assert!(super::super::console010r2::hidden_point(7,4,(400.0,300.0)));assert!(!super::super::console010r2::hidden_point(0x17,0,(20.0,20.0)));
  put(&mut env,app+0x2210,0);put(&mut env,app+0x1bc,0x11);put(&mut env,app+0x1c8,1);let t=l.get(6).unwrap();let f=super::super::dmc4_input::focus_visual(&env,&l,t,false);let(v,hit,hidden)=pointer::hover(&env,app,&l,f.center,true,true);assert!(!hidden&&v.is_some()&&hit.is_some());assert!(v.unwrap().pressed);assert!(pointer::hover(&env,app,&l,(470.0,240.0),false,true).0.is_none());
 }
 fn ten_arg_probe(_env:&mut Environment,a:u32,b:u32,c:u32,d:u32,e:u32,f:u32,g:u32,h:u32,i:u32,j:u32)->u32{assert_eq!([a,b,c,d,e,f,g,h,i,j],[1,2,3,4,5,6,7,8,9,10]);0x12345678}
 #[test]fn draw_abi_ten_raw_arguments_and_stack_preserved(){let(mut env,_,_,_)=fixture();let(_,f)=crate::export_c_func!(ten_arg_probe(_,_,_,_,_,_,_,_,_,_));let f=env.dyld.create_guest_function(&mut env.mem,"ten_arg_fixture",f);let sp=env.cpu.regs()[crate::cpu::Cpu::SP];let result:u32=f.call_from_host(&mut env,(1u32,2u32,3u32,4u32,5u32,6u32,7u32,8u32,9u32,10u32));assert_eq!(result,0x12345678);assert_eq!(env.cpu.regs()[crate::cpu::Cpu::SP],sp);}
 #[test]fn complete_help_and_gameplay_pause_hooks_restore_only_for_touch_fallback(){
  let(mut env,app,_,_)=fixture();put(&mut env,app+0x1bc,7);put(&mut env,app+0x1c8,4);env.framework_state.uikit.dmc4_input.draw_app=Some(app);env.cpu.regs_mut()[crate::cpu::Cpu::LR]=0x36f0f;assert_eq!(rect010r2(&mut env,123,0,0,255,0x21),123);env.cpu.regs_mut()[crate::cpu::Cpu::LR]=0x36f29;assert_eq!(pict010r2(&mut env,app,0x5b,0xf39da,3,3,0x3f800000,0),app);assert_eq!(env.framework_state.uikit.dmc4_input.draw_logs.len(),2);
  let address=env.mem.alloc(8).to_bits();let original=[1,2,3,4,5,6,7,8];let jump=[8,7,6,5,4,3,2,1];env.mem.bytes_at_mut(MutPtr::<u8>::from_bits(address),8).copy_from_slice(&original);env.framework_state.uikit.dmc4_input.render_hooks.push(super::super::console010r2::RenderHook{address,original,jump,active:false});super::super::console010r2::update_draw_hooks(&mut env,app);assert_eq!(env.mem.bytes_at(MutPtr::<u8>::from_bits(address),8),jump);put(&mut env,app+0x1bc,0x17);put(&mut env,app+0x1c8,0);super::super::console010r2::update_draw_hooks(&mut env,app);assert_eq!(env.mem.bytes_at(MutPtr::<u8>::from_bits(address),8),jump);env.framework_state.uikit.dmc4_input.hud_visibility.real_touch();env.framework_state.uikit.dmc4_input.hud_visibility.update(true,false,true,23,0);super::super::console010r2::update_draw_hooks(&mut env,app);assert_eq!(env.mem.bytes_at(MutPtr::<u8>::from_bits(address),8),original);
 }
 #[test]fn correlated_editor_is_buttons_not_language_and_context_swords_has_plus(){
  use super::super::console010r2 as c;let(mut env,app,_pad,e)=fixture();put(&mut env,app+0x1bc,9);for(i,k)in[0x80000,0x100000,1,2,4,8,0x40].into_iter().enumerate(){put(&mut env,e+i as u32*0x44,k);}let table=env.mem.calloc(1017*4).to_bits();put(&mut env,app+0x2e50,table);put(&mut env,table+0x2ab*4,123);put(&mut env,table+0x2ad*4,456);assert_eq!(c::draw_role(&env,app,123),Some(c::Role::TouchButtonEditor));assert_eq!(c::draw_role(&env,app,456),None);
  put(&mut env,app+0x1bc,0x13);put(&mut env,app+0x1c8,1);put(&mut env,app+0x1290,5);let l=layout(&env);assert_eq!(c::context_shortcut(&env,app,&l),Some(0x100000));assert!(c::soft_roles(&env,app).contains(&(0x1290,5,c::Role::MissionCrossedSwords)));assert!(c::hidden(&env,app,&l,l.get(1).unwrap()));put(&mut env,app+0x1c8,2);assert_eq!(c::context_shortcut(&env,app,&l),None);
 }

 #[test]fn pointer_foreground_overlay_and_gameplay_transition_release_owned_touch(){
  use super::super::pointer010r2 as pointer;use crate::objc::{id,msg,msg_class};use crate::frameworks::core_graphics::{CGPoint,CGRect,CGSize};let(mut runtime,app,pad,entries)=fixture();let env=&mut runtime;let frame=CGRect{origin:CGPoint{x:0.0,y:0.0},size:CGSize{width:480.0,height:320.0}};let w:id=msg_class![env;UIWindow alloc];let w:id=msg![env;w initWithFrame:frame];let view:id=msg_class![env;UIControl alloc];let view:id=msg![env;view initWithFrame:frame];()=msg![env;w addSubview:view];()=msg![env;w makeKeyAndVisible];put(env,app+0x1bc,0x11);put(env,app+0x1c8,2);put(env,pad+8,0);let empty=Layout::default();let mut s=Snapshot{instance:Some(1),..Default::default()};pointer::handle(env,s,Some((w,view)),&empty);s.buttons=dmc4_input::A;pointer::handle(env,s,Some((w,view)),&empty);assert_eq!(env.framework_state.uikit.ui_touch.current_touches.len(),1);
  put(env,app+0x1bc,0x17);put(env,app+0x1c8,0);put(env,pad+8,1<<29);put(env,entries+29*0x44,0x200000);let l=layout(env);assert!(!pointer::handle(env,s,Some((w,view)),&l));assert!(env.framework_state.uikit.ui_touch.current_touches.is_empty());assert_eq!(env.framework_state.uikit.dmc4_input.pointer.mode,pointer::Mode::Gameplay);assert_eq!(env.framework_state.uikit.dmc4_input.dialog.gameplay(s).buttons&dmc4_input::A,0);
  let modal_frame=CGRect{origin:CGPoint{x:200.0,y:140.0},size:CGSize{width:80.0,height:40.0}};let modal:id=msg_class![env;UIControl alloc];let modal:id=msg![env;modal initWithFrame:modal_frame];()=msg![env;view addSubview:modal];s.buttons=0;assert!(pointer::handle(env,s,Some((w,view)),&l));assert_eq!(env.framework_state.uikit.dmc4_input.pointer.mode,pointer::Mode::Ui);assert!(env.framework_state.uikit.dmc4_input.menu_pending.is_none());s.buttons=dmc4_input::A;pointer::handle(env,s,Some((w,view)),&l);let touch=env.framework_state.uikit.ui_touch.current_touches[&crate::window::FingerId::VirtualCursor];assert_eq!(env.objc.borrow::<super::super::ui_touch::UITouchHostObject>(touch).view,modal);
 }

 #[test]fn first_draw_back_and_context_components_hidden_without_cpad_during_fade(){use super::super::console010r2 as c;let(mut env,app,pad,_)=fixture();put(&mut env,pad+8,0);put(&mut env,app+0x1bc,0x13);put(&mut env,app+0x1c8,1);put(&mut env,app+0x2210,80);put(&mut env,app+0x128c,0);put(&mut env,app+0x1290,5);let roles=c::soft_roles(&env,app);assert!(roles.contains(&(0x128c,0,c::Role::Back)));assert!(roles.contains(&(0x1290,5,c::Role::MissionCrossedSwords)));assert!(c::soft_hidden_point(&env,app,(20.0,20.0)));assert!(c::soft_hidden_point(&env,app,(450.0,20.0)));assert!(!c::soft_hidden_point(&env,app,(240.0,160.0)));}

 #[test]fn release100_normal_only_exact_field_after_legacy_load(){let(mut env,app,_,_)=fixture();put(&mut env,app+0xdb8,0x12345678);put(&mut env,app+0xdc0,0x87654321);put(&mut env,app+0xdbc,0);assert!(normalize100(&mut env,app));assert_eq!(super::super::dmc4_input::word(&env,app+0xdbc),Some(1));assert_eq!(super::super::dmc4_input::word(&env,app+0x11c8),Some(1));assert_eq!(super::super::dmc4_input::word(&env,app+0xdb8),Some(0x12345678));assert_eq!(super::super::dmc4_input::word(&env,app+0xdc0),Some(0x87654321));assert!(!normalize100(&mut env,app));}
 #[test]fn release100_real_guest_simple_branch_disables23_normal_passes_key8(){
  let(mut env,app,pad,_)=fixture();let core=env.mem.calloc(0x4000).to_bits();put(&mut env,app+0x80,core);let table=env.mem.calloc(1017*4).to_bits();put(&mut env,app+0x2e50,table);
  for address in[0x50d4,0x529a,0x52c6]{env.mem.bytes_at_mut(MutPtr::<u8>::from_bits(address),2).copy_from_slice(&[0x77,0xdf]);env.cpu.invalidate_cache_range(address,2);}
  let sp=env.cpu.regs()[crate::cpu::Cpu::SP]-0x100;env.cpu.regs_mut()[crate::cpu::Cpu::SP]=sp;
  for value in[0u32,1]{
   put(&mut env,app+0xdbc,value);env.cpu.regs_mut()[0]=app;env.cpu.branch(GuestFunction::from_addr_with_thumb_bit(0x5087));let mut ticks=200;assert!(matches!(env.cpu.run_or_step(&mut env.mem,Some(&mut ticks)),crate::cpu::CpuState::Svc(0x77)));assert_eq!(env.mem.read(MutPtr::<u32>::from_bits(sp+0x4c)),u32::from(value==0));assert_eq!(super::super::dmc4_input::word(&env,app+0x11c8),Some(value));
   put(&mut env,sp+0x40,app);put(&mut env,sp+0x44,4);put(&mut env,sp+0x3c,8);env.cpu.regs_mut()[4]=app;env.cpu.regs_mut()[6]=0;env.cpu.branch(GuestFunction::from_addr_with_thumb_bit(0x5243));let mut ticks=200;assert!(matches!(env.cpu.run_or_step(&mut env.mem,Some(&mut ticks)),crate::cpu::CpuState::Svc(0x77)));assert_eq!(env.cpu.regs()[0],pad);assert_eq!(env.cpu.regs()[1],23);assert_eq!(env.cpu.regs()[2],if value==0{0}else{8});assert_eq!(env.cpu.regs()[crate::cpu::Cpu::SP],sp);
  }
 }
 #[test]fn release100_buttons_all_pages_whole_row_language_and_other_arrows_retained(){
  use super::super::console010r2 as c;let(mut env,app,_,e)=fixture();let table=env.mem.calloc(1017*4).to_bits();put(&mut env,app+0x2e50,table);for art in[0x2ab,0x2b8,0x2b9,0x2b0,0x2b1,0x2ad,0x2d9]{put(&mut env,table+art*4,0x1000+art);}for(i,k)in[0x80000,0x100000,1,2,4,8,0x40].into_iter().enumerate(){put(&mut env,e+i as u32*0x44,k);}
  for(state,scene)in[(9,4),(0x17,8)]{put(&mut env,app+0x1bc,state);put(&mut env,app+0x1c8,scene);for page in 0..3{put(&mut env,app+0x11c0,page);put(&mut env,app+0x27d4,0);let l=layout(&env);for art in[0x2ab,0x2b8,0x2b9,0x2b0,0x2b1]{assert_eq!(c::draw_role(&env,app,0x1000+art),Some(c::Role::TouchButtonEditor));}assert_eq!(c::role(&env,app,&l,l.get(2).unwrap()),Some(c::Role::TouchButtonEditor));assert_eq!(c::role(&env,app,&l,l.get(6).unwrap()),Some(c::Role::TouchButtonEditor));assert!(c::buttons_hidden_point(&env,app,(300.0,75.0)));assert_eq!(c::draw_role(&env,app,0x1000+0x2ad),None);assert_ne!(c::role(&env,app,&l,l.get(4).unwrap()),Some(c::Role::TouchButtonEditor));console_option100(&mut env,app);assert_eq!(super::super::dmc4_input::word(&env,app+0x27d4),Some(1));assert_eq!(super::super::dmc4_input::word(&env,e+6*0x44+0xc),Some(100));assert_eq!(c::draw_role(&env,app,0x1000+0x2b0),None);assert_eq!(c::draw_role(&env,app,0x1000+0x2d9),None);}}
 }
 #[test]fn release100_hub_gear_all_composite_layers_hidden_plus_binding_retained(){
  use super::super::console010r2 as c;let(mut env,app,_,e)=fixture();put(&mut env,app+0x1bc,0x11);put(&mut env,app+0x1c8,2);put(&mut env,app+0x1290,3);put(&mut env,e+1*0x44,0x100000);let l=layout(&env);assert!(c::soft_roles(&env,app).contains(&(0x1290,3,c::Role::MobileDocumentShortcut)));assert!(c::soft_hidden_point(&env,app,(450.0,20.0)));assert_eq!(c::context_shortcut(&env,app,&l),Some(0x100000));assert!(c::hidden(&env,app,&l,l.get(1).unwrap()));
  let address=env.mem.alloc(8).to_bits();let original=[1,2,3,4,5,6,7,8];let jump=[8,7,6,5,4,3,2,1];env.mem.bytes_at_mut(MutPtr::<u8>::from_bits(address),8).copy_from_slice(&original);env.framework_state.uikit.dmc4_input.render_hooks.push(c::RenderHook{address,original,jump,active:false});c::update_draw_hooks(&mut env,app);assert_eq!(env.mem.bytes_at(MutPtr::<u8>::from_bits(address),8),jump);
 }

 fn hub100_probe(env:&mut Environment,app:u32){assert_eq!(super::super::dmc4_input::word(env,app+0x1290),Some(u32::MAX));}
 #[test]fn release100_hub_submenu_actual_soft_hook_suppresses_and_restores(){
  let(mut env,app,pad,_)=fixture();put(&mut env,app+0x1bc,0x11);put(&mut env,app+0x1c8,2);put(&mut env,app+0x1290,3);put(&mut env,pad+8,0);
  let(_,f)=crate::export_c_func!(hub100_probe(_));let f=env.dyld.create_guest_function(&mut env.mem,"hub100_sentinel_probe",f);env.framework_state.uikit.dmc4_input.soft_draw_original=Some(f);soft_draw(&mut env,app);
  assert_eq!(super::super::dmc4_input::word(&env,app+0x1290),Some(3));assert!(!env.framework_state.uikit.dmc4_input.draw_logs.is_empty());
 }

 fn tutorial_fixture(env:&mut Environment,app:u32,pad:u32,e:u32)->Layout {
  put(env,app+0x1bc,23);put(env,app+0x1c8,15);put(env,app+0x1280,0);put(env,app+0x125c,0);put(env,app+0x1cec,0);put(env,app+0x1cf4,100);put(env,pad+8,1);put(env,e,0x10000);
  let root=env.mem.calloc(4).to_bits();let scene=env.mem.calloc(4).to_bits();let script=env.mem.calloc(12).to_bits();let message=env.mem.calloc(8).to_bits();
  for(a,v)in[(app+0x2ea4,root),(root,scene),(scene,script),(script,10),(script+4,(-0x23i32)as u32),(app+0x29a8,message)]{put(env,a,v);}
  layout(env)
 }
 #[test]fn prompt19_instruction_identity_excludes_story_choices_fade_and_animation(){
  use super::super::dialog010r1 as d;let(mut env,app,pad,e)=fixture();let l=tutorial_fixture(&mut env,app,pad,e);
  let m=d::model(&env,&l).unwrap();assert_eq!(m.class,d::Class::TapDismissInstruction);assert!(m.ready);assert!(d::command(m,dmc4_input::A).is_none());
  put(&mut env,app+0x2210,4);assert!(!d::model(&env,&l).unwrap().ready);put(&mut env,app+0x2210,0);
  put(&mut env,pad+8,3);assert!(d::model(&env,&l).is_none());put(&mut env,pad+8,1);
  put(&mut env,app+0x1280,1);assert_ne!(d::model(&env,&l).unwrap().class,d::Class::TapDismissInstruction);put(&mut env,app+0x1280,0);
  let root=super::super::dmc4_input::word(&env,app+0x2ea4).unwrap();let inner=super::super::dmc4_input::word(&env,root).unwrap();let script=super::super::dmc4_input::word(&env,inner).unwrap();
  put(&mut env,script,101);assert!(d::model(&env,&l).is_none());put(&mut env,script,10);put(&mut env,script+4,(-0x15i32)as u32);assert!(!d::model(&env,&l).unwrap().advance);
  put(&mut env,script+4,(-0x1ci32)as u32);assert_eq!(d::model(&env,&l).unwrap().class,d::Class::Story);assert!(d::model(&env,&l).unwrap().advance);
  put(&mut env,script+4,(-0x23i32)as u32);put(&mut env,app+0x29a8,0);assert!(d::model(&env,&l).is_none());
 }
 #[test]fn prompt19_instruction_real_uikit_one_pair_ab_hold_release_and_gameplay(){
  use super::super::pointer010r2 as pointer;use crate::objc::{id,msg,msg_class};use crate::frameworks::core_graphics::{CGPoint,CGRect,CGSize};use crate::window::FingerId;
  let(mut runtime,app,pad,e)=fixture();let env=&mut runtime;let l=tutorial_fixture(env,app,pad,e);let frame=CGRect{origin:CGPoint{x:0.0,y:0.0},size:CGSize{width:480.0,height:320.0}};
  let w:id=msg_class![env;UIWindow alloc];let w:id=msg![env;w initWithFrame:frame];let v:id=msg_class![env;UIControl alloc];let v:id=msg![env;v initWithFrame:frame];()=msg![env;w addSubview:v];()=msg![env;w makeKeyAndVisible];
  let mut s=Snapshot{instance:Some(1),..Default::default()};pointer::handle(env,s,Some((w,v)),&l);
  for b in[dmc4_input::A,dmc4_input::B,dmc4_input::A|dmc4_input::B]{
   s.buttons=0;pointer::handle(env,s,Some((w,v)),&l);s.buttons=b;pointer::handle(env,s,Some((w,v)),&l);
   let t=env.framework_state.uikit.ui_touch.current_touches[&FingerId::VirtualCursor];let h=env.objc.borrow::<super::super::ui_touch::UITouchHostObject>(t);assert_eq!(h.view,v);assert_eq!(h.window,w);
   assert_eq!(env.framework_state.uikit.ui_touch.current_touches.len(),1);assert!(env.framework_state.uikit.dmc4_input.menu_pending.is_none());
   pointer::handle(env,s,Some((w,v)),&l);assert!(env.framework_state.uikit.ui_touch.current_touches.is_empty());
   for _ in 0..10{pointer::handle(env,s,Some((w,v)),&l);assert!(env.framework_state.uikit.ui_touch.current_touches.is_empty());}
   assert_eq!(env.framework_state.uikit.dmc4_input.dialog.gameplay(s).buttons&b,0);
  }
  put(env,app+0x1c8,0);put(env,pad+8,1<<29);put(env,e+29*0x44,0x200000);let game=layout(env);pointer::handle(env,s,Some((w,v)),&game);assert_eq!(env.framework_state.uikit.dmc4_input.dialog.gameplay(s).buttons&(dmc4_input::A|dmc4_input::B),0);
  s.buttons=0;assert_eq!(env.framework_state.uikit.dmc4_input.dialog.gameplay(s).buttons,0);s.buttons=dmc4_input::A;assert_ne!(env.framework_state.uikit.dmc4_input.dialog.gameplay(s).buttons,0);
 }
 #[test]fn prompt19_two_results_stale_ledger_owner_transition_rearm_raw_touch(){
  use super::super::{pointer010r2 as pointer,ui_touch};use crate::objc::{id,msg,msg_class};use crate::frameworks::core_graphics::{CGPoint,CGRect,CGSize};use crate::window::{Event,FingerId};use std::collections::HashMap;
  let(mut runtime,app,pad,_)=fixture();let env=&mut runtime;put(env,pad+8,0);let l=Layout::default();let frame=CGRect{origin:CGPoint{x:0.0,y:0.0},size:CGSize{width:480.0,height:320.0}};
  let w:id=msg_class![env;UIWindow alloc];let w:id=msg![env;w initWithFrame:frame];let v:id=msg_class![env;UIControl alloc];let v:id=msg![env;v initWithFrame:frame];()=msg![env;w addSubview:v];()=msg![env;w makeKeyAndVisible];
  let mut s=Snapshot{instance:Some(1),..Default::default()};put(env,app+0x1bc,23);put(env,app+0x1c8,16);pointer::handle(env,s,Some((w,v)),&l);
  // Reproduce lost held_screen with a still-live synthetic UIKit finger.
  ui_touch::handle_event(env,Event::TouchesDown(HashMap::from([(FingerId::Dmc4(21),(240.0,160.0))])));env.framework_state.uikit.dmc4_input.held_screen.clear();
  for mission in 0..2{put(env,app+0x1bc,5);s.buttons=dmc4_input::A;
   for scene in[1,3,5,6,7,15,16]{put(env,app+0x1c8,scene);pointer::handle(env,s,Some((w,v)),&l);assert!(env.framework_state.uikit.ui_touch.current_touches.is_empty());assert!(env.framework_state.uikit.dmc4_input.held_screen.is_empty());
    s.buttons=0;pointer::handle(env,s,Some((w,v)),&l);s.buttons=dmc4_input::A;pointer::handle(env,s,Some((w,v)),&l);assert_eq!(env.framework_state.uikit.ui_touch.current_touches.len(),1);
    // Result count-up is not a new owner/page: a held click remains live.
    put(env,app+0x1368,mission+scene);pointer::handle(env,s,Some((w,v)),&l);assert_eq!(env.framework_state.uikit.ui_touch.current_touches.len(),1);
    s.buttons=0;pointer::handle(env,s,Some((w,v)),&l);assert!(env.framework_state.uikit.ui_touch.current_touches.is_empty());s.buttons=dmc4_input::A;
   }
   put(env,app+0x1bc,32);put(env,app+0x1c8,3);pointer::handle(env,s,Some((w,v)),&l);assert!(env.framework_state.uikit.ui_touch.current_touches.is_empty());
  }
 }
 #[test]fn prompt19_instruction_owner_change_disconnect_and_multiple_messages(){
  use super::super::pointer010r2 as p;use crate::objc::{id,msg,msg_class};use crate::frameworks::core_graphics::{CGPoint,CGRect,CGSize};use crate::window::FingerId;
  let(mut runtime,app,pad,e)=fixture();let env=&mut runtime;let l=tutorial_fixture(env,app,pad,e);let frame=CGRect{origin:CGPoint{x:0.0,y:0.0},size:CGSize{width:480.0,height:320.0}};
  let w:id=msg_class![env;UIWindow alloc];let w:id=msg![env;w initWithFrame:frame];let v:id=msg_class![env;UIControl alloc];let v:id=msg![env;v initWithFrame:frame];()=msg![env;w addSubview:v];()=msg![env;w makeKeyAndVisible];let mut s=Snapshot{instance:Some(1),..Default::default()};
  for _ in 0..3{p::handle(env,s,Some((w,v)),&l);s.buttons=dmc4_input::DOWN;p::handle(env,s,Some((w,v)),&l);assert!(env.framework_state.uikit.ui_touch.current_touches.is_empty());s.buttons=0;p::handle(env,s,Some((w,v)),&l);s.buttons=dmc4_input::A;p::handle(env,s,Some((w,v)),&l);let t=env.framework_state.uikit.ui_touch.current_touches[&FingerId::VirtualCursor];let _:id=msg![env;t retain];
   let child:id=msg_class![env;UIControl alloc];let child:id=msg![env;child initWithFrame:frame];()=msg![env;v addSubview:child];s.instance=None;p::handle(env,s,Some((w,v)),&l);assert!(env.framework_state.uikit.ui_touch.current_touches.is_empty());assert_eq!(env.objc.borrow::<super::super::ui_touch::UITouchHostObject>(t).view,v);()=msg![env;t release];()=msg![env;child removeFromSuperview];s.instance=Some(1);s.buttons=0;
   let m=env.mem.calloc(8).to_bits();put(env,app+0x29a8,m);
  }
 }
 #[test]fn prompt19_result_owner_change_preserves_physical_touch_and_release_position(){
  use super::super::{pointer010r2 as p,ui_touch};use crate::objc::{id,msg,msg_class};use crate::frameworks::core_graphics::{CGPoint,CGRect,CGSize};use crate::window::{Event,FingerId};use std::collections::HashMap;
  let(mut runtime,app,pad,_)=fixture();let env=&mut runtime;put(env,app+0x1bc,5);put(env,app+0x1c8,3);put(env,pad+8,0);let l=Layout::default();let frame=CGRect{origin:CGPoint{x:0.0,y:0.0},size:CGSize{width:480.0,height:320.0}};
  let w:id=msg_class![env;UIWindow alloc];let w:id=msg![env;w initWithFrame:frame];let v:id=msg_class![env;UIControl alloc];let v:id=msg![env;v initWithFrame:frame];()=msg![env;w addSubview:v];()=msg![env;w makeKeyAndVisible];let mut s=Snapshot{instance:Some(1),..Default::default()};p::handle(env,s,Some((w,v)),&l);s.buttons=dmc4_input::A;p::handle(env,s,Some((w,v)),&l);let t=env.framework_state.uikit.ui_touch.current_touches[&FingerId::VirtualCursor];let _:id=msg![env;t retain];
  ui_touch::handle_event(env,Event::TouchesDown(HashMap::from([(FingerId::Touch(1),(10.0,100.0))])));let child:id=msg_class![env;UIControl alloc];let child:id=msg![env;child initWithFrame:frame];()=msg![env;v addSubview:child];p::handle(env,s,Some((w,v)),&l);assert!(!env.framework_state.uikit.ui_touch.current_touches.contains_key(&FingerId::VirtualCursor));assert!(env.framework_state.uikit.ui_touch.current_touches.contains_key(&FingerId::Touch(1)));assert_eq!(env.objc.borrow::<ui_touch::UITouchHostObject>(t).view,v);()=msg![env;t release];
  s.buttons=0;p::handle(env,s,Some((w,v)),&l);s.buttons=dmc4_input::A;p::handle(env,s,Some((w,v)),&l);let t=env.framework_state.uikit.ui_touch.current_touches[&FingerId::VirtualCursor];assert_eq!(env.objc.borrow::<ui_touch::UITouchHostObject>(t).view,child);let _:id=msg![env;t retain];env.framework_state.uikit.dmc4_input.mapper.set_pointer_position((250.0,170.0));s.buttons=0;p::handle(env,s,Some((w,v)),&l);let point:CGPoint=msg![env;t locationInView:child];assert_eq!((point.x,point.y),(250.0,170.0));assert_eq!(env.objc.borrow::<ui_touch::UITouchHostObject>(t).view,child);()=msg![env;t release];
 }
 #[test]fn prompt19_startup_yes_no_is_raw_pointer_b_declines_and_loading_blocks(){
  use super::super::{pointer010r2 as p,dialog010r1 as d};use crate::objc::{id,msg,msg_class};use crate::frameworks::core_graphics::{CGPoint,CGRect,CGSize};
  let(mut runtime,app,pad,e)=fixture();let env=&mut runtime;put(env,app+0x1bc,1);put(env,app+0x1c8,20);put(env,pad+8,3);put(env,e,0x80000);put(env,e+0x44,0x100000);let l=layout(env);assert!(d::model(env,&l).is_none());let frame=CGRect{origin:CGPoint{x:0.0,y:0.0},size:CGSize{width:480.0,height:320.0}};let w:id=msg_class![env;UIWindow alloc];let w:id=msg![env;w initWithFrame:frame];let v:id=msg_class![env;UIControl alloc];let v:id=msg![env;v initWithFrame:frame];()=msg![env;w addSubview:v];()=msg![env;w makeKeyAndVisible];let mut s=Snapshot{instance:Some(1),..Default::default()};
  p::handle(env,s,Some((w,v)),&l);assert_eq!(env.framework_state.uikit.dmc4_input.pointer.mode,p::Mode::Ui);s.buttons=dmc4_input::A;p::handle(env,s,Some((w,v)),&l);assert_eq!(env.framework_state.uikit.ui_touch.current_touches.len(),1);assert!(env.framework_state.uikit.dmc4_input.menu_pending.is_none());s.buttons=0;p::handle(env,s,Some((w,v)),&l);s.buttons=dmc4_input::B;p::handle(env,s,Some((w,v)),&l);assert_eq!(cpad_call(env,pad),0x100000);assert_eq!(super::super::dmc4_input::word(env,app+0x1d4),Some(1));assert!(env.framework_state.uikit.ui_touch.current_touches.is_empty());put(env,app+0x1c8,3);p::handle(env,s,Some((w,v)),&l);assert_eq!(env.framework_state.uikit.dmc4_input.pointer.mode,p::Mode::Transient);assert!(env.framework_state.uikit.ui_touch.current_touches.is_empty());
 }
 fn prompt19_back_probe(env:&mut Environment,app:u32){assert_eq!(super::super::dmc4_input::word(env,app+0x128c),Some(u32::MAX));}
 #[test]fn prompt19_combos_back_full_hook_and_dd8_semantic_b(){
  use super::super::{console010r2 as c,pointer010r2 as p};let(mut env,app,pad,e)=fixture();put(&mut env,app+0x1bc,3);put(&mut env,app+0x128c,0);put(&mut env,app+0x1290,u32::MAX);put(&mut env,pad+8,1);put(&mut env,e,0x100000);let l=layout(&env);
  assert_eq!(c::role(&env,app,&l,l.get(0).unwrap()),Some(c::Role::Back));assert!(c::soft_hidden_point(&env,app,(20.0,20.0)));assert!(!c::soft_hidden_point(&env,app,(240.0,160.0)));
  let(_,f)=crate::export_c_func!(prompt19_back_probe(_));env.framework_state.uikit.dmc4_input.soft_draw_original=Some(env.dyld.create_guest_function(&mut env.mem,"prompt19_back_draw_probe",f));soft_draw(&mut env,app);assert_eq!(super::super::dmc4_input::word(&env,app+0x128c),Some(0));
  use crate::objc::{id,msg,msg_class};use crate::frameworks::core_graphics::{CGPoint,CGRect,CGSize};let runtime=&mut env;let frame=CGRect{origin:CGPoint{x:0.0,y:0.0},size:CGSize{width:480.0,height:320.0}};let w:id=msg_class![runtime;UIWindow alloc];let w:id=msg![runtime;w initWithFrame:frame];let v:id=msg_class![runtime;UIControl alloc];let v:id=msg![runtime;v initWithFrame:frame];()=msg![runtime;w addSubview:v];()=msg![runtime;w makeKeyAndVisible];
  let mut s=Snapshot{instance:Some(1),..Default::default()};p::handle(runtime,s,Some((w,v)),&l);s.buttons=dmc4_input::B;p::handle(runtime,s,Some((w,v)),&l);assert_eq!(cpad_call(runtime,pad),0x100000);assert!(runtime.framework_state.uikit.ui_touch.current_touches.is_empty());
  // Save/Guardar nested confirmation and the hub submenu use dd4, unlike
  // Combos. Keep the entire same SoftButton composite and its hitbox hidden.
  for(state,scene)in[(0x11,1),(0x13,8)]{put(runtime,app+0x1bc,state);put(runtime,app+0x1c8,scene);put(runtime,e,0x80000);let l=layout(runtime);assert!(c::soft_roles(runtime,app).contains(&(0x128c,0,c::Role::Back)));soft_draw(runtime,app);assert_eq!(super::super::dmc4_input::word(runtime,app+0x128c),Some(0));assert!(c::soft_hidden_point(runtime,app,(20.0,20.0)));assert!(!c::soft_hidden_point(runtime,app,(240.0,160.0)));s.buttons=0;p::handle(runtime,s,Some((w,v)),&l);s.buttons=dmc4_input::A;runtime.framework_state.uikit.dmc4_input.mapper.set_pointer_position((20.0,20.0));p::handle(runtime,s,Some((w,v)),&l);assert!(runtime.framework_state.uikit.ui_touch.current_touches.is_empty());s.buttons=0;p::handle(runtime,s,Some((w,v)),&l);s.buttons=dmc4_input::B;p::handle(runtime,s,Some((w,v)),&l);assert_eq!(cpad_call(runtime,pad),0x80000);assert!(runtime.framework_state.uikit.ui_touch.current_touches.is_empty());}
 }

 #[test]fn release150_live_bindings_masks_plus_trigger_aliases_and_disabled_hud(){
  let(mut env,app,pad,e)=fixture();put(&mut env,app+0x1bc,23);put(&mut env,app+0x1c8,0);
  for(slot,key)in[(21,0x10000),(23,8),(24,4),(25,2),(26,0x80000),(27,0x1000000),(29,0x200000)]{put(&mut env,e+slot*0x44,key);}
  let l=layout(&env);assert_eq!(super::super::console010r2::role(&env,app,&l,l.get(26).unwrap()),None);
  for(button,key)in[(dmc4_input::B,4),(dmc4_input::Y,8),(dmc4_input::X,0x10000),(dmc4_input::A,2),(dmc4_input::L,0x80000),(dmc4_input::R,0x80000),(dmc4_input::L|dmc4_input::R,0x80000),(dmc4_input::ZL,8),(dmc4_input::ZR,4),(dmc4_input::PLUS,0x1000000)]{assert_eq!(physical_keys(Snapshot{buttons:button,..Default::default()},&l),key);}
  put(&mut env,pad+8,(1<<21)|(1<<29));let l=layout(&env);assert_eq!(physical_keys(Snapshot{buttons:dmc4_input::L|dmc4_input::R,..Default::default()},&l),0);
  put(&mut env,pad+8,1<<26);put(&mut env,e+26*0x44,8);assert!(layout(&env).get(26).is_none());
 }
 #[test]fn release150_pause_cockpit_exact_plate_pict_and_touch_fallback(){
  use super::super::{console010r2 as c,pointer010r2 as p,ui_touch};use crate::objc::{id,msg,msg_class};use crate::frameworks::core_graphics::{CGPoint,CGRect,CGSize};use crate::window::{Event,FingerId};use std::collections::HashMap;
  let(mut runtime,app,pad,e)=fixture();let env=&mut runtime;put(env,app+0x1bc,23);put(env,app+0x1c8,0);put(env,e+27*0x44,0x1000000);put(env,e+27*0x44+8,457);put(env,e+27*0x44+12,23);
  let frame=CGRect{origin:CGPoint{x:0.0,y:0.0},size:CGSize{width:480.0,height:320.0}};let w:id=msg_class![env;UIWindow alloc];let w:id=msg![env;w initWithFrame:frame];let v:id=msg_class![env;UIControl alloc];let v:id=msg![env;v initWithFrame:frame];()=msg![env;w addSubview:v];()=msg![env;w makeKeyAndVisible];env.framework_state.uikit.dmc4_input.target=Some((w,v));
  let l=layout(env);assert_eq!(c::role(env,app,&l,l.get(27).unwrap()),Some(c::Role::GameplayPauseShortcut));
  assert!(c::pause_rect(23,0,0x55edb)&&c::pause_pict(23,1,0x55ef9));assert!(!c::pause_rect(7,0,0x55edb)&&!c::pause_pict(23,0,0x55ef7));
  env.framework_state.uikit.dmc4_input.draw_app=Some(app);env.cpu.regs_mut()[crate::cpu::Cpu::LR]=0x55edb;assert_eq!(rect010r2(env,99,0,0,0,0),99);env.cpu.regs_mut()[crate::cpu::Cpu::LR]=0x55ef9;assert_eq!(pict010r2(env,app,0,0,0,0,0,0),app);
  ui_touch::handle_event(env,Event::TouchesDown(HashMap::from([(FingerId::Touch(1),(450.0,20.0))])));assert!(env.framework_state.uikit.ui_touch.current_touches.is_empty());assert_eq!(physical_keys(Snapshot{buttons:dmc4_input::PLUS,..Default::default()},&l),0x1000000);
  ui_touch::handle_event(env,Event::TouchesDown(HashMap::from([(FingerId::Touch(3),(300.0,100.0))])));assert!(env.framework_state.uikit.ui_touch.current_touches.contains_key(&FingerId::Touch(3)));
  ui_touch::handle_event(env,Event::TouchesMove(HashMap::from([(FingerId::Touch(3),(450.0,20.0))])));assert!(!env.framework_state.uikit.ui_touch.current_touches.contains_key(&FingerId::Touch(3)));
  env.framework_state.uikit.dmc4_input.hud_visibility.real_touch();env.framework_state.uikit.dmc4_input.hud_visibility.update(true,false,true,23,0);assert!(!p::pause_touch_blocked150(env,(450.0,20.0)));ui_touch::handle_event(env,Event::TouchesDown(HashMap::from([(FingerId::Touch(2),(450.0,20.0))])));assert!(env.framework_state.uikit.ui_touch.current_touches.contains_key(&FingerId::Touch(2)));let _=pad;
 }

 #[test]fn release200_original13_branch_exact_bytes_and_unrelated_timers(){
  let ipa=std::env::var("DMC4_TEST_IPA").unwrap();let data=crate::fs::BundleData::open_ipa(std::path::Path::new(&ipa)).unwrap();let(bundle,fs)=crate::bundle::Bundle::new_bundle_and_fs_from_host_path(data,true).unwrap();let mut opt=crate::options::Options::default();opt.headless=true;let mut env=Environment::new(bundle,fs,opt,vec![]).unwrap();env.prepare_guest_fixture();
  let branch=env.mem.bytes_at(MutPtr::<u8>::from_bits(0x446a8),24).to_vec();let timers=env.mem.bytes_at(MutPtr::<u8>::from_bits(0x2e7da),16).to_vec();install(&mut env);assert!(env.framework_state.uikit.dmc4_input.bridge_original.is_some());assert_eq!(env.mem.bytes_at(MutPtr::<u8>::from_bits(0x446a8),24),branch);assert_eq!(env.mem.bytes_at(MutPtr::<u8>::from_bits(0x2e7da),16),timers);
  let app=env.mem.calloc(0x3300).to_bits();env.mem.bytes_at_mut(MutPtr::<u8>::from_bits(0x446c8),4).copy_from_slice(&[0x77,0xdf,0,0xbf]);env.cpu.invalidate_cache_range(0x446c8,4);
  put(&mut env,app+0x174,0);env.mem.write(MutPtr::<u8>::from_bits(app+0x2c78),1);env.cpu.regs_mut()[5]=app;env.cpu.regs_mut()[3]=0x2e14;env.cpu.regs_mut()[4]=0;env.cpu.branch(GuestFunction::from_addr_with_thumb_bit(0x446a5));let mut ticks=100;assert!(matches!(env.cpu.run_or_step(&mut env.mem,Some(&mut ticks)),crate::cpu::CpuState::Svc(0x77)));assert_eq!(super::super::dmc4_input::word(&env,app+0x170),Some(76));assert_eq!(env.mem.read(MutPtr::<u8>::from_bits(app+0x2c78)),1);
 }
 #[test]fn release200_root_b_no_queue_touch_exit_and_submenu_back(){
  use super::super::{dmc4_input as input,pointer010r2 as p};use crate::objc::{id,msg,msg_class};use crate::frameworks::core_graphics::{CGPoint,CGRect,CGSize};let(mut runtime,app,pad,_)=fixture();let env=&mut runtime;
  let frame=CGRect{origin:CGPoint{x:0.0,y:0.0},size:CGSize{width:480.0,height:320.0}};let w:id=msg_class![env;UIWindow alloc];let w:id=msg![env;w initWithFrame:frame];let v:id=msg_class![env;UIControl alloc];let v:id=msg![env;v initWithFrame:frame];()=msg![env;w addSubview:v];()=msg![env;w makeKeyAndVisible];let l=layout(env);let mut blocked=false;
  // Supply a real foreground child owner rather than sending UIWindow a view
  // conversion. Exercise the same root gate used by handle, then UIKit routing.
  let route=|env:&mut Environment,s:Snapshot,blocked:&mut bool|{let(st,sc,_)=input::scene_info(env);let root=input::root_title200(env.framework_state.uikit.dmc4_input.bridge_original.is_some(),st,sc);let filtered=input::root_b200(blocked,root,s);assert!(p::handle(env,filtered,Some((w,v)),&l));};
  put(env,app+0x1bc,7);put(env,app+0x1c8,4);let mut s=Snapshot{instance:Some(1),..Default::default()};route(env,s,&mut blocked);s.buttons=dmc4_input::B;for _ in 0..8{route(env,s,&mut blocked);assert!(env.framework_state.uikit.dmc4_input.menu_pending.is_none());assert!(env.framework_state.uikit.ui_touch.current_touches.is_empty());assert_eq!(cpad_call(env,pad),0);}
  put(env,app+0x1c8,5);route(env,s,&mut blocked);assert!(env.framework_state.uikit.dmc4_input.menu_pending.is_none());s.buttons=0;route(env,s,&mut blocked);s.buttons=dmc4_input::B;route(env,s,&mut blocked);assert!(env.framework_state.uikit.dmc4_input.menu_pending.is_some());assert_eq!(cpad_call(env,pad),0x80000);
 }
 #[test]fn release200_autosave_ui_live_pointer_yes_no_b_touch_fade_handoff(){
  use super::super::{pointer010r2 as p,ui_touch};use crate::objc::{id,msg,msg_class};use crate::frameworks::core_graphics::{CGPoint,CGRect,CGSize};use crate::window::{Event,FingerId};use std::collections::HashMap;
  let(mut runtime,app,pad,e)=fixture();let env=&mut runtime;put(env,app+0x1bc,1);put(env,app+0x1c8,20);put(env,pad+8,3);put(env,e,0x80000);put(env,e+0x44,0x100000);let l=layout(env);assert_eq!(p::autosave200(env,&l),Some(true));
  let frame=CGRect{origin:CGPoint{x:0.0,y:0.0},size:CGSize{width:480.0,height:320.0}};let w:id=msg_class![env;UIWindow alloc];let w:id=msg![env;w initWithFrame:frame];let v:id=msg_class![env;UIControl alloc];let v:id=msg![env;v initWithFrame:frame];()=msg![env;w addSubview:v];()=msg![env;w makeKeyAndVisible];let mut s=Snapshot{instance:Some(1),..Default::default()};
  put(env,app+0x2210,1);p::handle(env,s,Some((w,v)),&l);assert_eq!(env.framework_state.uikit.dmc4_input.pointer.mode,p::Mode::Transient);assert!(!env.framework_state.uikit.dmc4_input.pointer.visible);s.buttons=dmc4_input::A;p::handle(env,s,Some((w,v)),&l);assert!(env.framework_state.uikit.ui_touch.current_touches.is_empty());s.buttons=0;put(env,app+0x2210,0);p::handle(env,s,Some((w,v)),&l);assert_eq!(env.framework_state.uikit.dmc4_input.pointer.mode,p::Mode::Ui);
  std::thread::sleep(std::time::Duration::from_millis(125));put(env,app+0x29a8,42);p::handle(env,s,Some((w,v)),&l);assert!(env.framework_state.uikit.dmc4_input.pointer.visible);
  for input in[Snapshot{buttons:dmc4_input::RIGHT,..s},Snapshot{left:(1.0,0.0),..s}]{std::thread::sleep(std::time::Duration::from_millis(10));let before=env.framework_state.uikit.dmc4_input.mapper.pointer_position();p::handle(env,input,Some((w,v)),&l);assert!(env.framework_state.uikit.dmc4_input.mapper.pointer_position().0>before.0);}
  for point in[l.get(0).unwrap().center,l.get(1).unwrap().center]{s.buttons=0;p::handle(env,s,Some((w,v)),&l);env.framework_state.uikit.dmc4_input.mapper.set_pointer_position(point);s.buttons=dmc4_input::A;p::handle(env,s,Some((w,v)),&l);let touch=env.framework_state.uikit.ui_touch.current_touches[&FingerId::VirtualCursor];let q:CGPoint=msg![env;touch locationInView:v];assert_eq!((q.x,q.y),point);for _ in 0..8{p::handle(env,s,Some((w,v)),&l);assert_eq!(env.framework_state.uikit.ui_touch.current_touches[&FingerId::VirtualCursor],touch);}assert!(env.framework_state.uikit.dmc4_input.menu_pending.is_none());assert_eq!(env.framework_state.uikit.dmc4_input.dialog.gameplay(s).buttons&dmc4_input::A,0);s.buttons=0;p::handle(env,s,Some((w,v)),&l);assert!(env.framework_state.uikit.ui_touch.current_touches.is_empty());}
  s.buttons=dmc4_input::B;p::handle(env,s,Some((w,v)),&l);assert_eq!(cpad_call(env,pad),0x100000);assert_eq!(super::super::dmc4_input::word(env,app+0x1d4),Some(1));for _ in 0..8{p::handle(env,s,Some((w,v)),&l);assert_eq!(cpad_call(env,pad),0);}assert!(env.framework_state.uikit.ui_touch.current_touches.is_empty());
  ui_touch::handle_event(env,Event::TouchesDown(HashMap::from([(FingerId::Touch(9),(200.0,135.0))])));put(env,app+0x1378,1);p::handle(env,s,Some((w,v)),&l);assert!(!env.framework_state.uikit.dmc4_input.pointer.visible);assert!(env.framework_state.uikit.ui_touch.current_touches.contains_key(&FingerId::Touch(9)));put(env,app+0x1bc,7);put(env,app+0x1c8,4);p::handle(env,s,Some((w,v)),&l);assert!(env.framework_state.uikit.dmc4_input.menu_pending.is_none());assert_eq!(env.framework_state.uikit.dmc4_input.dialog.gameplay(s).buttons&dmc4_input::B,0);
  put(env,app+0x1bc,1);put(env,app+0x1c8,20);put(env,e+0x44,8);assert!(p::autosave200(env,&layout(env)).is_none());
 }

 #[test]fn release150_gameover_live_ui_cursor_click_b_hold_fade_transition_and_real_touch(){
  use super::super::{pointer010r2 as p,ui_touch};use crate::objc::{id,msg,msg_class};use crate::frameworks::core_graphics::{CGPoint,CGRect,CGSize};use crate::window::{Event,FingerId};use std::collections::HashMap;
  let(mut runtime,app,pad,e)=fixture();let env=&mut runtime;put(env,app+0x1bc,23);put(env,app+0x1c8,11);put(env,app+0x1288,2);put(env,pad+8,6);
  for(slot,key,y)in[(1,1,135),(2,2,205)]{put(env,e+slot*0x44,key);put(env,e+slot*0x44+8,240);put(env,e+slot*0x44+12,y);}
  let l=layout(env);assert!(p::gameover150(env,&l).unwrap().0);put(env,app+0x2210,1);assert!(!p::gameover150(env,&l).unwrap().0);put(env,app+0x2210,0);
  let frame=CGRect{origin:CGPoint{x:0.0,y:0.0},size:CGSize{width:480.0,height:320.0}};let w:id=msg_class![env;UIWindow alloc];let w:id=msg![env;w initWithFrame:frame];let v:id=msg_class![env;UIControl alloc];let v:id=msg![env;v initWithFrame:frame];()=msg![env;w addSubview:v];()=msg![env;w makeKeyAndVisible];let mut s=Snapshot{instance:Some(1),..Default::default()};p::handle(env,s,Some((w,v)),&l);assert_eq!(env.framework_state.uikit.dmc4_input.pointer.mode,p::Mode::Ui);
  std::thread::sleep(std::time::Duration::from_millis(125));p::handle(env,s,Some((w,v)),&l);assert!(env.framework_state.uikit.dmc4_input.pointer.visible);
  for input in[Snapshot{buttons:dmc4_input::RIGHT,..s},Snapshot{left:(1.0,0.0),..s}]{std::thread::sleep(std::time::Duration::from_millis(10));let before=env.framework_state.uikit.dmc4_input.mapper.pointer_position();p::handle(env,input,Some((w,v)),&l);assert!(env.framework_state.uikit.dmc4_input.mapper.pointer_position().0>before.0);assert!(env.framework_state.uikit.ui_touch.current_touches.is_empty());}
  for point in[l.get(1).unwrap().center,l.get(2).unwrap().center]{s.buttons=0;p::handle(env,s,Some((w,v)),&l);env.framework_state.uikit.dmc4_input.mapper.set_pointer_position(point);s.buttons=dmc4_input::A;p::handle(env,s,Some((w,v)),&l);let t=env.framework_state.uikit.ui_touch.current_touches[&FingerId::VirtualCursor];let q:CGPoint=msg![env;t locationInView:v];assert_eq!((q.x,q.y),point);for _ in 0..8{p::handle(env,s,Some((w,v)),&l);assert_eq!(env.framework_state.uikit.ui_touch.current_touches.len(),1);assert_eq!(env.framework_state.uikit.ui_touch.current_touches[&FingerId::VirtualCursor],t);}assert!(env.framework_state.uikit.dmc4_input.menu_pending.is_none());assert_eq!(env.framework_state.uikit.dmc4_input.dialog.gameplay(s).buttons&dmc4_input::A,0);s.buttons=0;p::handle(env,s,Some((w,v)),&l);assert!(env.framework_state.uikit.ui_touch.current_touches.is_empty());}
  s.buttons=dmc4_input::B;p::handle(env,s,Some((w,v)),&l);let t=env.framework_state.uikit.ui_touch.current_touches[&FingerId::Dmc4(61)];let q:CGPoint=msg![env;t locationInView:v];let qy=q.y;assert_eq!(qy,l.get(2).unwrap().center.1);for _ in 0..8{p::handle(env,s,Some((w,v)),&l);assert_eq!(env.framework_state.uikit.ui_touch.current_touches[&FingerId::Dmc4(61)],t);}assert_eq!(super::super::dmc4_input::word(env,app+0x1d4),Some(0));assert!(env.framework_state.uikit.dmc4_input.menu_pending.is_none());assert_eq!(env.framework_state.uikit.dmc4_input.dialog.gameplay(s).buttons&dmc4_input::B,0);
  ui_touch::handle_event(env,Event::TouchesDown(HashMap::from([(FingerId::Touch(9),(200.0,135.0))])));put(env,app+0x1c8,12);p::handle(env,s,Some((w,v)),&l);assert_eq!(env.framework_state.uikit.dmc4_input.pointer.mode,p::Mode::Transient);assert!(!env.framework_state.uikit.dmc4_input.pointer.visible);assert!(!env.framework_state.uikit.ui_touch.current_touches.contains_key(&FingerId::Dmc4(61)));assert!(env.framework_state.uikit.ui_touch.current_touches.contains_key(&FingerId::Touch(9)));
  put(env,app+0x1c8,0);put(env,pad+8,1<<29);put(env,e+29*0x44,0x200000);let game=layout(env);assert!(!p::handle(env,s,Some((w,v)),&game));assert_eq!(env.framework_state.uikit.dmc4_input.dialog.gameplay(s).buttons&dmc4_input::B,0);s.buttons=0;env.framework_state.uikit.dmc4_input.dialog.gameplay(s);s.buttons=dmc4_input::B;assert_eq!(env.framework_state.uikit.dmc4_input.dialog.gameplay(s).buttons,dmc4_input::B);
  put(env,app+0x1c8,11);put(env,pad+8,2);assert!(p::gameover150(env,&layout(env)).is_none());put(env,pad+8,6);put(env,e+2*0x44,8);assert!(p::gameover150(env,&layout(env)).is_none());
 }

 #[test]fn release150_actual_guest_key_edges_alias_hold_release_and_dante_cycle(){
  let(mut env,app,pad,_)=fixture();let player=env.mem.calloc(0x800).to_bits();put(&mut env,app+0x11ec,0x80000);
  for address in[0x5906,0x63bf0,0x63c36]{env.mem.bytes_at_mut(MutPtr::<u8>::from_bits(address),2).copy_from_slice(&[0x77,0xdf]);env.cpu.invalidate_cache_range(address,2);}
  let mut old=0;
  // Execute the original KeyManager press/release logic and original Dante
  // modulo-three block. Stop before art-changing external calls only.
  for(button,expected_edge,expected_release,style)in[(dmc4_input::L,0x80000,0,1),(dmc4_input::L|dmc4_input::R,0,0,1),(dmc4_input::R,0,0,1),(0,0,0x80000,1),(dmc4_input::R,0x80000,0,2),(0,0,0x80000,2),(dmc4_input::L|dmc4_input::R,0x80000,0,0)]{
   let l=Layout{token:u64::from(pad),targets:vec![dmc4_input::Target{slot:26,center:(80.0,30.0),radius:20.0}]};let held=physical_keys(Snapshot{buttons:button,..Default::default()},&l);
   put(&mut env,app+0x2fa0,old);put(&mut env,app+0x2f9c,held);put(&mut env,pad+0x4c,held);env.cpu.regs_mut()[4]=app;env.cpu.regs_mut()[0]=pad;env.cpu.branch(GuestFunction::from_addr_with_thumb_bit(0x58d3));let mut ticks=200;assert!(matches!(env.cpu.run_or_step(&mut env.mem,Some(&mut ticks)),crate::cpu::CpuState::Svc(0x77)));
   let edge=super::super::dmc4_input::word(&env,app+0x2fa4).unwrap();assert_eq!(edge,expected_edge);assert_eq!(super::super::dmc4_input::word(&env,app+0x2fac),Some(expected_release));
   env.cpu.regs_mut()[4]=player;env.cpu.regs_mut()[5]=app;env.cpu.regs_mut()[11]=edge;env.cpu.branch(GuestFunction::from_addr_with_thumb_bit(0x63bc5));let mut ticks=200;assert!(matches!(env.cpu.run_or_step(&mut env.mem,Some(&mut ticks)),crate::cpu::CpuState::Svc(0x77)));assert_eq!(super::super::dmc4_input::word(&env,player+0x6a0),Some(style));old=held;
  }
 }
 #[test]fn release150_actual_guest_nero_hold_cap_and_release(){
  let(mut env,app,_,_)=fixture();let player=env.mem.calloc(0x800).to_bits();put(&mut env,app+0x11ec,0x80000);put(&mut env,player+0xc,0x28);
  env.mem.bytes_at_mut(MutPtr::<u8>::from_bits(0x64922),2).copy_from_slice(&[0x77,0xdf]);env.cpu.invalidate_cache_range(0x64922,2);
  for i in 1..=15{env.cpu.regs_mut()[8]=player;env.cpu.regs_mut()[10]=app;env.cpu.regs_mut()[11]=0x80000;env.cpu.branch(GuestFunction::from_addr_with_thumb_bit(0x648f5));let mut ticks=200;assert!(matches!(env.cpu.run_or_step(&mut env.mem,Some(&mut ticks)),crate::cpu::CpuState::Svc(0x77)));assert_eq!(super::super::dmc4_input::word(&env,player+0x2c0),Some(i.min(10)));}
  env.cpu.regs_mut()[11]=0;env.cpu.branch(GuestFunction::from_addr_with_thumb_bit(0x648f5));let mut ticks=200;assert!(matches!(env.cpu.run_or_step(&mut env.mem,Some(&mut ticks)),crate::cpu::CpuState::Svc(0x77)));assert_eq!(super::super::dmc4_input::word(&env,player+0x2c0),Some(0));
 }

}
