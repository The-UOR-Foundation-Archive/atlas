//! AVX2 Compute Kernels - THE Implementation Path
//!
//! This module provides the single, optimized implementation for all
//! Res96 SIMD operations. There are no fallbacks - if AVX2 is not
//! available, this code should not be used.
//!
//! # Design Decisions
//!
//! 1. **No Fallbacks**: We optimize for one target (AVX2 x86_64).
//!    Non-AVX2 platforms use scalar code from the hierarchy module.
//!
//! 2. **Float Division Trick**: For mod-96 reduction, we use:
//!    `x - 96 * floor(x / 96.0)` via SIMD float operations.
//!    This is faster than integer division for our value range.
//!
//! 3. **Row-Scalar FMA**: The primary operation is `C[*] += k × A[*]`
//!    where k is a scalar. This is the matmul inner loop.
//!
//! # Performance Target
//!
//! - Single-thread: 3.5+ Gelem/s
//! - 8 cores: 25+ Gelem/s
//! - Target: Path to 20 TFLOPS via GPU acceleration

use std::arch::x86_64::*;

use crate::hierarchy::level1_constants::RESONANCE_COUNT;

/// AVX2 lane count (8 × 32-bit integers per 256-bit register)
pub const AVX2_LANES: usize = 8;

/// Check if AVX2 is available at runtime
#[inline]
pub fn is_avx2_available() -> bool {
    is_x86_feature_detected!("avx2")
}

/// Panic if AVX2 is not available
///
/// Call this at program startup to fail fast.
#[inline]
pub fn require_avx2() {
    if !is_avx2_available() {
        panic!("AVX2 is required for cosmos-runtime. This CPU does not support AVX2.");
    }
}

/// Reduce values mod 96 using float division trick
///
/// For values in [0, 9120] (max after FMA), computes x mod 96.
/// Uses: x - 96 * floor(x / 96.0)
///
/// # Safety
///
/// The caller must ensure that the `avx2` CPU feature is available on the
/// target platform. This function uses AVX2 SIMD instructions which will
/// cause undefined behavior if executed on a CPU without AVX2 support.
#[inline]
#[target_feature(enable = "avx2")]
pub unsafe fn modulo_96_8(v: __m256i) -> __m256i {
    let modulus_f = _mm256_set1_ps(RESONANCE_COUNT as f32);
    let inv_modulus_f = _mm256_set1_ps(1.0 / RESONANCE_COUNT as f32);

    // Convert to float
    let v_f = _mm256_cvtepi32_ps(v);

    // Compute floor(v / 96)
    let quotient_f = _mm256_mul_ps(v_f, inv_modulus_f);
    let quotient_floor = _mm256_floor_ps(quotient_f);

    // Compute v - 96 * floor(v / 96)
    let product_f = _mm256_mul_ps(quotient_floor, modulus_f);
    let remainder_f = _mm256_sub_ps(v_f, product_f);

    // Convert back to int
    _mm256_cvtps_epi32(remainder_f)
}

/// Fused Multiply-Add: target[i] = (target[i] + a[i] × k) mod 96
///
/// This is the fundamental operation for matmul.
/// Uses float division trick for modulo reduction.
///
/// # Safety
///
/// The caller must ensure that the `avx2` CPU feature is available on the
/// target platform. This function uses AVX2 SIMD instructions which will
/// cause undefined behavior if executed on a CPU without AVX2 support.
#[inline]
#[target_feature(enable = "avx2")]
pub unsafe fn fma_scalar_8(target: &mut [i32; 8], a: &[i32; 8], k: i32) {
    let vt = _mm256_loadu_si256(target.as_ptr() as *const __m256i);
    let va = _mm256_loadu_si256(a.as_ptr() as *const __m256i);
    let vk = _mm256_set1_epi32(k);

    // Multiply: a × k (max 95 × 95 = 9025)
    let product = _mm256_mullo_epi32(va, vk);

    // Add to target (max 9025 + 95 = 9120)
    let sum = _mm256_add_epi32(vt, product);

    // Reduce mod 96
    let result = modulo_96_8(sum);

    _mm256_storeu_si256(target.as_mut_ptr() as *mut __m256i, result);
}

/// Row-scalar FMA on slices: target[i] = (target[i] + a[i] × k) mod 96
///
/// Processes in chunks of 8, with scalar remainder handling.
///
/// # Safety
///
/// The caller must ensure that the `avx2` CPU feature is available on the
/// target platform. This function uses AVX2 SIMD instructions which will
/// cause undefined behavior if executed on a CPU without AVX2 support.
#[inline]
#[target_feature(enable = "avx2")]
pub unsafe fn fma_scalar_batch(target: &mut [i32], a: &[i32], k: i32) {
    debug_assert_eq!(target.len(), a.len());

    let n = target.len();
    let chunks = n / AVX2_LANES;

    let vk = _mm256_set1_epi32(k);
    let modulus = RESONANCE_COUNT as i32;

    // Process 8 elements at a time
    for i in 0..chunks {
        let offset = i * AVX2_LANES;
        let t_ptr = target.as_mut_ptr().add(offset);
        let a_ptr = a.as_ptr().add(offset);

        let vt = _mm256_loadu_si256(t_ptr as *const __m256i);
        let va = _mm256_loadu_si256(a_ptr as *const __m256i);

        let product = _mm256_mullo_epi32(va, vk);
        let sum = _mm256_add_epi32(vt, product);
        let result = modulo_96_8(sum);

        _mm256_storeu_si256(t_ptr as *mut __m256i, result);
    }

    // Handle remainder (0-7 elements)
    let remainder_start = chunks * AVX2_LANES;
    for i in remainder_start..n {
        let product = (a[i] as i64 * k as i64) % modulus as i64;
        let sum = (target[i] as i64 + product) % modulus as i64;
        target[i] = sum as i32;
    }
}

/// Batch addition: target[i] = (target[i] + a[i]) mod 96
///
/// # Safety
///
/// The caller must ensure that the `avx2` CPU feature is available on the
/// target platform. This function uses AVX2 SIMD instructions which will
/// cause undefined behavior if executed on a CPU without AVX2 support.
#[inline]
#[target_feature(enable = "avx2")]
pub unsafe fn add_batch(target: &mut [i32], a: &[i32]) {
    debug_assert_eq!(target.len(), a.len());

    let n = target.len();
    let chunks = n / AVX2_LANES;
    let modulus = _mm256_set1_epi32(RESONANCE_COUNT as i32);

    for i in 0..chunks {
        let offset = i * AVX2_LANES;
        let t_ptr = target.as_mut_ptr().add(offset);
        let a_ptr = a.as_ptr().add(offset);

        let vt = _mm256_loadu_si256(t_ptr as *const __m256i);
        let va = _mm256_loadu_si256(a_ptr as *const __m256i);

        let sum = _mm256_add_epi32(vt, va);

        // Conditional subtract for mod 96 (sum is at most 190)
        let mask = _mm256_cmpgt_epi32(sum, _mm256_set1_epi32(95));
        let result = _mm256_sub_epi32(sum, _mm256_and_si256(mask, modulus));

        _mm256_storeu_si256(t_ptr as *mut __m256i, result);
    }

    // Remainder
    let remainder_start = chunks * AVX2_LANES;
    for i in remainder_start..n {
        let sum = target[i] + a[i];
        target[i] = if sum >= RESONANCE_COUNT as i32 {
            sum - RESONANCE_COUNT as i32
        } else {
            sum
        };
    }
}

/// Batch multiplication: dst[i] = (a[i] × b[i]) mod 96
///
/// # Safety
///
/// The caller must ensure that the `avx2` CPU feature is available on the
/// target platform. This function uses AVX2 SIMD instructions which will
/// cause undefined behavior if executed on a CPU without AVX2 support.
#[inline]
#[target_feature(enable = "avx2")]
pub unsafe fn mul_batch(dst: &mut [i32], a: &[i32], b: &[i32]) {
    debug_assert_eq!(dst.len(), a.len());
    debug_assert_eq!(dst.len(), b.len());

    let n = dst.len();
    let chunks = n / AVX2_LANES;

    for i in 0..chunks {
        let offset = i * AVX2_LANES;
        let d_ptr = dst.as_mut_ptr().add(offset);
        let a_ptr = a.as_ptr().add(offset);
        let b_ptr = b.as_ptr().add(offset);

        let va = _mm256_loadu_si256(a_ptr as *const __m256i);
        let vb = _mm256_loadu_si256(b_ptr as *const __m256i);

        let product = _mm256_mullo_epi32(va, vb);
        let result = modulo_96_8(product);

        _mm256_storeu_si256(d_ptr as *mut __m256i, result);
    }

    // Remainder
    let remainder_start = chunks * AVX2_LANES;
    for i in remainder_start..n {
        dst[i] = ((a[i] as i64 * b[i] as i64) % RESONANCE_COUNT as i64) as i32;
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_modulo_96_8() {
        if !is_avx2_available() {
            return;
        }

        unsafe {
            let v = _mm256_setr_epi32(0, 95, 96, 97, 191, 9025, 9120, 100);
            let result = modulo_96_8(v);

            let mut out = [0i32; 8];
            _mm256_storeu_si256(out.as_mut_ptr() as *mut __m256i, result);

            assert_eq!(out[0], 0);
            assert_eq!(out[1], 95);
            assert_eq!(out[2], 0);
            assert_eq!(out[3], 1);
            assert_eq!(out[4], 95);
            assert_eq!(out[5], (9025 % 96));
            assert_eq!(out[6], (9120 % 96));
            assert_eq!(out[7], 4);
        }
    }

    #[test]
    fn test_fma_scalar_8() {
        if !is_avx2_available() {
            return;
        }

        unsafe {
            let mut target = [10i32; 8];
            let a = [1, 2, 3, 4, 5, 6, 7, 8];
            let k = 10;

            fma_scalar_8(&mut target, &a, k);

            for i in 0..8 {
                let expected = (10 + a[i] * k) % 96;
                assert_eq!(target[i], expected, "Mismatch at index {}", i);
            }
        }
    }

    #[test]
    fn test_fma_scalar_batch() {
        if !is_avx2_available() {
            return;
        }

        unsafe {
            let mut target: Vec<i32> = (0..100).map(|i| i % 96).collect();
            let a: Vec<i32> = (0..100).map(|i| (i * 3) % 96).collect();
            let k = 17;

            let expected: Vec<i32> = target
                .iter()
                .zip(a.iter())
                .map(|(&t, &a)| ((t as i64 + a as i64 * k as i64) % 96) as i32)
                .collect();

            fma_scalar_batch(&mut target, &a, k);

            for i in 0..100 {
                assert_eq!(
                    target[i], expected[i],
                    "Mismatch at index {}: got {}, expected {}",
                    i, target[i], expected[i]
                );
            }
        }
    }

    #[test]
    fn test_add_batch() {
        if !is_avx2_available() {
            return;
        }

        unsafe {
            let mut target: Vec<i32> = (0..100).map(|i| i % 96).collect();
            let a: Vec<i32> = (0..100).map(|i| (i * 7) % 96).collect();

            let expected: Vec<i32> = target
                .iter()
                .zip(a.iter())
                .map(|(&t, &a)| (t + a) % 96)
                .collect();

            add_batch(&mut target, &a);

            for i in 0..100 {
                assert_eq!(target[i], expected[i], "Mismatch at index {}", i);
            }
        }
    }

    #[test]
    fn test_mul_batch() {
        if !is_avx2_available() {
            return;
        }

        unsafe {
            let a: Vec<i32> = (0..100).map(|i| i % 96).collect();
            let b: Vec<i32> = (0..100).map(|i| (i * 5) % 96).collect();
            let mut dst = vec![0i32; 100];

            let expected: Vec<i32> = a
                .iter()
                .zip(b.iter())
                .map(|(&a, &b)| ((a as i64 * b as i64) % 96) as i32)
                .collect();

            mul_batch(&mut dst, &a, &b);

            for i in 0..100 {
                assert_eq!(dst[i], expected[i], "Mismatch at index {}", i);
            }
        }
    }
}
