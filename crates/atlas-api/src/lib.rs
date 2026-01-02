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

// =============================================================================
// Categorical Computer API (Phase 5+)
// =============================================================================

/// Categorical execution system for backend-agnostic program execution.
///
/// This module provides the core traits and types for implementing
/// categorical execution backends.
pub mod categorical {
    // Core execution traits
    pub use atlas_runtime::backend::{AtlasBackend, ScalarBackend};
    pub use atlas_runtime::executor::{CategoricalExecutor, ProgramResult};

    // Program types
    pub use atlas_runtime::builder::ProgramBuilder;
    pub use atlas_runtime::program::{ElementwiseOp, FusedOp, Instruction, Program, ReductionOp};

    // Boundary mutations
    pub use atlas_runtime::{BoundaryMutation, ExecutionError, ExecutionResult};

    // Sector-based parallel execution utilities (for external backends)
    // These functions enable backends to implement true parallel execution
    // by operating on independent triality sectors with rayon::join()
    pub use atlas_runtime::{
        apply_mutation_to_sector, apply_to_sector, SectorAccess, SectorPartition, SectorPattern,
    };

    // QuTypes algebraic system
    pub use atlas_primitives::QuType;
    pub use atlas_runtime::qutype::{algebra::TransitionElement, mapping::QuTypeCRT};

    // Program category types from atlas-program
    pub use atlas_program::{
        // Atlas category
        AtlasMor,
        AtlasObj as ProgramAtlasObj,
        CellMutation,
        // Computation functor
        ComputationFunctor,
        ConservationError,
        ConservationValidator,
        ConservedOp,
        // Conservation system
        ConservedPath,
        CrushOp,
        DefaultValidator,
        // L/R/κ operators
        LiftOp,
        // Program morphisms
        ProgMor,
        // Program state
        ProgState,
        // Error types
        ProgramError,
        RestrictOp,
        CONSERVATION_PERIOD,
    };

    // Re-export functor submodule for ComputationPath
    pub use atlas_program::functor::ComputationPath;

    // Re-export operators constants (Griess algebra dimensions)
    pub use atlas_program::operators::{
        BOUNDARY_SIZE as OPERATORS_BOUNDARY_SIZE, CORRECTION_SECTOR,
        GRIESS_DIM as OPERATORS_GRIESS_DIM, OCTONION_EXTENSION, TRIALITY_EXTENSION,
    };
}

// Re-export key categorical types at top level for convenience
pub use categorical::{
    AtlasBackend, CategoricalExecutor, Program, ProgramBuilder, ProgramResult, ScalarBackend,
};

/// Prelude module for convenient imports
pub mod prelude {
    pub use super::categorical::*;
    pub use super::*;
}
