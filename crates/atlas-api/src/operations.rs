//! Atlas Operations
//!
//! High-level operations for the Atlas computational framework.

use atlas_primitives::{Page, Byte};

#[cfg(feature = "openapi")]
use utoipa::ToSchema;

/// Boundary operation request
#[derive(Debug, Clone, serde::Serialize, serde::Deserialize)]
#[cfg_attr(feature = "openapi", derive(ToSchema))]
pub struct BoundaryGetRequest {
    /// Page coordinate (0..47)
    pub page: u64,
    /// Byte coordinate (0..255)
    pub byte: u64,
}

/// Boundary operation response
#[derive(Debug, Clone, serde::Serialize, serde::Deserialize)]
#[cfg_attr(feature = "openapi", derive(ToSchema))]
pub struct BoundaryGetResponse {
    /// Resonance value (0..95)
    pub value: u64,
}

/// Get boundary value
#[must_use]
pub fn get_boundary(req: &BoundaryGetRequest) -> BoundaryGetResponse {
    let page = Page::new(req.page);
    let byte = Byte::new(req.byte);
    let value = atlas_primitives::boundary_get(page, byte);

    BoundaryGetResponse {
        value: value.value(),
    }
}

/// Matrix multiplication request
#[derive(Debug, Clone, serde::Serialize, serde::Deserialize)]
#[cfg_attr(feature = "openapi", derive(ToSchema))]
pub struct MatmulRequest {
    /// Number of rows/columns
    pub size: usize,
}

/// Matrix multiplication response
#[derive(Debug, Clone, serde::Serialize, serde::Deserialize)]
#[cfg_attr(feature = "openapi", derive(ToSchema))]
pub struct MatmulResponse {
    /// Result checksum
    pub checksum: u64,
    /// Computation time (milliseconds)
    pub time_ms: u64,
}

/// Perform large-scale matrix multiplication
///
/// Uses SIMD-optimized CRT matrix multiplication from atlas-runtime.
/// Supports arbitrary matrix sizes with AVX2 acceleration.
#[must_use]
pub fn matmul_large(req: &MatmulRequest) -> MatmulResponse {
    #[cfg(target_arch = "x86_64")]
    {
        use std::time::Instant;

        let n = req.size;

        // Create test matrices in CRT form with deterministic values
        let a: Vec<atlas_runtime::atlas_core::crt::ResCRT> = (0..n * n)
            .map(|i| {
                let val = ((i as u32 * 13 + 17) * 31) % atlas_runtime::RESONANCE_COUNT as u32;
                atlas_runtime::atlas_core::crt::ResCRT::from_val(val)
            })
            .collect();

        let b: Vec<atlas_runtime::atlas_core::crt::ResCRT> = (0..n * n)
            .map(|i| {
                let val = ((i as u32 * 37 + 17) * 31) % atlas_runtime::RESONANCE_COUNT as u32;
                atlas_runtime::atlas_core::crt::ResCRT::from_val(val)
            })
            .collect();

        let mut c = vec![atlas_runtime::atlas_core::crt::ResCRT::ZERO; n * n];

        // Execute SIMD matmul with timing
        let start = Instant::now();
        let matmul = atlas_runtime::CRTMatmul::new(n as u64, n as u64, n as u64);
        unsafe {
            matmul.execute(&mut c, &a, &b);
        }
        let elapsed = start.elapsed();

        // Compute checksum
        let checksum: u64 = c.iter()
            .map(|&crt| crt.to_val() as u64)
            .sum::<u64>() % (1u64 << 32);

        MatmulResponse {
            checksum,
            time_ms: elapsed.as_millis() as u64,
        }
    }

    #[cfg(not(target_arch = "x86_64"))]
    {
        // Fallback for non-x86_64 architectures
        let _ = req;
        MatmulResponse {
            checksum: 0,
            time_ms: 0,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_boundary_get() {
        let req = BoundaryGetRequest { page: 0, byte: 0 };
        let _resp = get_boundary(&req);
    }
}
