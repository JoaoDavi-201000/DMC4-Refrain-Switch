/*
 * This Source Code Form is subject to the terms of the Mozilla Public
 * License, v. 2.0. If a copy of the MPL was not distributed with this
 * file, You can obtain one at https://mozilla.org/MPL/2.0/.
 */
//! CPU emulation.
//!
//! Implemented using the C++ library dynarmic, which is a dynamic recompiler.
//!
//! iPhone OS apps used either ARMv6 or ARMv7-A, which are both 32-bit ISAs.
//! For the moment, only ARMv6 has been tested.

use crate::abi::GuestFunction;
use crate::mem::{ConstPtr, GuestUSize, Mem, MutPtr, Ptr, SafeRead, SafeWrite};

// Import functions from C++
use touchHLE_dynarmic_wrapper::*;

#[cfg(all(test,not(target_os="horizon")))]
mod sparse008_tests;
#[cfg(all(test,not(target_os="horizon")))]
mod hotfix008r1_tests;

type VAddr = u32;
pub type CpuContext = touchHLE_DynarmicContext;

#[cfg(all(test, not(target_os = "horizon")))]
mod recovery_dynarmic_tests {
    use super::*;
    use crate::mem::PAGE_SIZE;

    fn setup(code: &[u32]) -> (Mem, Cpu) {
        let mut mem = Mem::new().unwrap();
        mem.set_null_segment_size(PAGE_SIZE);
        for (i, word) in code.iter().enumerate() {
            mem.write(Ptr::<u32, true>::from_bits(0x1000 + i as u32 * 4), *word);
        }
        let mut cpu = Cpu::new(None).unwrap(); // Use callbacks, as on Switch.
        cpu.set_cpsr(Cpu::CPSR_USER_MODE);
        cpu.branch(GuestFunction::from_addr_and_thumb_flag(0x1000, false));
        (mem, cpu)
    }

    #[test]
    fn a32_memory_callbacks_and_rewritten_code_recompile() {
        // MOV r0,#42; STR r0,[r1]; LDR r2,[r1]; SVC #0x123.
        let (mut mem, mut cpu) = setup(&[0xe3a0002a, 0xe5810000, 0xe5912000, 0xef000123]);
        cpu.regs_mut()[1] = 0x3000;
        let mut ticks = 100;
        assert!(matches!(cpu.run_or_step(&mut mem, Some(&mut ticks)), CpuState::Svc(0x123)));
        assert_eq!(cpu.regs()[2], 42);
        assert_eq!(mem.read(Ptr::<u32, false>::from_bits(0x3000)), 42);
        mem.write(Ptr::<u32, true>::from_bits(0x1000), 0xe3a0002b);
        cpu.invalidate_cache_range(0x1000, 4);
        cpu.branch(GuestFunction::from_addr_and_thumb_flag(0x1000, false));
        ticks = 100;
        assert!(matches!(cpu.run_or_step(&mut mem, Some(&mut ticks)), CpuState::Svc(0x123)));
        assert_eq!(cpu.regs()[2], 43);
        assert_eq!(mem.read(Ptr::<u32, false>::from_bits(0x3000)), 43);
    }

    #[test]
    fn thumb_arithmetic_and_svc_execute_through_dynarmic() {
        let (mut mem, mut cpu) = setup(&[]);
        // MOVS r0,#7; ADDS r0,#5; SVC #42.
        for (i, word) in [0x2007u16, 0x3005, 0xdf2a].iter().enumerate() {
            mem.write(Ptr::<u16, true>::from_bits(0x1000 + i as u32 * 2), *word);
        }
        cpu.branch(GuestFunction::from_addr_and_thumb_flag(0x1000, true));
        let mut ticks = 100;
        assert!(matches!(cpu.run_or_step(&mut mem, Some(&mut ticks)), CpuState::Svc(42)));
        assert_eq!(cpu.regs()[0], 12);
    }

    #[test]
    fn null_page_read_is_contained_as_cpu_error() {
        // MOV r1,#0; LDR r0,[r1]; SVC #1.
        let (mut mem, mut cpu) = setup(&[0xe3a01000, 0xe5910000, 0xef000001]);
        let mut ticks = 100;
        assert!(matches!(cpu.run_or_step(&mut mem, Some(&mut ticks)), CpuState::Error(CpuError::MemoryError)));
    }
}

fn touchHLE_cpu_read_impl<T: SafeRead + Default>(
    mem: *mut touchHLE_Mem,
    addr: VAddr,
    error: *mut bool,
) -> T {
    crate::performance::count(2);
    #[cfg(target_os = "horizon")]
    {
        // This target uses panic_abort. A failed page lookup must be reported
        // to Dynarmic directly; catch_unwind cannot recover from a panic here.
        let mem = unsafe { &mut *mem.cast::<Mem>() };
        let bytes = mem.get_bytes_fallible(
            Ptr::from_bits(addr),
            crate::mem::guest_size_of::<T>(),
        );
        unsafe { error.write(bytes.is_none()) };
        return bytes
            .map(|bytes| unsafe { bytes.as_ptr().cast::<T>().read_unaligned() })
            .unwrap_or_default();
    }
    #[cfg(not(target_os = "horizon"))]
    {
    // If a panic occurs (probably due to a null-pointer access), we can't let
    // it keep unwinding as it will hit non-Rust stack frames (dynarmic).
    // Instead we catch the unwind and then tell the C++ code a problem occurred
    // so it can immediately halt CPU execution and then panic itself, now
    // with only Rust stack frames to worry about and with CPU state information
    // available that's useful for debugging.
    //
    // TODO: Disable this in debug mode? This relies on dynarmic's
    // check_halt_on_memory_access option which surely has a significant
    // performance impact.
    //
    // I'm not sure if this actually is unwind-safe, but considering
    // the emulator will crash anyway, maybe this is okay.
    let res = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
        let mem = unsafe { &mut *mem.cast::<Mem>() };
        let ptr: ConstPtr<T> = Ptr::from_bits(addr);
        mem.read(ptr)
    }));
    unsafe {
        error.write(res.is_err());
    }
    res.unwrap_or_default()
    }
}

fn touchHLE_cpu_write_impl<T: SafeWrite>(mem: *mut touchHLE_Mem, addr: VAddr, value: T) -> bool {
    crate::performance::count(3);
    #[cfg(target_os = "horizon")]
    {
        let mem = unsafe { &mut *mem.cast::<Mem>() };
        let Some(bytes) = mem.get_bytes_fallible_mut(
            Ptr::from_bits(addr),
            crate::mem::guest_size_of::<T>(),
        ) else {
            return true;
        };
        unsafe { bytes.as_mut_ptr().cast::<T>().write_unaligned(value) };
        return false;
    }
    #[cfg(not(target_os = "horizon"))]
    {
    // See comments above about catch_unwind
    let res = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
        let mem = unsafe { &mut *mem.cast::<Mem>() };
        let ptr: MutPtr<T> = Ptr::from_bits(addr);
        mem.write(ptr, value)
    }));
    res.is_err()
    }
}

// Export functions for use by C++
#[no_mangle]
extern "C" fn touchHLE_cpu_read_u8(mem: *mut touchHLE_Mem, addr: VAddr, error: *mut bool) -> u8 {
    touchHLE_cpu_read_impl(mem, addr, error)
}
#[no_mangle]
extern "C" fn touchHLE_cpu_read_u16(mem: *mut touchHLE_Mem, addr: VAddr, error: *mut bool) -> u16 {
    touchHLE_cpu_read_impl(mem, addr, error)
}
#[no_mangle]
extern "C" fn touchHLE_cpu_read_u32(mem: *mut touchHLE_Mem, addr: VAddr, error: *mut bool) -> u32 {
    touchHLE_cpu_read_impl(mem, addr, error)
}
#[no_mangle]
extern "C" fn touchHLE_cpu_read_u64(mem: *mut touchHLE_Mem, addr: VAddr, error: *mut bool) -> u64 {
    touchHLE_cpu_read_impl(mem, addr, error)
}
#[no_mangle]
extern "C" fn touchHLE_cpu_write_u8(mem: *mut touchHLE_Mem, addr: VAddr, value: u8) -> bool {
    touchHLE_cpu_write_impl(mem, addr, value)
}
#[no_mangle]
extern "C" fn touchHLE_cpu_write_u16(mem: *mut touchHLE_Mem, addr: VAddr, value: u16) -> bool {
    touchHLE_cpu_write_impl(mem, addr, value)
}
#[no_mangle]
extern "C" fn touchHLE_cpu_write_u32(mem: *mut touchHLE_Mem, addr: VAddr, value: u32) -> bool {
    touchHLE_cpu_write_impl(mem, addr, value)
}
#[no_mangle]
extern "C" fn touchHLE_cpu_write_u64(mem: *mut touchHLE_Mem, addr: VAddr, value: u64) -> bool {
    touchHLE_cpu_write_impl(mem, addr, value)
}

pub struct Cpu {
    dynarmic_wrapper: *mut touchHLE_DynarmicWrapper,
    /// Copy of the direct memory access pointer used to check it has not
    /// changed. If this is null, direct memory access is not in use.
    direct_memory_access_ptr: *const std::ffi::c_void,
    sparse_table_ptr: *mut std::ffi::c_void,
}

impl Drop for Cpu {
    fn drop(&mut self) {
        unsafe { touchHLE_DynarmicWrapper_delete(self.dynarmic_wrapper) }
    }
}

/// Why CPU execution ended.
#[derive(Debug)]
pub enum CpuState {
    /// Execution halted due to using up all remaining ticks (normal execution)
    /// or after the single instruction was executed (step execution).
    Normal,
    /// SVC instruction encountered.
    Svc(u32),
    /// An error was encountered.
    Error(CpuError),
}

/// A reason that can cause CPU execution to be interrupted.
#[derive(Debug, Clone, PartialEq)]
pub enum CpuError {
    /// Memory error during execution (probably a null page access).
    MemoryError,
    /// Undefined instruction (perhaps from a GDB software breakpoint).
    UndefinedInstruction,
    /// Breakpoint (`bkpt` instruction).
    Breakpoint,
}

impl Cpu {
    /// The register number of the stack pointer.
    pub const SP: usize = 13;
    /// The register number of the link register.
    #[allow(unused)]
    pub const LR: usize = 14;
    /// The register number of the program counter.
    pub const PC: usize = 15;

    /// When this bit is set in CPSR, the CPU is in Thumb mode.
    pub const CPSR_THUMB: u32 = 0x00000020;

    /// When this bit is set in CPSR, the CPU is in user mode.
    pub const CPSR_USER_MODE: u32 = 0x00000010;

    /// Construct a new CPU instance. If a mutable reference to a [Mem] instance
    /// is provided, direct memory access is enabled, and the CPU instance
    /// becomes bound to that [Mem] instance (subsequent calls must use the same
    /// one).
    pub fn new(direct_memory_access: Option<&mut Mem>) -> Result<Cpu, String> {
        // Null page count is in pages rather than bytes. Mem ensures it is
        // page aligned.
        let null_page_count: usize = direct_memory_access
            .as_ref()
            .map_or(0, |mem| mem.null_segment_size() / 0x1000)
            .try_into()
            .unwrap();
        // Safety: the direct memory access pointer will be retained directly by
        // the dynarmic wrapper and indirectly by cached JIT code, so we must
        // ensure we only execute the CPU while holding a &mut on the Mem object
        // to which that pointer belongs.
        let direct_memory_access_ptr = direct_memory_access
            .map_or(std::ptr::null_mut(), |mem| unsafe {
                mem.direct_memory_access_ptr()
            });
        let dynarmic_wrapper =
            unsafe { touchHLE_DynarmicWrapper_new(direct_memory_access_ptr, null_page_count) };
        if dynarmic_wrapper.is_null() {
            return Err("Dynarmic A32 JIT initialization failed".to_string());
        }
        Ok(Cpu {
            dynarmic_wrapper,
            direct_memory_access_ptr,
            sparse_table_ptr: std::ptr::null_mut(),
        })
    }

    /// Default Switch boot path matches the hardware-working007 callbacks.
    pub(crate) fn new_switch_008r1(mem:&mut Mem)->Result<Self,String> {
        if !crate::hotfix008r1::SPARSE_JIT { return Self::new(None); }
        #[cfg(target_os="horizon")] { Self::new_sparse(mem) }
        #[cfg(not(target_os="horizon"))] { let _=mem;Err("Experimental Switch table requires Horizon mappings".into()) }
    }

    /// Sparse page table owns only committed addresses, never the whole 4 GiB.
    #[cfg(target_os="horizon")]
    pub fn new_sparse(mem:&mut Mem) -> Result<Self,String> { Self::with_sparse_table(mem.sparse_table()) }
    fn with_sparse_table(table:*mut std::ffi::c_void) -> Result<Self,String> {
        if table.is_null() { return Err("Sparse JIT table is disabled or unavailable".into()); }
        let wrapper=unsafe { touchHLE_DynarmicWrapper_new_sparse(table) };
        if wrapper.is_null() { return Err("Sparse Dynarmic initialization failed".into()); }
        Ok(Self{dynarmic_wrapper:wrapper,direct_memory_access_ptr:std::ptr::null(),sparse_table_ptr:table})
    }
    pub fn regs(&self) -> &[u32; 16] {
        unsafe {
            let ptr = touchHLE_DynarmicWrapper_regs_const(self.dynarmic_wrapper);
            &*(ptr as *const [u32; 16])
        }
    }
    pub fn regs_mut(&mut self) -> &mut [u32; 16] {
        unsafe {
            let ptr = touchHLE_DynarmicWrapper_regs_mut(self.dynarmic_wrapper);
            &mut *(ptr as *mut [u32; 16])
        }
    }

    /// Dump the registers of the current cpu to the log output.
    /// Silently ignores panics.
    pub fn dump_regs(&self) {
        let regs = self.regs();
        Self::echo_regs(regs);
    }

    pub fn echo_regs(regs: &[u32; 16]) {
        // Silently ignore panics so it's safe to use in contexts where we
        // can't panic.
        let _ = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
            for row in 0..4 {
                use std::fmt::Write;
                let mut line = String::new();
                for col in 0..4 {
                    let reg_idx = row * 4 + col;
                    match reg_idx {
                        Self::SP => write!(&mut line, "\t SP: "),
                        Self::LR => write!(&mut line, "\t LR: "),
                        Self::PC => write!(&mut line, "\t PC: "),
                        _ if reg_idx <= 9 => write!(&mut line, "\t R{reg_idx}: "),
                        _ => write!(&mut line, "\tR{reg_idx}: "),
                    }
                    .unwrap();
                    write!(&mut line, "{:#010x}", regs[reg_idx]).unwrap();
                }
                echo!("{}", line);
            }
        }));
    }

    pub fn cpsr(&self) -> u32 {
        unsafe { touchHLE_DynarmicWrapper_cpsr(self.dynarmic_wrapper) }
    }
    pub fn set_cpsr(&mut self, cpsr: u32) {
        unsafe { touchHLE_DynarmicWrapper_set_cpsr(self.dynarmic_wrapper, cpsr) }
    }

    /// Swap the current state of the CPU (registers etc) with the state stored
    /// in the context object.
    pub fn swap_context(&mut self, context: &mut CpuContext) {
        unsafe { touchHLE_DynarmicWrapper_swap_context(self.dynarmic_wrapper, context) }
    }

    /// Get PC with the Thumb bit appropriately set.
    pub fn pc_with_thumb_bit(&self) -> GuestFunction {
        let pc = self.regs()[Self::PC];
        let thumb = (self.cpsr() & Self::CPSR_THUMB) == Self::CPSR_THUMB;
        GuestFunction::from_addr_and_thumb_flag(pc, thumb)
    }

    /// Set PC and the Thumb flag for executing a guest function. Note that this
    /// does not touch LR.
    pub fn branch(&mut self, new_pc: GuestFunction) {
        self.regs_mut()[Self::PC] = new_pc.addr_without_thumb_bit();
        let cpsr_without_thumb = self.cpsr() & (!Self::CPSR_THUMB);
        self.set_cpsr(cpsr_without_thumb | ((new_pc.is_thumb() as u32) * Self::CPSR_THUMB))
    }

    /// Set the PC and Thumb flag (like [Self::branch]), but also set the LR,
    /// and return the original PC and LR.
    pub fn branch_with_link(
        &mut self,
        new_pc: GuestFunction,
        new_lr: GuestFunction,
    ) -> (GuestFunction, GuestFunction) {
        let old_pc = self.pc_with_thumb_bit();
        let old_lr = GuestFunction::from_addr_with_thumb_bit(self.regs()[Self::LR]);
        self.branch(new_pc);
        self.regs_mut()[Self::LR] = new_lr.addr_with_thumb_bit();
        (old_pc, old_lr)
    }

    /// Clear dynarmic's instruction cache for some range of addresses.
    /// This is of interest to the dynamic linker, which will sometimes rewrite
    /// code.
    pub fn invalidate_cache_range(&mut self, base: VAddr, size: GuestUSize) {
        crate::performance::count(1);
        unsafe {
            touchHLE_DynarmicWrapper_invalidate_cache_range(self.dynarmic_wrapper, base, size)
        }
    }

    /// Start CPU execution.
    ///
    /// If `ticks` is [Some], it is used as an abstract time limit. The value
    /// will be reduced proportionately with the amount of ticks expended.
    ///
    /// If `ticks` is [None], the CPU executes only a single instruction. This
    /// is also known as "stepping".
    ///
    /// This will return either because the CPU ran out of time, or because
    /// something else happened which requires attention from the host.
    #[must_use]
    pub fn run_or_step(&mut self, mem: &mut Mem, mut ticks: Option<&mut u64>) -> CpuState {
    let _profile=crate::performance::scope(crate::performance::Bucket::Cpu,"run_or_step");
    crate::performance::count(0);
        #[cfg(target_os="horizon")]
        if !self.sparse_table_ptr.is_null() { assert_eq!(self.sparse_table_ptr,mem.sparse_table()); }
        // See ::new() for why this is done.
        if !self.direct_memory_access_ptr.is_null() {
            assert!(self.direct_memory_access_ptr == unsafe { mem.direct_memory_access_ptr() });
        }

        let start=std::time::Instant::now();let pc=self.regs()[Self::PC];let cpsr=self.cpsr();let requested=ticks.as_deref().copied();
        let enabled=crate::hotfix008r1::PERF008_SAFE && crate::performance::enabled();let before=if enabled{crate::performance::counter_snapshot()}else{[0;8]};
        let hle_before=crate::performance::hle_transitions();
        let mut native_before=[0u64;5];if enabled{unsafe{touchHLE_DynarmicWrapper_diagnostics(native_before.as_mut_ptr());}}
        crate::hang010::cpu(pc,self.regs()[Self::LR],cpsr,true);
        let res = unsafe {
            touchHLE_DynarmicWrapper_run_or_step(
                self.dynarmic_wrapper,
                mem as *mut Mem as *mut touchHLE_Mem,
                ticks.as_deref_mut(),
            )
        };
        crate::hang010::cpu(self.regs()[Self::PC],self.regs()[Self::LR],self.cpsr(),false);
        if enabled && start.elapsed()>=std::time::Duration::from_millis(100){
            let mut native_after=[0u64;5];unsafe{touchHLE_DynarmicWrapper_diagnostics(native_after.as_mut_ptr());}
            crate::performance008::stall(start,pc,self.regs()[Self::PC],cpsr,requested,ticks.as_deref().copied(),res,before,crate::performance::counter_snapshot(),native_before,native_after,hle_before,crate::performance::hle_transitions());
        }
        match res {
            -1 => CpuState::Normal,
            -2 => CpuState::Error(CpuError::MemoryError),
            -3 => CpuState::Error(CpuError::UndefinedInstruction),
            -4 => CpuState::Error(CpuError::Breakpoint),
            _ if res < -4 => panic!("Unexpected CPU execution result"),
            svc => CpuState::Svc(svc as u32),
        }
    }
}
