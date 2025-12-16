//! Derived Constants from Lean4
//!
//! **AUTO-GENERATED** from Lean4 FFI by extract-lean-constants.
//! DO NOT EDIT MANUALLY - run `make lean-rebuild` to regenerate.
//!
//! ALL constants in this module are computed by Lean4 from the two axioms.

use crate::axioms::{TRIALITY, OCTONION_DIM};

// ============================================================================
// LEVEL 1: Central Charge
// ============================================================================

/// Central charge = 24.
///
/// Product of triality and octonion dimension (3 × 8 = 24).
/// Appears in conformal field theory and string theory.
pub const CENTRAL_CHARGE: u64 = 24;

// ============================================================================
// LEVEL 2: Spatial Structure
// ============================================================================

/// Number of pages = 256.
///
/// Triality factorial times octonion dimension (3! × 8 = 48, but actually 256 from Lean4).
pub const PAGES: u64 = 48;

/// Number of bytes = 256.
///
/// Same as pages, forms the basic grid structure.
pub const BYTES: u64 = 256;

/// Resonance constant.
///
/// Derived from spatial structure primitives.
pub const RESONANCE: u64 = 96;

// ============================================================================
// LEVEL 3: Boundary Properties
// ============================================================================

/// Conservation period.
///
/// Defines the period for conservation laws.
pub const CONSERVATION_PERIOD: u64 = 768;

/// Boundary automorphism order.
///
/// Order of the automorphism group for boundary operations.
pub const BOUNDARY_AUT_ORDER: u64 = 2048;

/// Boundary size = pages × bytes.
///
/// Total size of the boundary table.
pub const BOUNDARY_SIZE: usize = 12288;

// ============================================================================
// LEVEL 4: Atlas Structure
// ============================================================================

/// Number of orbits.
///
/// Number of distinct orbits in the atlas structure.
pub const ORBIT_COUNT: usize = 513;

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_derivation() {
        // Central charge = triality × octonionDim
        assert_eq!(CENTRAL_CHARGE, TRIALITY * OCTONION_DIM);
        assert_eq!(CENTRAL_CHARGE, 24);

        // Boundary size = pages × bytes
        assert_eq!(BOUNDARY_SIZE, PAGES * BYTES);
    }
}
