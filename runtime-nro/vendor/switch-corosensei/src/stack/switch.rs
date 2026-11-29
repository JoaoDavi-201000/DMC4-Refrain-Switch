//! Horizon stack allocation with a protected guard page.

extern crate std;

use core::alloc::Layout;
use std::format;
use std::io::{Error, Result};

use super::{Stack, StackPointer, MIN_STACK_SIZE};

const PAGE_SIZE: usize = 4096;

unsafe extern "C" {
    fn svcSetMemoryPermission(address: *mut core::ffi::c_void, size: u64, permission: u32) -> u32;
}

pub struct DefaultStack {
    allocation: *mut u8,
    layout: Layout,
    base: StackPointer,
}

impl DefaultStack {
    pub fn new(size: usize) -> Result<Self> {
        let size = size.max(MIN_STACK_SIZE);
        let total = size
            .checked_add(PAGE_SIZE)
            .and_then(|value| value.checked_add(PAGE_SIZE - 1))
            .map(|value| value & !(PAGE_SIZE - 1))
            .ok_or_else(|| Error::other("coroutine stack size overflow"))?;
        let layout = Layout::from_size_align(total, PAGE_SIZE)
            .map_err(|_| Error::other("invalid coroutine stack layout"))?;
        let allocation = unsafe { std::alloc::alloc_zeroed(layout) };
        if allocation.is_null() {
            return Err(Error::other("Switch coroutine stack allocation failed"));
        }
        let result = unsafe { svcSetMemoryPermission(allocation.cast(), PAGE_SIZE as u64, 0) };
        if result != 0 {
            unsafe { std::alloc::dealloc(allocation, layout) };
            return Err(Error::other(format!(
                "Switch coroutine guard page failed: {result:#x}"
            )));
        }
        Ok(Self {
            allocation,
            layout,
            base: StackPointer::new(allocation as usize + total).unwrap(),
        })
    }
}

impl Default for DefaultStack {
    fn default() -> Self {
        Self::new(1024 * 1024).expect("failed to allocate Switch coroutine stack")
    }
}

impl Drop for DefaultStack {
    fn drop(&mut self) {
        let result = unsafe { svcSetMemoryPermission(self.allocation.cast(), PAGE_SIZE as u64, 3) };
        debug_assert_eq!(result, 0);
        if result == 0 {
            unsafe { std::alloc::dealloc(self.allocation, self.layout) };
        }
    }
}

unsafe impl Send for DefaultStack {}
unsafe impl Sync for DefaultStack {}

unsafe impl Stack for DefaultStack {
    fn base(&self) -> StackPointer {
        self.base
    }

    fn limit(&self) -> StackPointer {
        StackPointer::new(self.allocation as usize).unwrap()
    }
}
