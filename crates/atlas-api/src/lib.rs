//! # atlas-api: High-Level API with OpenAPI Documentation
//!
//! This crate provides the user-facing API for the Atlas computational framework.
//!
//! ## Features
//!
//! - **Lean4-Verified Primitives**: All constants from formal proofs
//! - **SIMD Optimizations**: High-performance Rust runtime
//! - **OpenAPI Documentation**: Auto-generated API specs
//!
//! ## Example
//!
//! ```rust
//! use atlas_api::Cosmos;
//!
//! let cosmos = Cosmos::new();
//! let (triality, octonion_dim) = cosmos.axioms();
//! ```

#![warn(missing_docs, rust_2018_idioms)]

pub mod cosmos;
pub mod operations;

#[cfg(feature = "openapi")]
pub mod openapi;

// Re-export main types
pub use cosmos::Cosmos;

#[cfg(feature = "openapi")]
pub use openapi::ApiDoc;

// Re-export primitives
pub use atlas_primitives::{
    // Axioms
    triality, octonion_dim, TRIALITY, OCTONION_DIM,

    // Constants
    central_charge, pages, bytes, boundary_size, orbit_count,
    CENTRAL_CHARGE, PAGES, BYTES, BOUNDARY_SIZE, ORBIT_COUNT, GRIESS_DIM,

    // Types
    Page, Byte, Res96, Cell, AtlasObj,

    // Boundary operations
    boundary_get, boundary_set, get_cell, set_cell,

    // Atlas operations
    compute_orbit,
};

/// Prelude module for convenient imports
pub mod prelude {
    pub use super::*;
}
