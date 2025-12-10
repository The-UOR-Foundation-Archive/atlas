//! Derived Constants from Lean4
//!
//! ALL constants in this module are computed by Lean4 from the two axioms.
//! They are organized by derivation level:
//!
//! - **Level 1**: Direct arithmetic (triality × octonionDim)
//! - **Level 2**: Spatial structure (pages, bytes, resonance)
//! - **Level 3**: Boundary properties (size, automorphisms, period)
//! - **Level 4**: Atlas structure (orbits, Griess dimension)
//!
//! ## Philosophy
//!
//! "Nothing is arbitrary—everything is necessary."
//!
//! ## Source
//!
//! - `lean/ComputationalCosmos/DerivedConstants/Level{0..4}.lean`

use atlas_lean_ffi::raw;

// ============================================================================
// LEVEL 1: Central Charge
// ============================================================================

/// Central charge = triality × octonion_dim = 3 × 8 = 24
#[inline]
#[must_use]
pub fn central_charge() -> u64 {
    unsafe { raw::lean_centralCharge(std::ptr::null_mut()) }
}

/// Compile-time constant: Central charge = 24
pub const CENTRAL_CHARGE: u64 = 24;

// ============================================================================
// LEVEL 2: Spatial Structure
// ============================================================================

/// Pages = 2 × central_charge = 2 × 24 = 48
#[inline]
#[must_use]
pub fn pages() -> u64 {
    unsafe { raw::lean_pages(std::ptr::null_mut()) }
}

/// Bytes = 2^octonion_dim = 2^8 = 256
#[inline]
#[must_use]
pub fn bytes() -> u64 {
    unsafe { raw::lean_bytes(std::ptr::null_mut()) }
}

/// Resonance states = 96
#[inline]
#[must_use]
pub fn resonance() -> u64 {
    unsafe { raw::lean_resonance(std::ptr::null_mut()) }
}

/// Compile-time constant: Pages = 48
pub const PAGES: u64 = 48;
/// Compile-time constant: Bytes per page = 256
pub const BYTES: u64 = 256;
/// Compile-time constant: Resonance states = 96
pub const RESONANCE: u64 = 96;

// ============================================================================
// LEVEL 3: Boundary Properties
// ============================================================================

/// Conservation period = LCM(pages, bytes) = 768
#[inline]
#[must_use]
pub fn conservation_period() -> u64 {
    unsafe { raw::lean_conservationPeriod(std::ptr::null_mut()) }
}

/// Boundary automorphism order = 2048
#[inline]
#[must_use]
pub fn boundary_aut_order() -> u64 {
    unsafe { raw::lean_boundaryAutOrder(std::ptr::null_mut()) }
}

/// Boundary size = pages × bytes = 48 × 256 = 12,288
#[inline]
#[must_use]
pub fn boundary_size() -> u64 {
    unsafe { raw::lean_boundarySize(std::ptr::null_mut()) }
}

/// Compile-time constant: Conservation period = LCM(48, 256) = 768
pub const CONSERVATION_PERIOD: u64 = 768;
/// Compile-time constant: Boundary automorphism order = 2¹¹ = 2048
pub const BOUNDARY_AUT_ORDER: u64 = 2048;
/// Compile-time constant: Boundary size = 48 × 256 = 12,288 cells
pub const BOUNDARY_SIZE: usize = 12_288;

// ============================================================================
// LEVEL 4: Atlas Structure
// ============================================================================

/// Orbit count = 513 (derived via Burnside's lemma)
#[inline]
#[must_use]
pub fn orbit_count() -> u64 {
    unsafe { raw::lean_orbitCount(std::ptr::null_mut()) }
}

/// Compile-time constants
pub const ORBIT_COUNT: usize = 513;

/// Griess algebra dimension = 196,884
/// (From holographic identity: 16 × 12,288 + 276)
pub const GRIESS_DIM: usize = 196_884;

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_level1_derivation() {
        assert_eq!(central_charge(), 24);
        assert_eq!(central_charge(), crate::axioms::triality() * crate::axioms::octonion_dim());
    }

    #[test]
    fn test_level2_derivation() {
        assert_eq!(pages(), 48);
        assert_eq!(pages(), 2 * central_charge());

        assert_eq!(bytes(), 256);
        assert_eq!(bytes(), 2_u64.pow(crate::axioms::octonion_dim() as u32));
    }

    #[test]
    fn test_level3_derivation() {
        assert_eq!(boundary_size(), 12_288);
        assert_eq!(boundary_size(), pages() * bytes());
    }

    #[test]
    fn test_level4_values() {
        assert_eq!(orbit_count(), 513);
    }
}
