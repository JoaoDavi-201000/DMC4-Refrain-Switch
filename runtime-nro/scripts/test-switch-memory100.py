# SPDX-License-Identifier: MPL-2.0
# Nintendo Switch port-specific source; developed under the LunarX Studios project identity.
"""Compile the actual Horizon HostMemory and Mem::free_in_heap with mock SVCs.
The kernel-resource limit is simulated; this is not physical Switch validation.
"""
from pathlib import Path
import subprocess,json,re
import argparse,os,shutil
a=argparse.ArgumentParser();a.add_argument('--work',required=True);a.add_argument('--baseline');a.add_argument('--rustc',default=shutil.which('rustc'));args=a.parse_args()
s=Path(__file__).resolve().parents[1];out=Path(args.work);out.mkdir(parents=True,exist_ok=True)
assert args.rustc,'rustc is required'
template=r'''
#![allow(dead_code,non_snake_case,unused_variables)]
use std::sync::atomic::{AtomicUsize,Ordering};
static LIVE:AtomicUsize=AtomicUsize::new(0);static BACKING:AtomicUsize=AtomicUsize::new(0);static PEAK:AtomicUsize=AtomicUsize::new(0);
static FAIL_UNMAP:AtomicUsize=AtomicUsize::new(0);static FAIL_COMMIT:AtomicUsize=AtomicUsize::new(0);
static FRAGMENTED:AtomicUsize=AtomicUsize::new(0);static CACHED:AtomicUsize=AtomicUsize::new(0);
unsafe extern "C" {fn mmap(p:*mut std::ffi::c_void,n:usize,prot:i32,flags:i32,fd:i32,offset:isize)->*mut std::ffi::c_void;fn munmap(p:*mut std::ffi::c_void,n:usize)->i32;fn mprotect(p:*mut std::ffi::c_void,n:usize,prot:i32)->i32;}
#[macro_export]macro_rules! log {($($x:tt)*)=>{()};}
#[macro_export]macro_rules! log_dbg {($($x:tt)*)=>{()};}
mod log{pub fn write_line(_: &str){}}
mod hotfix008r1{pub const SPARSE_JIT:bool=false;}
mod performance {pub fn count(_:usize){}pub enum Bucket{Memory}pub fn scope(_:Bucket,_:&str){}}
#[unsafe(no_mangle)]extern "C" fn touchHLE_switch_guest_backend()->u32{2}
#[unsafe(no_mangle)]extern "C" fn touchHLE_switch_guest_heap_free(_:u32,_:u32,fragmented:u64,unused:u64){FRAGMENTED.store(fragmented as usize,Ordering::SeqCst);CACHED.store(unused as usize,Ordering::SeqCst);}
#[unsafe(no_mangle)]unsafe extern "C" fn touchHLE_switch_reserve_guest(base:*mut *mut std::ffi::c_void,r:*mut *mut std::ffi::c_void)->u32{
 let p=unsafe{mmap(std::ptr::null_mut(),1usize<<32,0,0x22|0x4000,-1,0)};assert_ne!(p as isize,-1);unsafe{*base=p;*r=p;}0
}
#[unsafe(no_mangle)]unsafe extern "C" fn touchHLE_switch_commit_guest(p:*mut std::ffi::c_void,back:*mut *mut std::ffi::c_void)->u32{
 unsafe{*back=std::ptr::null_mut();}if LIVE.load(Ordering::SeqCst)>=64{return 0xce01;}
 let fail=FAIL_COMMIT.swap(0,Ordering::SeqCst);if fail==1{return 0xce01;}
 let source=unsafe{std::alloc::alloc_zeroed(std::alloc::Layout::from_size_align(4096,4096).unwrap())};assert!(!source.is_null());
 assert_eq!(unsafe{mprotect(p,4096,3)},0);unsafe{*back=source.cast();}let live=LIVE.fetch_add(1,Ordering::SeqCst)+1;PEAK.fetch_max(live,Ordering::SeqCst);BACKING.fetch_add(1,Ordering::SeqCst);if fail==2{0xce01}else{0}
}
#[unsafe(no_mangle)]unsafe extern "C" fn touchHLE_switch_decommit_guest(p:*mut std::ffi::c_void,back:*mut *mut std::ffi::c_void)->u32{
 if FAIL_UNMAP.load(Ordering::SeqCst)!=0{return 0xce01;}
 assert_eq!(unsafe{mprotect(p,4096,0)},0);unsafe{std::alloc::dealloc((*back).cast(),std::alloc::Layout::from_size_align(4096,4096).unwrap());*back=std::ptr::null_mut();}LIVE.fetch_sub(1,Ordering::SeqCst);BACKING.fetch_sub(1,Ordering::SeqCst);0
}
#[unsafe(no_mangle)]extern "C" fn virtmemLock(){}
#[unsafe(no_mangle)]extern "C" fn virtmemUnlock(){}
#[unsafe(no_mangle)]unsafe extern "C" fn virtmemRemoveReservation(p:*mut std::ffi::c_void){assert_eq!(LIVE.load(Ordering::SeqCst),0);assert_eq!(unsafe{munmap(p,1usize<<32)},0);}
mod mem {
 pub type GuestUSize=u32;pub type VAddr=u32;pub const PAGE_SIZE:u32=4096;
 pub mod sparse_table {pub struct SparseTable;impl SparseTable{pub fn new()->Result<Self,String>{Ok(Self)}pub fn clear(&self){}pub fn remove(&self,_:u32){}pub unsafe fn publish(&self,_:u32,_:*mut std::ffi::c_void){}}}
 #[path="@ALLOCATOR@"]mod allocator;pub use allocator::{HeapAllocator,VMAllocator};
 #[path="@HOST@"]mod host;
 #[derive(Clone,Copy)]pub struct Ptr(u32);impl Ptr{pub fn from_bits(n:u32)->Self{Self(n)}pub fn to_bits(self)->u32{self.0}pub fn cast(self)->Self{self}}
 pub type MutVoidPtr=Ptr;
 pub struct Mem {host_allocation:host::HostMemory,vm:VMAllocator,heap:HeapAllocator,zero_memory_on_free:bool}
 impl Mem {
 pub fn new()->Self{let mut vm=VMAllocator::new(0x10000,0x80000000);let heap=HeapAllocator::new(&mut vm,0);Self{host_allocation:host::HostMemory::new().unwrap(),vm,heap,zero_memory_on_free:false}}
 fn allocators_mut<'a>(&'a mut self,h:Option<&'a mut HeapAllocator>)->(&'a mut VMAllocator,&'a mut HeapAllocator){(&mut self.vm,h.unwrap_or(&mut self.heap))}
 fn bytes_at_mut(&mut self,p:Ptr,size:u32)->&mut[u8]{self.host_allocation.ensure_range(p.to_bits()as usize,size as usize).unwrap();unsafe{std::slice::from_raw_parts_mut(self.host_allocation.base().cast::<u8>().add(p.to_bits()as usize),size as usize)}}
 @FREE_BODY@
 }
 pub fn fragmented_cycle(m:&mut Mem)->Result<(),u32>{
  let mut anchors=Vec::new();
  for n in 1..=16u32{
   let a=m.heap.valloc(&mut m.vm,n*4096).unwrap();let p=Ptr::from_bits(a.base);
   anchors.push(m.vm.allocate(None,4096).unwrap());
   if let Err(_)=m.host_allocation.ensure_range(a.base as usize,a.size.get()as usize){return Err(0xce01);}
   m.bytes_at_mut(p,n*4096).fill(0x5a);m.free_in_heap(None,p);
   // Keep the freed virtual range unavailable until cycle end: fragmented
   // workloads must not accidentally reuse the same already-mapped pages.
   anchors.push(m.vm.allocate(Some(a.base),a.size.get()).unwrap());
   if @NEW@{assert_eq!(super::LIVE.load(super::Ordering::SeqCst),0);assert_eq!(super::BACKING.load(super::Ordering::SeqCst),0);}
  }
  for a in anchors{m.vm.deallocate(a.base,a.size.get());}Ok(())
 }
 pub fn execute(){
  let mut m=Mem::new();
  if !@NEW@{assert_eq!(fragmented_cycle(&mut m),Err(0xce01));assert_eq!(super::LIVE.load(super::Ordering::SeqCst),64);println!("BASELINE_REPRODUCED: resource limit64, old free retains aliases");return;}
  for _ in 0..128{fragmented_cycle(&mut m).unwrap();}assert_eq!(super::PEAK.load(super::Ordering::SeqCst),16);
  // Small allocations share a backing page: freeing one must retain its
  // sibling. After both frees, the existing shared-heap cache is measured.
  let a=m.heap.alloc(&mut m.vm,32).unwrap();let b=m.heap.alloc(&mut m.vm,32).unwrap();let p=Ptr::from_bits(a.base);let q=Ptr::from_bits(b.base);
  m.bytes_at_mut(p,32).fill(0x33);m.bytes_at_mut(q,32).fill(0x77);m.free_in_heap(None,p);
  assert_eq!(super::FRAGMENTED.load(super::Ordering::SeqCst),1);assert_eq!(m.bytes_at_mut(q,32),&[0x77;32]);m.free_in_heap(None,q);assert_eq!(super::CACHED.load(super::Ordering::SeqCst),1);assert_eq!(m.host_allocation.mapped_page_count(),1);
  m.host_allocation.release_pages((a.base as usize/4096)*4096,4096).unwrap();
  let p=0x123000usize;m.host_allocation.ensure_range(p+4095,2).unwrap();assert_eq!(m.host_allocation.mapped_page_count(),2);unsafe{assert_eq!(*(m.host_allocation.base().cast::<u8>().add(p)),0);}
  m.host_allocation.release_pages(p,8192).unwrap();m.host_allocation.release_pages(p,8192).unwrap();assert_eq!(super::LIVE.load(super::Ordering::SeqCst),0);
  super::FAIL_COMMIT.store(1,super::Ordering::SeqCst);assert!(m.host_allocation.ensure_range(p,1).is_err());assert_eq!(m.host_allocation.mapped_page_count(),0);assert_eq!(super::BACKING.load(super::Ordering::SeqCst),0);
  drop(m);let mut m=Mem::new();m.host_allocation.ensure_range(p,4096).unwrap();super::FAIL_UNMAP.store(1,super::Ordering::SeqCst);assert!(m.host_allocation.release_pages(p,4096).is_err());assert!(m.host_allocation.ensure_range(p,1).is_err());assert_eq!(m.host_allocation.mapped_page_count(),1);assert_eq!(super::BACKING.load(super::Ordering::SeqCst),1);
  super::FAIL_UNMAP.store(0,super::Ordering::SeqCst);m.host_allocation.release_pages(p,4096).unwrap();drop(m);
  let m=Mem::new();super::FAIL_COMMIT.store(2,super::Ordering::SeqCst);assert!(m.host_allocation.ensure_range(p,1).is_err());assert_eq!(m.host_allocation.mapped_page_count(),1);assert!(m.host_allocation.ensure_range(p,1).is_err());drop(m);assert_eq!(super::BACKING.load(super::Ordering::SeqCst),0);
  println!("PASS: actual Horizon free/HostMemory;2048 fragmented VM frees;limit64 peak16;crosspage zero fill;double decommit;commit rejection;rollback retained;failed decommit poisoned");
 }
}
fn main(){mem::execute();}
'''
def free_body(root):
 t=(root/'src/mem.rs').read_text();start=t.index('    pub fn free_in_heap(');end=t.index('\n    /// Free an allocation made with `vm_alloc`',start);return t[start:end]
records=[]
for tag,root,new in ([('baseline',Path(args.baseline),False)] if args.baseline else [])+[('corrected',s,True)]:
 code=template.replace('@ALLOCATOR@',str(root/'src/mem/allocator.rs').replace('\\','/')).replace('@HOST@',str(root/'src/mem/host.rs').replace('\\','/')).replace('@FREE_BODY@',free_body(root)).replace('@NEW@',str(new).lower())
 p=out/(tag+'.rs');p.write_text(code,encoding='utf-8');linux=str(p).replace('N:','/mnt/n').replace('\\','/');exe=linux[:-3]
 cmd=[args.rustc,'--edition=2021','--cfg','target_os="horizon"','-Aexplicit_builtin_cfgs_in_flags',str(p),'-o',str(out/tag)]
 env=os.environ.copy();env['TMPDIR']=str(out)
 r=subprocess.run(cmd,stdout=subprocess.PIPE,stderr=subprocess.STDOUT,env=env);assert r.returncode==0,r.stdout.decode(errors='replace')
 cmd=[str(out/tag)]
 r=subprocess.run(cmd,stdout=subprocess.PIPE,stderr=subprocess.STDOUT);(out/(tag+'.log')).write_bytes(r.stdout);assert r.returncode==0,r.stdout.decode(errors='replace');records.append({'fixture':tag,'exit_code':r.returncode,'output':r.stdout.decode()})
(out/'result.json').write_text(json.dumps({'passed':True,'simulated_kernel_resource_limit':64,'physical_switch_test':False,'runs':records},indent=2))
print(json.dumps(records))
