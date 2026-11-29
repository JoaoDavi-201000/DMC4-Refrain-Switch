// SPDX-License-Identifier: MPL-2.0
// Nintendo Switch port-specific source; developed under the LunarX Studios project identity.
/* MPL 2.0: https://mozilla.org/MPL/2.0/ */
//! Host-only executable JIT fixtures; these do not measure Switch FPS.
use super::*;
use crate::mem::sparse_table::SparseTable;
use crate::mem::PAGE_SIZE;
use std::time::Instant;
pub(super) fn setup(code:&[u32],fast:bool)->(Mem,Cpu,Option<SparseTable>){
    let mut m=Mem::new().unwrap();m.set_null_segment_size(PAGE_SIZE);
    for(i,v)in code.iter().enumerate(){m.write(MutPtr::<u32>::from_bits(0x1000+i as u32*4),*v);}
    let table=fast.then(||SparseTable::new().unwrap());
    if let Some(t)=&table {let base=unsafe{m.direct_memory_access_ptr().cast::<u8>()};unsafe{t.publish(3,base.add(0x3000).cast());}}
    let mut cpu=if let Some(t)=&table{Cpu::with_sparse_table(t.0).unwrap()}else{Cpu::new(None).unwrap()};
    cpu.set_cpsr(Cpu::CPSR_USER_MODE);cpu.branch(GuestFunction::from_addr_and_thumb_flag(0x1000,false));(m,cpu,table)
}
pub(super) fn run(m:&mut Mem,c:&mut Cpu){let mut ticks=1000;assert!(matches!(c.run_or_step(m,Some(&mut ticks)),CpuState::Svc(1)));}
pub(super) fn counts(c:&Cpu)->[u64;2]{let mut out=[0;2];unsafe{touchHLE_DynarmicWrapper_memory_counts(c.dynarmic_wrapper,out.as_mut_ptr());}out}
#[test] fn sparse_data_pages_fall_back_on_absence_and_removal(){
    let(mut m,mut c,t)=setup(&[0xe3a0002a,0xe5810000,0xe5912000,0xef000001],true);
    c.regs_mut()[1]=0x3000;run(&mut m,&mut c);assert_eq!(c.regs()[2],42);assert_eq!(counts(&c),[0,0]);
    t.as_ref().unwrap().remove(3);c.branch(GuestFunction::from_addr_and_thumb_flag(0x1000,false));run(&mut m,&mut c);assert_eq!(c.regs()[2],42);assert_eq!(counts(&c),[1,1]);
    let base=unsafe{m.direct_memory_access_ptr().cast::<u8>()};unsafe{t.as_ref().unwrap().publish(3,base.add(0x3000).cast());}
    // Drop the Rust owner first: the wrapper must retain its shared C++ table.
    drop(t);c.branch(GuestFunction::from_addr_and_thumb_flag(0x1000,false));run(&mut m,&mut c);assert_eq!(counts(&c),[1,1]);
    m.write(MutPtr::<u32>::from_bits(0x1000),0xe3a0002b);c.invalidate_cache_range(0x1000,4);c.branch(GuestFunction::from_addr_and_thumb_flag(0x1000,false));run(&mut m,&mut c);assert_eq!(c.regs()[2],43);
}
#[test] fn sparse_null_page_and_cross_page_are_checked(){
    let(mut m,mut c,t)=setup(&[0xe5910000,0xef000001],true);c.regs_mut()[1]=0;
    let mut ticks=100;assert!(matches!(c.run_or_step(&mut m,Some(&mut ticks)),CpuState::Error(CpuError::MemoryError)));
    c.branch(GuestFunction::from_addr_and_thumb_flag(0x1000,false));m.write(MutPtr::<u32>::from_bits(0x3ffe),0x12345678);c.regs_mut()[1]=0x3ffe;run(&mut m,&mut c);assert_eq!(c.regs()[0],0x12345678);assert_eq!(counts(&c)[0],2);
    t.unwrap().clear();c.branch(GuestFunction::from_addr_and_thumb_flag(0x1000,false));c.regs_mut()[1]=0x3000;run(&mut m,&mut c);assert_eq!(counts(&c)[0],3);
}
#[test] fn sparse_widths_and_unaligned_access_match_callbacks(){
    for(read,write,width)in [(0xe5d12000,0xe5c12000,1),(0xe1d120b0,0xe1c120b0,2),(0xe5912000,0xe5812000,4),(0xe1c120d0,0xe1c120f0,8)] {
        for addr in [0x3000,0x3001,0x3fff,0x3ffe,0x3ffc] {
            let code=[read,write,0xef000001];let(mut a,mut ac,_)=setup(&code,false);let(mut b,mut bc,_t)=setup(&code,true);
            let bytes=[0x12,0x34,0x56,0x78,0x9a,0xbc,0xde,0xf0];a.bytes_at_mut(MutPtr::<u8>::from_bits(addr),width).copy_from_slice(&bytes[..width as usize]);b.bytes_at_mut(MutPtr::<u8>::from_bits(addr),width).copy_from_slice(&bytes[..width as usize]);
            ac.regs_mut()[1]=addr;bc.regs_mut()[1]=addr;run(&mut a,&mut ac);run(&mut b,&mut bc);
            assert_eq!(ac.regs()[2..4],bc.regs()[2..4],"width {width} address {addr:#x}");assert_eq!(a.bytes_at(Ptr::<u8,false>::from_bits(addr),width),b.bytes_at(Ptr::<u8,false>::from_bits(addr),width));
        }
    }
}
#[test] fn host_only_quantum_and_memory_benchmark(){
    let code=[0xe5912000,0xe2822001,0xe5812000,0xe2533001,0x1afffffa,0xef000001];
    for quantum in [32768,50000,100000] {for fast in [false,true]{
        let(mut m,mut c,_t)=setup(&code,fast);c.regs_mut()[1]=0x3000;c.regs_mut()[3]=32;run(&mut m,&mut c);
        m.write(MutPtr::<u32>::from_bits(0x3000),0);c.regs_mut()[3]=200000;c.branch(GuestFunction::from_addr_and_thumb_flag(0x1000,false));let before=counts(&c);
        let start=Instant::now();let mut calls=0;let mut max_ms=0.0f64;
        loop{let mut ticks=quantum;let n=Instant::now();let state=c.run_or_step(&mut m,Some(&mut ticks));max_ms=max_ms.max(n.elapsed().as_secs_f64()*1000.0);calls+=1;match state{CpuState::Normal=>{},CpuState::Svc(1)=>break,other=>panic!("{other:?}")}}
        let after=counts(&c);assert_eq!(m.read(Ptr::<u32,false>::from_bits(0x3000)),200000);
        assert_eq!([after[0]-before[0],after[1]-before[1]],if fast{[0,0]}else{[200000,200000]});
        eprintln!("HOST_ONLY008: sparse={fast} quantum={quantum} iterations=200000 calls={calls} total_ms={:.3} max_run_ms={max_ms:.3} data_callbacks={:?}; NOT_SWITCH_FPS",start.elapsed().as_secs_f64()*1000.0,[after[0]-before[0],after[1]-before[1]]);
    }}
}
