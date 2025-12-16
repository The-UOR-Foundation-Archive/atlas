//! Initialization-Time Verification Against Lean4 Proofs
//!
//! This module verifies that all Rust compile-time constants match the values
//! formally proven in Lean4. Call [`verify_all_constants`] once at initialization
//! to ensure correctness.
//!
//! ## Usage
//!
//! ```ignore
//! // With `ffi` feature enabled:
//! use atlas_primitives::verify;
//!
//! // Initialize Lean4 runtime first (requires ffi feature)
//! atlas_lean_ffi::init::initialize();
//!
//! // Verify all constants match Lean4 proofs
//! verify::verify_all_constants();
//! ```
//!
//! Without the `ffi` feature, `verify_all_constants()` is a no-op.
//!
//! ## Architecture
//!
//! - **Execution**: Uses Rust `const fn` (zero FFI overhead)
//! - **Verification**: Calls Lean4 FFI once at init to confirm correctness
//!
//! ## Platform Support
//!
//! - **Native**: Full Lean4 FFI verification against formal proofs
//! - **WASM**: Verification functions are no-ops (constants are compile-time values)
//!
//! This provides the best of both worlds: optimal execution performance with
//! formal verification guarantees on native, and full API compatibility on WASM.

#[cfg(all(feature = "ffi", not(target_arch = "wasm32")))]
use atlas_lean_ffi::{io, raw};

#[cfg(all(feature = "ffi", not(target_arch = "wasm32")))]
use crate::axioms::{OCTONION_DIM, TRIALITY};
#[cfg(all(feature = "ffi", not(target_arch = "wasm32")))]
use crate::constants::{
    BOUNDARY_AUT_ORDER, BOUNDARY_SIZE, BYTES, CENTRAL_CHARGE, CONSERVATION_PERIOD, ORBIT_COUNT,
    PAGES, RESONANCE,
};

/// Verification result containing any mismatches found.
#[derive(Debug, Clone, Default)]
pub struct VerificationResult {
    /// List of constant name, expected value, actual Lean4 value for any mismatches.
    pub mismatches: Vec<(&'static str, u64, u64)>,
}

impl VerificationResult {
    /// Returns true if all constants match Lean4 proofs.
    #[must_use]
    pub fn is_ok(&self) -> bool {
        self.mismatches.is_empty()
    }

    /// Returns the number of mismatches found.
    #[must_use]
    pub fn mismatch_count(&self) -> usize {
        self.mismatches.len()
    }
}

/// Verify all Rust constants match Lean4 proven values.
///
/// This function calls Lean4 FFI to retrieve the formally proven values and
/// compares them against our Rust compile-time constants. Any mismatch indicates
/// a serious bug that must be fixed before execution.
///
/// # Platform Behavior
///
/// - **Native**: Calls Lean4 FFI to compare values, panics on mismatch
/// - **WASM**: No-op (constants are compile-time verified, FFI unavailable)
///
/// # Panics
///
/// On native targets with FFI enabled, panics if any Rust constant doesn't match the Lean4 formal proof.
///
/// # Safety
///
/// When FFI is enabled, requires Lean4 runtime to be initialized via
/// `atlas_lean_ffi::init::initialize()`.
///
/// # Example
///
/// ```no_run
/// #[cfg(all(feature = "ffi", not(target_arch = "wasm32")))]
/// atlas_lean_ffi::init::initialize();
/// atlas_primitives::verify::verify_all_constants();
/// ```
#[cfg(all(feature = "ffi", not(target_arch = "wasm32")))]
pub fn verify_all_constants() {
    let result = verify_all_constants_checked();
    if !result.is_ok() {
        let mut msg = String::from("Lean4 verification failed! Mismatches:\n");
        for (name, rust_val, lean_val) in &result.mismatches {
            msg.push_str(&format!(
                "  {}: Rust={}, Lean4={}\n",
                name, rust_val, lean_val
            ));
        }
        panic!("{}", msg);
    }
}

/// Verify all Rust constants match Lean4 proven values - stub version.
///
/// When FFI is disabled or on WASM, this is a no-op since constants are
/// compile-time values and Lean4 FFI is unavailable. The constants have
/// been verified during FFI-enabled development builds.
#[cfg(any(not(feature = "ffi"), target_arch = "wasm32"))]
pub fn verify_all_constants() {
    // Stub - constants are compile-time values, no runtime verification when FFI disabled
}

/// Verify all constants and return detailed results without panicking.
///
/// Use this for programmatic verification where you want to handle mismatches
/// gracefully.
///
/// # Platform Behavior
///
/// - **Native**: Returns detailed verification results from Lean4 FFI
/// - **WASM**: Returns `VerificationResult::default()` (always ok)
///
/// # Safety
///
/// When FFI is enabled, requires Lean4 runtime to be initialized via
/// `atlas_lean_ffi::init::initialize()`.
#[cfg(all(feature = "ffi", not(target_arch = "wasm32")))]
#[must_use]
pub fn verify_all_constants_checked() -> VerificationResult {
    let mut result = VerificationResult::default();
    let unit = io::lean_unit();

    // Axioms
    let lean_t = unsafe { raw::lean_triality(unit) };
    if TRIALITY != lean_t {
        result.mismatches.push(("triality", TRIALITY, lean_t));
    }

    let lean_o = unsafe { raw::lean_octonionDim(unit) };
    if OCTONION_DIM != lean_o {
        result
            .mismatches
            .push(("octonion_dim", OCTONION_DIM, lean_o));
    }

    // Level 1 constants
    let lean_cc = unsafe { raw::lean_centralCharge(unit) };
    if CENTRAL_CHARGE != lean_cc {
        result
            .mismatches
            .push(("central_charge", CENTRAL_CHARGE, lean_cc));
    }

    // Level 2 constants
    let lean_p = unsafe { raw::lean_pages(unit) };
    if PAGES != lean_p {
        result.mismatches.push(("pages", PAGES, lean_p));
    }

    let lean_b = unsafe { raw::lean_bytes(unit) };
    if BYTES != lean_b {
        result.mismatches.push(("bytes", BYTES, lean_b));
    }

    let lean_r = unsafe { raw::lean_resonance(unit) };
    if RESONANCE != lean_r {
        result.mismatches.push(("resonance", RESONANCE, lean_r));
    }

    // Level 3 constants
    let lean_cp = unsafe { raw::lean_conservationPeriod(unit) };
    if CONSERVATION_PERIOD != lean_cp {
        result
            .mismatches
            .push(("conservation_period", CONSERVATION_PERIOD, lean_cp));
    }

    let lean_bao = unsafe { raw::lean_boundaryAutOrder(unit) };
    if BOUNDARY_AUT_ORDER != lean_bao {
        result
            .mismatches
            .push(("boundary_aut_order", BOUNDARY_AUT_ORDER, lean_bao));
    }

    let lean_bs = unsafe { raw::lean_boundarySize(unit) };
    if (BOUNDARY_SIZE as u64) != lean_bs {
        result
            .mismatches
            .push(("boundary_size", BOUNDARY_SIZE as u64, lean_bs));
    }

    // Level 4 constants
    let lean_oc = unsafe { raw::lean_orbitCount(unit) };
    if (ORBIT_COUNT as u64) != lean_oc {
        result
            .mismatches
            .push(("orbit_count", ORBIT_COUNT as u64, lean_oc));
    }

    result
}

/// Verify all constants and return detailed results - stub version.
///
/// When FFI is disabled or on WASM, always returns success since constants
/// are compile-time values and Lean4 FFI is unavailable.
#[cfg(any(not(feature = "ffi"), target_arch = "wasm32"))]
#[must_use]
pub fn verify_all_constants_checked() -> VerificationResult {
    VerificationResult::default()
}

/// Verify the default orbit computation matches Lean4.
///
/// # Platform Behavior
///
/// - **Native**: Calls Lean4 FFI, panics on mismatch
/// - **WASM**: No-op (compile-time constants are verified)
///
/// # Panics
///
/// When FFI is enabled, panics if the default orbit doesn't match Lean4's computation.
///
/// # Safety
///
/// When FFI is enabled, requires Lean4 runtime to be initialized.
#[cfg(all(feature = "ffi", not(target_arch = "wasm32")))]
pub fn verify_default_orbit() {
    let unit = io::lean_unit();
    let lean_orbit = unsafe { raw::lean_computeOrbit(unit) };
    assert_eq!(
        lean_orbit, 0,
        "Default orbit mismatch: expected 0, got {}",
        lean_orbit
    );
}

/// Verify the default orbit computation - stub version.
///
/// When FFI is disabled or on WASM, this is a no-op since Lean4 FFI is unavailable.
#[cfg(any(not(feature = "ffi"), target_arch = "wasm32"))]
pub fn verify_default_orbit() {
    // Stub - no-op when FFI is disabled
}

/// Tests that work on all targets
#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_verification_result_default() {
        let result = VerificationResult::default();
        assert!(result.is_ok());
        assert_eq!(result.mismatch_count(), 0);
    }

    #[test]
    fn test_verify_functions_exist() {
        // These functions exist on all targets (WASM stubs or native FFI)
        verify_all_constants();
        let result = verify_all_constants_checked();
        assert!(result.is_ok());
        verify_default_orbit();
    }
}

/// Tests for FFI-enabled builds only (require Lean4 FFI)
#[cfg(all(test, feature = "ffi", not(target_arch = "wasm32")))]
mod ffi_tests {
    use super::*;
    use std::sync::Once;

    static INIT: Once = Once::new();

    fn ensure_lean_initialized() {
        INIT.call_once(|| {
            atlas_lean_ffi::init::initialize();
        });
    }

    #[test]
    fn test_verify_all_constants_pass() {
        ensure_lean_initialized();
        let result = verify_all_constants_checked();
        assert!(
            result.is_ok(),
            "Verification failed with {} mismatches: {:?}",
            result.mismatch_count(),
            result.mismatches
        );
    }

    #[test]
    fn test_verify_all_constants_no_panic() {
        ensure_lean_initialized();
        // Should not panic if constants are correct
        verify_all_constants();
    }

    #[test]
    fn test_verify_default_orbit() {
        ensure_lean_initialized();
        verify_default_orbit();
    }
}
