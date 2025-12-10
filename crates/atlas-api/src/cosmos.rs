//! Main Cosmos API
//!
//! The `Cosmos` struct is the primary entry point for interacting with the
//! Atlas computational framework.

#[cfg(feature = "openapi")]
use utoipa::ToSchema;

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
    /// ```rust
    /// use atlas_api::Cosmos;
    ///
    /// let cosmos = Cosmos::new();
    /// ```
    #[must_use]
    pub fn new() -> Self {
        Cosmos {}
    }

    /// Get the two irreducible axioms
    ///
    /// Returns (triality, octonion_dim) = (3, 8)
    ///
    /// # Example
    ///
    /// ```rust
    /// use atlas_api::Cosmos;
    ///
    /// let cosmos = Cosmos::new();
    /// let (t, o) = cosmos.axioms();
    /// assert_eq!(t, 3);
    /// assert_eq!(o, 8);
    /// ```
    #[must_use]
    pub fn axioms(&self) -> (u64, u64) {
        (
            atlas_primitives::triality(),
            atlas_primitives::octonion_dim()
        )
    }

    /// Get all derived constants
    ///
    /// Returns a struct with all constants derived from the axioms.
    #[must_use]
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
    /// For m × k matrices using SIMD-optimized CRT matrix multiplication.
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
    /// * `k` - Number of columns in matrices A and B (square matrices assumed)
    ///
    /// # Returns
    ///
    /// Flattened result matrix C (m × k elements) in scalar form.
    #[must_use]
    pub fn matmul_large(&self, m: usize, k: usize) -> Vec<u64> {
        #[cfg(target_arch = "x86_64")]
        {
            // Create test matrices in CRT form with deterministic values
            let a: Vec<atlas_runtime::atlas_core::crt::ResCRT> = (0..m * k)
                .map(|i| {
                    let val = ((i as u32 * 13 + 17) * 31) % atlas_runtime::RESONANCE_COUNT as u32;
                    atlas_runtime::atlas_core::crt::ResCRT::from_val(val)
                })
                .collect();

            let b: Vec<atlas_runtime::atlas_core::crt::ResCRT> = (0..k * k)
                .map(|i| {
                    let val = ((i as u32 * 37 + 17) * 31) % atlas_runtime::RESONANCE_COUNT as u32;
                    atlas_runtime::atlas_core::crt::ResCRT::from_val(val)
                })
                .collect();

            let mut c = vec![atlas_runtime::atlas_core::crt::ResCRT::ZERO; m * k];

            // Execute SIMD matmul (C = A × B)
            let matmul = atlas_runtime::CRTMatmul::new(m as u64, k as u64, k as u64);
            unsafe {
                matmul.execute(&mut c, &a, &b);
            }

            // Convert result back to scalar form
            c.iter().map(|&crt| crt.to_val() as u64).collect()
        }

        #[cfg(not(target_arch = "x86_64"))]
        {
            // Fallback for non-x86_64 architectures - return zeros
            vec![0; m * k]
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
}
