//! Computational Cosmos Core
//!
//! This crate provides the foundational types, constants, and operations
//! for the Computational Cosmos, all derived from Lean4 proofs.

pub mod boundary;
pub mod crt;
pub mod crt_packed;
pub mod generated;
pub mod typestate;
pub mod r#virtual;
pub mod zmod;

pub use crt::{ConservedCRT, ResCRT};
pub use crt_packed::{ConservedPacked, ResCRTPacked};
pub use generated::*;
