//! Structure-of-Arrays (SoA) CRT Matrix
//!
//! Separates r32 and r3 components into contiguous arrays for:
//! - Better cache utilization: r32 ops don't touch r3 memory
//! - Better SIMD efficiency: 32 u8 elements per AVX2 register
//! - Better prefetching: sequential access patterns
//!
//! # Cosmos Derivation
//!
//! ```text
//! AoS (Array-of-Structures):   [r32_0, r3_0, r32_1, r3_1, ...]
//! SoA (Structure-of-Arrays):   [r32_0, r32_1, ...] [r3_0, r3_1, ...]
//!
//! For r32 operations (bitwise AND): only touch r32 array
//! For r3 operations (mod 3): only touch r3 array
//! ```

use crate::atlas_core::crt::ResCRT;

#[cfg(target_arch = "x86_64")]
use std::arch::x86_64::*;

/// Structure-of-Arrays CRT matrix representation
///
/// Stores r32 and r3 components in separate contiguous arrays.
/// This allows SIMD operations to process 32 elements at a time
/// (vs 16 for AoS layout).
#[derive(Clone, Debug)]
pub struct CRTMatrixSoA {
    /// Mod-32 components (OCTONION_DIM derived)
    pub r32: Vec<u8>,
    /// Mod-3 components (TRIALITY derived)
    pub r3: Vec<u8>,
    /// Number of rows
    pub rows: usize,
    /// Number of columns
    pub cols: usize,
}

impl CRTMatrixSoA {
    /// Create a new SoA matrix filled with zeros
    #[inline]
    pub fn zeros(rows: usize, cols: usize) -> Self {
        let size = rows * cols;
        Self {
            r32: vec![0u8; size],
            r3: vec![0u8; size],
            rows,
            cols,
        }
    }

    /// Create from AoS ResCRT slice
    #[inline]
    pub fn from_aos(aos: &[ResCRT], rows: usize, cols: usize) -> Self {
        debug_assert_eq!(aos.len(), rows * cols);
        let size = rows * cols;

        let mut r32 = Vec::with_capacity(size);
        let mut r3 = Vec::with_capacity(size);

        for crt in aos {
            r32.push(crt.r32);
            r3.push(crt.r3);
        }

        Self {
            r32,
            r3,
            rows,
            cols,
        }
    }

    /// Convert back to AoS ResCRT vector
    #[inline]
    pub fn to_aos(&self) -> Vec<ResCRT> {
        let size = self.rows * self.cols;
        let mut aos = Vec::with_capacity(size);

        for i in 0..size {
            aos.push(ResCRT::new(self.r32[i], self.r3[i]));
        }

        aos
    }

    /// Get element at (row, col)
    #[inline]
    pub fn get(&self, row: usize, col: usize) -> ResCRT {
        let idx = row * self.cols + col;
        ResCRT::new(self.r32[idx], self.r3[idx])
    }

    /// Set element at (row, col)
    #[inline]
    pub fn set(&mut self, row: usize, col: usize, val: ResCRT) {
        let idx = row * self.cols + col;
        self.r32[idx] = val.r32;
        self.r3[idx] = val.r3;
    }

    /// Get row slice for r32 component
    #[inline]
    pub fn row_r32(&self, row: usize) -> &[u8] {
        let start = row * self.cols;
        &self.r32[start..start + self.cols]
    }

    /// Get row slice for r3 component
    #[inline]
    pub fn row_r3(&self, row: usize) -> &[u8] {
        let start = row * self.cols;
        &self.r3[start..start + self.cols]
    }

    /// Get mutable row slice for r32 component
    #[inline]
    pub fn row_r32_mut(&mut self, row: usize) -> &mut [u8] {
        let start = row * self.cols;
        &mut self.r32[start..start + self.cols]
    }

    /// Get mutable row slice for r3 component
    #[inline]
    pub fn row_r3_mut(&mut self, row: usize) -> &mut [u8] {
        let start = row * self.cols;
        &mut self.r3[start..start + self.cols]
    }

    /// Total number of elements
    #[inline]
    pub fn len(&self) -> usize {
        self.rows * self.cols
    }

    /// Check if empty
    #[inline]
    pub fn is_empty(&self) -> bool {
        self.len() == 0
    }
}

/// SoA FMA batch: target += a * k (all SoA)
///
/// Optimized for separate r32/r3 processing.
#[inline]
pub fn fma_soa_batch(
    target_r32: &mut [u8],
    target_r3: &mut [u8],
    a_r32: &[u8],
    a_r3: &[u8],
    k_r32: u8,
    k_r3: u8,
) {
    debug_assert_eq!(target_r32.len(), a_r32.len());
    debug_assert_eq!(target_r3.len(), a_r3.len());
    debug_assert_eq!(target_r32.len(), target_r3.len());

    #[cfg(target_arch = "x86_64")]
    {
        if is_x86_feature_detected!("avx2") {
            unsafe {
                fma_soa_batch_avx2(target_r32, target_r3, a_r32, a_r3, k_r32, k_r3);
            }
            return;
        }
    }

    // Scalar fallback
    fma_soa_batch_scalar(target_r32, target_r3, a_r32, a_r3, k_r32, k_r3);
}

/// AVX2 implementation of SoA FMA
///
/// Processes 32 u8 elements per register (vs 16 for AoS).
#[cfg(target_arch = "x86_64")]
#[target_feature(enable = "avx2")]
unsafe fn fma_soa_batch_avx2(
    target_r32: &mut [u8],
    target_r3: &mut [u8],
    a_r32: &[u8],
    a_r3: &[u8],
    k_r32: u8,
    k_r3: u8,
) {
    let n = target_r32.len();
    const LANES: usize = 32; // 32 u8 per AVX2 register

    // Dispatch based on k_r3 at outer level
    match k_r3 {
        0 => fma_soa_r3_zero_native(target_r32, a_r32, k_r32, n, LANES),
        1 => fma_soa_r3_one_native(target_r32, target_r3, a_r32, a_r3, k_r32, n, LANES),
        2 => fma_soa_r3_two_native(target_r32, target_r3, a_r32, a_r3, k_r32, n, LANES),
        _ => unreachable!(),
    }
}

/// LUT for mod-3 addition: input [0,4] → output [0,2]
/// Cosmos derivation: TRIALITY = 3 encodes exactly 5 possible sums
#[cfg(target_arch = "x86_64")]
const MOD3_ADD_LUT: [u8; 16] = [0, 1, 2, 0, 1, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0];

/// Native u8 multiplication for r32 component
/// Uses even/odd byte interleaving to do 32 u8 multiplications in one pass
///
/// Cosmos justification: OCTONION_DIM = 8 → 2^5 = 32 → r32 ∈ [0,31]
/// 5-bit × 5-bit = 10-bit max, AND with 31 = 5 bits
#[cfg(target_arch = "x86_64")]
#[inline]
#[target_feature(enable = "avx2")]
unsafe fn mul_u8_mod32_native(a: __m256i, k: u8) -> __m256i {
    let mask_lo = _mm256_set1_epi16(0x00FF_u16 as i16);
    let mask_31 = _mm256_set1_epi16(31);

    // Even bytes (positions 0, 2, 4, ...)
    let a_even = _mm256_and_si256(a, mask_lo);
    let k_even = _mm256_set1_epi16(k as i16);
    let prod_even = _mm256_mullo_epi16(a_even, k_even);
    let result_even = _mm256_and_si256(prod_even, mask_31);

    // Odd bytes (positions 1, 3, 5, ...)
    let a_odd = _mm256_srli_epi16(a, 8);
    let prod_odd = _mm256_mullo_epi16(a_odd, k_even);
    let result_odd = _mm256_slli_epi16(_mm256_and_si256(prod_odd, mask_31), 8);

    _mm256_or_si256(result_even, result_odd)
}

/// Native u8 addition mod 32
#[cfg(target_arch = "x86_64")]
#[inline]
#[target_feature(enable = "avx2")]
unsafe fn add_u8_mod32_native(a: __m256i, b: __m256i) -> __m256i {
    let mask_lo = _mm256_set1_epi16(0x00FF_u16 as i16);
    let mask_31 = _mm256_set1_epi16(31);

    // Even bytes
    let a_even = _mm256_and_si256(a, mask_lo);
    let b_even = _mm256_and_si256(b, mask_lo);
    let sum_even = _mm256_add_epi16(a_even, b_even);
    let result_even = _mm256_and_si256(sum_even, mask_31);

    // Odd bytes
    let a_odd = _mm256_srli_epi16(a, 8);
    let b_odd = _mm256_srli_epi16(b, 8);
    let sum_odd = _mm256_add_epi16(a_odd, b_odd);
    let result_odd = _mm256_slli_epi16(_mm256_and_si256(sum_odd, mask_31), 8);

    _mm256_or_si256(result_even, result_odd)
}

/// Branchless mod-3 addition using pshufb LUT
///
/// Cosmos justification: TRIALITY = 3 → sum of two [0,2] values is [0,4]
/// LUT directly encodes Z/3Z addition table
#[cfg(target_arch = "x86_64")]
#[inline]
#[target_feature(enable = "avx2")]
unsafe fn add_mod3_branchless(a: __m256i, b: __m256i) -> __m256i {
    let sum = _mm256_add_epi8(a, b);
    // Use pshufb for parallel LUT lookup (32 elements at once)
    let lut = _mm256_broadcastsi128_si256(_mm_loadu_si128(MOD3_ADD_LUT.as_ptr() as *const __m128i));
    _mm256_shuffle_epi8(lut, sum)
}

/// Native FMA for k.r3 = 0: product r3 = 0, only update r32
/// Uses native u8 operations without expansion to u16
#[cfg(target_arch = "x86_64")]
#[target_feature(enable = "avx2")]
#[inline]
unsafe fn fma_soa_r3_zero_native(
    target_r32: &mut [u8],
    a_r32: &[u8],
    k_r32: u8,
    n: usize,
    lanes: usize,
) {
    let chunks = n / lanes;

    for i in 0..chunks {
        let offset = i * lanes;
        let t_ptr = target_r32.as_mut_ptr().add(offset);
        let a_ptr = a_r32.as_ptr().add(offset);

        // Load 32 u8 values directly
        let t_r32 = _mm256_loadu_si256(t_ptr as *const __m256i);
        let a_r32_v = _mm256_loadu_si256(a_ptr as *const __m256i);

        // Native u8 multiply mod 32
        let prod = mul_u8_mod32_native(a_r32_v, k_r32);

        // Native u8 add mod 32
        let result = add_u8_mod32_native(t_r32, prod);

        _mm256_storeu_si256(t_ptr as *mut __m256i, result);
    }

    // Remainder
    let remainder_start = chunks * lanes;
    for i in remainder_start..n {
        let prod = (a_r32[i] as u16 * k_r32 as u16) & 31;
        target_r32[i] = ((target_r32[i] as u16 + prod) & 31) as u8;
    }
}

/// Native FMA for k.r3 = 1: prod_r3 = a_r3 (identity)
/// Uses native u8 operations and branchless mod-3 LUT
#[cfg(target_arch = "x86_64")]
#[target_feature(enable = "avx2")]
#[inline]
unsafe fn fma_soa_r3_one_native(
    target_r32: &mut [u8],
    target_r3: &mut [u8],
    a_r32: &[u8],
    a_r3: &[u8],
    k_r32: u8,
    n: usize,
    lanes: usize,
) {
    let chunks = n / lanes;

    for i in 0..chunks {
        let offset = i * lanes;

        // r32 update using native u8 ops
        let t32_ptr = target_r32.as_mut_ptr().add(offset);
        let a32_ptr = a_r32.as_ptr().add(offset);

        let t_r32 = _mm256_loadu_si256(t32_ptr as *const __m256i);
        let a_r32_v = _mm256_loadu_si256(a32_ptr as *const __m256i);

        let prod = mul_u8_mod32_native(a_r32_v, k_r32);
        let result_r32 = add_u8_mod32_native(t_r32, prod);
        _mm256_storeu_si256(t32_ptr as *mut __m256i, result_r32);

        // r3 update using branchless LUT: (target_r3 + a_r3) mod 3
        let t3_ptr = target_r3.as_mut_ptr().add(offset);
        let a3_ptr = a_r3.as_ptr().add(offset);

        let t_r3 = _mm256_loadu_si256(t3_ptr as *const __m256i);
        let a_r3_v = _mm256_loadu_si256(a3_ptr as *const __m256i);

        // Branchless mod-3 addition via pshufb LUT
        let result_r3 = add_mod3_branchless(t_r3, a_r3_v);

        _mm256_storeu_si256(t3_ptr as *mut __m256i, result_r3);
    }

    // Remainder
    let remainder_start = chunks * lanes;
    for i in remainder_start..n {
        let prod32 = (a_r32[i] as u16 * k_r32 as u16) & 31;
        target_r32[i] = ((target_r32[i] as u16 + prod32) & 31) as u8;

        let sum3 = target_r3[i] + a_r3[i];
        target_r3[i] = if sum3 >= 3 { sum3 - 3 } else { sum3 };
    }
}

/// LUT for k.r3=2 multiplication: (a_r3 == 0) ? 0 : (3 - a_r3)
/// Maps: 0→0, 1→2, 2→1
#[cfg(target_arch = "x86_64")]
const MULT3_BY2_LUT: [u8; 16] = [0, 2, 1, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0];

/// Native FMA for k.r3 = 2: prod_r3 = (a_r3 == 0) ? 0 : (3 - a_r3)
/// Uses native u8 operations and branchless LUTs
#[cfg(target_arch = "x86_64")]
#[target_feature(enable = "avx2")]
#[inline]
unsafe fn fma_soa_r3_two_native(
    target_r32: &mut [u8],
    target_r3: &mut [u8],
    a_r32: &[u8],
    a_r3: &[u8],
    k_r32: u8,
    n: usize,
    lanes: usize,
) {
    let chunks = n / lanes;

    // Preload LUTs
    let mult3_lut =
        _mm256_broadcastsi128_si256(_mm_loadu_si128(MULT3_BY2_LUT.as_ptr() as *const __m128i));
    let mod3_lut =
        _mm256_broadcastsi128_si256(_mm_loadu_si128(MOD3_ADD_LUT.as_ptr() as *const __m128i));

    for i in 0..chunks {
        let offset = i * lanes;

        // r32 update using native u8 ops
        let t32_ptr = target_r32.as_mut_ptr().add(offset);
        let a32_ptr = a_r32.as_ptr().add(offset);

        let t_r32 = _mm256_loadu_si256(t32_ptr as *const __m256i);
        let a_r32_v = _mm256_loadu_si256(a32_ptr as *const __m256i);

        let prod = mul_u8_mod32_native(a_r32_v, k_r32);
        let result_r32 = add_u8_mod32_native(t_r32, prod);
        _mm256_storeu_si256(t32_ptr as *mut __m256i, result_r32);

        // r3 update: prod_r3 = LUT[a_r3] where LUT = [0, 2, 1]
        let t3_ptr = target_r3.as_mut_ptr().add(offset);
        let a3_ptr = a_r3.as_ptr().add(offset);

        let t_r3 = _mm256_loadu_si256(t3_ptr as *const __m256i);
        let a_r3_v = _mm256_loadu_si256(a3_ptr as *const __m256i);

        // Use pshufb for ×2 mod 3 lookup (branchless)
        let prod_r3 = _mm256_shuffle_epi8(mult3_lut, a_r3_v);

        // Add to target using mod-3 LUT
        let sum3 = _mm256_add_epi8(t_r3, prod_r3);
        let result_r3 = _mm256_shuffle_epi8(mod3_lut, sum3);

        _mm256_storeu_si256(t3_ptr as *mut __m256i, result_r3);
    }

    // Remainder
    let remainder_start = chunks * lanes;
    for i in remainder_start..n {
        let prod32 = (a_r32[i] as u16 * k_r32 as u16) & 31;
        target_r32[i] = ((target_r32[i] as u16 + prod32) & 31) as u8;

        let prod_r3 = if a_r3[i] == 0 { 0 } else { 3 - a_r3[i] };
        let sum3 = target_r3[i] + prod_r3;
        target_r3[i] = if sum3 >= 3 { sum3 - 3 } else { sum3 };
    }
}

/// Scalar fallback for SoA FMA
fn fma_soa_batch_scalar(
    target_r32: &mut [u8],
    target_r3: &mut [u8],
    a_r32: &[u8],
    a_r3: &[u8],
    k_r32: u8,
    k_r3: u8,
) {
    for i in 0..target_r32.len() {
        // r32: (a * k) & 31
        let prod32 = (a_r32[i] as u16 * k_r32 as u16) & 31;
        target_r32[i] = ((target_r32[i] as u16 + prod32) & 31) as u8;

        // r3: MULT3[a][k]
        let prod_r3 = match k_r3 {
            0 => 0,
            1 => a_r3[i],
            2 => {
                if a_r3[i] == 0 {
                    0
                } else {
                    3 - a_r3[i]
                }
            }
            _ => unreachable!(),
        };
        let sum3 = target_r3[i] + prod_r3;
        target_r3[i] = if sum3 >= 3 { sum3 - 3 } else { sum3 };
    }
}

/// SoA matmul: C = A × B
///
/// All matrices in SoA format.
/// SoA matrix multiplication with 4× loop unrolling
///
/// Uses 32-lane SIMD operations (vs 16-lane for AoS) for 2× parallelism.
/// 4× unrolled k-loop reduces branch overhead by 75%.
///
/// Generic over `ComputeBackend` for API consistency. Note that SoA operations
/// use their own optimized path with runtime platform detection via `fma_soa_batch`,
/// which operates on raw u8 slices rather than ResCRT types.
pub fn matmul_soa<B: crate::backend::ComputeBackend>(
    _backend: &B,
    c: &mut CRTMatrixSoA,
    a: &CRTMatrixSoA,
    b: &CRTMatrixSoA,
) {
    let m = a.rows;
    let k = a.cols;
    let n = b.cols;

    debug_assert_eq!(a.cols, b.rows);
    debug_assert_eq!(c.rows, m);
    debug_assert_eq!(c.cols, n);

    // Zero output
    c.r32.iter_mut().for_each(|x| *x = 0);
    c.r3.iter_mut().for_each(|x| *x = 0);

    // 4× unrolled k-loop
    let k4 = k / 4 * 4;

    // Row-scalar FMA pattern with 4× unrolling
    for i in 0..m {
        let c_row_start = i * n;
        let a_row_start = i * k;

        // Process 4 k-values per iteration (reduces loop overhead by 75%)
        for kk in (0..k4).step_by(4) {
            let a0_r32 = a.r32[a_row_start + kk];
            let a0_r3 = a.r3[a_row_start + kk];
            let a1_r32 = a.r32[a_row_start + kk + 1];
            let a1_r3 = a.r3[a_row_start + kk + 1];
            let a2_r32 = a.r32[a_row_start + kk + 2];
            let a2_r3 = a.r3[a_row_start + kk + 2];
            let a3_r32 = a.r32[a_row_start + kk + 3];
            let a3_r3 = a.r3[a_row_start + kk + 3];

            let b0_start = kk * n;
            let b1_start = (kk + 1) * n;
            let b2_start = (kk + 2) * n;
            let b3_start = (kk + 3) * n;

            // 4× FMA in sequence
            fma_soa_batch(
                &mut c.r32[c_row_start..c_row_start + n],
                &mut c.r3[c_row_start..c_row_start + n],
                &b.r32[b0_start..b0_start + n],
                &b.r3[b0_start..b0_start + n],
                a0_r32,
                a0_r3,
            );
            fma_soa_batch(
                &mut c.r32[c_row_start..c_row_start + n],
                &mut c.r3[c_row_start..c_row_start + n],
                &b.r32[b1_start..b1_start + n],
                &b.r3[b1_start..b1_start + n],
                a1_r32,
                a1_r3,
            );
            fma_soa_batch(
                &mut c.r32[c_row_start..c_row_start + n],
                &mut c.r3[c_row_start..c_row_start + n],
                &b.r32[b2_start..b2_start + n],
                &b.r3[b2_start..b2_start + n],
                a2_r32,
                a2_r3,
            );
            fma_soa_batch(
                &mut c.r32[c_row_start..c_row_start + n],
                &mut c.r3[c_row_start..c_row_start + n],
                &b.r32[b3_start..b3_start + n],
                &b.r3[b3_start..b3_start + n],
                a3_r32,
                a3_r3,
            );
        }

        // Remainder
        for kk in k4..k {
            let a_ik_r32 = a.r32[a_row_start + kk];
            let a_ik_r3 = a.r3[a_row_start + kk];
            let b_row_start = kk * n;

            fma_soa_batch(
                &mut c.r32[c_row_start..c_row_start + n],
                &mut c.r3[c_row_start..c_row_start + n],
                &b.r32[b_row_start..b_row_start + n],
                &b.r3[b_row_start..b_row_start + n],
                a_ik_r32,
                a_ik_r3,
            );
        }
    }
}

#[cfg(test)]
#[allow(clippy::needless_range_loop)]
mod tests {
    use super::*;
    use crate::atlas_core::generated::RESONANCE_COUNT;

    #[test]
    fn test_soa_from_aos_roundtrip() {
        let aos: Vec<ResCRT> = (0..96).map(ResCRT::from_val).collect();
        let soa = CRTMatrixSoA::from_aos(&aos, 8, 12);
        let recovered = soa.to_aos();

        for (i, (orig, rec)) in aos.iter().zip(recovered.iter()).enumerate() {
            assert_eq!(orig.to_val(), rec.to_val(), "Mismatch at index {}", i);
        }
    }

    #[test]
    fn test_fma_soa_batch() {
        let n = 100;
        let a_r32: Vec<u8> = (0..n).map(|i| (i as u8) & 31).collect();
        let a_r3: Vec<u8> = (0..n).map(|i| (i as u8) % 3).collect();
        let k = ResCRT::from_val(7);

        let mut target_r32 = vec![10u8; n];
        let mut target_r3 = vec![1u8; n];

        // Expected result
        let mut expected_r32 = vec![10u8; n];
        let mut expected_r3 = vec![1u8; n];
        for i in 0..n {
            let a = ResCRT::new(a_r32[i], a_r3[i]);
            let t = ResCRT::new(expected_r32[i], expected_r3[i]);
            let result = t.add(a.mul(k));
            expected_r32[i] = result.r32;
            expected_r3[i] = result.r3;
        }

        fma_soa_batch(&mut target_r32, &mut target_r3, &a_r32, &a_r3, k.r32, k.r3);

        for i in 0..n {
            assert_eq!(
                target_r32[i], expected_r32[i],
                "r32 mismatch at {}: got {}, expected {}",
                i, target_r32[i], expected_r32[i]
            );
            assert_eq!(
                target_r3[i], expected_r3[i],
                "r3 mismatch at {}: got {}, expected {}",
                i, target_r3[i], expected_r3[i]
            );
        }
    }

    #[test]
    fn test_matmul_soa() {
        use crate::backend::ScalarBackend;

        let (m, k, n) = (8, 8, 8);

        // Create test matrices
        let a_aos: Vec<ResCRT> = (0..m * k)
            .map(|i| ResCRT::from_val(((i as u32 * 13 + 17) * 31) % RESONANCE_COUNT as u32))
            .collect();
        let b_aos: Vec<ResCRT> = (0..k * n)
            .map(|i| ResCRT::from_val(((i as u32 * 37 + 23) * 17) % RESONANCE_COUNT as u32))
            .collect();

        let a_soa = CRTMatrixSoA::from_aos(&a_aos, m, k);
        let b_soa = CRTMatrixSoA::from_aos(&b_aos, k, n);
        let mut c_soa = CRTMatrixSoA::zeros(m, n);

        matmul_soa(&ScalarBackend, &mut c_soa, &a_soa, &b_soa);

        // Reference calculation
        let mut expected = vec![0u32; m * n];
        for i in 0..m {
            for j in 0..n {
                let mut sum = 0u64;
                for kk in 0..k {
                    let a_val = a_aos[i * k + kk].to_val() as u64;
                    let b_val = b_aos[kk * n + j].to_val() as u64;
                    sum += a_val * b_val;
                }
                expected[i * n + j] = (sum % RESONANCE_COUNT as u64) as u32;
            }
        }

        // Verify
        let c_aos = c_soa.to_aos();
        for i in 0..m * n {
            assert_eq!(
                c_aos[i].to_val(),
                expected[i],
                "Mismatch at {}: got {}, expected {}",
                i,
                c_aos[i].to_val(),
                expected[i]
            );
        }
    }
}
