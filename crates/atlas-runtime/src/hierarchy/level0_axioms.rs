//! Level 0: Axioms of the Computational Cosmos
//!
//! These are the ONLY arbitrary constants in the entire system.
//! Everything else derives from these two values through mathematical necessity.
//!
//! # Mathematical Foundation
//!
//! TRIALITY (3): The fundamental 3-fold symmetry arising from:
//! - Monster group structure (three conjugacy classes of involutions)
//! - Octonion automorphism group Spin(8) triality
//! - Conformal field theory (three sectors: V, S, C)
//!
//! OCTONION_DIM (8): The dimension of the octonion algebra:
//! - Largest normed division algebra (Hurwitz theorem)
//! - E8 lattice structure
//! - Exceptional Lie algebra dimensions

/// Triality: The fundamental 3-fold symmetry
///
/// From Monster group structure and octonion automorphisms.
/// This is not derived - it is an axiom of the Computational Cosmos.
pub const TRIALITY: u32 = 3;

/// Octonion dimension: The 8-dimensional division algebra
///
/// From Cayley-Dickson construction and E8 lattice.
/// This is not derived - it is an axiom of the Computational Cosmos.
pub const OCTONION_DIM: u32 = 8;

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_axioms_are_prime_power() {
        // TRIALITY is prime
        assert_eq!(TRIALITY, 3);
        // OCTONION_DIM is 2^3
        assert_eq!(OCTONION_DIM, 8);
        assert_eq!(OCTONION_DIM, 1 << 3);
    }

    #[test]
    fn test_axioms_product() {
        // The product gives CENTRAL_CHARGE = 24
        assert_eq!(TRIALITY * OCTONION_DIM, 24);
    }
}
