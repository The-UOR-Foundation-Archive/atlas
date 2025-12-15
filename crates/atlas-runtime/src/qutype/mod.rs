//! QuTypes Runtime Module
//!
//! This module provides runtime support for the QuTypes algebraic system:
//! - **Transition Algebra:** ℤ-linear combinations of QuTypes
//! - **CRT Mapping:** Integration with the CRT representation
//! - **Packed Operations:** SIMD-friendly QuType arithmetic
//!
//! ## Architecture
//!
//! ```text
//! atlas-primitives/qutype.rs   - QuType enum (ℂ, ℍ, P, 𝕆)
//!        ↓
//! atlas-runtime/qutype/
//! ├── mod.rs (this file)       - Module organization
//! ├── algebra.rs               - TransitionElement algebra
//! └── mapping.rs               - CRT integration
//! ```
//!
//! ## Usage
//!
//! ```ignore
//! use atlas_runtime::qutype::{TransitionElement, QuTypeCRT};
//! use atlas_primitives::QuType;
//!
//! // Create a transition element: 2ℂ + 3ℍ - 1𝕆
//! let elem = TransitionElement::new(2, 3, 0, -1);
//! assert_eq!(elem.weight(), 2*2 + 3*4 + 0*6 + (-1)*8); // = 8
//!
//! // Convert to Res96
//! let res = elem.to_res96();
//! ```

pub mod algebra;
pub mod mapping;

pub use algebra::{TransitionElement, TransitionOp};
pub use mapping::{QuTypeCRT, QUTYPE_CRT_TABLE};

// Re-export the primitive QuType for convenience
pub use atlas_primitives::QuType;
