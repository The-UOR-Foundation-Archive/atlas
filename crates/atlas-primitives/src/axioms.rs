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

#[cfg(feature = "lean-ffi")]
use atlas_lean_ffi::{io, raw};

/// Compile-time constant for triality (known to be 3)
pub const TRIALITY: u64 = 3;

/// Compile-time constant for octonion dimension (known to be 8)
pub const OCTONION_DIM: u64 = 8;

/// Get triality value from Lean4 (should always be 3)
///
/// Triality represents the S₃ outer automorphism of Spin(8).
#[cfg(feature = "lean-ffi")]
#[inline]
#[must_use]
pub fn triality() -> u64 {
    unsafe { raw::lean_triality(io::lean_unit()) }
}

/// Get triality value (compile-time constant when lean-ffi is disabled)
///
/// Triality represents the S₃ outer automorphism of Spin(8).
#[cfg(not(feature = "lean-ffi"))]
#[inline]
#[must_use]
pub const fn triality() -> u64 {
    TRIALITY
}

/// Get octonion dimension from Lean4 (should always be 8)
///
/// This is the dimension of the octonions, the largest non-associative
/// normed division algebra.
#[cfg(feature = "lean-ffi")]
#[inline]
#[must_use]
pub fn octonion_dim() -> u64 {
    unsafe { raw::lean_octonionDim(io::lean_unit()) }
}

/// Get octonion dimension (compile-time constant when lean-ffi is disabled)
///
/// This is the dimension of the octonions, the largest non-associative
/// normed division algebra.
#[cfg(not(feature = "lean-ffi"))]
#[inline]
#[must_use]
pub const fn octonion_dim() -> u64 {
    OCTONION_DIM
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
    #[cfg(feature = "lean-ffi")]
    fn test_axioms_match_constants() {
        ensure_lean_initialized();
        assert_eq!(triality(), TRIALITY);
        assert_eq!(octonion_dim(), OCTONION_DIM);
    }

    #[test]
    fn test_axiom_values() {
        #[cfg(feature = "lean-ffi")]
        ensure_lean_initialized();
        assert_eq!(triality(), 3);
        assert_eq!(octonion_dim(), 8);
    }
}
