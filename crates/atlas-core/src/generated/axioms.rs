//! Axioms - The two irreducible constants of the Computational Cosmos
//!
//! GENERATED FROM: Foundation/Axioms.lean
//! DO NOT EDIT - Regenerate with `cosmos-codegen`
//!
//! The entire Computational Cosmos derives from exactly two axioms:
//! 1. triality = 3 (S₃ outer automorphism of Spin(8))
//! 2. octonionDim = 8 (dimension of the octonions)

/// Source: Foundation/Axioms.lean:29
pub const TRIALITY: u32 = 3;

/// Source: Foundation/Axioms.lean:42
pub const OCTONION_DIM: u32 = 8;

// Compile-time verification of axiom values
const _: () = assert!(TRIALITY == 3);
const _: () = assert!(OCTONION_DIM == 8);
