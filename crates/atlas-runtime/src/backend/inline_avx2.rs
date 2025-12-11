//! Inline AVX2 backend (temporary for Phase 2).
//!
//! This backend wraps the existing AVX2 SIMD code to verify zero-cost abstraction.
//! It will be removed in Phase 4 when all platform-specific code moves to hologram-backend-cpu.
//!
//! # Phase 2 Goal
//!
//! Prove that the ComputeBackend trait abstraction has < 1% performance overhead
//! compared to direct function calls by:
//! 1. Benchmarking this backend vs the old direct AVX2 calls
//! 2. Verifying generated assembly is identical using `cargo asm`

#[cfg(target_arch = "x86_64")]
use super::ComputeBackend;
#[cfg(target_arch = "x86_64")]
use crate::atlas_core::crt::ResCRT;
#[cfg(target_arch = "x86_64")]
use crate::atlas_core::crt_packed::ResCRTPacked;

/// Temporary AVX2 backend for zero-cost validation.
///
/// **This will be removed in Phase 4** when we extract to hologram-backend-cpu.
///
/// # Example
///
/// ```ignore
/// use atlas_runtime::backend::{ComputeBackend, InlineAvx2Backend};
///
/// let backend = InlineAvx2Backend;
/// let mut target = vec![ResCRT::from_val(10); 1000];
/// let a = vec![ResCRT::from_val(5); 1000];
/// let k = ResCRT::from_val(3);
///
/// backend.fma_scalar_crt_batch(&mut target, &a, k);
/// ```
#[cfg(target_arch = "x86_64")]
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct InlineAvx2Backend;

#[cfg(target_arch = "x86_64")]
impl ComputeBackend for InlineAvx2Backend {
    const CRT_LANES: usize = 16; // 256 bits / 16 bits per ResCRT
    const PACKED_LANES: usize = 32; // 256 bits / 8 bits per ResCRTPacked

    #[inline(always)]
    fn name(&self) -> &'static str {
        "inline-avx2"
    }

    #[inline(always)]
    fn fma_scalar_crt_batch(&self, target: &mut [ResCRT], a: &[ResCRT], k: ResCRT) {
        // SAFETY: Delegate to existing AVX2 implementation
        // The target_feature(enable = "avx2") attribute ensures AVX2 is available
        unsafe {
            crate::compute::crt_simd::fma_scalar_crt_batch(target, a, k);
        }
    }

    #[inline(always)]
    fn add_crt_batch(&self, target: &mut [ResCRT], a: &[ResCRT]) {
        // SAFETY: Delegate to existing AVX2 implementation
        unsafe {
            crate::compute::crt_simd::add_crt_batch(target, a);
        }
    }

    #[inline(always)]
    fn total_budget_crt(&self, data: &[ResCRT]) -> i64 {
        // SAFETY: Delegate to existing AVX2 implementation
        unsafe { crate::compute::crt_simd::total_budget_crt(data) }
    }

    #[inline(always)]
    fn fma_scalar_crt_batch_tracked(&self, target: &mut [ResCRT], a: &[ResCRT], k: ResCRT) -> i64 {
        // SAFETY: Delegate to existing AVX2 implementation
        unsafe { crate::compute::crt_simd::fma_scalar_crt_batch_tracked(target, a, k) }
    }

    #[inline(always)]
    fn fma_scalar_packed(&self, target: &mut [ResCRTPacked], a: &[ResCRTPacked], k: ResCRTPacked) {
        // SAFETY: Delegate to existing AVX2 implementation
        unsafe {
            crate::compute::packed_simd::fma_scalar_packed(target, a, k);
        }
    }

    #[inline(always)]
    fn add_packed_batch(&self, target: &mut [ResCRTPacked], a: &[ResCRTPacked]) {
        // SAFETY: Delegate to existing AVX2 implementation
        // Uses add_packed_32 in a loop (no dedicated batch function exists yet)
        unsafe {
            add_packed_batch_impl(target, a);
        }
    }
}

/// Helper function for add_packed_batch (no existing batch function).
///
/// This implements the same pattern as fma_scalar_packed but for addition only.
#[cfg(target_arch = "x86_64")]
#[target_feature(enable = "avx2")]
unsafe fn add_packed_batch_impl(target: &mut [ResCRTPacked], a: &[ResCRTPacked]) {
    use crate::compute::packed_simd::{add_packed_32, load_packed_32, store_packed_32};

    debug_assert_eq!(target.len(), a.len());

    const LANES: usize = 32; // PACKED_LANES
    let n = target.len();
    let chunks = n / LANES;
    let remainder = n % LANES;

    // Process full chunks of 32 elements
    for i in 0..chunks {
        let offset = i * LANES;
        let t_ptr = target.as_mut_ptr().add(offset);
        let a_ptr = a.as_ptr().add(offset);

        let t_vec = load_packed_32(t_ptr);
        let a_vec = load_packed_32(a_ptr);
        let result = add_packed_32(t_vec, a_vec);
        store_packed_32(t_ptr, result);
    }

    // Handle remainder with scalar operations
    if remainder > 0 {
        let offset = chunks * LANES;
        for i in 0..remainder {
            let t_crt = target[offset + i].to_crt();
            let a_crt = a[offset + i].to_crt();
            let result = t_crt.add(a_crt);
            target[offset + i] = ResCRTPacked::from_crt(result);
        }
    }
}

#[cfg(target_arch = "x86_64")]
#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_inline_avx2_backend_name() {
        let backend = InlineAvx2Backend;
        assert_eq!(backend.name(), "inline-avx2");
    }

    #[test]
    fn test_inline_avx2_backend_lanes() {
        assert_eq!(InlineAvx2Backend::CRT_LANES, 16);
        assert_eq!(InlineAvx2Backend::PACKED_LANES, 32);
    }

    #[test]
    fn test_inline_avx2_matches_scalar() {
        use crate::backend::ScalarBackend;

        // Test data
        let mut target_avx2 = vec![
            ResCRT::from_val(10),
            ResCRT::from_val(20),
            ResCRT::from_val(30),
        ];
        let mut target_scalar = target_avx2.clone();
        let a = vec![
            ResCRT::from_val(5),
            ResCRT::from_val(6),
            ResCRT::from_val(7),
        ];
        let k = ResCRT::from_val(3);

        // Run both backends
        InlineAvx2Backend.fma_scalar_crt_batch(&mut target_avx2, &a, k);
        ScalarBackend.fma_scalar_crt_batch(&mut target_scalar, &a, k);

        // Results must match exactly
        assert_eq!(target_avx2[0].to_val(), target_scalar[0].to_val());
        assert_eq!(target_avx2[1].to_val(), target_scalar[1].to_val());
        assert_eq!(target_avx2[2].to_val(), target_scalar[2].to_val());
    }

    #[test]
    fn test_inline_avx2_add_packed_batch() {
        use crate::backend::ScalarBackend;

        let mut target_avx2 = vec![
            ResCRTPacked::from_val(10),
            ResCRTPacked::from_val(20),
            ResCRTPacked::from_val(30),
        ];
        let mut target_scalar = target_avx2.clone();
        let a = vec![
            ResCRTPacked::from_val(5),
            ResCRTPacked::from_val(6),
            ResCRTPacked::from_val(7),
        ];

        // Run both backends
        InlineAvx2Backend.add_packed_batch(&mut target_avx2, &a);
        ScalarBackend.add_packed_batch(&mut target_scalar, &a);

        // Results must match exactly
        assert_eq!(target_avx2[0].to_val(), target_scalar[0].to_val());
        assert_eq!(target_avx2[1].to_val(), target_scalar[1].to_val());
        assert_eq!(target_avx2[2].to_val(), target_scalar[2].to_val());
    }
}
