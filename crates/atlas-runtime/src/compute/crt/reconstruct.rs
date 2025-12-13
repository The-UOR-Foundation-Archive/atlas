//! CRT Reconstruction: Combine Mod-32 and Mod-3 Components
//!
//! Given r32 = x mod 32 and r3 = x mod 3, recover x mod 96.
//!
//! # Algorithm
//!
//! By CRT, x ≡ r32 (mod 32) and x ≡ r3 (mod 3) has a unique solution mod 96.
//!
//! We use the formula:
//!   x = r32 + 32 × k
//! where k is chosen so that (r32 + 32k) ≡ r3 (mod 3).
//!
//! Since 32 ≡ 2 (mod 3) and 2^(-1) ≡ 2 (mod 3):
//!   k = ((r3 - r32 mod 3) × 2) mod 3
//!
//! This gives k ∈ {0, 1, 2}, so x = r32 + 32k ∈ [0, 95].

#[cfg(target_arch = "x86_64")]
use std::arch::x86_64::*;

use crate::hierarchy::level2_algebra::CRT_COEFF_32_INV_MOD_3;

/// CRT reconstruction (scalar)
///
/// Given r32 = x mod 32 and r3 = x mod 3, returns x mod 96.
#[inline(always)]
pub const fn reconstruct(r32: u32, r3: u32) -> u32 {
    let r32_mod3 = r32 % 3; // Could use mod3::mod3_table if r32 < 96
                            // diff = (r3 - r32_mod3 + 3) mod 3  (add 3 to ensure positive)
    let diff = (r3 + 3 - r32_mod3) % 3;
    // k = (diff × 2) mod 3
    let k = (diff * CRT_COEFF_32_INV_MOD_3) % 3;
    // result = r32 + 32 × k
    r32 + 32 * k
}

/// CRT reconstruction for multiplication result
///
/// Given a, b in [0, 95], computes (a × b) mod 96 using CRT.
#[inline(always)]
pub const fn mult_via_crt(a: u32, b: u32) -> u32 {
    let product = a * b; // max 9025

    // Mod-32 component (pure bitwise)
    let r32 = product & 31;

    // Mod-3 component
    let a3 = a % 3;
    let b3 = b % 3;
    let r3 = (a3 * b3) % 3;

    // Reconstruct
    reconstruct(r32, r3)
}

#[cfg(target_arch = "x86_64")]
pub mod avx2 {
    use super::super::{mod3, mod32};
    use super::*;

    /// CRT reconstruction for 8 elements
    ///
    /// Given `r32\[i\] = x\[i\] mod 32` and `r3\[i\] = x\[i\] mod 3`, returns `x\[i\] mod 96`.
    ///
    /// # Safety
    ///
    /// The caller must ensure that the `avx2` CPU feature is available on the
    /// target platform. This function uses AVX2 SIMD instructions which will
    /// cause undefined behavior if executed on a CPU without AVX2 support.
    #[inline]
    #[target_feature(enable = "avx2")]
    pub unsafe fn reconstruct_8(r32: __m256i, r3: __m256i) -> __m256i {
        let three = _mm256_set1_epi32(3);

        // r32_mod3 = r32 mod 3 (r32 is in [0, 31], so use mod3_8)
        let r32_mod3 = mod3::avx2::mod3_8(r32);

        // diff = (r3 - r32_mod3 + 3) mod 3
        // r3 is in [0, 2], r32_mod3 is in [0, 2], so diff_raw is in [-2, 2]
        // diff_pos is in [1, 5], so mod3_small_8 works
        let diff_raw = _mm256_sub_epi32(r3, r32_mod3);
        let diff_pos = _mm256_add_epi32(diff_raw, three);
        let diff = mod3::avx2::mod3_small_8(diff_pos);

        // k = (diff × 2) mod 3
        // diff is in [0, 2], so k_raw is in [0, 4], mod3_small_8 works
        let k_raw = _mm256_slli_epi32(diff, 1); // × 2 via shift
        let k = mod3::avx2::mod3_small_8(k_raw);

        // result = r32 + 32 × k
        // r32 is in [0, 31], k is in [0, 2], so result is in [0, 95]
        let k_times_32 = _mm256_slli_epi32(k, 5); // × 32 via shift
        _mm256_add_epi32(r32, k_times_32)
    }

    /// Full CRT multiplication for 8 elements
    ///
    /// Computes `(a\[i\] × b\[i\]) mod 96` using CRT decomposition.
    ///
    /// # Safety
    ///
    /// The caller must ensure that the `avx2` CPU feature is available on the
    /// target platform. This function uses AVX2 SIMD instructions which will
    /// cause undefined behavior if executed on a CPU without AVX2 support.
    #[inline]
    #[target_feature(enable = "avx2")]
    pub unsafe fn mult_crt_8(a: __m256i, b: __m256i) -> __m256i {
        // Full product (max 95×95 = 9025)
        let product = _mm256_mullo_epi32(a, b);

        // Mod-32 component (pure bitwise)
        let r32 = mod32::avx2::project_mod32_8(product);

        // Mod-3 components
        let a3 = mod3::avx2::mod3_8(a);
        let b3 = mod3::avx2::mod3_8(b);
        let r3 = mod3::avx2::mul_mod3_8(a3, b3);

        // Reconstruct
        reconstruct_8(r32, r3)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::hierarchy::level1_constants::RESONANCE_COUNT;

    #[test]
    fn test_reconstruct_exhaustive() {
        // Verify CRT reconstruction for all possible (r32, r3) pairs
        for x in 0..RESONANCE_COUNT {
            let r32 = x % 32;
            let r3 = x % 3;
            assert_eq!(
                reconstruct(r32, r3),
                x,
                "CRT reconstruction failed for x={} (r32={}, r3={})",
                x,
                r32,
                r3
            );
        }
    }

    #[test]
    fn test_mult_via_crt() {
        // Verify CRT multiplication matches direct computation
        for a in 0..RESONANCE_COUNT {
            for b in 0..RESONANCE_COUNT {
                let expected = (a * b) % RESONANCE_COUNT;
                let result = mult_via_crt(a, b);
                assert_eq!(
                    result, expected,
                    "CRT mult failed for {}×{}: got {}, expected {}",
                    a, b, result, expected
                );
            }
        }
    }

    #[test]
    #[cfg(target_arch = "x86_64")]
    fn test_reconstruct_simd() {
        if !is_x86_feature_detected!("avx2") {
            return;
        }

        unsafe {
            // Test values with known CRT decompositions
            let r32 = _mm256_setr_epi32(0, 1, 31, 0, 31, 16, 8, 24);
            let r3 = _mm256_setr_epi32(0, 1, 2, 2, 0, 1, 2, 0);

            let result = avx2::reconstruct_8(r32, r3);

            let mut out = [0i32; 8];
            _mm256_storeu_si256(out.as_mut_ptr() as *mut __m256i, result);

            // Verify each result
            for i in 0..8 {
                let r32_i = [0, 1, 31, 0, 31, 16, 8, 24][i] as u32;
                let r3_i = [0, 1, 2, 2, 0, 1, 2, 0][i] as u32;
                let expected = reconstruct(r32_i, r3_i);
                assert_eq!(
                    out[i] as u32, expected,
                    "SIMD reconstruct failed at {}: got {}, expected {}",
                    i, out[i], expected
                );
            }
        }
    }

    #[test]
    #[cfg(target_arch = "x86_64")]
    fn test_mult_crt_simd() {
        if !is_x86_feature_detected!("avx2") {
            return;
        }

        unsafe {
            let a = _mm256_setr_epi32(0, 1, 95, 48, 17, 32, 64, 50);
            let b = _mm256_setr_epi32(1, 95, 95, 2, 5, 3, 2, 50);

            let result = avx2::mult_crt_8(a, b);

            let mut out = [0i32; 8];
            _mm256_storeu_si256(out.as_mut_ptr() as *mut __m256i, result);

            let a_vals = [0, 1, 95, 48, 17, 32, 64, 50];
            let b_vals = [1, 95, 95, 2, 5, 3, 2, 50];

            for i in 0..8 {
                let expected = ((a_vals[i] as u32) * (b_vals[i] as u32)) % 96;
                assert_eq!(
                    out[i] as u32, expected,
                    "SIMD CRT mult failed at {}: {}×{} got {}, expected {}",
                    i, a_vals[i], b_vals[i], out[i], expected
                );
            }
        }
    }
}
