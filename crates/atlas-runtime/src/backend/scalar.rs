//! Scalar (non-SIMD) backend implementation.
//!
//! This is a portable reference implementation that works on all platforms.
//! It processes one element at a time (no SIMD) and serves as:
//!
//! 1. **Reference implementation** - Other backends must match its results exactly
//! 2. **Fallback** - Works on platforms without SIMD support
//! 3. **Testing** - Used to verify correctness of optimized backends
//!
//! # Performance
//!
//! This backend is significantly slower than SIMD backends (typically 8-32× slower),
//! but it's guaranteed to work on all platforms and produce correct results.

use super::ComputeBackend;
use crate::atlas_core::crt::ResCRT;
use crate::atlas_core::crt_packed::ResCRTPacked;

/// Scalar backend that processes one element at a time.
///
/// This backend uses no SIMD instructions and works on all platforms.
/// It serves as a reference implementation for testing and as a fallback.
///
/// # Example
///
/// ```ignore
/// use atlas_runtime::backend::{ComputeBackend, ScalarBackend};
///
/// let backend = ScalarBackend;
/// let mut target = vec![ResCRT::from_u32(10); 1000];
/// let a = vec![ResCRT::from_u32(5); 1000];
/// let k = ResCRT::from_u32(3);
///
/// backend.fma_scalar_crt_batch(&mut target, &a, k);
/// ```
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct ScalarBackend;

impl ComputeBackend for ScalarBackend {
    const CRT_LANES: usize = 1;
    const PACKED_LANES: usize = 1;

    #[inline(always)]
    fn name(&self) -> &'static str {
        "scalar"
    }

    #[inline]
    fn fma_scalar_crt_batch(&self, target: &mut [ResCRT], a: &[ResCRT], k: ResCRT) {
        // Scalar implementation: process one element at a time
        // target[i] += a[i] * k
        for (t, &a_val) in target.iter_mut().zip(a.iter()) {
            // Use ResCRT's arithmetic operations which handle CRT correctly
            *t = t.add(a_val.mul(k));
        }
    }

    #[inline]
    fn add_crt_batch(&self, target: &mut [ResCRT], a: &[ResCRT]) {
        // Scalar addition: target[i] += a[i]
        for (t, &a_val) in target.iter_mut().zip(a.iter()) {
            *t = t.add(a_val);
        }
    }

    #[inline]
    fn total_budget_crt(&self, data: &[ResCRT]) -> i64 {
        // Sum all elements as i64
        data.iter().map(|&x| x.to_val() as i64).sum()
    }

    #[inline]
    fn fma_scalar_packed(&self, target: &mut [ResCRTPacked], a: &[ResCRTPacked], k: ResCRTPacked) {
        // Scalar implementation for packed format
        // target[i] += a[i] * k
        // Convert to CRT, do arithmetic, convert back
        for (t, &a_val) in target.iter_mut().zip(a.iter()) {
            let t_crt = t.to_crt();
            let a_crt = a_val.to_crt();
            let k_crt = k.to_crt();
            let result = t_crt.add(a_crt.mul(k_crt));
            *t = ResCRTPacked::from_crt(result);
        }
    }

    #[inline]
    fn add_packed_batch(&self, target: &mut [ResCRTPacked], a: &[ResCRTPacked]) {
        // Scalar addition for packed format
        // target[i] += a[i]
        // Convert to CRT, do arithmetic, convert back
        for (t, &a_val) in target.iter_mut().zip(a.iter()) {
            let t_crt = t.to_crt();
            let a_crt = a_val.to_crt();
            let result = t_crt.add(a_crt);
            *t = ResCRTPacked::from_crt(result);
        }
    }

    // Note: fma_scalar_crt_batch_tracked uses the default implementation from trait
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_scalar_backend_name() {
        let backend = ScalarBackend;
        assert_eq!(backend.name(), "scalar");
    }

    #[test]
    fn test_scalar_backend_lanes() {
        assert_eq!(ScalarBackend::CRT_LANES, 1);
        assert_eq!(ScalarBackend::PACKED_LANES, 1);
    }

    #[test]
    fn test_fma_scalar_crt_batch() {
        let backend = ScalarBackend;

        // Test with small vectors
        let mut target = vec![
            ResCRT::from_val(10),
            ResCRT::from_val(20),
            ResCRT::from_val(30),
        ];
        let a = vec![
            ResCRT::from_val(5),
            ResCRT::from_val(6),
            ResCRT::from_val(7),
        ];
        let k = ResCRT::from_val(3);

        backend.fma_scalar_crt_batch(&mut target, &a, k);

        // target[i] should now be original + (a[i] * k)
        // target[0] = 10 + (5 * 3) = 10 + 15 = 25 (mod 96)
        // target[1] = 20 + (6 * 3) = 20 + 18 = 38 (mod 96)
        // target[2] = 30 + (7 * 3) = 30 + 21 = 51 (mod 96)
        assert_eq!(target[0].to_val(), 25);
        assert_eq!(target[1].to_val(), 38);
        assert_eq!(target[2].to_val(), 51);
    }

    #[test]
    fn test_add_crt_batch() {
        let backend = ScalarBackend;

        let mut target = vec![
            ResCRT::from_val(10),
            ResCRT::from_val(20),
            ResCRT::from_val(30),
        ];
        let a = vec![
            ResCRT::from_val(5),
            ResCRT::from_val(6),
            ResCRT::from_val(7),
        ];

        backend.add_crt_batch(&mut target, &a);

        // target[i] = original + a[i]
        assert_eq!(target[0].to_val(), 15);
        assert_eq!(target[1].to_val(), 26);
        assert_eq!(target[2].to_val(), 37);
    }

    #[test]
    fn test_total_budget_crt() {
        let backend = ScalarBackend;

        let data = vec![
            ResCRT::from_val(10),
            ResCRT::from_val(20),
            ResCRT::from_val(30),
        ];

        let budget = backend.total_budget_crt(&data);
        assert_eq!(budget, 60);
    }

    #[test]
    fn test_fma_scalar_crt_batch_tracked() {
        let backend = ScalarBackend;

        let mut target = vec![
            ResCRT::from_val(10),
            ResCRT::from_val(20),
            ResCRT::from_val(30),
        ];
        let a = vec![
            ResCRT::from_val(5),
            ResCRT::from_val(6),
            ResCRT::from_val(7),
        ];
        let k = ResCRT::from_val(3);

        // Original budget: 10 + 20 + 30 = 60
        // After: 25 + 38 + 51 = 114
        // Delta: 114 - 60 = 54
        let delta = backend.fma_scalar_crt_batch_tracked(&mut target, &a, k);
        assert_eq!(delta, 54);
    }

    #[test]
    fn test_fma_scalar_packed() {
        let backend = ScalarBackend;

        let mut target = vec![
            ResCRTPacked::from_val(10),
            ResCRTPacked::from_val(20),
            ResCRTPacked::from_val(30),
        ];
        let a = vec![
            ResCRTPacked::from_val(5),
            ResCRTPacked::from_val(6),
            ResCRTPacked::from_val(7),
        ];
        let k = ResCRTPacked::from_val(3);

        backend.fma_scalar_packed(&mut target, &a, k);

        // Same logic as CRT version
        assert_eq!(target[0].to_val(), 25);
        assert_eq!(target[1].to_val(), 38);
        assert_eq!(target[2].to_val(), 51);
    }

    #[test]
    fn test_add_packed_batch() {
        let backend = ScalarBackend;

        let mut target = vec![
            ResCRTPacked::from_val(10),
            ResCRTPacked::from_val(20),
            ResCRTPacked::from_val(30),
        ];
        let a = vec![
            ResCRTPacked::from_val(5),
            ResCRTPacked::from_val(6),
            ResCRTPacked::from_val(7),
        ];

        backend.add_packed_batch(&mut target, &a);

        assert_eq!(target[0].to_val(), 15);
        assert_eq!(target[1].to_val(), 26);
        assert_eq!(target[2].to_val(), 37);
    }

    #[test]
    fn test_scalar_backend_is_send_sync() {
        fn assert_send<T: Send>() {}
        fn assert_sync<T: Sync>() {}
        fn assert_clone<T: Clone>() {}

        assert_send::<ScalarBackend>();
        assert_sync::<ScalarBackend>();
        assert_clone::<ScalarBackend>();
    }
}
