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
//! ## Formal Verification
//!
//! These values are formally proven in Lean4:
//! - `lean/ComputationalCosmos/Foundation/Axioms.lean`
//!
//! The Rust constants match the Lean4 proofs. Use `verify::verify_all_constants()`
//! to verify at runtime that Rust and Lean4 agree.

/// Triality constant = 3.
///
/// Represents the S₃ outer automorphism of Spin(8), arising from the D₄ Dynkin diagram.
/// This is one of the two irreducible axioms from which all other constants derive.
///
/// Formally proven in Lean4: `lean/ComputationalCosmos/Foundation/Axioms.lean`
pub const TRIALITY: u64 = 3;

/// Octonion dimension constant = 8.
///
/// The dimension of the octonions, the largest non-associative normed division algebra.
/// This is one of the two irreducible axioms from which all other constants derive.
///
/// Formally proven in Lean4: `lean/ComputationalCosmos/Foundation/Axioms.lean`
pub const OCTONION_DIM: u64 = 8;

/// Get triality value.
///
/// Triality represents the S₃ outer automorphism of Spin(8).
/// Returns 3 (formally proven in Lean4).
#[inline(always)]
#[must_use]
pub const fn triality() -> u64 {
    TRIALITY
}

/// Get octonion dimension.
///
/// This is the dimension of the octonions, the largest non-associative
/// normed division algebra. Returns 8 (formally proven in Lean4).
#[inline(always)]
#[must_use]
pub const fn octonion_dim() -> u64 {
    OCTONION_DIM
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_axiom_values() {
        assert_eq!(triality(), 3);
        assert_eq!(octonion_dim(), 8);
    }

    #[test]
    fn test_constants_match_functions() {
        assert_eq!(triality(), TRIALITY);
        assert_eq!(octonion_dim(), OCTONION_DIM);
    }
}
