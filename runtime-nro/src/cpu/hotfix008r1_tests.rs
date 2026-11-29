// SPDX-License-Identifier: MPL-2.0
// Nintendo Switch port-specific source; developed under the LunarX Studios project identity.
/* MPL 2.0: https://mozilla.org/MPL/2.0/ */
//! Offline executable regression checks, not physical Switch validation.
use super::*;
use super::sparse008_tests::{setup,run,counts};
#[test] fn conservative_cpu_requires_no_sparse_table() {
 let mut m=Mem::new().unwrap();m.set_null_segment_size(crate::mem::PAGE_SIZE);
 m.write(MutPtr::<u32>::from_bits(0x1000),0xe3a0002a);m.write(MutPtr::<u32>::from_bits(0x1004),0xef000001);
 let mut c=Cpu::new_switch_008r1(&mut m).unwrap();assert!(c.sparse_table_ptr.is_null());assert!(c.direct_memory_access_ptr.is_null());
 c.set_cpsr(Cpu::CPSR_USER_MODE);c.branch(GuestFunction::from_addr_and_thumb_flag(0x1000,false));run(&mut m,&mut c);assert_eq!(c.regs()[0],42);
}
#[test] fn null_sparse_table_is_rejected_before_ffi(){assert!(Cpu::with_sparse_table(std::ptr::null_mut()).is_err());}
#[test] fn callback_errors_do_not_require_perf_initialization(){
 let(mut m,mut c,_)=setup(&[0xe5910000,0xef000001],false);c.regs_mut()[1]=0;let mut ticks=100;
 assert!(matches!(c.run_or_step(&mut m,Some(&mut ticks)),CpuState::Error(CpuError::MemoryError)));
}
#[test] fn boot_smoke_callback_and_sparse_are_equivalent(){
 let code=[0xe3a00007,0xe58d0000,0xe59d2000,0xe5914000,0xe2844001,0xe5814000,0xef000001];
 let(mut a,mut ac,_)=setup(&code,false);let(mut b,mut bc,table)=setup(&code,true);let table=table.unwrap();
 for(m,c)in [(&mut a,&mut ac),(&mut b,&mut bc)] {m.write(MutPtr::<u32>::from_bits(0x3000),41);c.regs_mut()[1]=0x3000;c.regs_mut()[Cpu::SP]=0xffffefb4;run(m,c);}
 assert_eq!(ac.regs(),bc.regs());assert_eq!(counts(&ac),[2,2]);assert_eq!(counts(&bc),[1,1]);
 let base=unsafe{b.direct_memory_access_ptr().cast::<u8>()};unsafe{table.publish(0xffffe,base.add(0xffffe000).cast());}
 for(m,c)in [(&mut a,&mut ac),(&mut b,&mut bc)] {m.write(MutPtr::<u32>::from_bits(0x1000),0xe3a00008);c.invalidate_cache_range(0x1000,4);c.branch(GuestFunction::from_addr_and_thumb_flag(0x1000,false));run(m,c);}
 assert_eq!(ac.regs(),bc.regs());assert_eq!(counts(&ac),[4,4]);assert_eq!(counts(&bc),[1,1]);
 table.remove(3);
 for(m,c)in [(&mut a,&mut ac),(&mut b,&mut bc)] {c.branch(GuestFunction::from_addr_and_thumb_flag(0x1000,false));run(m,c);assert_eq!(m.read(Ptr::<u32,false>::from_bits(0x3000)),44);assert_eq!(m.read(Ptr::<u32,false>::from_bits(0xffffefb4)),8);}
 assert_eq!(ac.regs(),bc.regs());assert_eq!(counts(&ac),[6,6]);assert_eq!(counts(&bc),[2,2]);
 for(m,c)in [(&mut a,&mut ac),(&mut b,&mut bc)] {m.write(MutPtr::<u32>::from_bits(0x1000),0xe5901000);c.invalidate_cache_range(0x1000,4);c.regs_mut()[0]=0;c.branch(GuestFunction::from_addr_and_thumb_flag(0x1000,false));let mut t=100;assert!(matches!(c.run_or_step(m,Some(&mut t)),CpuState::Error(CpuError::MemoryError)));}
 eprintln!("BOOT_SMOKE008R1: 007_COMPAT_CALLBACK_MEMORY == 008_SPARSE_MEMORY; registers/memory/invalidation/exceptions pass; NOT_SWITCH_BOOT");
}
#[test] fn callback_exclusive_word_access_survives(){
 // LDREX r2,[r1]; ADD r2,#1; STREX r3,r2,[r1]; SVC #1.
 let(mut m,mut c,_)=setup(&[0xe1912f9f,0xe2822001,0xe1813f92,0xef000001],false);m.write(MutPtr::<u32>::from_bits(0x3000),41);c.regs_mut()[1]=0x3000;run(&mut m,&mut c);assert_eq!(c.regs()[3],0);assert_eq!(m.read(Ptr::<u32,false>::from_bits(0x3000)),42);
}
