// SPDX-License-Identifier: MPL-2.0
// Nintendo Switch port-specific source; developed under the LunarX Studios project identity.
/* MPL 2.0: https://mozilla.org/MPL/2.0/ */
//! Non-destructive independent watchdog. Never reads live Environment/guest
//! memory from another thread. Atomic fields are last safe main-thread samples.
use std::sync::{OnceLock,atomic::{AtomicBool,AtomicU64,Ordering}};
use std::time::{Instant,Duration};
static START:OnceLock<Instant>=OnceLock::new();
static ENABLED:AtomicBool=AtomicBool::new(false);
static ACTIVE:AtomicBool=AtomicBool::new(true);
static PAUSED:AtomicBool=AtomicBool::new(false);
static FIRST:AtomicBool=AtomicBool::new(false);
static SEEN:AtomicU64=AtomicU64::new(0);
static MILESTONE:AtomicU64=AtomicU64::new(0);
static DATA:[AtomicU64;16]=[const{AtomicU64::new(0)};16];
static WAIT:AtomicU64=AtomicU64::new(0);
pub fn wait_class(class:u64){if enabled(){WAIT.store(class,Ordering::Relaxed);}}
pub fn wait_is_live(n:u64,event:u64,class:u64,fs:u64,jit:u64)->bool{class!=0&&event!=0&&n.saturating_sub(event)<2000&&fs==0&&jit==0}
static SELECTOR:[AtomicU64;12]=[const{AtomicU64::new(0)};12];
static FS:[AtomicU64;12]=[const{AtomicU64::new(0)};12];
fn now()->u64{START.get_or_init(Instant::now).elapsed().as_millis()as u64+1}
fn text(dst:&[AtomicU64;12],value:&str){let mut bytes=[0u8;96];let n=value.len().min(95);bytes[..n].copy_from_slice(&value.as_bytes()[..n]);for(i,a)in dst.iter().enumerate(){a.store(u64::from_le_bytes(bytes[i*8..i*8+8].try_into().unwrap()),Ordering::Relaxed);}}
fn read_text(src:&[AtomicU64;12])->String{let mut bytes=Vec::with_capacity(96);for a in src{bytes.extend_from_slice(&a.load(Ordering::Relaxed).to_le_bytes());}let n=bytes.iter().position(|b|*b==0).unwrap_or(96);String::from_utf8_lossy(&bytes[..n]).into_owned()}
pub fn enabled()->bool{ENABLED.load(Ordering::Relaxed)}
fn milestone_allowed(first:bool,number:u64)->bool{first||matches!(number,90|95|96)}
// The bridge may install before the first swap. Preserve its actual begin/end
// evidence instead of discarding it and then waiting for a second installation.
pub fn milestone(number:u64,label:&str){if !enabled()||!milestone_allowed(FIRST.load(Ordering::Relaxed),number){return;}let bit=1u64<<(number-90);if SEEN.fetch_or(bit,Ordering::Relaxed)&bit==0{MILESTONE.store(number,Ordering::Relaxed);crate::log::write_line(label);}}
pub fn first_frame(){if enabled(){FIRST.store(true,Ordering::Relaxed);DATA[0].store(now(),Ordering::Relaxed);milestone(91,"R91_POST_FIRST_FRAME_ENTER: swap returned; no wait introduced");}}
pub fn swap(){if enabled(){DATA[0].store(now(),Ordering::Relaxed);}}
pub fn timer(){if enabled(){DATA[1].store(now(),Ordering::Relaxed);milestone(97,"R97_POST_FRAME_TIMER_PROGRESS");if SEEN.load(Ordering::Relaxed)&((1<<6)|(1<<8))==((1<<6)|(1<<8)){milestone(99,"R99_PRE_GAME_LOOP_READY: bridge and second swap observed");}}}
pub fn timer_due(due:Option<Instant>){if enabled(){let n=Instant::now();DATA[15].store(due.map_or(0,|d|now().saturating_sub(n.saturating_duration_since(d).as_millis()as u64)),Ordering::Relaxed);}}
pub fn events(){if enabled(){DATA[2].store(now(),Ordering::Relaxed);milestone(92,"R92_EVENT_PUMP_READY");}}
pub fn focus(active:bool){if enabled(){ACTIVE.store(active,Ordering::Relaxed);}}
pub fn cpu(pc:u32,lr:u32,cpsr:u32,running:bool){if enabled(){DATA[3].store(pc.into(),Ordering::Relaxed);DATA[4].store(lr.into(),Ordering::Relaxed);DATA[5].store(cpsr.into(),Ordering::Relaxed);DATA[6].store(running.into(),Ordering::Relaxed);}}
pub fn selector(value:&str){if enabled(){text(&SELECTOR,value);}}
pub fn fs_enter(){if enabled(){DATA[13].fetch_add(1,Ordering::Relaxed);}}
pub fn fs_leave(){if enabled(){DATA[13].fetch_sub(1,Ordering::Relaxed);}}
pub fn fs(op:&str){if enabled(){text(&FS,op);}}
pub fn scene(state:u32,subscene:u32,controller:bool,mode:u64,pending:bool){if enabled(){for(i,v)in [(7,u64::from(state)),(8,u64::from(subscene)),(9,u64::from(controller)),(10,mode),(11,u64::from(pending))]{DATA[i].store(v,Ordering::Relaxed);}PAUSED.store(state==0x17&&matches!(subscene,7|8),Ordering::Relaxed);}}
pub fn jit(compiling:bool){if enabled(){DATA[12].store(compiling.into(),Ordering::Relaxed);}}
pub fn stalled(now:u64,draw:u64,timer:u64,active:bool,first:bool)->bool{active&&first&&now.saturating_sub(draw.max(timer))>=15_000}
pub fn start(){
 if !cfg!(target_os="horizon")||ENABLED.swap(true,Ordering::Relaxed){return;}
 START.get_or_init(Instant::now);
 // Separate file/descriptor avoids logger mutex contention during a main-thread
 // hang. Creation and thread initialization happen before guest execution.
 let result=std::thread::Builder::new().name("dmc4-watch100".into()).stack_size(128*1024).spawn(||{
  // Independent nonblocking native append descriptor, same bounded latest.log.
  let mut emitted=false;let mut transitions=0;
  loop{std::thread::sleep(Duration::from_secs(1));let n=now();let d:[u64;16]=std::array::from_fn(|i|DATA[i].load(Ordering::Relaxed));let total=crate::performance::hle_transitions();
   if stalled(n,d[0],d[1],ACTIVE.load(Ordering::Relaxed)&&!PAUSED.load(Ordering::Relaxed),FIRST.load(Ordering::Relaxed)){
    if !emitted{let class=WAIT.load(Ordering::Relaxed);let classification=if wait_is_live(n,d[2],class,d[13],d[12]){if class==1{"awaiting_dialog_input"}else{"awaiting_menu_input"}}else{"unexplained_stall"};let line=format!("HANG100: build=DMC4R-SW-2.0.0 classification={} threshold_ms=15000 milestone=R{} state={} scene={} pc={:#x} lr={:#x} cpsr={:#x} run_or_step={} selector={} draw_age_ms={} timer_age_ms={} timer_due_age_ms={} event_age_ms={} fs_last_op={} fs_active={} jit_first_compile_active={} controller={} input_mode={} pending_input={} guest_to_host_delta={} samples=last_safe_atomic_main_thread; no_restart_no_skip\n",classification,MILESTONE.load(Ordering::Relaxed),d[7],d[8],d[3],d[4],d[5],d[6],read_text(&SELECTOR),n.saturating_sub(d[0]),n.saturating_sub(d[1]),if d[15]==0{0}else{n.saturating_sub(d[15])},n.saturating_sub(d[2]),read_text(&FS),d[13]!=0,d[12],d[9],d[10],d[11],total.saturating_sub(transitions));crate::log::session_line(line.trim_end(),true);emitted=true;}
   }else{emitted=false;}transitions=total;
  }
 });
 if let Err(e)=result{ENABLED.store(false,Ordering::Relaxed);crate::log::write_line(&format!("HANG010_WATCHDOG_UNAVAILABLE: {e}"));}
}
#[cfg(test)]mod tests{use super::*;
 #[test]fn bridge_evidence_survives_installation_before_first_frame(){assert!(milestone_allowed(false,95));assert!(milestone_allowed(false,96));assert!(!milestone_allowed(false,97));for n in 91..=100{assert!(milestone_allowed(true,n));}}
 #[test]fn recognized_wait_needs_live_events_and_no_fs_or_jit(){assert!(wait_is_live(20000,19500,1,0,0));assert!(!wait_is_live(20000,1000,1,0,0));assert!(!wait_is_live(20000,19500,1,1,0));assert!(!wait_is_live(20000,19500,1,0,1));assert!(!wait_is_live(20000,19500,0,0,0));}
 #[test]fn watchdog_threshold_pause_and_progress(){assert!(!stalled(14999,0,0,true,true));assert!(stalled(15000,0,0,true,true));assert!(!stalled(20000,10000,19000,true,true));assert!(!stalled(20000,0,0,false,true));assert!(!stalled(20000,0,0,true,false));}
 #[test]fn bounded_atomic_text_has_no_live_guest_borrow(){text(&FS,&"x".repeat(500));assert_eq!(read_text(&FS).len(),95);text(&FS,"read");assert_eq!(read_text(&FS),"read");}
}
