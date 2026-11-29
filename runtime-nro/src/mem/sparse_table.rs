/* MPL 2.0: https://mozilla.org/MPL/2.0/ */
//! Stable, single-emulator-thread publication of committed 4 KiB pages.
use touchHLE_dynarmic_wrapper::*;
pub(crate) struct SparseTable(pub(crate) *mut std::ffi::c_void);
impl SparseTable {
    pub(crate) fn new() -> Result<Self, String> {
        let ptr = unsafe { touchHLE_sparse_table_new() };
        if ptr.is_null() { Err("Cannot allocate sparse JIT page table".into()) } else { Ok(Self(ptr)) }
    }
    /// Caller owns the mapping; no CPU may run concurrently with publication.
    pub(crate) unsafe fn publish(&self, page:u32, ptr:*mut std::ffi::c_void) {
        assert_eq!(ptr as usize & 4095, 0);
        unsafe { touchHLE_sparse_table_set(self.0, page, ptr); }
    }
    pub(crate) fn remove(&self, page:u32) { unsafe { touchHLE_sparse_table_set(self.0,page,std::ptr::null_mut()); } }
    pub(crate) fn clear(&self) { unsafe { touchHLE_sparse_table_clear(self.0); } }
}
impl Drop for SparseTable { fn drop(&mut self) { unsafe { touchHLE_sparse_table_delete(self.0); } } }
