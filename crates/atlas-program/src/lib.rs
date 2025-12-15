//! # atlas-program: Categorical Program Representation
//!
//! This crate provides the categorical abstraction layer for Atlas programs.
//! It implements the **Program Category** (Prog) and the **Computation Functor**
//! that maps programs to the Atlas category.
//!
//! ## Category Structure
//!
//! - **Objects (ProgState):** Program states (configurations of the 12,288-cell boundary)
//! - **Morphisms (ProgMor):** Elementary operations (budget-preserving mutations)
//! - **Functor (ComputationFunctor):** Maps Prog → Atlas (513 orbits)
//!
//! ## Mathematical Foundation
//!
//! The Program Category satisfies:
//! - **Identity:** `comp(id, f) = f = comp(f, id)`
//! - **Associativity:** `comp(h, comp(g, f)) = comp(comp(h, g), f)`
//!
//! The Computation Functor preserves:
//! - **Identity:** `F(id_X) = id_{F(X)}`
//! - **Composition:** `F(g ∘ f) = F(g) ∘ F(f)`
//!
//! ## Conservation
//!
//! All morphisms preserve the **total budget** invariant:
//! ```text
//! Σ budgetInt(cell[i]) = constant
//! ```
//!
//! ## Zero-Copy Architecture
//!
//! All operations are designed for in-place mutation with no allocation:
//! - ProgState wraps a ToroidalBoundary reference
//! - ProgMor describes mutations without owning data
//! - ComputationFunctor performs pure calculations
//!
//! ## Example
//!
//! ```ignore
//! use atlas_program::{ProgState, ProgMor, ComputationFunctor};
//!
//! // Create initial state
//! let state = ProgState::new_atlas();
//!
//! // Create a morphism
//! let morphism = ProgMor::set(Cell::from_index(0), Res96::new(42));
//!
//! // Apply morphism (in-place)
//! let new_state = morphism.apply(state);
//!
//! // Map to Atlas category
//! let orbit = ComputationFunctor::map_obj(&new_state);
//! ```

#![warn(missing_docs, rust_2018_idioms)]
#![deny(unsafe_code)]

pub mod atlas;
pub mod bridge;
pub mod conservation;
pub mod functor;
pub mod morphism;
pub mod operators;
pub mod state;

// Re-exports for convenience
pub use atlas::{AtlasMor, AtlasObj};
pub use conservation::{
    BudgetNeutral, CompensatedOp, ConservationError, ConservationResult, ConservationValidator,
    ConservedPath, ConservedProgramBuilder, DefaultValidator, CONSERVATION_PERIOD,
};
pub use functor::ComputationFunctor;
pub use morphism::{CellMutation, ConservedOp, ProgMor};
pub use operators::{CrushOp, LiftOp, RestrictOp};
pub use state::ProgState;

// Bridge module exports
pub use bridge::{mutations_to_morphism, MutationBridge};

/// Error types for program operations
pub mod error {
    use thiserror::Error;

    /// Errors that can occur during program execution
    #[derive(Error, Debug, Clone, PartialEq, Eq)]
    pub enum ProgramError {
        /// Conservation law would be violated
        #[error("conservation violation: expected budget {expected}, got {actual}")]
        ConservationViolation {
            /// Expected total budget
            expected: i64,
            /// Actual total budget after operation
            actual: i64,
        },

        /// Cell index out of bounds
        #[error("cell index {index} out of bounds (max: 12287)")]
        CellOutOfBounds {
            /// The invalid index
            index: usize,
        },

        /// Invalid morphism composition
        #[error("morphism composition failed: {reason}")]
        CompositionFailed {
            /// Reason for failure
            reason: String,
        },

        /// Orbit computation failed
        #[error("orbit computation failed: {reason}")]
        OrbitFailed {
            /// Reason for failure
            reason: String,
        },
    }

    /// Result type for program operations
    pub type ProgramResult<T> = Result<T, ProgramError>;
}

pub use error::{ProgramError, ProgramResult};
