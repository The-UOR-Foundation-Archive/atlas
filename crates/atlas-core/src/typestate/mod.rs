//! Typestate system for conservation verification
//!
//! This module provides compile-time and runtime verification of the
//! conservation law: total budget must remain constant through operations.
//!
//! The typestate pattern uses phantom type parameters to track verification
//! status at compile time, preventing unverified operations from being used
//! where verified ones are required.

mod balanced;
mod conserved;

pub use balanced::*;
pub use conserved::*;
