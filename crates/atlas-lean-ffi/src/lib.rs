//! Raw FFI bindings to Lean4 Computational Cosmos library.
//!
//! This crate provides low-level unsafe bindings to the Lean4-compiled
//! C library. For safe wrappers, use `atlas-primitives`.

#![allow(non_upper_case_globals)]
#![allow(non_camel_case_types)]
#![allow(non_snake_case)]
#![allow(dead_code)]

pub mod raw {
    //! Raw extern "C" declarations for Lean4 exported functions.
    //!
    //! All functions take a `*mut lean_object` parameter (representing Unit).
    //! To call these functions, pass `std::ptr::null_mut()` as the argument.

    /// Opaque Lean object type
    #[repr(C)]
    pub struct lean_object {
        _private: [u8; 0],
    }

    extern "C" {
        // Axioms (Foundation)
        pub fn lean_triality(unit: *mut lean_object) -> u64;
        pub fn lean_octonionDim(unit: *mut lean_object) -> u64;

        // Level 1 constants
        pub fn lean_centralCharge(unit: *mut lean_object) -> u64;

        // Level 2 constants
        pub fn lean_pages(unit: *mut lean_object) -> u64;
        pub fn lean_bytes(unit: *mut lean_object) -> u64;
        pub fn lean_resonance(unit: *mut lean_object) -> u64;

        // Level 3 constants
        pub fn lean_conservationPeriod(unit: *mut lean_object) -> u64;
        pub fn lean_boundaryAutOrder(unit: *mut lean_object) -> u64;
        pub fn lean_boundarySize(unit: *mut lean_object) -> u64;

        // Level 4 constants
        pub fn lean_orbitCount(unit: *mut lean_object) -> u64;

        // Atlas operations
        pub fn lean_computeOrbit(unit: *mut lean_object) -> u64;

        // Boundary operations (IO-based, require world token)
        pub fn lean_boundaryGet(page: u64, byte: u64, world: *mut lean_object) -> *mut lean_object;
        pub fn lean_boundarySet(
            page: u64,
            byte: u64,
            value: u64,
            world: *mut lean_object,
        ) -> *mut lean_object;
    }
}

pub mod io {
    //! IO helpers for Lean4 IO monad operations
    use super::raw::*;
    use std::ptr;

    // Lean runtime functions for IO result extraction
    extern "C" {
        fn lean_io_result_is_ok(res: *mut lean_object) -> u8;
        fn lean_io_result_get_value(res: *mut lean_object) -> *mut lean_object;
        fn lean_unbox_uint64(obj: *mut lean_object) -> u64;
        fn lean_dec(obj: *mut lean_object);
    }

    /// Call lean_boundaryGet and extract the UInt64 result
    ///
    /// # Safety
    ///
    /// This function is unsafe because it:
    /// - Calls Lean4 FFI functions which are inherently unsafe
    /// - Dereferences raw pointers returned by Lean runtime
    /// - Assumes the Lean runtime is properly initialized
    /// - Relies on correct memory management of lean_object pointers
    ///
    /// Caller must ensure:
    /// - Page value is in range [0, 47]
    /// - Byte value is in range [0, 255]
    /// - Lean4 runtime has been initialized before calling
    pub unsafe fn boundary_get(page: u64, byte: u64) -> u64 {
        let world = ptr::null_mut();
        let io_result = lean_boundaryGet(page, byte, world);

        if lean_io_result_is_ok(io_result) != 0 {
            let value_obj = lean_io_result_get_value(io_result);
            let value = lean_unbox_uint64(value_obj);
            lean_dec(io_result);
            value
        } else {
            lean_dec(io_result);
            0
        }
    }

    /// Call lean_boundarySet
    ///
    /// # Safety
    ///
    /// This function is unsafe because it:
    /// - Calls Lean4 FFI functions which are inherently unsafe
    /// - Modifies global Lean4 state through FFI
    /// - Assumes the Lean runtime is properly initialized
    /// - Relies on correct memory management of lean_object pointers
    ///
    /// Caller must ensure:
    /// - Page value is in range [0, 47]
    /// - Byte value is in range [0, 255]
    /// - Value is in range [0, 95] (will be taken modulo 96 by Lean4)
    /// - Lean4 runtime has been initialized before calling
    pub unsafe fn boundary_set(page: u64, byte: u64, value: u64) {
        let world = ptr::null_mut();
        let io_result = lean_boundarySet(page, byte, value, world);
        lean_dec(io_result);
    }
}

#[cfg(test)]
mod tests {
    use super::raw::*;

    #[test]
    fn test_axioms() {
        unsafe {
            let t = lean_triality(std::ptr::null_mut());
            let o = lean_octonionDim(std::ptr::null_mut());
            assert_eq!(t, 3);
            assert_eq!(o, 8);
        }
    }

    #[test]
    fn test_derived_constants() {
        unsafe {
            let cc = lean_centralCharge(std::ptr::null_mut());
            assert_eq!(cc, 24);

            let pages = lean_pages(std::ptr::null_mut());
            assert_eq!(pages, 48);

            let bytes = lean_bytes(std::ptr::null_mut());
            assert_eq!(bytes, 256);

            let boundary = lean_boundarySize(std::ptr::null_mut());
            assert_eq!(boundary, 12288);

            let orbits = lean_orbitCount(std::ptr::null_mut());
            assert_eq!(orbits, 513);
        }
    }
}
