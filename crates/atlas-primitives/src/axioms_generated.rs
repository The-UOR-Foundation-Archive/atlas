//! The Two Irreducible Axioms
//!
//! **AUTO-GENERATED** from Lean4 FFI by extract-lean-constants.
//! DO NOT EDIT MANUALLY - run `make lean-rebuild` to regenerate.
//!
//! These are the ONLY two hardcoded values in the entire system.
//! Everything else mathematically derives from these via arithmetic.

/// Triality constant = 3.
///
/// Represents the S₃ outer automorphism of Spin(8), arising from the D₄ Dynkin diagram.
/// This is one of the two irreducible axioms from which all other constants derive.
pub const TRIALITY: u64 = 3;

/// Get triality value.
///
/// Returns 3 (formally proven in Lean4).
#[inline(always)]
#[must_use]
pub const fn triality() -> u64 {
    TRIALITY
}

/// Octonion dimension constant = 8.
///
/// The dimension of the octonions, the largest non-associative normed division algebra.
/// This is one of the two irreducible axioms from which all other constants derive.
pub const OCTONION_DIM: u64 = 8;

/// Get octonionDim value.
///
/// Returns 8 (formally proven in Lean4).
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
