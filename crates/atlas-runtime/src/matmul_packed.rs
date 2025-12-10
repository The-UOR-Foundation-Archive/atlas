//! Packed CRT-Native Matrix Multiplication
//!
//! Matrix multiplication using the ultra-compact ResCRTPacked (1-byte) representation.
//! Achieves 2× SIMD throughput over AoS (32 lanes vs 16 lanes per AVX2 register).
//!
//! # Cosmos Derivation
//!
//! ```text
//! INFORMATION THEORY:
//!   RESONANCE_COUNT = 96
//!   Information content: log₂(96) = 6.585 bits
//!
//! PACKED ENCODING:
//!   r32: 5 bits (from OCTONION_DIM = 8 = 2³, extended to 2⁵ = 32)
//!   r3:  2 bits (from TRIALITY = 3)
//!   Total: 7 bits → 1 byte physical
//!
//! EFFICIENCY:
//!   ResCRTPacked: 6.585/8 = 82.3% information efficiency
//!   vs ResCRT (2 bytes): 6.585/16 = 41.2% efficiency
//!   Packed is 2× more efficient
//!
//! SIMD DENSITY:
//!   AVX2 256-bit register capacity:
//!     Packed: 32 elements (1 byte each)
//!     AoS:    16 elements (2 bytes each)
//!   Throughput gain: 2×
//! ```
//!
//! # Algorithm
//!
//! ```text
//! C[i,j] = Σₖ A[i,k] ⊗ B[k,j]  (mod RESONANCE_COUNT)
//!
//! In packed CRT form:
//! C.r32[i,j] = Σₖ (A.r32[i,k] × B.r32[k,j]) & 31
//! C.r3[i,j]  = Σₖ MULT3[A.r3[i,k]][B.r3[k,j]]  mod 3
//! ```

use crate::atlas_core::crt::ResCRT;
use crate::atlas_core::crt_packed::ResCRTPacked;
use crate::atlas_core::generated::RESONANCE_COUNT;
use crate::compute::packed_simd::fma_scalar_packed;

/// Cosmos-derived tile size: RESONANCE_COUNT for perfect axiom alignment
/// 96² × 1 byte = 9.2KB fits comfortably in L1 cache (32KB)
pub const PACKED_TILE_SIZE: usize = RESONANCE_COUNT as usize;

/// Packed CRT matrix with contiguous storage
///
/// Uses 1-byte ResCRTPacked for 2× SIMD throughput over 2-byte ResCRT.
/// Row-major layout for cache-friendly row traversal.
#[derive(Clone, Debug)]
pub struct PackedCRTMatrix {
    /// Packed data in row-major order
    pub data: Vec<ResCRTPacked>,
    /// Number of rows
    pub rows: usize,
    /// Number of columns
    pub cols: usize,
}

impl PackedCRTMatrix {
    /// Create a zero-initialized matrix
    #[inline]
    pub fn zeros(rows: usize, cols: usize) -> Self {
        Self {
            data: vec![ResCRTPacked::ZERO; rows * cols],
            rows,
            cols,
        }
    }

    /// Create from AoS (Array-of-Structures) ResCRT data
    ///
    /// Converts 2-byte ResCRT to 1-byte ResCRTPacked for 2× SIMD throughput.
    #[inline]
    pub fn from_aos(aos: &[ResCRT], rows: usize, cols: usize) -> Self {
        debug_assert_eq!(aos.len(), rows * cols);
        let data = aos.iter().map(|crt| ResCRTPacked::from_crt(*crt)).collect();
        Self { data, rows, cols }
    }

    /// Convert back to AoS (Array-of-Structures) ResCRT format
    #[inline]
    pub fn to_aos(&self) -> Vec<ResCRT> {
        self.data.iter().map(|p| p.to_crt()).collect()
    }

    /// Get a row slice
    #[inline]
    pub fn row(&self, i: usize) -> &[ResCRTPacked] {
        let start = i * self.cols;
        &self.data[start..start + self.cols]
    }

    /// Get a mutable row slice
    #[inline]
    pub fn row_mut(&mut self, i: usize) -> &mut [ResCRTPacked] {
        let start = i * self.cols;
        &mut self.data[start..start + self.cols]
    }

    /// Get element at (row, col)
    #[inline]
    pub fn get(&self, row: usize, col: usize) -> ResCRTPacked {
        self.data[row * self.cols + col]
    }

    /// Get raw pointer to row start (for prefetching)
    #[inline]
    pub fn row_ptr(&self, i: usize) -> *const ResCRTPacked {
        self.data.as_ptr().wrapping_add(i * self.cols)
    }
}

/// Pure Cosmos Packed Matmul: C = A × B with 4× loop unrolling
///
/// Uses 32-lane AVX2 SIMD for 2× throughput over AoS.
/// All operations stay in packed CRT form. No reconstruction during compute.
/// No fallbacks - this IS the cosmos implementation.
///
/// # Safety
/// Requires AVX2 support (cosmos substrate requirement)
#[cfg(target_arch = "x86_64")]
#[target_feature(enable = "avx2")]
pub unsafe fn matmul_packed(c: &mut PackedCRTMatrix, a: &PackedCRTMatrix, b: &PackedCRTMatrix) {
    let m = c.rows;
    let k_dim = a.cols;
    let n = c.cols;

    debug_assert_eq!(a.rows, m);
    debug_assert_eq!(b.rows, k_dim);
    debug_assert_eq!(b.cols, n);

    // Zero output
    c.data.iter_mut().for_each(|x| *x = ResCRTPacked::ZERO);

    // 4× unrolled inner loop (reduces loop overhead by 75%)
    let k4 = k_dim / 4 * 4;

    for i in 0..m {
        let c_row = c.row_mut(i);
        let a_row_start = i * k_dim;

        // Process 4 k-values per iteration
        for kk in (0..k4).step_by(4) {
            let a_ik0 = a.data[a_row_start + kk];
            let a_ik1 = a.data[a_row_start + kk + 1];
            let a_ik2 = a.data[a_row_start + kk + 2];
            let a_ik3 = a.data[a_row_start + kk + 3];

            let b_row0 = b.row(kk);
            let b_row1 = b.row(kk + 1);
            let b_row2 = b.row(kk + 2);
            let b_row3 = b.row(kk + 3);

            // 4× FMA in sequence (amortizes branch prediction cost)
            // Pure cosmos - no runtime checks
            fma_scalar_packed(c_row, b_row0, a_ik0);
            fma_scalar_packed(c_row, b_row1, a_ik1);
            fma_scalar_packed(c_row, b_row2, a_ik2);
            fma_scalar_packed(c_row, b_row3, a_ik3);
        }

        // Remainder
        for kk in k4..k_dim {
            let a_ik = a.data[a_row_start + kk];
            let b_row = b.row(kk);
            fma_scalar_packed(c_row, b_row, a_ik);
        }
    }
}

#[cfg(test)]
#[allow(clippy::needless_range_loop)]
mod tests {
    use super::*;

    /// Create test matrix with deterministic values
    fn create_test_matrix_packed(rows: usize, cols: usize, seed: u32) -> PackedCRTMatrix {
        let data: Vec<ResCRTPacked> = (0..rows * cols)
            .map(|i| ResCRTPacked::from_val(((i as u32 * seed + 17) * 31) % RESONANCE_COUNT))
            .collect();
        PackedCRTMatrix { data, rows, cols }
    }

    /// Reference matmul implementation using scalar values
    fn reference_matmul_packed(
        m: usize,
        k: usize,
        n: usize,
        a: &PackedCRTMatrix,
        b: &PackedCRTMatrix,
    ) -> Vec<u32> {
        let mut c = vec![0u32; m * n];

        for i in 0..m {
            for j in 0..n {
                let mut sum = 0u64;
                for kk in 0..k {
                    let a_val = a.get(i, kk).to_val() as u64;
                    let b_val = b.get(kk, j).to_val() as u64;
                    sum += a_val * b_val;
                }
                c[i * n + j] = (sum % RESONANCE_COUNT as u64) as u32;
            }
        }

        c
    }

    #[test]
    #[cfg(target_arch = "x86_64")]
    fn test_packed_matmul_small() {
        let (m, k, n) = (4, 4, 4);
        let a = create_test_matrix_packed(m, k, 13);
        let b = create_test_matrix_packed(k, n, 37);
        let mut c = PackedCRTMatrix::zeros(m, n);

        unsafe { matmul_packed(&mut c, &a, &b) };

        let expected = reference_matmul_packed(m, k, n, &a, &b);

        for i in 0..m * n {
            assert_eq!(
                c.data[i].to_val(),
                expected[i],
                "Mismatch at index {}: got {}, expected {}",
                i,
                c.data[i].to_val(),
                expected[i]
            );
        }
    }

    #[test]
    #[cfg(target_arch = "x86_64")]
    fn test_packed_matmul_arbitrary() {
        // Test arbitrary non-aligned shape (73×91×67)
        let (m, k, n) = (73, 91, 67);
        let a = create_test_matrix_packed(m, k, 7);
        let b = create_test_matrix_packed(k, n, 11);
        let mut c = PackedCRTMatrix::zeros(m, n);

        unsafe { matmul_packed(&mut c, &a, &b) };

        let expected = reference_matmul_packed(m, k, n, &a, &b);

        for i in 0..m * n {
            assert_eq!(
                c.data[i].to_val(),
                expected[i],
                "Mismatch at index {}: got {}, expected {}",
                i,
                c.data[i].to_val(),
                expected[i]
            );
        }
    }

    #[test]
    #[cfg(target_arch = "x86_64")]
    fn test_packed_matmul_medium() {
        let (m, k, n) = (64, 64, 64);
        let a = create_test_matrix_packed(m, k, 13);
        let b = create_test_matrix_packed(k, n, 37);
        let mut c = PackedCRTMatrix::zeros(m, n);

        unsafe { matmul_packed(&mut c, &a, &b) };

        let expected = reference_matmul_packed(m, k, n, &a, &b);

        for i in 0..m * n {
            assert_eq!(
                c.data[i].to_val(),
                expected[i],
                "Mismatch at index {}: got {}, expected {}",
                i,
                c.data[i].to_val(),
                expected[i]
            );
        }
    }

    #[test]
    #[cfg(target_arch = "x86_64")]
    fn test_packed_vs_aos_equivalence() {
        // Verify packed matmul produces same results as AoS matmul
        let (m, k, n) = (32, 32, 32);

        // Create matching test data
        let a_aos: Vec<ResCRT> = (0..m * k)
            .map(|i| ResCRT::from_val(((i as u32 * 13 + 17) * 31) % RESONANCE_COUNT))
            .collect();
        let b_aos: Vec<ResCRT> = (0..k * n)
            .map(|i| ResCRT::from_val(((i as u32 * 37 + 17) * 31) % RESONANCE_COUNT))
            .collect();

        // Convert to packed
        let a_packed = PackedCRTMatrix::from_aos(&a_aos, m, k);
        let b_packed = PackedCRTMatrix::from_aos(&b_aos, k, n);

        // Run packed matmul
        let mut c_packed = PackedCRTMatrix::zeros(m, n);
        unsafe { matmul_packed(&mut c_packed, &a_packed, &b_packed) };

        // Run AoS matmul for reference
        let mut c_aos = vec![ResCRT::ZERO; m * n];
        let matmul = crate::matmul_crt::CRTMatmul::new(m as u64, k as u64, n as u64);
        unsafe { matmul.execute(&mut c_aos, &a_aos, &b_aos) };

        // Compare results
        for i in 0..m * n {
            assert_eq!(
                c_packed.data[i].to_val(),
                c_aos[i].to_val(),
                "Packed vs AoS mismatch at index {}: packed={}, aos={}",
                i,
                c_packed.data[i].to_val(),
                c_aos[i].to_val()
            );
        }
    }

    #[test]
    #[cfg(target_arch = "x86_64")]
    fn test_packed_remainder_handling() {
        // Test sizes that exercise remainder handling
        for n in [33, 65, 97, 1000] {
            let (m, k) = (n, n);
            let a = create_test_matrix_packed(m, k, 13);
            let b = create_test_matrix_packed(k, n, 37);
            let mut c = PackedCRTMatrix::zeros(m, n);

            unsafe { matmul_packed(&mut c, &a, &b) };

            let expected = reference_matmul_packed(m, k, n, &a, &b);

            for i in 0..m * n {
                assert_eq!(
                    c.data[i].to_val(),
                    expected[i],
                    "Size {} mismatch at index {}: got {}, expected {}",
                    n,
                    i,
                    c.data[i].to_val(),
                    expected[i]
                );
            }
        }
    }
}
