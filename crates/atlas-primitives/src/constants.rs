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

#[cfg(feature = "lean-ffi")]
use atlas_lean_ffi::{io, raw};

// ============================================================================
// LEVEL 1: Central Charge
// ============================================================================

/// Compile-time constant: Central charge = 24
pub const CENTRAL_CHARGE: u64 = 24;

/// Central charge = triality × octonion_dim = 3 × 8 = 24
#[cfg(feature = "lean-ffi")]
#[inline]
#[must_use]
pub fn central_charge() -> u64 {
    unsafe { raw::lean_centralCharge(io::lean_unit()) }
}

/// Central charge = triality × octonion_dim = 3 × 8 = 24
#[cfg(not(feature = "lean-ffi"))]
#[inline]
#[must_use]
pub const fn central_charge() -> u64 {
    CENTRAL_CHARGE
}

// ============================================================================
// LEVEL 2: Spatial Structure
// ============================================================================

/// Compile-time constant: Pages = 48
pub const PAGES: u64 = 48;
/// Compile-time constant: Bytes per page = 256
pub const BYTES: u64 = 256;
/// Compile-time constant: Resonance states = 96
pub const RESONANCE: u64 = 96;

/// Pages = 2 × central_charge = 2 × 24 = 48
#[cfg(feature = "lean-ffi")]
#[inline]
#[must_use]
pub fn pages() -> u64 {
    unsafe { raw::lean_pages(io::lean_unit()) }
}

/// Pages = 2 × central_charge = 2 × 24 = 48
#[cfg(not(feature = "lean-ffi"))]
#[inline]
#[must_use]
pub const fn pages() -> u64 {
    PAGES
}

/// Bytes = 2^octonion_dim = 2^8 = 256
#[cfg(feature = "lean-ffi")]
#[inline]
#[must_use]
pub fn bytes() -> u64 {
    unsafe { raw::lean_bytes(io::lean_unit()) }
}

/// Bytes = 2^octonion_dim = 2^8 = 256
#[cfg(not(feature = "lean-ffi"))]
#[inline]
#[must_use]
pub const fn bytes() -> u64 {
    BYTES
}

/// Resonance states = 96
#[cfg(feature = "lean-ffi")]
#[inline]
#[must_use]
pub fn resonance() -> u64 {
    unsafe { raw::lean_resonance(io::lean_unit()) }
}

/// Resonance states = 96
#[cfg(not(feature = "lean-ffi"))]
#[inline]
#[must_use]
pub const fn resonance() -> u64 {
    RESONANCE
}

// ============================================================================
// LEVEL 3: Boundary Properties
// ============================================================================

/// Compile-time constant: Conservation period = LCM(48, 256) = 768
pub const CONSERVATION_PERIOD: u64 = 768;
/// Compile-time constant: Boundary automorphism order = 2¹¹ = 2048
pub const BOUNDARY_AUT_ORDER: u64 = 2048;
/// Compile-time constant: Boundary size = 48 × 256 = 12,288 cells
pub const BOUNDARY_SIZE: usize = 12_288;

/// Conservation period = LCM(pages, bytes) = 768
#[cfg(feature = "lean-ffi")]
#[inline]
#[must_use]
pub fn conservation_period() -> u64 {
    unsafe { raw::lean_conservationPeriod(io::lean_unit()) }
}

/// Conservation period = LCM(pages, bytes) = 768
#[cfg(not(feature = "lean-ffi"))]
#[inline]
#[must_use]
pub const fn conservation_period() -> u64 {
    CONSERVATION_PERIOD
}

/// Boundary automorphism order = 2048
#[cfg(feature = "lean-ffi")]
#[inline]
#[must_use]
pub fn boundary_aut_order() -> u64 {
    unsafe { raw::lean_boundaryAutOrder(io::lean_unit()) }
}

/// Boundary automorphism order = 2048
#[cfg(not(feature = "lean-ffi"))]
#[inline]
#[must_use]
pub const fn boundary_aut_order() -> u64 {
    BOUNDARY_AUT_ORDER
}

/// Boundary size = pages × bytes = 48 × 256 = 12,288
#[cfg(feature = "lean-ffi")]
#[inline]
#[must_use]
pub fn boundary_size() -> u64 {
    unsafe { raw::lean_boundarySize(io::lean_unit()) }
}

/// Boundary size = pages × bytes = 48 × 256 = 12,288
#[cfg(not(feature = "lean-ffi"))]
#[inline]
#[must_use]
pub const fn boundary_size() -> u64 {
    BOUNDARY_SIZE as u64
}

// ============================================================================
// LEVEL 4: Atlas Structure
// ============================================================================

/// Compile-time constants
pub const ORBIT_COUNT: usize = 513;

/// Griess algebra dimension = 196,884
/// (From holographic identity: 16 × 12,288 + 276)
pub const GRIESS_DIM: usize = 196_884;

/// Orbit count = 513 (derived via Burnside's lemma)
#[cfg(feature = "lean-ffi")]
#[inline]
#[must_use]
pub fn orbit_count() -> u64 {
    unsafe { raw::lean_orbitCount(io::lean_unit()) }
}

/// Orbit count = 513 (derived via Burnside's lemma)
#[cfg(not(feature = "lean-ffi"))]
#[inline]
#[must_use]
pub const fn orbit_count() -> u64 {
    ORBIT_COUNT as u64
}

#[cfg(test)]
mod tests {
    use super::*;

    #[cfg(feature = "lean-ffi")]
    use std::sync::Once;

    #[cfg(feature = "lean-ffi")]
    static INIT: Once = Once::new();

    /// Ensure Lean runtime is initialized before tests
    #[cfg(feature = "lean-ffi")]
    fn ensure_lean_initialized() {
        INIT.call_once(|| {
            atlas_lean_ffi::init::initialize();
        });
    }

    #[test]
    fn test_level1_derivation() {
        #[cfg(feature = "lean-ffi")]
        ensure_lean_initialized();
        assert_eq!(central_charge(), 24);
        assert_eq!(
            central_charge(),
            crate::axioms::triality() * crate::axioms::octonion_dim()
        );
    }

    #[test]
    fn test_level2_derivation() {
        #[cfg(feature = "lean-ffi")]
        ensure_lean_initialized();
        assert_eq!(pages(), 48);
        assert_eq!(pages(), 2 * central_charge());

        assert_eq!(bytes(), 256);
        assert_eq!(bytes(), 2_u64.pow(crate::axioms::octonion_dim() as u32));
    }

    #[test]
    fn test_level3_derivation() {
        #[cfg(feature = "lean-ffi")]
        ensure_lean_initialized();
        assert_eq!(boundary_size(), 12_288);
        assert_eq!(boundary_size(), pages() * bytes());
    }

    #[test]
    fn test_level4_values() {
        #[cfg(feature = "lean-ffi")]
        ensure_lean_initialized();
        assert_eq!(orbit_count(), 513);
    }
}
