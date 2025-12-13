//! Atlas Operations
//!
//! High-level operations for the Atlas computational framework.

use atlas_primitives::{Byte, Page};

#[cfg(feature = "openapi")]
use utoipa::ToSchema;

#[cfg(feature = "tracing")]
use tracing::instrument;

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
#[cfg_attr(feature = "tracing", instrument(level = "info", fields(page = %req.page, byte = %req.byte)))]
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

/// Matrix multiplication using atlas-runtime primitives
///
/// Implements C = A × B using fused multiply-add operations.
///
/// Only available on x86_64 architecture.
#[cfg(target_arch = "x86_64")]
fn matmul_primitives(
    c: &mut [atlas_runtime::ResCRT],
    a: &[atlas_runtime::ResCRT],
    b: &[atlas_runtime::ResCRT],
    n: usize,
) {
    use atlas_runtime::fma_scalar_crt_batch;

    #[cfg(feature = "tracing")]
    let _span = tracing::debug_span!("matmul_primitives", n).entered();

    // Zero output
    c.iter_mut().for_each(|x| *x = atlas_runtime::ResCRT::ZERO);

    // 4× unrolled inner loop
    let k4 = n / 4 * 4;

    for i in 0..n {
        let c_row = &mut c[i * n..(i + 1) * n];
        let a_row_start = i * n;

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
        for kk in k4..n {
            let a_ik = a[a_row_start + kk];
            let b_row = &b[kk * n..(kk + 1) * n];
            fma_scalar_crt_batch(c_row, b_row, a_ik);
        }
    }
}

/// Perform large-scale matrix multiplication
///
/// Uses SIMD-optimized CRT matrix multiplication primitives from atlas-runtime.
/// Supports arbitrary matrix sizes with AVX2 acceleration.
#[must_use]
#[cfg_attr(feature = "tracing", instrument(level = "info", fields(size = %req.size)))]
pub fn matmul_large(req: &MatmulRequest) -> MatmulResponse {
    #[cfg(target_arch = "x86_64")]
    {
        use std::time::Instant;

        let n = req.size;

        // Create test matrices in CRT form with deterministic values
        let a: Vec<atlas_runtime::ResCRT> = (0..n * n)
            .map(|i| {
                let val = ((i as u32 * 13 + 17) * 31) % atlas_runtime::RESONANCE_COUNT as u32;
                atlas_runtime::ResCRT::from_val(val)
            })
            .collect();

        let b: Vec<atlas_runtime::ResCRT> = (0..n * n)
            .map(|i| {
                let val = ((i as u32 * 37 + 17) * 31) % atlas_runtime::RESONANCE_COUNT as u32;
                atlas_runtime::ResCRT::from_val(val)
            })
            .collect();

        let mut c = vec![atlas_runtime::ResCRT::ZERO; n * n];

        // Execute matmul using primitives
        let start = Instant::now();
        matmul_primitives(&mut c, &a, &b, n);
        let elapsed = start.elapsed();

        // Compute checksum
        let checksum: u64 = c.iter().map(|&crt| crt.to_val() as u64).sum::<u64>() % (1u64 << 32);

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
    #[ignore = "Requires Lean IO boundary operations"]
    fn test_boundary_get() {
        let req = BoundaryGetRequest { page: 0, byte: 0 };
        let _resp = get_boundary(&req);
    }

    #[test]
    #[cfg(all(feature = "tracing", target_arch = "x86_64"))]
    fn test_operations_tracing() {
        // Test that instrumented operations work correctly
        // This verifies the tracing instrumentation doesn't break functionality

        // Test matmul_large (instrumented at INFO level)
        let req = MatmulRequest { size: 8 };
        let resp = matmul_large(&req);

        // Should have valid response (time_ms is always >= 0 as u64)
        let _ = resp.checksum;
        let _ = resp.time_ms;

        // Note: This test works with or without an active subscriber
        // Library code should be subscriber-agnostic
    }
}
