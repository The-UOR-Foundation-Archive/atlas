//! Compute Module: Implementation Layer
//!
//! This module provides the actual implementations of Res96 operations,
//! building on the hierarchy definitions.
//!
//! # Structure
//!
//! ```text
//! compute/
//! ├── crt/           - CRT decomposition (mod-32, mod-3, reconstruct)
//! ├── crt_simd/      - CRT-native SIMD (packed ResCRT representation)
//! └── simd/          - SIMD vectorized operations (AVX2, AVX-512)
//! ```
//!
//! # Design Principles
//!
//! 1. **Single Implementation Path**: Each operation has ONE optimized implementation.
//!    No fallbacks, no legacy code paths.
//!
//! 2. **Hierarchy Dependency**: Compute modules import from hierarchy modules,
//!    never the reverse.
//!
//! 3. **SIMD First**: The primary implementation is always SIMD.
//!    Scalar code exists for testing and non-x86 platforms.
//!
//! # Usage
//!
//! ```ignore
//! use atlas_runtime::compute::simd::fma_scalar_batch;
//! use atlas_runtime::compute::crt::mult_via_crt;
//! use atlas_runtime::compute::crt_simd::fma_scalar_crt_batch;
//! ```

pub mod crt;
// Note: crt_simd, packed_simd, and simd modules have been moved to hologram-backend-cpu
// They are now part of the backend implementation, not atlas-runtime

// Re-export commonly used functions from CRT module
pub use crt::{mod32, mod3_table, mult_via_crt, reconstruct};
