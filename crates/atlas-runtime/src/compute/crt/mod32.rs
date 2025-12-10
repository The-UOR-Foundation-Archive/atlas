//! Mod-32 Component of CRT Decomposition
//!
//! All operations in this module are pure bitwise - no division, no lookup.
//! This is possible because 32 = 2^5 is a power of 2.
//!
//! # SIMD Vectorization
//!
//! The bitwise AND operation vectorizes perfectly:
//! - AVX2: 8 × 32-bit operations per instruction
//! - AVX-512: 16 × 32-bit operations per instruction
//!
//! This is the "free" part of CRT decomposition.

#[cfg(target_arch = "x86_64")]
use std::arch::x86_64::*;

use crate::hierarchy::level2_algebra::MOD32_MASK;

/// Compute x mod 32 (scalar)
#[inline(always)]
pub const fn mod32(x: u32) -> u32 {
    x & MOD32_MASK
}

/// Compute (a × b) mod 32 (scalar)
#[inline(always)]
pub const fn mul_mod32(a: u32, b: u32) -> u32 {
    (a * b) & MOD32_MASK
}

/// Compute (a + b) mod 32 (scalar)
#[inline(always)]
pub const fn add_mod32(a: u32, b: u32) -> u32 {
    (a + b) & MOD32_MASK
}

#[cfg(target_arch = "x86_64")]
pub mod avx2 {
    use super::*;

    /// SIMD constant for mod-32 mask
    ///
    /// # Safety
    ///
    /// The caller must ensure that the `avx2` CPU feature is available on the
    /// target platform. This function uses AVX2 SIMD instructions which will
    /// cause undefined behavior if executed on a CPU without AVX2 support.
    #[inline]
    #[target_feature(enable = "avx2")]
    pub unsafe fn mask32() -> __m256i {
        _mm256_set1_epi32(MOD32_MASK as i32)
    }

    /// Project to mod-32: v & 31 (8 elements)
    ///
    /// # Safety
    ///
    /// The caller must ensure that the `avx2` CPU feature is available on the
    /// target platform. This function uses AVX2 SIMD instructions which will
    /// cause undefined behavior if executed on a CPU without AVX2 support.
    #[inline]
    #[target_feature(enable = "avx2")]
    pub unsafe fn project_mod32_8(v: __m256i) -> __m256i {
        _mm256_and_si256(v, mask32())
    }

    /// Compute (a × b) mod 32 for 8 elements
    /// This is just: multiply then AND with 31
    ///
    /// # Safety
    ///
    /// The caller must ensure that the `avx2` CPU feature is available on the
    /// target platform. This function uses AVX2 SIMD instructions which will
    /// cause undefined behavior if executed on a CPU without AVX2 support.
    #[inline]
    #[target_feature(enable = "avx2")]
    pub unsafe fn mul_mod32_8(a: __m256i, b: __m256i) -> __m256i {
        let product = _mm256_mullo_epi32(a, b);
        _mm256_and_si256(product, mask32())
    }

    /// Compute (a + b) mod 32 for 8 elements
    ///
    /// # Safety
    ///
    /// The caller must ensure that the `avx2` CPU feature is available on the
    /// target platform. This function uses AVX2 SIMD instructions which will
    /// cause undefined behavior if executed on a CPU without AVX2 support.
    #[inline]
    #[target_feature(enable = "avx2")]
    pub unsafe fn add_mod32_8(a: __m256i, b: __m256i) -> __m256i {
        let sum = _mm256_add_epi32(a, b);
        _mm256_and_si256(sum, mask32())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_mod32_scalar() {
        for x in 0..1000u32 {
            assert_eq!(mod32(x), x % 32);
        }
    }

    #[test]
    fn test_mul_mod32_scalar() {
        for a in 0..96u32 {
            for b in 0..96u32 {
                assert_eq!(mul_mod32(a, b), (a * b) % 32);
            }
        }
    }

    #[test]
    #[cfg(target_arch = "x86_64")]
    fn test_mul_mod32_simd() {
        if !is_x86_feature_detected!("avx2") {
            return;
        }

        unsafe {
            let a = _mm256_setr_epi32(0, 1, 31, 32, 95, 50, 17, 63);
            let b = _mm256_setr_epi32(1, 31, 31, 2, 95, 3, 5, 7);

            let result = avx2::mul_mod32_8(a, b);

            let mut out = [0i32; 8];
            _mm256_storeu_si256(out.as_mut_ptr() as *mut __m256i, result);

            assert_eq!(out[0], 0); // (0 * 1) % 32
            assert_eq!(out[1], 31); // (1 * 31) % 32
            assert_eq!(out[2], (31 * 31) % 32);
            assert_eq!(out[3], (32 * 2) % 32);
            assert_eq!(out[4], (95 * 95) % 32);
            assert_eq!(out[5], (50 * 3) % 32);
            assert_eq!(out[6], (17 * 5) % 32);
            assert_eq!(out[7], (63 * 7) % 32);
        }
    }
}
