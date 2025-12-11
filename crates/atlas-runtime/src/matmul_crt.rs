//! CRT-Native Matrix Multiplication
//!
//! Matrix multiplication in CRT representation.
//! All operations stay in CRT form. No reconstruction during compute.
//!
//! # Algorithm
//!
//! ```text
//! C[i,j] = Σₖ A[i,k] ⊗ B[k,j]  (mod RESONANCE_COUNT)
//!
//! In CRT form:
//! C.r32[i,j] = Σₖ (A.r32[i,k] × B.r32[k,j]) & 31
//! C.r3[i,j]  = Σₖ MULT3[A.r3[i,k]][B.r3[k,j]]  mod 3
//! ```
//!
//! # Performance
//!
//! - 2× memory density: 2 bytes per element vs 4 bytes
//! - 2× SIMD parallelism: 16 elements per AVX2 register vs 8
//! - No reconstruction: operations stay in CRT form
//!
//! # Cosmos-Derived Parameters
//!
//! - Tile size = 96 (RESONANCE_COUNT) for axiom alignment
//! - 96 = 3 × 32 = TRIALITY × CACHE_LINE_ELEMENTS
//! - 96² × 2B = 18KB fits in L1 cache (32KB)

use crate::atlas_core::crt::ResCRT;
use crate::atlas_core::generated::RESONANCE_COUNT;
use crate::backend::ComputeBackend;

/// Cosmos-derived tile size: RESONANCE_COUNT for perfect axiom alignment
pub const CRT_TILE_SIZE: usize = RESONANCE_COUNT as usize;

/// CRT-native fused matrix multiplication
///
/// Computes: C = A × B where all matrices are in CRT representation.
/// Dimensions: A is m×k, B is k×n, C is m×n.
#[derive(Clone, Copy, Debug)]
pub struct CRTMatmul {
    /// Number of rows in A and C
    pub m: u64,
    /// Inner dimension (columns of A, rows of B)
    pub k: u64,
    /// Number of columns in B and C
    pub n: u64,
}

impl CRTMatmul {
    /// Create a new CRT matmul operation
    #[inline]
    pub const fn new(m: u64, k: u64, n: u64) -> Self {
        Self { m, k, n }
    }

    /// Execute the matmul: C = A × B with 4× loop unrolling
    ///
    /// Layout: row-major
    /// - A: m × k elements
    /// - B: k × n elements
    /// - C: m × n elements (output, will be zeroed)
    ///
    /// Uses 4× unrolled inner loop to reduce loop overhead by 75%.
    /// Cosmos justification: RESONANCE_COUNT = 96 = 4 × 24 = natural 4× grouping
    ///
    /// Generic over `ComputeBackend` for platform-agnostic execution.
    #[inline]
    pub fn execute<B: ComputeBackend>(
        &self,
        backend: &B,
        c: &mut [ResCRT],
        a: &[ResCRT],
        b: &[ResCRT],
    ) {
        let m = self.m as usize;
        let k_dim = self.k as usize;
        let n = self.n as usize;

        debug_assert_eq!(c.len(), m * n);
        debug_assert_eq!(a.len(), m * k_dim);
        debug_assert_eq!(b.len(), k_dim * n);

        // Zero output
        c.iter_mut().for_each(|x| *x = ResCRT::ZERO);

        // 4× unrolled inner loop
        let k4 = k_dim / 4 * 4;

        for i in 0..m {
            let c_row = &mut c[i * n..(i + 1) * n];
            let a_row_start = i * k_dim;

            // Process 4 k-values per iteration (reduces loop overhead by 75%)
            for kk in (0..k4).step_by(4) {
                let a_ik0 = a[a_row_start + kk];
                let a_ik1 = a[a_row_start + kk + 1];
                let a_ik2 = a[a_row_start + kk + 2];
                let a_ik3 = a[a_row_start + kk + 3];

                let b_row0 = &b[kk * n..(kk + 1) * n];
                let b_row1 = &b[(kk + 1) * n..(kk + 2) * n];
                let b_row2 = &b[(kk + 2) * n..(kk + 3) * n];
                let b_row3 = &b[(kk + 3) * n..(kk + 4) * n];

                // 4× FMA in sequence (amortizes branch prediction cost)
                backend.fma_scalar_crt_batch(c_row, b_row0, a_ik0);
                backend.fma_scalar_crt_batch(c_row, b_row1, a_ik1);
                backend.fma_scalar_crt_batch(c_row, b_row2, a_ik2);
                backend.fma_scalar_crt_batch(c_row, b_row3, a_ik3);
            }

            // Remainder
            for kk in k4..k_dim {
                let a_ik = a[a_row_start + kk];
                let b_row = &b[kk * n..(kk + 1) * n];
                backend.fma_scalar_crt_batch(c_row, b_row, a_ik);
            }
        }
    }

    /// Execute with parallel row processing
    ///
    /// Generic over `ComputeBackend` for platform-agnostic execution.
    #[cfg(feature = "parallel")]
    pub fn execute_parallel<B: ComputeBackend + Sync>(
        &self,
        backend: &B,
        c: &mut [ResCRT],
        a: &[ResCRT],
        b: &[ResCRT],
    ) {
        use rayon::prelude::*;

        let m = self.m as usize;
        let k_dim = self.k as usize;
        let n = self.n as usize;

        debug_assert_eq!(c.len(), m * n);
        debug_assert_eq!(a.len(), m * k_dim);
        debug_assert_eq!(b.len(), k_dim * n);

        // 4× unrolled inner loop (matches serial version optimization)
        let k4 = k_dim / 4 * 4;

        // Process rows in parallel
        c.par_chunks_mut(n).enumerate().for_each(|(i, c_row)| {
            // Zero this row
            c_row.iter_mut().for_each(|x| *x = ResCRT::ZERO);

            let a_row_start = i * k_dim;

            // Process 4 k-values per iteration (reduces loop overhead by 75%)
            for kk in (0..k4).step_by(4) {
                let a_ik0 = a[a_row_start + kk];
                let a_ik1 = a[a_row_start + kk + 1];
                let a_ik2 = a[a_row_start + kk + 2];
                let a_ik3 = a[a_row_start + kk + 3];

                let b_row0 = &b[kk * n..(kk + 1) * n];
                let b_row1 = &b[(kk + 1) * n..(kk + 2) * n];
                let b_row2 = &b[(kk + 2) * n..(kk + 3) * n];
                let b_row3 = &b[(kk + 3) * n..(kk + 4) * n];

                // 4× FMA in sequence (amortizes branch prediction cost)
                backend.fma_scalar_crt_batch(c_row, b_row0, a_ik0);
                backend.fma_scalar_crt_batch(c_row, b_row1, a_ik1);
                backend.fma_scalar_crt_batch(c_row, b_row2, a_ik2);
                backend.fma_scalar_crt_batch(c_row, b_row3, a_ik3);
            }

            // Remainder
            for kk in k4..k_dim {
                let a_ik = a[a_row_start + kk];
                let b_row = &b[kk * n..(kk + 1) * n];
                backend.fma_scalar_crt_batch(c_row, b_row, a_ik);
            }
        });
    }
}

// Note: TiledCRTMatmul and MortonCRTMatmul removed (Phase 19 cleanup)
// Benchmarks showed 37% overhead from tile management. Basic 4× unrolled matmul is optimal.

#[cfg(test)]
#[allow(clippy::needless_range_loop)]
mod tests {
    use super::*;
    use crate::atlas_core::generated::RESONANCE_COUNT;

    /// Create test matrix with deterministic values
    fn create_test_matrix(rows: usize, cols: usize, seed: u32) -> Vec<ResCRT> {
        (0..rows * cols)
            .map(|i| ResCRT::from_val(((i as u32 * seed + 17) * 31) % (RESONANCE_COUNT as u32)))
            .collect()
    }

    /// Reference matmul implementation using scalar values
    fn reference_matmul(m: usize, k: usize, n: usize, a: &[ResCRT], b: &[ResCRT]) -> Vec<u32> {
        let mut c = vec![0u32; m * n];

        for i in 0..m {
            for j in 0..n {
                let mut sum = 0u64;
                for kk in 0..k {
                    let a_val = a[i * k + kk].to_val() as u64;
                    let b_val = b[kk * n + j].to_val() as u64;
                    sum += a_val * b_val;
                }
                c[i * n + j] = (sum % RESONANCE_COUNT as u64) as u32;
            }
        }

        c
    }

    #[test]
    fn test_crt_matmul_small() {
        use crate::backend::ScalarBackend;

        let (m, k, n) = (4, 4, 4);
        let a = create_test_matrix(m, k, 13);
        let b = create_test_matrix(k, n, 37);
        let mut c = vec![ResCRT::ZERO; m * n];

        let matmul = CRTMatmul::new(m as u64, k as u64, n as u64);
        matmul.execute(&ScalarBackend, &mut c, &a, &b);

        let expected = reference_matmul(m, k, n, &a, &b);

        for i in 0..m * n {
            assert_eq!(
                c[i].to_val(),
                expected[i],
                "Mismatch at index {}: got {}, expected {}",
                i,
                c[i].to_val(),
                expected[i]
            );
        }
    }

    #[test]
    fn test_crt_matmul_rectangular() {
        use crate::backend::ScalarBackend;

        let (m, k, n) = (10, 15, 8);
        let a = create_test_matrix(m, k, 7);
        let b = create_test_matrix(k, n, 11);
        let mut c = vec![ResCRT::ZERO; m * n];

        let matmul = CRTMatmul::new(m as u64, k as u64, n as u64);
        matmul.execute(&ScalarBackend, &mut c, &a, &b);

        let expected = reference_matmul(m, k, n, &a, &b);

        for i in 0..m * n {
            assert_eq!(
                c[i].to_val(),
                expected[i],
                "Mismatch at index {}: got {}, expected {}",
                i,
                c[i].to_val(),
                expected[i]
            );
        }
    }

    #[test]
    fn test_crt_matmul_medium() {
        use crate::backend::ScalarBackend;

        let (m, k, n) = (64, 64, 64);
        let a = create_test_matrix(m, k, 13);
        let b = create_test_matrix(k, n, 37);
        let mut c = vec![ResCRT::ZERO; m * n];

        let matmul = CRTMatmul::new(m as u64, k as u64, n as u64);
        matmul.execute(&ScalarBackend, &mut c, &a, &b);

        let expected = reference_matmul(m, k, n, &a, &b);

        for i in 0..m * n {
            assert_eq!(
                c[i].to_val(),
                expected[i],
                "Mismatch at index {}: got {}, expected {}",
                i,
                c[i].to_val(),
                expected[i]
            );
        }
    }

    #[test]
    #[cfg(feature = "parallel")]
    fn test_crt_matmul_parallel() {
        use crate::backend::ScalarBackend;

        let (m, k, n) = (64, 64, 64);
        let a = create_test_matrix(m, k, 13);
        let b = create_test_matrix(k, n, 37);
        let mut c = vec![ResCRT::ZERO; m * n];

        let matmul = CRTMatmul::new(m as u64, k as u64, n as u64);
        matmul.execute_parallel(&ScalarBackend, &mut c, &a, &b);

        let expected = reference_matmul(m, k, n, &a, &b);

        for i in 0..m * n {
            assert_eq!(
                c[i].to_val(),
                expected[i],
                "Mismatch at index {}: got {}, expected {}",
                i,
                c[i].to_val(),
                expected[i]
            );
        }
    }

    #[test]
    fn test_matmul_identity() {
        use crate::backend::ScalarBackend;

        // Test A × I = A
        let n = 8;
        let a = create_test_matrix(n, n, 13);

        // Create identity matrix
        let mut identity = vec![ResCRT::ZERO; n * n];
        for i in 0..n {
            identity[i * n + i] = ResCRT::from_val(1);
        }

        let mut c = vec![ResCRT::ZERO; n * n];
        let matmul = CRTMatmul::new(n as u64, n as u64, n as u64);
        matmul.execute(&ScalarBackend, &mut c, &a, &identity);

        for i in 0..n * n {
            assert_eq!(c[i].to_val(), a[i].to_val(), "A × I != A at index {}", i);
        }
    }

    #[test]
    fn test_matmul_zero() {
        use crate::backend::ScalarBackend;

        // Test A × 0 = 0
        let (m, k, n) = (8, 8, 8);
        let a = create_test_matrix(m, k, 13);
        let zero = vec![ResCRT::ZERO; k * n];
        let mut c = vec![ResCRT::from_val(1); m * n]; // Start non-zero to ensure zeroing

        let matmul = CRTMatmul::new(m as u64, k as u64, n as u64);
        matmul.execute(&ScalarBackend, &mut c, &a, &zero);

        for i in 0..m * n {
            assert_eq!(c[i].to_val(), 0, "A × 0 != 0 at index {}", i);
        }
    }
}
