//! Lean object lifecycle management
//!
//! Lean4 uses reference counting for memory management. This module provides
//! safe Rust wrappers that handle inc_ref/dec_ref automatically.

use std::ptr::NonNull;

/// Safe wrapper around `lean_object*`
///
/// Automatically manages reference counting via `Clone` and `Drop`.
pub struct LeanObject {
    ptr: NonNull<crate::raw::lean_object>,
}

impl LeanObject {
    /// Create from raw pointer (takes ownership)
    ///
    /// # Safety
    ///
    /// - The pointer must be valid
    /// - The pointer must have been returned by Lean with ownership transfer
    pub unsafe fn from_raw(ptr: *mut crate::raw::lean_object) -> crate::Result<Self> {
        NonNull::new(ptr)
            .map(|ptr| LeanObject { ptr })
            .ok_or(crate::Error::NullPointer)
    }

    /// Get raw pointer (does not transfer ownership)
    #[must_use]
    pub fn as_ptr(&self) -> *mut crate::raw::lean_object {
        self.ptr.as_ptr()
    }

    /// Get raw pointer and consume self (transfers ownership)
    #[must_use]
    pub fn into_raw(self) -> *mut crate::raw::lean_object {
        let ptr = self.ptr.as_ptr();
        std::mem::forget(self); // Don't drop, transferring ownership
        ptr
    }
}

impl Clone for LeanObject {
    fn clone(&self) -> Self {
        unsafe {
            crate::raw::lean_inc_ref(self.as_ptr());
        }
        LeanObject { ptr: self.ptr }
    }
}

impl Drop for LeanObject {
    fn drop(&mut self) {
        unsafe {
            crate::raw::lean_dec_ref(self.as_ptr());
        }
    }
}

unsafe impl Send for LeanObject {}
unsafe impl Sync for LeanObject {}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_lean_object_lifecycle() {
        // This is a smoke test - actual behavior depends on Lean runtime
        // We can't easily test ref counting without Lean objects
    }
}
