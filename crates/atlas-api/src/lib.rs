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
//! ```no_run
//! use atlas_api::Cosmos;
//!
//! let cosmos = Cosmos::new();
//! let (triality, octonion_dim) = cosmos.axioms();
//! ```
//!
//! ## Tracing
//!
//! This crate emits structured tracing events when the `tracing` feature is enabled (on by default).
//! To capture tracing output, initialize a subscriber in your application:
//!
//! ```ignore
//! use tracing_subscriber::{fmt, EnvFilter};
//!
//! tracing_subscriber::fmt()
//!     .with_env_filter(EnvFilter::from_default_env())
//!     .init();
//! ```
//!
//! See the [docs/TRACING.md](../../docs/TRACING.md) guide for detailed configuration options.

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
    // Boundary operations
    boundary_get,
    boundary_set,
    boundary_size,
    bytes,
    // Constants
    central_charge,
    // Atlas operations
    compute_orbit,
    get_cell,
    octonion_dim,
    orbit_count,
    pages,
    set_cell,

    // Axioms
    triality,
    AtlasObj,

    Byte,
    Cell,
    // Types
    Page,
    Res96,
    BOUNDARY_SIZE,
    BYTES,
    CENTRAL_CHARGE,
    GRIESS_DIM,

    OCTONION_DIM,

    ORBIT_COUNT,
    PAGES,
    TRIALITY,
};

// Re-export fusion operations from runtime
pub use atlas_runtime::fusion::{
    apply_class_map, class_representative, compose_class_maps, extract_class_from_f32,
    identity_map, CLASS_REPRESENTATIVES, GELU_MAP, RELU_MAP, RESONANCE_CLASSES, SIGMOID_MAP,
    TANH_MAP,
};

/// Prelude module for convenient imports
pub mod prelude {
    pub use super::*;
}
