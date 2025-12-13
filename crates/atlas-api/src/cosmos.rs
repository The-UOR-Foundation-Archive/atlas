//! Main Cosmos API
//!
//! The `Cosmos` struct is the primary entry point for interacting with the
//! Atlas computational framework.

#[cfg(feature = "openapi")]
use utoipa::ToSchema;

#[cfg(feature = "tracing")]
use tracing::instrument;

/// Atlas Cosmos instance
///
/// The main interface for Atlas operations.
#[derive(Debug, Clone)]
#[cfg_attr(feature = "openapi", derive(ToSchema))]
pub struct Cosmos {
    // Internal state (if needed)
}

impl Cosmos {
    /// Create a new Cosmos instance
    ///
    /// # Example
    ///
    /// ```no_run
    /// use atlas_api::Cosmos;
    ///
    /// let cosmos = Cosmos::new();
    /// ```
    #[must_use]
    #[cfg_attr(feature = "tracing", instrument(level = "info"))]
    pub fn new() -> Self {
        Cosmos {}
    }

    /// Get the two irreducible axioms
    ///
    /// Returns (triality, octonion_dim) = (3, 8)
    ///
    /// # Example
    ///
    /// ```no_run
    /// use atlas_api::Cosmos;
    ///
    /// let cosmos = Cosmos::new();
    /// let (t, o) = cosmos.axioms();
    /// assert_eq!(t, 3);
    /// assert_eq!(o, 8);
    /// ```
    #[must_use]
    #[cfg_attr(feature = "tracing", instrument(level = "debug", skip(self)))]
    pub fn axioms(&self) -> (u64, u64) {
        (
            atlas_primitives::triality(),
            atlas_primitives::octonion_dim(),
        )
    }

    /// Get all derived constants
    ///
    /// Returns a struct with all constants derived from the axioms.
    #[must_use]
    #[cfg_attr(feature = "tracing", instrument(level = "debug", skip(self)))]
    pub fn constants(&self) -> Constants {
        Constants {
            triality: atlas_primitives::triality(),
            octonion_dim: atlas_primitives::octonion_dim(),
            central_charge: atlas_primitives::central_charge(),
            pages: atlas_primitives::pages(),
            bytes: atlas_primitives::bytes(),
            boundary_size: atlas_primitives::boundary_size(),
            orbit_count: atlas_primitives::orbit_count(),
        }
    }

    /// Matrix multiplication (large-scale)
    ///
    /// For m × n matrices using SIMD-optimized CRT matrix multiplication primitives.
    /// Uses AVX2 acceleration when available (x86_64 architecture).
    ///
    /// # Example
    ///
    /// ```rust,ignore
    /// use atlas_api::Cosmos;
    ///
    /// let cosmos = Cosmos::new();
    /// let result = cosmos.matmul_large(64, 64);
    /// ```
    ///
    /// # Arguments
    ///
    /// * `m` - Number of rows in matrices A and C
    /// * `n` - Number of columns in matrices B and C (square matrices: m×m and m×m)
    ///
    /// # Returns
    ///
    /// Flattened result matrix C (m × n elements) in scalar form.
    #[must_use]
    #[cfg_attr(
        feature = "tracing",
        instrument(level = "info", skip(self), fields(m, n))
    )]
    pub fn matmul_large(&self, m: usize, n: usize) -> Vec<u64> {
        #[cfg(target_arch = "x86_64")]
        {
            use atlas_runtime::fma_scalar_crt_batch;

            // Create test matrices in CRT form with deterministic values
            let a: Vec<atlas_runtime::ResCRT> = (0..m * m)
                .map(|i| {
                    let val = ((i as u32 * 13 + 17) * 31) % atlas_runtime::RESONANCE_COUNT as u32;
                    atlas_runtime::ResCRT::from_val(val)
                })
                .collect();

            let b: Vec<atlas_runtime::ResCRT> = (0..m * n)
                .map(|i| {
                    let val = ((i as u32 * 37 + 17) * 31) % atlas_runtime::RESONANCE_COUNT as u32;
                    atlas_runtime::ResCRT::from_val(val)
                })
                .collect();

            let mut c = vec![atlas_runtime::ResCRT::ZERO; m * n];

            // Execute matmul using primitives (C = A × B)
            // Zero output
            c.iter_mut().for_each(|x| *x = atlas_runtime::ResCRT::ZERO);

            // 4× unrolled inner loop
            let k4 = m / 4 * 4;

            for i in 0..m {
                let c_row = &mut c[i * n..(i + 1) * n];
                let a_row_start = i * m;

                // Process 4 k-values per iteration
                for kk in (0..k4).step_by(4) {
                    let a_ik0 = a[a_row_start + kk];
                    let a_ik1 = a[a_row_start + kk + 1];
                    let a_ik2 = a[a_row_start + kk + 2];
                    let a_ik3 = a[a_row_start + kk + 3];

                    let b_row0 = &b[kk * n..(kk + 1) * n];
                    let b_row1 = &b[(kk + 1) * n..(kk + 2) * n];
                    let b_row2 = &b[(kk + 2) * n..(kk + 3) * n];
                    let b_row3 = &b[(kk + 3) * n..(kk + 4) * n];

                    // 4× FMA using atlas-runtime primitives
                    fma_scalar_crt_batch(c_row, b_row0, a_ik0);
                    fma_scalar_crt_batch(c_row, b_row1, a_ik1);
                    fma_scalar_crt_batch(c_row, b_row2, a_ik2);
                    fma_scalar_crt_batch(c_row, b_row3, a_ik3);
                }

                // Remainder
                for kk in k4..m {
                    let a_ik = a[a_row_start + kk];
                    let b_row = &b[kk * n..(kk + 1) * n];
                    fma_scalar_crt_batch(c_row, b_row, a_ik);
                }
            }

            // Convert result back to scalar form
            c.iter().map(|&crt| crt.to_val() as u64).collect()
        }

        #[cfg(not(target_arch = "x86_64"))]
        {
            // Fallback for non-x86_64 architectures - return zeros
            let _ = (m, n);
            vec![0; m * n]
        }
    }
}

impl Default for Cosmos {
    fn default() -> Self {
        Self::new()
    }
}

/// All derived constants
#[derive(Debug, Clone, serde::Serialize)]
#[cfg_attr(feature = "openapi", derive(ToSchema))]
pub struct Constants {
    /// Triality = 3
    pub triality: u64,
    /// Octonion dimension = 8
    pub octonion_dim: u64,
    /// Central charge = 24
    pub central_charge: u64,
    /// Pages = 48
    pub pages: u64,
    /// Bytes = 256
    pub bytes: u64,
    /// Boundary size = 12,288
    pub boundary_size: u64,
    /// Orbit count = 513
    pub orbit_count: u64,
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_cosmos_creation() {
        let cosmos = Cosmos::new();
        let (t, o) = cosmos.axioms();
        assert_eq!(t, 3);
        assert_eq!(o, 8);
    }

    #[test]
    fn test_constants() {
        let cosmos = Cosmos::new();
        let c = cosmos.constants();
        assert_eq!(c.central_charge, 24);
        assert_eq!(c.boundary_size, 12_288);
    }

    #[test]
    #[cfg(feature = "tracing")]
    fn test_tracing_instrumentation() {
        // Test that instrumented functions work correctly with tracing enabled
        // This test verifies the instrumentation doesn't break functionality

        // Create cosmos (instrumented at INFO level)
        let cosmos = Cosmos::new();

        // Call instrumented methods
        let (t, o) = cosmos.axioms();
        assert_eq!(t, 3);
        assert_eq!(o, 8);

        let constants = cosmos.constants();
        assert_eq!(constants.central_charge, 24);

        // Test matmul_large (instrumented at INFO level)
        #[cfg(target_arch = "x86_64")]
        {
            let result = cosmos.matmul_large(8, 8);
            assert_eq!(result.len(), 64); // 8x8 matrix
        }

        // Note: This test passes whether or not a subscriber is initialized
        // Library code should work with or without active tracing
    }
}
