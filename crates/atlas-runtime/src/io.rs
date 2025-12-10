//! I/O Boundary: Conversion between scalar and CRT representations
//!
//! External data enters in scalar form [0, 95], is converted to CRT at the
//! input boundary, processed entirely in CRT form, then converted back at
//! the output boundary.
//!
//! # Design
//!
//! ```text
//! External World          CRT Compute Domain          External World
//! (scalar u32)            (ResCRT packed)             (scalar u32)
//!     │                        │                           │
//!     ├─── to_crt() ──────────►│                           │
//!     │                        ├─── operations ───────────►│
//!     │                        │                           │
//!     │◄───────────────────────┼─── from_crt() ───────────┤
//!     │                        │                           │
//! ```
//!
//! Reconstruction happens ONLY at I/O boundaries, never during computation.

use crate::atlas_core::crt::ResCRT;
use crate::atlas_core::generated::RESONANCE_COUNT;

/// Convert scalar values [0, 95] to CRT form (input boundary)
///
/// This is the entry point from external data into the CRT compute domain.
#[inline]
pub fn to_crt(values: &[u32]) -> Vec<ResCRT> {
    values
        .iter()
        .map(|&v| {
            debug_assert!(
                v < RESONANCE_COUNT as u32,
                "Value {} exceeds RESONANCE_COUNT",
                v
            );
            ResCRT::from_val(v)
        })
        .collect()
}

/// Convert CRT form back to scalar values (output boundary)
///
/// This is the exit point from the CRT compute domain to external data.
#[inline]
pub fn from_crt(values: &[ResCRT]) -> Vec<u32> {
    values.iter().map(|v| v.to_val()).collect()
}

/// Convert scalar values to CRT in-place using pre-allocated buffer
///
/// More efficient when buffer can be reused.
#[inline]
pub fn to_crt_into(values: &[u32], out: &mut [ResCRT]) {
    debug_assert_eq!(values.len(), out.len());
    for i in 0..values.len() {
        debug_assert!(
            values[i] < RESONANCE_COUNT as u32,
            "Value {} exceeds RESONANCE_COUNT",
            values[i]
        );
        out[i] = ResCRT::from_val(values[i]);
    }
}

/// Convert CRT to scalar in-place using pre-allocated buffer
#[inline]
pub fn from_crt_into(values: &[ResCRT], out: &mut [u32]) {
    debug_assert_eq!(values.len(), out.len());
    for i in 0..values.len() {
        out[i] = values[i].to_val();
    }
}

/// Convert a single Res96 value to CRT
#[inline]
pub fn val_to_crt(v: u32) -> ResCRT {
    ResCRT::from_val(v % RESONANCE_COUNT as u32)
}

/// Convert a single CRT value to scalar
#[inline]
pub fn crt_to_val(crt: ResCRT) -> u32 {
    crt.to_val()
}

#[cfg(test)]
#[allow(clippy::needless_range_loop)]
mod tests {
    use super::*;

    #[test]
    fn test_to_crt_from_crt_roundtrip() {
        let values: Vec<u32> = (0..96).collect();
        let crt = to_crt(&values);
        let recovered = from_crt(&crt);
        assert_eq!(values, recovered);
    }

    #[test]
    fn test_to_crt_into() {
        let values: Vec<u32> = (0..96).collect();
        let mut crt = vec![ResCRT::ZERO; 96];
        to_crt_into(&values, &mut crt);

        for i in 0..96 {
            assert_eq!(crt[i].to_val(), values[i]);
        }
    }

    #[test]
    fn test_from_crt_into() {
        let crt: Vec<ResCRT> = (0..96).map(ResCRT::from_val).collect();
        let mut values = vec![0u32; 96];
        from_crt_into(&crt, &mut values);

        for i in 0..96 {
            assert_eq!(values[i], i as u32);
        }
    }

    #[test]
    fn test_val_to_crt() {
        for v in 0..96u32 {
            let crt = val_to_crt(v);
            assert_eq!(crt.to_val(), v);
        }
    }

    #[test]
    fn test_crt_to_val() {
        for v in 0..96u32 {
            let crt = ResCRT::from_val(v);
            assert_eq!(crt_to_val(crt), v);
        }
    }
}
