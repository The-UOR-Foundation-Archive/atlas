//! Backend abstraction layer for platform-specific compute operations.
//!
//! This module defines the [`ComputeBackend`] trait that enables zero-cost abstraction
//! over different platforms (CPU SIMD, GPU, WebAssembly, etc.).
//!
//! # Architecture
//!
//! Atlas runtime is 100% platform-agnostic and only defines traits. Platform-specific
//! implementations are provided by external crates:
//!
//! - `hologram-backend-cpu` - AVX2, NEON, scalar backends
//! - `hologram-backend-cuda` - NVIDIA GPU backend
//! - `hologram-backend-wasm` - WebAssembly SIMD backend
//!
//! # Zero-Cost Abstraction
//!
//! All trait methods are marked `#[inline(always)]` to ensure monomorphization and
//! zero runtime overhead. Generic code using `Executor<B: ComputeBackend>` compiles
//! to the same assembly as hardcoded platform-specific code.

pub mod compute_backend;
pub mod scalar;

// Phase 2: Temporary AVX2 backend for zero-cost validation (will be removed in Phase 4)
#[cfg(target_arch = "x86_64")]
pub mod inline_avx2;

pub use compute_backend::ComputeBackend;
pub use scalar::ScalarBackend;

#[cfg(target_arch = "x86_64")]
pub use inline_avx2::InlineAvx2Backend;
