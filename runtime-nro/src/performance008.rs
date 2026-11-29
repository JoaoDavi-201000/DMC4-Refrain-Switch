// SPDX-License-Identifier: MPL-2.0
// Nintendo Switch port-specific source; developed under the LunarX Studios project identity.
/* MPL 2.0: https://mozilla.org/MPL/2.0/ */
//! Bounded telemetry. Clock rate is NOT measured simulation or pixel identity.
use std::cell::RefCell;
use std::time::{Duration,Instant};
thread_local!{static STATE:RefCell<State>=RefCell::new(State::default());}
#[derive(Default)]
struct State {draw_gameplay:u64,draw_menu:u64,native:[u64;5],draws:u64,completions:u64,audio:u64,rate:Option<f64>,clock:Clock,
    pending:Vec<String>,deadline:Option<Instant>,callback:Option<Instant>,scene:(u32,u32,u32)}
#[derive(Default)]
pub struct Clock {first:Option<(Instant,i64)>,last:Option<(Instant,i64)>,invalid:bool}
impl Clock {
    pub fn sample(&mut self,now:Instant,micros:i64){
        if let Some((old,t))=self.last {let wall=now.saturating_duration_since(old).as_micros() as i64;
            if micros<t || (micros-t-wall).abs()>250_000 {self.invalid=true;}}
        self.first.get_or_insert((now,micros));self.last=Some((now,micros));
    }
    pub fn rate(&self)->Option<f64>{let(a,x)=self.first?;let(b,y)=self.last?;let wall=b.saturating_duration_since(a).as_secs_f64();
        (!self.invalid && wall>=0.1 && y>=x).then_some((y-x) as f64/1_000_000.0/wall)}
}
fn active()->bool{crate::hotfix008r1::PERF008_SAFE && crate::performance::enabled()}
pub fn clock(now:Instant,micros:i64){if active(){STATE.with(|s|s.borrow_mut().clock.sample(now,micros));}}
pub fn audio(){if active(){STATE.with(|s|s.borrow_mut().audio+=1);}}
pub fn timer_pass(){if active(){STATE.with(|s|s.borrow_mut().deadline=None);}}
pub fn deadline(due:Option<Instant>){crate::hang010::timer_due(due);if active(){STATE.with(|s|{let mut s=s.borrow_mut();if let Some(d)=due{s.deadline=Some(s.deadline.map_or(d,|o|o.min(d)));}});}}
pub fn draw_begin(scene:(u32,u32,u32),gameplay:bool){if active(){STATE.with(|s|{let mut s=s.borrow_mut();s.scene=scene;s.draws+=1;if gameplay{s.draw_gameplay+=1;}else{s.draw_menu+=1;}s.callback=Some(Instant::now());});}}
pub fn draw_end(){if active(){STATE.with(|s|{let mut s=s.borrow_mut();s.completions+=1;s.callback=None;});}}
pub fn rate_change(interval:f64,pc:u32,lr:u32,scene:(u32,u32,u32),cpad:bool,host_us:u128){
    if !active(){return;}
    STATE.with(|s|{let mut s=s.borrow_mut();let hz=1.0/interval;let old=s.rate.replace(hz);s.scene=scene;
        let caller=if pc==0x2f98c{"AppMain::ChangeFrame"}else{"NSTimer_from_guest"};
        let guest_sample=s.clock.last.map(|(_,t)|t);
        let changed=old.is_none_or(|h|(h-hz).abs()>0.0001);
        if changed && s.pending.len()<8{s.pending.push(format!("DRAW_RATE_CHANGE: old_hz={old:?} new_hz={hz:.4} guest_pc={pc:#x} guest_lr={lr:#x} caller={caller} state={} scene={} device_state_field_7c={} mode={} host_monotonic_us={host_us} guest_time_us_last_sample={guest_sample:?}",scene.0,scene.1,scene.2,if cpad{"gameplay_layout"}else{"menu_or_loading"}));}
    });
}
pub fn stall(start:Instant,pc:u32,end:u32,cpsr:u32,ticks:Option<u64>,remaining:Option<u64>,reason:i32,before:[u64;8],after:[u64;8],native_before:[u64;5],native_after:[u64;5],hle_before:u64,hle_after:u64){
    if !active(){return;}
    let elapsed=start.elapsed().as_secs_f64()*1000.0;if elapsed<100.0{return;}
    STATE.with(|s|{let mut s=s.borrow_mut();if s.pending.len()>=8{return;}
        let counters:Vec<_>=before.into_iter().zip(after).map(|(a,b)|b.saturating_sub(a)).collect();
        let native:Vec<_>=native_before.into_iter().zip(native_after).enumerate().map(|(i,(a,b))|if i==4{b}else{b.saturating_sub(a)}).collect();
        let due=s.deadline.map(|d|if d>=start{d.duration_since(start).as_secs_f64()*1000.0}else{-start.duration_since(d).as_secs_f64()*1000.0});
        let hle=hle_after.saturating_sub(hle_before);let selector=crate::performance::last_selector();let svc_boundary=reason>=0;
        let callback=s.callback.map(|t|start.saturating_duration_since(t).as_secs_f64()*1000.0);
        s.pending.push(format!("STALL010: class=ACTIVE_CPU_JIT_STALL operation=run_or_step elapsed_ms={elapsed:.3} guest_pc_start={pc:#x} guest_pc_end={end:#x} cpsr_start={cpsr:#x} ticks_requested={ticks:?} ticks_remaining={remaining:?} return_reason={reason} guest_to_host_transitions_during_run={hle} svc_boundary={svc_boundary} last_hle_selector={selector} pending_timer_due_from_start_ms={due:?} draw_callback_age_ms={callback:?} cpu_invalidate_read_write_lookup_crosspage_commit_readback={counters:?} native_compile_count_ns_cache_clear_code_fetch_supported={native:?}; compile_ns subset of combined CPU/JIT, remainder includes execution/callbacks/lookup"));
    });
}
pub fn window(elapsed_ms:f64,present_fps:f64,active_frame:(f64,f64,f64),active_stalls:[u64;4],sleep_ms:f64)->Vec<String>{
    if !active(){return Vec::new();}
    STATE.with(|s|{let mut s=s.borrow_mut();let mut lines=std::mem::take(&mut s.pending);
        let clock=s.clock.rate().map_or("unknown".into(),|v|format!("{v:.6}"));
        let active=(elapsed_ms-sleep_ms).max(0.0);
        let active_draw_hz=if active>0.0{Some(s.draws as f64*1000.0/active)}else{None};
        let mut native=[0u64;5];unsafe{touchHLE_dynarmic_wrapper::touchHLE_DynarmicWrapper_diagnostics(native.as_mut_ptr());}
        let delta:Vec<_>=s.native.into_iter().zip(native).enumerate().map(|(i,(a,b))|if i==4{b}else{b.saturating_sub(a)}).collect();s.native=native;
        if native[4]!=0 {let mut buffer=[0u8;4096];unsafe{touchHLE_dynarmic_wrapper::touchHLE_DynarmicWrapper_jit009_window(buffer.as_mut_ptr(),buffer.len() as u64);}let end=buffer.iter().position(|b|*b==0).unwrap_or(buffer.len());lines.push(format!("{} state={} scene={} elapsed_ms={elapsed_ms:.3}",String::from_utf8_lossy(&buffer[..end]).replacen("JIT009_WINDOW:","JIT010_WINDOW:",1),s.scene.0,s.scene.1));}
        lines.push(format!("SIMRATE010: guest_time_delta_over_host_time_delta={clock} source=guest_gettimeofday simulation_progress=unknown; diagnostic_only clock_multiplier=1.0"));
        lines.push(format!("PERF010_JIT: compile_count_ns_cacheclear_codefetch_supported={delta:?} guest_to_host_transitions_total={} native_audio_callback_hz=unknown; compile_ns subset, execution_only_ns=unknown",crate::performance::hle_transitions()));
        lines.push(format!("PERF010: present_fps={present_fps:.3} draw_hz={:.3} draw_completed_hz={:.3} draw_gameplay_hz={:.3} draw_menu_or_loading_hz={:.3} active_draw_hz={active_draw_hz:?} new_frame_hz=unknown reason=no_pixel_identity_signal guest_rate={clock} guest_rate_source=guest_gettimeofday_vs_host_Instant simulation_progress=unknown audio_guest_callback_hz={:.3} active_frame_ms_p50={:.3} active_frame_ms_p95={:.3} active_frame_ms_max={:.3} active_stalls_100_250_500_1000={active_stalls:?} full_elapsed_ms={elapsed_ms:.3} active_elapsed_ms={active:.3} scheduler_sleep_ms={sleep_ms:.3} state={} scene={} requested_draw_hz={:?}",s.draws as f64*1000.0/elapsed_ms,s.completions as f64*1000.0/elapsed_ms,s.draw_gameplay as f64*1000.0/elapsed_ms,s.draw_menu as f64*1000.0/elapsed_ms,s.audio as f64*1000.0/elapsed_ms,active_frame.0,active_frame.1,active_frame.2,s.scene.0,s.scene.1,s.rate));
        s.draws=0;s.draw_gameplay=0;s.draw_menu=0;s.completions=0;s.audio=0;s.clock=Clock::default();lines
    })
}
pub fn classify(frame_ms:f64,buckets:&[f64;13])->&'static str {
    if buckets[10]>1000.0 && buckets[10]>=frame_ms*0.9{return "SCHEDULER_SLEEP";}
    let names=["ACTIVE_CPU_JIT_STALL","ACTIVE_HLE_STALL","ACTIVE_FS_STALL","ACTIVE_FS_STALL","UNKNOWN","ACTIVE_GL_STALL","ACTIVE_GL_STALL","ACTIVE_GL_STALL","UNKNOWN","UNKNOWN","UNKNOWN","UNKNOWN","ACTIVE_MEMORY_STALL"];
    let (index,value)=buckets.iter().enumerate().max_by(|(_,a),(_,b)|a.total_cmp(b)).unwrap();
    if *value>=frame_ms*0.5{names[index]}else{"UNKNOWN"}
}
/// Strictly future deadline on the original phase grid; skips missed firings.
pub fn next_timer(due:Instant,now:Instant,interval:Duration)->Instant {
    assert!(!interval.is_zero());let period=interval.as_nanos();let overdue=now.saturating_duration_since(due).as_nanos();
    let delta=period-overdue%period;
    now.checked_add(Duration::new((delta/1_000_000_000) as u64,(delta%1_000_000_000) as u32)).expect("timer deadline overflow")
}
#[cfg(test)] mod tests {
    use super::*;
    #[test] fn rates_units_exact_boundaries_and_suspend(){let now=Instant::now();for hz in [13.0,18.0,28.0,50.0]{let d=Duration::from_secs_f64(1.0/hz);assert!((d.as_secs_f64()*hz-1.0).abs()<1e-7);for multiples in [0,1,2,100000]{let t=now+d*multiples;assert_eq!(next_timer(now,t,d),t+d);}let t=now+Duration::from_secs(317);let next=next_timer(now,t,d);assert!(next>t && next<=t+d);}}
    #[test] fn clock_samples_not_simulation_and_jump_invalidates(){let n=Instant::now();let mut c=Clock::default();assert_eq!(c.rate(),None);c.sample(n,1_000_000);c.sample(n+Duration::from_secs(2),3_000_000);assert_eq!(c.rate(),Some(1.0));c.sample(n+Duration::from_secs(3),1_000_000);assert_eq!(c.rate(),None);}
    #[test] fn sleep_and_active_cpu_are_not_equivalent(){let mut b=[0.0;13];b[10]=316800.0;assert_eq!(classify(316900.0,&b),"SCHEDULER_SLEEP");b=[0.0;13];b[0]=21700.0;assert_eq!(classify(22330.0,&b),"ACTIVE_CPU_JIT_STALL");b=[0.0;13];assert_eq!(classify(1000.0,&b),"UNKNOWN");}
}
