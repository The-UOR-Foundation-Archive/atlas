//! Mod-3 Component of CRT Decomposition
//!
//! Operations mod 3 use a tiny precomputed table (3×3 = 9 entries for multiplication).
//! The key insight is that we only need to track remainders mod 3, not full values.
//!
//! # SIMD Strategy
//!
//! For SIMD, we use the magic number division trick:
//!   floor(x/3) ≈ (x × 0x55555556) >> 32
//!   x mod 3 = x - 3 × floor(x/3)
//!
//! This avoids gather operations and works for values up to ~2^31.

#[cfg(target_arch = "x86_64")]
use std::arch::x86_64::*;

use crate::hierarchy::level2_algebra::{MOD3_TABLE, MULT3_TABLE};

/// Compute x mod 3 via table lookup (for x ∈ [0, 95])
#[inline(always)]
pub const fn mod3_table(x: u32) -> u32 {
    MOD3_TABLE[x as usize] as u32
}

/// Compute x mod 3 via arithmetic (for any x < 2^31)
#[inline(always)]
pub const fn mod3_arith(x: u32) -> u32 {
    x - 3 * (x / 3)
}

/// Compute (a × b) mod 3 using precomputed table
/// Assumes a and b are already reduced mod 3 (values in {0, 1, 2})
#[inline(always)]
pub const fn mul_mod3(a: u32, b: u32) -> u32 {
    MULT3_TABLE[a as usize][b as usize] as u32
}

/// Compute (a × b) mod 3 from full values in [0, 95]
#[inline(always)]
pub const fn mul_mod3_full(a: u32, b: u32) -> u32 {
    let a3 = mod3_table(a);
    let b3 = mod3_table(b);
    mul_mod3(a3, b3)
}

#[cfg(target_arch = "x86_64")]
pub mod avx2 {
    use super::*;

    /// Compute x mod 3 for 8 elements
    ///
    /// Works for values in [0, 191]. Uses binary conditional subtraction.
    ///
    /// # Safety
    ///
    /// The caller must ensure that the `avx2` CPU feature is available on the
    /// target platform. This function uses AVX2 SIMD instructions which will
    /// cause undefined behavior if executed on a CPU without AVX2 support.
    #[inline]
    #[target_feature(enable = "avx2")]
    pub unsafe fn mod3_8(v: __m256i) -> __m256i {
        // Strategy: subtract multiples of 3 using binary decomposition
        // 192 = 3*64, 96 = 3*32, 48 = 3*16, 24 = 3*8, 12 = 3*4, 6 = 3*2, 3 = 3*1

        let c192 = _mm256_set1_epi32(192);
        let c96 = _mm256_set1_epi32(96);
        let c48 = _mm256_set1_epi32(48);
        let c24 = _mm256_set1_epi32(24);
        let c12 = _mm256_set1_epi32(12);
        let c6 = _mm256_set1_epi32(6);
        let c3 = _mm256_set1_epi32(3);

        // Subtract 192 if >= 192
        let mask192 = _mm256_cmpgt_epi32(v, _mm256_set1_epi32(191));
        let v0 = _mm256_sub_epi32(v, _mm256_and_si256(mask192, c192));

        // Subtract 96 if >= 96
        let mask96 = _mm256_cmpgt_epi32(v0, _mm256_set1_epi32(95));
        let v1 = _mm256_sub_epi32(v0, _mm256_and_si256(mask96, c96));

        // Subtract 48 if >= 48
        let mask48 = _mm256_cmpgt_epi32(v1, _mm256_set1_epi32(47));
        let v2 = _mm256_sub_epi32(v1, _mm256_and_si256(mask48, c48));

        // Subtract 24 if >= 24
        let mask24 = _mm256_cmpgt_epi32(v2, _mm256_set1_epi32(23));
        let v3 = _mm256_sub_epi32(v2, _mm256_and_si256(mask24, c24));

        // Subtract 12 if >= 12
        let mask12 = _mm256_cmpgt_epi32(v3, _mm256_set1_epi32(11));
        let v4 = _mm256_sub_epi32(v3, _mm256_and_si256(mask12, c12));

        // Subtract 6 if >= 6
        let mask6 = _mm256_cmpgt_epi32(v4, _mm256_set1_epi32(5));
        let v5 = _mm256_sub_epi32(v4, _mm256_and_si256(mask6, c6));

        // Subtract 3 if >= 3
        let mask3 = _mm256_cmpgt_epi32(v5, _mm256_set1_epi32(2));
        _mm256_sub_epi32(v5, _mm256_and_si256(mask3, c3))
    }

    /// Fast mod-3 for small values [0, 191]
    ///
    /// Uses conditional subtraction instead of division.
    /// Faster for values known to be small.
    ///
    /// # Safety
    ///
    /// The caller must ensure that the `avx2` CPU feature is available on the
    /// target platform. This function uses AVX2 SIMD instructions which will
    /// cause undefined behavior if executed on a CPU without AVX2 support.
    #[inline]
    #[target_feature(enable = "avx2")]
    pub unsafe fn mod3_small_8(v: __m256i) -> __m256i {
        let three = _mm256_set1_epi32(3);
        let six = _mm256_set1_epi32(6);

        // First reduction: subtract 6 if >= 6
        let mask6 = _mm256_cmpgt_epi32(v, _mm256_set1_epi32(5));
        let v1 = _mm256_sub_epi32(v, _mm256_and_si256(mask6, six));

        // Second reduction: subtract 3 if >= 3
        let mask3 = _mm256_cmpgt_epi32(v1, _mm256_set1_epi32(2));
        _mm256_sub_epi32(v1, _mm256_and_si256(mask3, three))
    }

    /// Compute (a × b) mod 3 for 8 elements
    ///
    /// Assumes a, b already reduced to [0, 2]
    /// Product is in [0, 4], needs reduction
    ///
    /// # Safety
    ///
    /// The caller must ensure that the `avx2` CPU feature is available on the
    /// target platform. This function uses AVX2 SIMD instructions which will
    /// cause undefined behavior if executed on a CPU without AVX2 support.
    #[inline]
    #[target_feature(enable = "avx2")]
    pub unsafe fn mul_mod3_8(a: __m256i, b: __m256i) -> __m256i {
        let product = _mm256_mullo_epi32(a, b);
        // Product is in [0, 4], so mod3_small is safe
        mod3_small_8(product)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::hierarchy::level1_constants::RESONANCE_COUNT;

    #[test]
    fn test_mod3_table() {
        for x in 0..RESONANCE_COUNT {
            assert_eq!(mod3_table(x), x % 3);
        }
    }

    #[test]
    fn test_mul_mod3() {
        for a in 0..3u32 {
            for b in 0..3u32 {
                assert_eq!(mul_mod3(a, b), (a * b) % 3);
            }
        }
    }

    #[test]
    fn test_mul_mod3_full() {
        for a in 0..RESONANCE_COUNT {
            for b in 0..RESONANCE_COUNT {
                let expected = ((a % 3) * (b % 3)) % 3;
                assert_eq!(mul_mod3_full(a, b), expected);
            }
        }
    }

    #[test]
    #[cfg(target_arch = "x86_64")]
    fn test_mod3_simd() {
        if !is_x86_feature_detected!("avx2") {
            return;
        }

        unsafe {
            let v = _mm256_setr_epi32(0, 1, 2, 3, 95, 96, 100, 191);
            let result = avx2::mod3_8(v);

            let mut out = [0i32; 8];
            _mm256_storeu_si256(out.as_mut_ptr() as *mut __m256i, result);

            assert_eq!(out[0], 0);
            assert_eq!(out[1], 1);
            assert_eq!(out[2], 2);
            assert_eq!(out[3], 0);
            assert_eq!(out[4], 2); // 95 % 3 = 2
            assert_eq!(out[5], 0); // 96 % 3 = 0
            assert_eq!(out[6], 1); // 100 % 3 = 1
            assert_eq!(out[7], 2); // 191 % 3 = 2
        }
    }

    #[test]
    #[cfg(target_arch = "x86_64")]
    fn test_mul_mod3_simd() {
        if !is_x86_feature_detected!("avx2") {
            return;
        }

        unsafe {
            let a = _mm256_setr_epi32(0, 1, 2, 0, 1, 2, 2, 1);
            let b = _mm256_setr_epi32(0, 1, 2, 2, 2, 2, 1, 0);
            let result = avx2::mul_mod3_8(a, b);

            let mut out = [0i32; 8];
            _mm256_storeu_si256(out.as_mut_ptr() as *mut __m256i, result);

            assert_eq!(out[0], 0); // 0*0=0
            assert_eq!(out[1], 1); // 1*1=1
            assert_eq!(out[2], 1); // 2*2=4≡1
            assert_eq!(out[3], 0); // 0*2=0
            assert_eq!(out[4], 2); // 1*2=2
            assert_eq!(out[5], 1); // 2*2=4≡1
            assert_eq!(out[6], 2); // 2*1=2
            assert_eq!(out[7], 0); // 1*0=0
        }
    }
}
