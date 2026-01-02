//! # Atlas: Lean4-Verified Computational Framework
//!
//! Atlas is a computational framework where **all primitives are formally verified**
//! by Lean4 proofs, derived from exactly **two irreducible axioms**.
//!
//! ## The Two Axioms
//!
//! 1. **Triality = 3** (S₃ outer automorphism of Spin(8))
//! 2. **Octonion Dimension = 8** (non-associative division algebra)
//!
//! Everything else—513 orbits, 12,288 boundary cells, 196,884-dimensional Griess
//! algebra—is mathematically **necessary**, not arbitrary.
//!
//! ## Architecture
//!
//! ```text
//! Lean4 Proofs (@[export])
//!     ↓
//! C Library (libComputationalCosmos.a)
//!     ↓
//! atlas-lean-ffi (raw FFI bindings)
//!     ↓
//! atlas-primitives (safe Rust wrappers)
//!     ↓
//! atlas-runtime (SIMD optimizations)
//!     ↓
//! atlas-api (high-level API)
//!     ↓
//! atlas (this crate - re-exports)
//! ```
//!
//! ## Features
//!
//! - ✅ **Lean4-verified primitives** (zero trust in Rust constants)
//! - ✅ **SIMD-optimized runtime** (AVX2/AVX-512)
//! - ✅ **Virtual boundary paging** for large-scale operations
//! - ✅ **Zero-copy execution**
//! - ✅ **Rayon-based parallelism**
//! - ✅ **OpenAPI documentation** (with `openapi` feature)
//!
//! ## Quick Start
//!
//! ```no_run
//! use atlas::prelude::*;
//!
//! let cosmos = Cosmos::new();
//!
//! // The two axioms
//! let (triality, octonion_dim) = cosmos.axioms();
//! assert_eq!(triality, 3);
//! assert_eq!(octonion_dim, 8);
//!
//! // All derived constants
//! let constants = cosmos.constants();
//! assert_eq!(constants.boundary_size, 12_288);
//! ```
//!
//! ## Large-Scale Matrix Multiplication
//!
//! ```rust,ignore
//! use atlas::prelude::*;
//!
//! let cosmos = Cosmos::new();
//!
//! // 1 billion element matrix multiplication
//! // 31,623 × 31,623 ≈ 1B elements
//! let result = cosmos.matmul_large(31_623, 31_623);
//! ```
//!
//! ## Feature Flags
//!
//! - `parallel` (default): Enable Rayon-based parallelism
//! - `mmap` (default): Enable memory-mapped page storage
//! - `openapi`: Enable OpenAPI documentation generation
//! - `simd`: Enable SIMD optimizations (AVX2/AVX-512)
//!
//! ## Philosophy
//!
//! > "Nothing is arbitrary—everything is necessary."
//!
//! Every constant, every structure, every theorem in this framework derives
//! from the two axioms through pure mathematical necessity.

#![warn(missing_docs, rust_2018_idioms)]
#![cfg_attr(docsrs, feature(doc_cfg))]

// Re-export all public APIs
pub use atlas_api::*;
pub use atlas_primitives as primitives;
pub use atlas_runtime as runtime;

// ============================================================================
// Note: CRT Types Moved to hologram-backend
// ============================================================================

// ResCRT and ResCRTPacked have been moved to hologram-backend/src/types/
// These are execution types, not verification types, so they belong in the execution layer.
// Use `hologram_backend::{ResCRT, ResCRTPacked}` to access them.

// ============================================================================
// Constants (from atlas_runtime::atlas_core::generated)
// ============================================================================

/// Re-export of core constants derived from the two axioms.
///
/// These values are computed from Lean4-verified proofs.
pub mod constants {

    pub use atlas_runtime::atlas_core::generated::{
        BYTES_PER_PAGE, CELLS_PER_SECTOR, PAGE_COUNT, RESONANCE_COUNT,
    };

    // Re-export primitives constants
    pub use atlas_primitives::{
        BOUNDARY_SIZE, BYTES, CENTRAL_CHARGE, GRIESS_DIM, OCTONION_DIM, PAGES, RESONANCE, TRIALITY,
    };

    // Additional derived constants
    pub use atlas_primitives::{BOUNDARY_AUT_ORDER, CONSERVATION_PERIOD, ORBIT_COUNT};
}

/// Resonance count (96) - commonly used constant
pub use atlas_runtime::atlas_core::generated::RESONANCE_COUNT;

// ============================================================================
// Fusion Maps (from atlas_api)
// ============================================================================

/// O(1) fusion maps for ML activation functions.
///
/// These maps provide constant-time activation function computation
/// by precomputing all 96 possible values.
pub mod fusion {

    pub use atlas_api::{
        apply_class_map,
        class_representative,
        compose_class_maps,
        extract_class_from_f32,
        identity_map,
        // Additional operation maps for O(1) lookup performance
        ABS_MAP,
        CLASS_REPRESENTATIVES,
        EXP_MAP,
        GELU_MAP,
        NEG_MAP,
        RELU_MAP,
        RESONANCE_CLASSES,
        RSQRT_MAP,
        SIGMOID_MAP,
        SQRT_MAP,
        TANH_MAP,
    };
}

// ============================================================================
// Virtual Address Types (from atlas_runtime::atlas_core)
// ============================================================================

/// Virtual address types for large-scale boundary operations.
pub mod virt {

    pub use atlas_runtime::atlas_core::r#virtual::{VirtualAddress, VirtualRange};
}

// ============================================================================
// Boundary Types (from atlas_runtime::atlas_core)
// ============================================================================

/// Boundary cell types for the 12,288-cell toroidal structure.
pub mod boundary {

    pub use atlas_runtime::atlas_core::boundary::{CellCoord, CellRange};
    pub use atlas_runtime::ToroidalBoundary;
}

// ============================================================================
// Prelude - Everything you need for common operations
// ============================================================================

/// Prelude module for convenient imports
///
/// Import everything you need with:
///
/// ```no_run
/// use atlas::prelude::*;
/// ```
///
/// This imports:
/// - Core types: `ResCRT`, `ResCRTPacked`, `Res96`, `Cell`, `Page`, `Byte`
/// - Constants: `RESONANCE_COUNT`, `BOUNDARY_SIZE`, etc.
/// - Fusion maps: `SIGMOID_MAP`, `TANH_MAP`, `RELU_MAP`, `GELU_MAP`
/// - API types: `Cosmos`, `CosmosConstants`
pub mod prelude {
    // API prelude (Cosmos, CosmosConstants, etc.)
    pub use atlas_api::prelude::*;

    // Note: CRT types (ResCRT, ResCRTPacked) have been moved to hologram-backend
    // They are execution types, not part of the verification layer.
    // Import from `hologram_backend::{ResCRT, ResCRTPacked}` if needed

    // Primitive types
    pub use atlas_primitives::{Byte, Cell, Page, Res96};

    // Essential constants
    pub use atlas_primitives::{BOUNDARY_SIZE, BYTES, PAGES, RESONANCE};
    pub use atlas_runtime::atlas_core::generated::RESONANCE_COUNT;

    // Fusion maps for ML operations
    pub use atlas_api::{
        apply_class_map, class_representative, compose_class_maps, GELU_MAP, RELU_MAP, SIGMOID_MAP,
        TANH_MAP,
    };

    // ToroidalBoundary for testing
    pub use atlas_runtime::ToroidalBoundary;
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_axioms() {
        use primitives::*;
        assert_eq!(triality(), 3);
        assert_eq!(octonion_dim(), 8);
    }

    #[test]
    fn test_constants() {
        use primitives::*;
        assert_eq!(central_charge(), 24);
        assert_eq!(pages(), 48);
        assert_eq!(bytes(), 256);
        assert_eq!(boundary_size(), 12_288);
    }

    #[test]
    fn test_cosmos_api() {
        use crate::Cosmos;
        let cosmos = Cosmos::new();
        let (t, o) = cosmos.axioms();
        assert_eq!(t, 3);
        assert_eq!(o, 8);
    }
}
