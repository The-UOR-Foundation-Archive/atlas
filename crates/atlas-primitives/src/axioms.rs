//! The Two Irreducible Axioms
//!
//! These are the ONLY two hardcoded values in the entire system.
//! Everything else mathematically derives from these via arithmetic.
//!
//! ## The Axioms
//!
//! 1. **Triality = 3**: The S₃ outer automorphism of Spin(8), arising from
//!    the D₄ Dynkin diagram
//!
//! 2. **Octonion Dimension = 8**: The dimension of the largest non-associative
//!    normed division algebra
//!
//! ## Source
//!
//! These values are exported from Lean4:
//! - `lean/ComputationalCosmos/Foundation/Axioms.lean`

use atlas_lean_ffi::raw;

/// Get triality value from Lean4 (should always be 3)
///
/// Triality represents the S₃ outer automorphism of Spin(8).
#[inline]
#[must_use]
pub fn triality() -> u64 {
    unsafe { raw::lean_triality(std::ptr::null_mut()) }
}

/// Get octonion dimension from Lean4 (should always be 8)
///
/// This is the dimension of the octonions, the largest non-associative
/// normed division algebra.
#[inline]
#[must_use]
pub fn octonion_dim() -> u64 {
    unsafe { raw::lean_octonionDim(std::ptr::null_mut()) }
}

/// Compile-time constant for triality (known to be 3)
pub const TRIALITY: u64 = 3;

/// Compile-time constant for octonion dimension (known to be 8)
pub const OCTONION_DIM: u64 = 8;

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_axioms_match_constants() {
        assert_eq!(triality(), TRIALITY);
        assert_eq!(octonion_dim(), OCTONION_DIM);
    }

    #[test]
    fn test_axiom_values() {
        assert_eq!(triality(), 3);
        assert_eq!(octonion_dim(), 8);
    }
}
