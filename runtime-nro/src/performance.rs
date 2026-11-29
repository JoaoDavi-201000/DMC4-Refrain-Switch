/* This Source Code Form is subject to the terms of the Mozilla Public
 * License, v. 2.0. https://mozilla.org/MPL/2.0/. */
//! Runtime swaps measured with Instant (Horizon std uses monotonic clock).
//! A fixed histogram bounds cost; p95 is an upper bin bound, never claimed as
//! gameplay FPS. No sampling of guest simulation time or per-frame file I/O.
use std::time::{Duration,Instant};
use std::cell::RefCell;
use std::sync::atomic::{AtomicBool,AtomicU64,Ordering};
const N:usize=13;
const LABELS:[&str;N]=["CPU_JIT","HLE","FS","IPA","Decode","Render","GL","Swap","Events","Audio","Wait","Logger","Memory"];
#[repr(usize)] #[derive(Clone,Copy)]
pub enum Bucket{Cpu,Hle,Fs,Ipa,Decode,Render,Gl,Swap,Events,Audio,Wait,Logger,Memory}
static TRANSITIONS:AtomicU64=AtomicU64::new(0);
pub fn hle_transitions()->u64{TRANSITIONS.load(Ordering::Relaxed)}
pub fn last_selector()->String{DETAIL.with(|s|{let d=s.borrow();String::from_utf8_lossy(&d.selector[..d.selector_len]).into_owned()})}
static ENABLED:AtomicBool=AtomicBool::new(false);
static COUNTERS:[AtomicU64;8]=[const{AtomicU64::new(0)};8];
thread_local!{static DETAIL:RefCell<Detail>=RefCell::new(Detail::new(Instant::now()));}
struct Detail {active_bins:[u32;4096],active_frames:u64,active_max:f64,active_slow:[u64;4],sleep_ms:f64,last:Instant, stack:Vec<(u64,usize,&'static str)>,next:u64, frame:[f64;N],window:[f64;N],slow:[u64;4],counters:[u64;8],last_op:&'static str,pending:Vec<String>,stall_count:u32,selector:[u8;96],selector_len:usize,last_stall:(&'static str,f64)}
impl Detail{
 fn new(now:Instant)->Self{Self{active_bins:[0;4096],active_frames:0,active_max:0.0,active_slow:[0;4],sleep_ms:0.0,last:now,stack:Vec::with_capacity(64),next:0,frame:[0.0;N],window:[0.0;N],slow:[0;4],counters:[0;8],last_op:"none",pending:Vec::with_capacity(8),stall_count:0,selector:[0;96],selector_len:0,last_stall:("none",0.0)}}
 fn charge(&mut self,now:Instant){if let Some((_,b,_))=self.stack.last(){let ms=now.saturating_duration_since(self.last).as_secs_f64()*1000.0;self.frame[*b]+=ms;self.window[*b]+=ms;}self.last=now;}
 fn enter(&mut self,b:Bucket,op:&'static str,now:Instant)->Option<u64>{self.charge(now);self.last_op=op;if self.stack.len()>=64{return None;}self.next=self.next.wrapping_add(1);self.stack.push((self.next,b as usize,op));Some(self.next)}
 fn leave(&mut self,id:u64,now:Instant){self.charge(now);if let Some(i)=self.stack.iter().position(|(token,_,_)|*token==id){self.stack.remove(i);}}
 fn buckets(values:&[f64;N])->String{LABELS.iter().zip(values).map(|(l,v)|format!("{l}={v:.2}")).collect::<Vec<_>>().join(",")}
 fn active_values(&self)->(f64,f64,f64){
     if self.active_frames==0{return (0.0,0.0,0.0);}
     let rank50=self.active_frames.div_ceil(2);let rank95=(self.active_frames*95).div_ceil(100);let mut count=0;let mut p50=None;let mut p95=0.0;
     for(i,n)in self.active_bins.iter().enumerate(){count+=u64::from(*n);let bound=if i==4095{self.active_max}else{i as f64*0.5};if p50.is_none() && count>=rank50{p50=Some(bound);}if count>=rank95{p95=bound;break;}}
     (p50.unwrap_or(0.0),p95,self.active_max)
 }
 fn frame(&mut self,ms:f64,now:Instant){self.charge(now);
 let class=crate::performance008::classify(ms,&self.frame);
 if class=="SCHEDULER_SLEEP" {self.sleep_ms+=self.frame[Bucket::Wait as usize];}
 else {self.active_frames+=1;self.active_max=self.active_max.max(ms);self.active_bins[((ms/0.5).ceil()as usize).min(4095)]+=1;for(i,t)in [100.0,250.0,500.0,1000.0].iter().enumerate(){self.active_slow[i]+=u64::from(ms>*t);}}
for(i,t)in [100.0,250.0,500.0,1000.0].iter().enumerate(){self.slow[i]+=u64::from(ms>*t);}if ms>100.0 && self.stall_count<8{self.pending.push(format!("STALL_FRAME: class={class} frame_ms={ms:.2} exclusive_ms=[{}] last_op={} unscoped_ms={:.2}",Self::buckets(&self.frame),self.last_op,(ms-self.frame.iter().sum::<f64>()).max(0.0)));self.stall_count+=1;}self.frame=[0.0;N];}
}
pub fn enabled()->bool{ENABLED.load(Ordering::Relaxed)}
pub fn counter_snapshot()->[u64;8]{std::array::from_fn(|i|COUNTERS[i].load(Ordering::Relaxed))}
pub fn enable(){crate::hang010::start();if cfg!(target_os="horizon"){ENABLED.store(true,Ordering::Relaxed);}}
pub struct Scope{fs_bucket:bool,token:Option<u64>,start:Option<Instant>,op:&'static str,context:[u8;96],context_len:usize,size:u32}
pub fn scope(b:Bucket,op:&'static str)->Scope{let mut out=Scope{fs_bucket:false,token:None,start:None,op,context:[0;96],context_len:0,size:0};if !ENABLED.load(Ordering::Relaxed){return out;}if matches!(b,Bucket::Hle) && op=="guest_to_host"{TRANSITIONS.fetch_add(1,Ordering::Relaxed);}
if matches!(b,Bucket::Fs){crate::hang010::fs(op);}
let now=Instant::now();out.token=DETAIL.with(|s|s.borrow_mut().enter(b,op,now));out.start=Some(now);if matches!(b,Bucket::Fs)&&out.token.is_some(){out.fs_bucket=true;crate::hang010::fs_enter();}out}
impl Scope{pub fn io(&mut self,path:&str,size:u32){if self.token.is_none(){return;}let name=path.rsplit('/').next().unwrap_or("?");self.context_len=name.len().min(96);self.context[..self.context_len].copy_from_slice(&name.as_bytes()[..self.context_len]);self.size=size;crate::hang010::fs(&format!("{}:{}",self.op,name));}}
impl Drop for Scope{fn drop(&mut self){if self.fs_bucket{crate::hang010::fs_leave();}if let Some(token)=self.token{let now=Instant::now();DETAIL.with(|s|{let mut d=s.borrow_mut();d.leave(token,now);let ms=now.saturating_duration_since(self.start.unwrap()).as_secs_f64()*1000.0;if ms>100.0{d.last_stall=(self.op,ms);if d.pending.len()<8{d.pending.push(format!("STALL_OP: operation={} inclusive_ms={ms:.2} size={} path={}",self.op,self.size,String::from_utf8_lossy(&self.context[..self.context_len])));}}});}}}
/// Cheap counters: CPU runs, invalidations, reads, writes, range lookups,
/// cross-page lookups, page commits, readback presentations. Not JIT blocks.
pub fn count(index:usize){if ENABLED.load(Ordering::Relaxed){COUNTERS[index].fetch_add(1,Ordering::Relaxed);}}
pub fn selector(name:&str){if ENABLED.load(Ordering::Relaxed){DETAIL.with(|s|{let mut d=s.borrow_mut();let n=name.len().min(96);if d.selector_len!=n || d.selector[..n]!=name.as_bytes()[..n]{crate::hang010::selector(name);}d.selector[..n].copy_from_slice(&name.as_bytes()[..n]);d.selector_len=n;});}}
pub fn panic_context()->String{if !ENABLED.load(Ordering::Relaxed){return String::new();}DETAIL.with(|s|s.try_borrow().map(|d|format!("R_FATAL_CONTEXT: last_api={} last_selector={} current_subsystem={} last_significant_stall={:?} pending_stalls={:?}",d.last_op,String::from_utf8_lossy(&d.selector[..d.selector_len]),d.stack.last().map_or("none",|(_,b,_)|LABELS[*b]),d.last_stall,d.pending)).unwrap_or_else(|_|"R_FATAL_CONTEXT: profiler busy".into()))}
pub struct WindowStats {start:Instant,last:Instant,frames:u64,sum_ms:f64,max_ms:f64,bins:[u32;4096]}
#[derive(Debug)]
pub struct Sample {pub frames:u64,pub elapsed_ms:f64,pub fps:f64,pub mean:f64,pub p50:f64,pub p95:f64,pub max:f64}
impl WindowStats {
    pub fn new(now:Instant)->Self{Self{start:now,last:now,frames:0,sum_ms:0.0,max_ms:0.0,bins:[0;4096]}}
    pub fn swap(&mut self,now:Instant)->Option<Sample>{
        let ms=now.saturating_duration_since(self.last).as_secs_f64()*1000.0;self.last=now;
        self.frames+=1;self.sum_ms+=ms;self.max_ms=self.max_ms.max(ms);
        let bin=((ms/0.5).ceil() as usize).min(4095);self.bins[bin]+=1;
        let elapsed=now.saturating_duration_since(self.start);
        if elapsed<Duration::from_secs(5){return None;}
        let rank=(self.frames*95).div_ceil(100).max(1);let rank50=self.frames.div_ceil(2);let mut count=0;let mut p95=0.0;let mut p50=None;
        for (i,n) in self.bins.iter().enumerate(){count+=u64::from(*n);let bound=if i==4095{self.max_ms}else{i as f64*0.5};if p50.is_none() && count>=rank50{p50=Some(bound);}if count>=rank{p95=bound;break;}}
        let elapsed_ms=elapsed.as_secs_f64()*1000.0;
        let result=Sample{frames:self.frames,elapsed_ms,fps:self.frames as f64*1000.0/elapsed_ms,mean:self.sum_ms/self.frames as f64,p50:p50.unwrap(),p95,max:self.max_ms};
        *self=Self::new(now);Some(result)
    }
}
pub fn record_swap(){
    use std::sync::{Mutex,OnceLock};
    static STATS:OnceLock<Mutex<WindowStats>>=OnceLock::new();
    let now=Instant::now();let stats=STATS.get_or_init(||Mutex::new(WindowStats::new(now)));
    if let Ok(mut stats)=stats.lock(){
        let frame_ms=now.saturating_duration_since(stats.last).as_secs_f64()*1000.0;
        if ENABLED.load(Ordering::Relaxed){DETAIL.with(|d|d.borrow_mut().frame(frame_ms,now));}
        if let Some(s)=stats.swap(now){
            let lines=if ENABLED.load(Ordering::Relaxed){DETAIL.with(|d|{let mut d=d.borrow_mut();d.counters=std::array::from_fn(|i|COUNTERS[i].swap(0,Ordering::Relaxed));let mut lines=std::mem::take(&mut d.pending);lines.extend(crate::performance008::window(s.elapsed_ms,s.fps,d.active_values(),d.active_slow,d.sleep_ms));d.active_bins=[0;4096];d.active_frames=0;d.active_max=0.0;d.active_slow=[0;4];d.sleep_ms=0.0;lines.push(format!("PERF_DETAIL: exclusive_window_ms=[{}] frames_over_100_250_500_1000={:?} counters_cpu_invalidate_read_write_lookup_crosspage_commit_readback={:?}; CPU_JIT combined; STALL008 separates bounded compile_ns; cache_usage unavailable",Detail::buckets(&d.window),d.slow,d.counters));d.window=[0.0;N];d.slow=[0;4];d.counters=[0;8];d.stall_count=0;lines})}else{Vec::new()};
            // One durable logger operation per window, even with outliers.
            // Individual STALL lines must not cause a chain of SD syncs.
            let sample=format!("PERF: frames={} elapsed_ms={:.1} avg_fps={:.2} avg_frame_ms={:.2} p50_frame_ms={:.2} p95_frame_ms={:.2} max_frame_ms={:.2} source=runtime_swaps p95_bin_ms=0.5",s.frames,s.elapsed_ms,s.fps,s.mean,s.p50,s.p95,s.max);
            let output=if lines.is_empty(){sample}else{format!("{}\n{sample}",lines.join("\n"))};crate::log::write_line(&output);
        }
    }
}
#[cfg(test)] mod tests {
    use super::*;
    #[test] fn exclusive_nested_spans_across_swaps(){let n=Instant::now();let mut d=Detail::new(n);let a=d.enter(Bucket::Hle,"outer",n).unwrap();let b=d.enter(Bucket::Fs,"read",n+Duration::from_millis(20)).unwrap();d.frame(50.0,n+Duration::from_millis(50));d.leave(b,n+Duration::from_millis(80));d.leave(a,n+Duration::from_millis(100));assert_eq!(d.window[Bucket::Hle as usize],40.0);assert_eq!(d.window[Bucket::Fs as usize],60.0);assert_eq!(d.frame.iter().sum::<f64>(),50.0);for i in 1..=100{d.frame(1001.0,n+Duration::from_millis(100+i*1001));}assert_eq!(d.slow,[100;4]);assert!(d.pending.len()<=8);assert!(d.stack.is_empty());let n=Instant::now();for _ in 0..100000{let now=Instant::now();let token=d.enter(Bucket::Fs,"host_benchmark",now).unwrap();d.leave(token,Instant::now());}eprintln!("HOST_ONLY_PROFILER: 100000 enter/leave pairs total_ms={:.3}; not Switch FPS",n.elapsed().as_secs_f64()*1000.0);}
    #[test] fn scheduler_sleep_is_excluded_from_active_tail(){let n=Instant::now();let mut d=Detail::new(n);let t=d.enter(Bucket::Wait,"scheduler_sleep",n).unwrap();d.frame(203000.0,n+Duration::from_secs(203));d.leave(t,n+Duration::from_secs(203));assert_eq!(d.active_frames,0);assert_eq!(d.sleep_ms,203000.0);d.frame(17.0,n+Duration::from_millis(203017));assert_eq!(d.active_frames,1);assert_eq!(d.active_values(),(17.0,17.0,17.0));assert_eq!(d.slow,[1;4]);assert_eq!(d.active_slow,[0;4]);}
    #[test] fn real_elapsed_and_tail(){let start=Instant::now();let mut w=WindowStats::new(start);let mut out=None;for i in 1..=300{out=w.swap(start+Duration::from_millis(i*17));if out.is_some(){break;}}let s=out.unwrap();assert!((s.fps-1000.0/17.0).abs()<0.001);assert_eq!(s.mean,17.0);assert_eq!(s.p50,17.0);assert_eq!(s.p95,17.0);assert_eq!(s.max,17.0);}
    #[test] fn long_stall_and_reset(){let now=Instant::now();let mut w=WindowStats::new(now);assert!(w.swap(now+Duration::from_secs(1)).is_none());let s=w.swap(now+Duration::from_secs(7)).unwrap();assert_eq!(s.frames,2);assert_eq!(s.max,6000.0);assert_eq!(s.p95,6000.0);assert!(w.swap(now+Duration::from_millis(7010)).is_none());}
}
