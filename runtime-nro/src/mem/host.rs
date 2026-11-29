/*
 * This Source Code Form is subject to the terms of the Mozilla Public
 * License, v. 2.0. If a copy of the MPL was not distributed with this
 * file, You can obtain one at https://mozilla.org/MPL/2.0/.
 */
//! Cross-platform memory management wrappers using the host's system calls.

#[cfg(target_os = "horizon")]
pub(super) struct HostMemory {
    pub(super) table: Option<super::sparse_table::SparseTable>,
    base: *mut u8,
    reservation: *mut core::ffi::c_void,
    backing: std::cell::RefCell<Box<[usize]>>,
    poisoned: std::cell::Cell<bool>,
    // One bit per 4 KiB guest page. The 4 GiB address space costs 128 KiB here.
    mapped: std::cell::RefCell<Box<[u64]>>,
}

#[cfg(target_os = "horizon")]
impl HostMemory {
    const SIZE: usize = 1usize << 32;
    const PAGE_SIZE: usize = 4096;
    const PAGE_COUNT: usize = Self::SIZE / Self::PAGE_SIZE;

    pub(super) fn new() -> std::io::Result<Self> {
        unsafe extern "C" {
            fn touchHLE_switch_guest_backend() -> u32;
            fn touchHLE_switch_reserve_guest(base: *mut *mut core::ffi::c_void,
                reservation: *mut *mut core::ffi::c_void) -> u32;
        }
        let table = if crate::hotfix008r1::SPARSE_JIT {
            Some(super::sparse_table::SparseTable::new().map_err(std::io::Error::other)?)
        } else { None }; // Conservative callback CPU does not allocate a direct table.
        let backend = unsafe { touchHLE_switch_guest_backend() };
        if backend != 1 && backend != 2 {
            return Err(std::io::Error::other("Guest memory backend was not selected by environment preflight"));
        }
        crate::log::write_line(&format!("R20_BACKEND_SELECTED: {backend}"));
        let mut base = std::ptr::null_mut();
        let mut reservation = std::ptr::null_mut();
        let rc = unsafe { touchHLE_switch_reserve_guest(&mut base, &mut reservation) };
        if rc != 0 || base.is_null() || reservation.is_null() {
            return Err(std::io::Error::other(format!(
                "Guest window/page preflight failed (result {rc:#x}); inspect R02_BACKEND and R20-R22 diagnostics.")));
        }
        Ok(Self {
            table,
            base: base.cast(),
            reservation,
            poisoned: std::cell::Cell::new(false),
            backing: std::cell::RefCell::new(vec![0usize; Self::PAGE_COUNT].into_boxed_slice()),
            mapped: std::cell::RefCell::new(vec![0u64; Self::PAGE_COUNT / 64].into_boxed_slice()),
        })
    }

    pub(super) fn base(&self) -> *mut core::ffi::c_void {
        self.base.cast()
    }

    pub(super) fn ensure_range(&self, offset: usize, size: usize) -> std::io::Result<()> {
        if self.poisoned.get() {
            return Err(std::io::Error::other("Guest mapping rollback failed; backend stopped"));
        }
        unsafe extern "C" {
            fn touchHLE_switch_commit_guest(address: *mut core::ffi::c_void, backing: *mut *mut core::ffi::c_void) -> u32;
        }
        let end = offset
            .checked_add(size)
            .filter(|&end| end <= Self::SIZE)
            .ok_or_else(|| std::io::Error::other("Guest memory range exceeds 32 bits"))?;
        if size == 0 {
            return Ok(());
        }
        crate::performance::count(4);
        let start_page = offset / Self::PAGE_SIZE;
        let end_page = (end - 1) / Self::PAGE_SIZE;
        if start_page!=end_page{crate::performance::count(5);}
        if start_page == end_page {
            let mapped = self.mapped.borrow();
            if mapped[start_page/64] & (1u64 << (start_page%64)) != 0 { return Ok(()); }
        }
        let mut mapped = self.mapped.borrow_mut();
        let mut backing = self.backing.borrow_mut();
        for page in start_page..=end_page {
            let (word, bit) = (page / 64, page % 64);
            if mapped[word] & (1u64 << bit) != 0 {
                continue;
            }
            let address = unsafe { self.base.add(page * Self::PAGE_SIZE) };
            let mut source = std::ptr::null_mut();
            let result = {let _profile=crate::performance::scope(crate::performance::Bucket::Memory,"commit_guest_page");crate::performance::count(6);unsafe { touchHLE_switch_commit_guest(address.cast(), &mut source) }};
            backing[page] = source as usize;
            if result != 0 && !source.is_null() {
                // Failed rollback retains a live alias; Drop must not release
                // its reservation or free the still-protected malloc page.
                mapped[word] |= 1u64 << bit;
                self.poisoned.set(true);
                if let Some(table)=&self.table { table.clear(); }
            }
            if result != 0 {
                return Err(std::io::Error::other(format!(
                    "Guest page commit failed for page {page:#x}: {result:#x}"
                )));
            }
            unsafe { std::ptr::write_bytes(address, 0, Self::PAGE_SIZE) };
            mapped[word] |= 1u64 << bit;
            // Publish only after successful RW mapping and complete zero-fill.
            if let Some(table)=&self.table { unsafe { table.publish(page as u32, address.cast()); } }
        }
        Ok(())
    }

    pub(super) fn release_pages(&self, offset: usize, size: usize) -> std::io::Result<()> {
        unsafe extern "C" {
            fn touchHLE_switch_decommit_guest(address: *mut core::ffi::c_void, backing: *mut *mut core::ffi::c_void) -> u32;
        }
        if offset % Self::PAGE_SIZE != 0 || size % Self::PAGE_SIZE != 0 {
            return Err(std::io::Error::other("Guest decommit range is not page aligned"));
        }
        let end = offset
            .checked_add(size)
            .filter(|&end| end <= Self::SIZE)
            .ok_or_else(|| std::io::Error::other("Guest decommit range exceeds 32 bits"))?;
        let mut mapped = self.mapped.borrow_mut();
        let mut backing = self.backing.borrow_mut();
        for page in offset / Self::PAGE_SIZE..end / Self::PAGE_SIZE {
            let (word, bit) = (page / 64, page % 64);
            if mapped[word] & (1u64 << bit) == 0 {
                continue;
            }
            let address = unsafe { self.base.add(page * Self::PAGE_SIZE) };
            let mut source = backing[page] as *mut core::ffi::c_void;
            // Clear before unmapping. On failure leave callbacks in charge;
            // no stale direct host address survives a partial decommit.
            if let Some(table)=&self.table { table.remove(page as u32); }
            let result = unsafe { touchHLE_switch_decommit_guest(address.cast(), &mut source) };
            backing[page] = source as usize;
            if result != 0 {
                self.poisoned.set(true);
                if let Some(table)=&self.table { table.clear(); }
                return Err(std::io::Error::other(format!(
                    "Guest page decommit failed for page {page:#x}: {result:#x}"
                )));
            }
            mapped[word] &= !(1u64 << bit);
        }
        Ok(())
    }

    pub(super) fn mapped_page_count(&self) -> usize {
        self.mapped
            .borrow()
            .iter()
            .map(|word| word.count_ones() as usize)
            .sum()
    }

    pub(super) fn note_heap_free(&self,external:bool,size:u32,pages:&[(u32,bool)]) {
        unsafe extern "C" {fn touchHLE_switch_guest_heap_free(external:u32,size:u32,fragmented:u64,unused:u64);}
        let mapped=self.mapped.borrow();let(mut fragmented,mut unused)=(0,0);
        for &(page,live) in pages{let p=page as usize;if mapped[p/64]&(1u64<<(p%64))!=0{if live{fragmented+=1}else{unused+=1}}}
        unsafe{touchHLE_switch_guest_heap_free(u32::from(external),size,fragmented,unused);}
    }
}

#[cfg(target_os = "horizon")]
impl Drop for HostMemory {
    fn drop(&mut self) {
        unsafe extern "C" {
            fn virtmemLock();
            fn virtmemUnlock();
            fn virtmemRemoveReservation(reservation: *mut core::ffi::c_void);
        }
        if let Err(error) = self.release_pages(0, Self::SIZE) {
            // Do not release a reservation that still contains live mappings.
            crate::log::write_line(&format!("R_ERROR_GUEST_CLEANUP: {error}; reservation retained until process exit"));
            return;
        }
        unsafe {
            virtmemLock();
            virtmemRemoveReservation(self.reservation);
            virtmemUnlock();
        }
    }
}

/// Cross-platform memory allocation using the host's system calls.
/// Returns an address aligned to the guest's 4KB page boundaries.
///
/// - The function returns a raw pointer to allocated memory.
///   The caller is responsible for managing that memory.
/// - The returned pointer must be freed using the corresponding
///   [`free_memory`] call.
#[cfg(windows)]
pub(super) unsafe fn allocate_memory(size: usize) -> std::io::Result<*mut core::ffi::c_void> {
    use windows_sys::Win32::System::Memory::{
        VirtualAlloc, MEM_COMMIT, MEM_RESERVE, PAGE_READWRITE,
    };

    let ptr = unsafe {
        VirtualAlloc(
            std::ptr::null(),
            size,
            MEM_RESERVE | MEM_COMMIT,
            PAGE_READWRITE,
        )
    };

    if ptr.is_null() {
        return Err(std::io::Error::last_os_error());
    }
    Ok(ptr)
}

#[cfg(all(unix, not(target_os = "horizon")))]
pub(super) unsafe fn allocate_memory(size: usize) -> std::io::Result<*mut core::ffi::c_void> {
    use libc::{mmap, sysconf, MAP_ANONYMOUS, MAP_PRIVATE, PROT_READ, PROT_WRITE};

    const PAGE_SIZE: usize = crate::mem::PAGE_SIZE as usize;
    let host_page_size = unsafe { sysconf(libc::_SC_PAGESIZE) as usize };

    assert!(
        host_page_size >= PAGE_SIZE,
        "Hosts with smaller than 4KiB pages are not supported."
    );

    // The host stress tests need a 4 GiB address reservation even in small
    // WSL instances. They touch only a few MiB; avoid charging all 4 GiB to
    // the test process's commit limit. Production host allocation is unchanged.
    let flags = MAP_PRIVATE | MAP_ANONYMOUS;
    #[cfg(all(test, target_os = "linux"))]
    let flags = flags | libc::MAP_NORESERVE;

    let ptr = unsafe {
        mmap(
            std::ptr::null_mut(),
            size,
            PROT_READ | PROT_WRITE,
            flags,
            -1,
            0,
        )
    };

    if ptr == libc::MAP_FAILED {
        return Err(std::io::Error::last_os_error());
    }
    Ok(ptr)
}

/// Cross-platform memory free using the host's system calls.
///
/// # Safety
/// - The address and size should match parameters and result of the
///   [`allocate_memory`] call.
#[cfg(windows)]
pub(super) unsafe fn free_memory(
    address: *mut core::ffi::c_void,
    _size: usize,
) -> std::io::Result<()> {
    use windows_sys::Win32::System::Memory::{VirtualFree, MEM_RELEASE};

    let res = unsafe { VirtualFree(address, 0, MEM_RELEASE) };

    if res == 0 {
        return Err(std::io::Error::last_os_error());
    }

    Ok(())
}

#[cfg(all(unix, not(target_os = "horizon")))]
pub(super) unsafe fn free_memory(
    address: *mut core::ffi::c_void,
    size: usize,
) -> std::io::Result<()> {
    use libc::munmap;

    let res = unsafe { munmap(address, size) };

    if res == -1 {
        return Err(std::io::Error::last_os_error());
    }

    Ok(())
}
