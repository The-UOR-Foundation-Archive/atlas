//! Raw FFI bindings to Lean4
//!
//! This module contains auto-generated bindings from bindgen plus manual
//! declarations for exported Lean functions.

#![allow(non_upper_case_globals)]
#![allow(non_camel_case_types)]
#![allow(non_snake_case)]
#![allow(dead_code)]

// Include auto-generated bindings from bindgen
include!(concat!(env!("OUT_DIR"), "/bindings.rs"));

// Manual extern "C" declarations for Lean4 exported functions
// These correspond to @[export] annotations in Lean4 code

extern "C" {
    // ========================================
    // AXIOMS (Foundation/Axioms.lean)
    // ========================================

    /// The first axiom: Triality = 3
    /// (S₃ outer automorphism of Spin(8))
    pub fn lean_triality() -> u64;

    /// The second axiom: Octonion Dimension = 8
    /// (Non-associative division algebra)
    pub fn lean_octonionDim() -> u64;

    // ========================================
    // LEVEL 1 CONSTANTS (DerivedConstants/Level1.lean)
    // ========================================

    /// Central charge = 3 × 8 = 24
    pub fn lean_centralCharge() -> u64;

    // ========================================
    // LEVEL 2 CONSTANTS (DerivedConstants/Level2.lean)
    // ========================================

    /// Pages = 2 × 24 = 48
    pub fn lean_pages() -> u64;

    /// Bytes = 2^8 = 256
    pub fn lean_bytes() -> u64;

    /// Resonance states = 96
    pub fn lean_resonance() -> u64;

    // ========================================
    // LEVEL 3 CONSTANTS (DerivedConstants/Level3.lean)
    // ========================================

    /// Conservation period = 768
    pub fn lean_conservationPeriod() -> u64;

    /// Boundary automorphism order = 2048
    pub fn lean_boundaryAutOrder() -> u64;

    /// Boundary size = 48 × 256 = 12,288
    pub fn lean_boundarySize() -> u64;

    // ========================================
    // LEVEL 4 CONSTANTS (DerivedConstants/Level4.lean)
    // ========================================

    /// Orbit count = 513 (from Burnside's lemma)
    pub fn lean_orbitCount() -> u64;

    // ========================================
    // BOUNDARY OPERATIONS (Tier1/Boundary.lean)
    // ========================================

    /// Get resonance value at (page, byte)
    pub fn lean_boundaryGet(page: u64, byte: u64) -> u64;

    /// Set resonance value at (page, byte)
    pub fn lean_boundarySet(page: u64, byte: u64, value: u64);

    // ========================================
    // ATLAS OPERATIONS (Tier2/Morphism.lean)
    // ========================================

    /// Compute orbit from program state
    pub fn lean_computeOrbit(state_ptr: u64) -> u64;
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_ffi_linkage() {
        // This test verifies that we can call Lean functions
        // It will fail if the library isn't linked properly
        unsafe {
            let triality = lean_triality();
            assert_eq!(triality, 3, "Triality should be 3");

            let octonion_dim = lean_octonionDim();
            assert_eq!(octonion_dim, 8, "Octonion dimension should be 8");
        }
    }

    #[test]
    fn test_derived_constants() {
        unsafe {
            let central_charge = lean_centralCharge();
            assert_eq!(
                central_charge, 24,
                "Central charge should be 24 = 3 × 8"
            );

            let pages = lean_pages();
            assert_eq!(pages, 48, "Pages should be 48");

            let bytes = lean_bytes();
            assert_eq!(bytes, 256, "Bytes should be 256");

            let boundary_size = lean_boundarySize();
            assert_eq!(
                boundary_size, 12_288,
                "Boundary size should be 12,288 = 48 × 256"
            );
        }
    }
}
