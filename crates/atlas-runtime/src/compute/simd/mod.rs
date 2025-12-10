//! SIMD Compute Kernels
//!
//! This module provides vectorized implementations of Res96 operations.
//! The primary target is AVX2 (x86_64), with a clear path to AVX-512.
//!
//! # Architecture
//!
//! ```text
//! SIMD Module
//! ├── avx2.rs    - AVX2 kernels (8-wide, primary target)
//! └── (future: avx512.rs - AVX-512 kernels, 16-wide)
//! ```
//!
//! # No Fallbacks
//!
//! This module does NOT provide scalar fallbacks. If SIMD is not available,
//! use the scalar functions from `hierarchy::level2_algebra`.

#[cfg(target_arch = "x86_64")]
pub mod avx2;

#[cfg(target_arch = "x86_64")]
pub use avx2::{
    add_batch, fma_scalar_8, fma_scalar_batch, is_avx2_available, modulo_96_8, mul_batch,
    require_avx2, AVX2_LANES,
};

/// Lane count for current SIMD implementation
#[cfg(target_arch = "x86_64")]
pub const SIMD_LANES: usize = avx2::AVX2_LANES;

#[cfg(not(target_arch = "x86_64"))]
pub const SIMD_LANES: usize = 1; // Scalar on non-x86
