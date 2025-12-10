//! # atlas-primitives: Lean4-Backed Primitives
//!
//! This crate provides safe Rust wrappers around Lean4-verified primitives.
//!
//! **Critical**: ALL constants and primitives come from Lean4. There are NO
//! Rust-defined constants in this crate. Everything derives from the two axioms:
//!
//! 1. **Triality = 3** (S₃ outer automorphism of Spin(8))
//! 2. **Octonion Dimension = 8** (non-associative division algebra)
//!
//! ## Architecture
//!
//! ```text
//! Lean4 Source (@[export])
//!     ↓
//! C Library (via build.rs)
//!     ↓
//! atlas-lean-ffi (raw bindings)
//!     ↓
//! atlas-primitives (safe wrappers) ← YOU ARE HERE
//! ```

#![warn(missing_docs, rust_2018_idioms)]

pub mod axioms;
pub mod constants;
pub mod types;
pub mod boundary;
pub mod atlas;

// Re-export everything for convenience
pub use axioms::*;
pub use constants::*;
pub use types::*;
pub use boundary::*;
pub use atlas::*;
