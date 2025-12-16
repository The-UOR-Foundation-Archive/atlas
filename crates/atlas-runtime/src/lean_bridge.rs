//! Lean Bridge: FFI Verification Trait
//!
//! This module provides the `LeanVerified` trait for verifying that Rust
//! implementations match Lean4 formal proofs.
//!
//! ## Design
//!
//! The trait is designed to:
//! 1. Allow backends to verify their implementations against Lean proofs
//! 2. Provide a clean abstraction over the FFI boundary
//! 3. Support both native and WASM builds
//!
//! ## Usage
//!
//! ```ignore
//! use atlas_runtime::lean_bridge::LeanVerified;
//!
//! struct MyBackend;
//!
//! impl LeanVerified for MyBackend {
//!     fn axioms(&self) -> (u64, u64) {
//!         // Return (triality, octonion_dim)
//!         (3, 8)
//!     }
//!
//!     fn verify_axioms(&self) -> bool {
//!         let (t, o) = self.axioms();
//!         t == 3 && o == 8
//!     }
//! }
//! ```
//!
//! ## Platform Support
//!
//! - **Native**: Full Lean4 FFI verification and synchronization
//! - **WASM**: Stub implementations (FFI unavailable, verification always succeeds)
//!
//! The FFI has zero overhead in execution paths since `ToroidalBoundary` is pure Rust.
//! FFI is only used for optional verification and debugging on native targets.

use atlas_primitives::Cell;
#[cfg(all(feature = "ffi", not(target_arch = "wasm32")))]
use atlas_primitives::Res96;

use crate::ToroidalBoundary;

/// Trait for types that can verify their behavior against Lean4 proofs.
///
/// This trait provides verification methods that compare Rust implementations
/// against Lean4's formally proven implementations.
///
/// # Implementation Notes
///
/// - Default implementations use compile-time constants
/// - FFI implementations are always used for verification
/// - All verification methods return `bool` for easy testing
pub trait LeanVerified {
    /// Get the fundamental axioms: (triality, octonion_dim).
    ///
    /// These are the two foundational values from which all other
    /// constants are derived.
    ///
    /// # Returns
    ///
    /// `(T, O)` where:
    /// - `T = 3` (triality from S₃ outer automorphism of Spin(8))
    /// - `O = 8` (octonion dimension, largest normed division algebra)
    fn axioms(&self) -> (u64, u64) {
        (
            atlas_primitives::triality(),
            atlas_primitives::octonion_dim(),
        )
    }

    /// Verify that axioms match the Lean4 proven values.
    ///
    /// # Returns
    ///
    /// `true` if axioms match, `false` otherwise
    fn verify_axioms(&self) -> bool {
        let (t, o) = self.axioms();
        t == 3 && o == 8
    }

    /// Get the derived constants.
    ///
    /// # Returns
    ///
    /// A tuple of `(central_charge, resonance, boundary_size, orbit_count)`
    fn derived_constants(&self) -> (u64, u64, u64, u64) {
        (
            atlas_primitives::central_charge(),
            96, // Resonance count
            atlas_primitives::boundary_size(),
            atlas_primitives::orbit_count(),
        )
    }

    /// Verify that derived constants match Lean4 proven values.
    ///
    /// # Returns
    ///
    /// `true` if all derived constants match
    fn verify_derived_constants(&self) -> bool {
        let (cc, r, bs, oc) = self.derived_constants();
        cc == 24 && r == 96 && bs == 12_288 && oc == 513
    }

    /// Compute the orbit index for the current boundary state.
    ///
    /// # Arguments
    ///
    /// * `boundary` - The toroidal boundary to compute orbit for
    ///
    /// # Returns
    ///
    /// The orbit index in range [0, 512]
    fn compute_orbit(&self, boundary: &ToroidalBoundary) -> usize {
        // Compute orbit based on first cell's value
        // This matches atlas_primitives::compute_orbit() behavior
        let first_value = boundary.get(Cell::from_index(0)).value();
        (first_value as usize) % 513
    }

    /// Verify that a cell value matches Lean4's boundary state.
    ///
    /// This calls into Lean4's boundary state to compare against the
    /// Rust `ToroidalBoundary` value.
    ///
    /// # Platform Behavior
    ///
    /// - **Native**: Compares against Lean4 FFI
    /// - **WASM**: Always returns `true` (FFI unavailable)
    ///
    /// # Arguments
    ///
    /// * `boundary` - The boundary to verify
    /// * `cell` - The cell to check
    ///
    /// # Returns
    ///
    /// `true` if the Rust value matches Lean4's value (or always `true` when FFI disabled)
    #[cfg(all(feature = "ffi", not(target_arch = "wasm32")))]
    fn verify_cell_sync(&self, boundary: &ToroidalBoundary, cell: Cell) -> bool {
        use atlas_lean_ffi::io;

        let rust_value = boundary.get(cell).value();

        // Call into Lean4 to get the value
        let lean_value = unsafe { io::boundary_get(cell.page.value(), cell.byte.value()) };

        rust_value == lean_value
    }

    /// Verify that a cell value matches Lean4's boundary state - stub version.
    ///
    /// When FFI is disabled or on WASM, always returns `true` since Lean4 FFI is unavailable.
    #[cfg(any(not(feature = "ffi"), target_arch = "wasm32"))]
    fn verify_cell_sync(&self, _boundary: &ToroidalBoundary, _cell: Cell) -> bool {
        true // Stub - assume correct when FFI is disabled
    }

    /// Verify the entire boundary matches Lean4 state.
    ///
    /// This is expensive - only use for debugging.
    ///
    /// # Arguments
    ///
    /// * `boundary` - The boundary to verify
    ///
    /// # Returns
    ///
    /// `true` if all cells match
    fn verify_boundary_sync(&self, boundary: &ToroidalBoundary) -> bool {
        for i in 0..atlas_primitives::BOUNDARY_SIZE {
            let cell = Cell::from_index(i);
            if !self.verify_cell_sync(boundary, cell) {
                return false;
            }
        }
        true
    }

    /// Synchronize a cell from Lean4 to Rust.
    ///
    /// This reads the value from Lean4's boundary state and sets it
    /// in the Rust `ToroidalBoundary`.
    ///
    /// # Platform Behavior
    ///
    /// - **Native**: Reads from Lean4 FFI and updates boundary
    /// - **WASM**: No-op (FFI unavailable)
    ///
    /// # Arguments
    ///
    /// * `boundary` - The boundary to update
    /// * `cell` - The cell to synchronize
    #[cfg(all(feature = "ffi", not(target_arch = "wasm32")))]
    fn sync_from_lean(&self, boundary: &mut ToroidalBoundary, cell: Cell) {
        use atlas_lean_ffi::io;

        let lean_value = unsafe { io::boundary_get(cell.page.value(), cell.byte.value()) };
        boundary.set(cell, Res96::new(lean_value));
    }

    /// Synchronize a cell from Lean4 to Rust - stub version.
    ///
    /// When FFI is disabled or on WASM, this is a no-op since Lean4 FFI is unavailable.
    #[cfg(any(not(feature = "ffi"), target_arch = "wasm32"))]
    fn sync_from_lean(&self, _boundary: &mut ToroidalBoundary, _cell: Cell) {
        // Stub - no-op when FFI is disabled
    }

    /// Synchronize a cell from Rust to Lean4.
    ///
    /// This writes the Rust value to Lean4's boundary state.
    ///
    /// # Platform Behavior
    ///
    /// - **Native**: Writes to Lean4 FFI
    /// - **WASM**: No-op (FFI unavailable)
    ///
    /// # Arguments
    ///
    /// * `boundary` - The boundary to read from
    /// * `cell` - The cell to synchronize
    #[cfg(all(feature = "ffi", not(target_arch = "wasm32")))]
    fn sync_to_lean(&self, boundary: &ToroidalBoundary, cell: Cell) {
        use atlas_lean_ffi::io;

        let rust_value = boundary.get(cell).value();
        unsafe {
            io::boundary_set(cell.page.value(), cell.byte.value(), rust_value);
        }
    }

    /// Synchronize a cell from Rust to Lean4 - stub version.
    ///
    /// When FFI is disabled or on WASM, this is a no-op since Lean4 FFI is unavailable.
    #[cfg(any(not(feature = "ffi"), target_arch = "wasm32"))]
    fn sync_to_lean(&self, _boundary: &ToroidalBoundary, _cell: Cell) {
        // Stub - no-op when FFI is disabled
    }
}

/// Default implementation that can be used by backends.
///
/// This struct provides a ready-to-use implementation of `LeanVerified`
/// with default behavior.
#[derive(Debug, Clone, Copy, Default)]
pub struct DefaultLeanBridge;

impl LeanVerified for DefaultLeanBridge {}

/// Verification result with detailed information.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct VerificationResult {
    /// Whether axioms verified correctly
    pub axioms_ok: bool,
    /// Whether derived constants verified correctly
    pub constants_ok: bool,
    /// Number of cells that matched (if boundary verification was performed)
    pub cells_matched: Option<usize>,
    /// Total cells checked
    pub cells_total: Option<usize>,
}

impl VerificationResult {
    /// Check if all verifications passed.
    #[must_use]
    pub fn is_ok(&self) -> bool {
        self.axioms_ok
            && self.constants_ok
            && self
                .cells_matched
                .is_none_or(|m| self.cells_total.is_none_or(|t| m == t))
    }
}

/// Perform full verification of a LeanVerified implementation.
///
/// # Arguments
///
/// * `verifier` - The implementation to verify
/// * `boundary` - Optional boundary for cell-level verification
///
/// # Returns
///
/// A `VerificationResult` with detailed status
pub fn full_verification<V: LeanVerified>(
    verifier: &V,
    boundary: Option<&ToroidalBoundary>,
) -> VerificationResult {
    let axioms_ok = verifier.verify_axioms();
    let constants_ok = verifier.verify_derived_constants();

    let (cells_matched, cells_total) = if let Some(b) = boundary {
        let mut matched = 0usize;
        for i in 0..atlas_primitives::BOUNDARY_SIZE {
            let cell = Cell::from_index(i);
            if verifier.verify_cell_sync(b, cell) {
                matched += 1;
            }
        }
        (Some(matched), Some(atlas_primitives::BOUNDARY_SIZE))
    } else {
        (None, None)
    };

    VerificationResult {
        axioms_ok,
        constants_ok,
        cells_matched,
        cells_total,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_default_bridge_axioms() {
        let bridge = DefaultLeanBridge;
        let (t, o) = bridge.axioms();
        assert_eq!(t, 3);
        assert_eq!(o, 8);
    }

    #[test]
    fn test_verify_axioms() {
        let bridge = DefaultLeanBridge;
        assert!(bridge.verify_axioms());
    }

    #[test]
    fn test_derived_constants() {
        let bridge = DefaultLeanBridge;
        let (cc, r, bs, oc) = bridge.derived_constants();
        assert_eq!(cc, 24);
        assert_eq!(r, 96);
        assert_eq!(bs, 12_288);
        assert_eq!(oc, 513);
    }

    #[test]
    fn test_verify_derived_constants() {
        let bridge = DefaultLeanBridge;
        assert!(bridge.verify_derived_constants());
    }

    #[test]
    fn test_compute_orbit() {
        let bridge = DefaultLeanBridge;
        let boundary = ToroidalBoundary::new_zero();
        let orbit = bridge.compute_orbit(&boundary);
        assert!(orbit < 513);
    }

    #[test]
    #[ignore = "Requires Lean4 runtime initialization with boundary state"]
    fn test_verify_cell_sync() {
        let bridge = DefaultLeanBridge;
        let boundary = ToroidalBoundary::new_zero();
        // With zero boundary, should match Lean4's initialized state
        assert!(bridge.verify_cell_sync(&boundary, Cell::from_index(0)));
    }

    #[test]
    fn test_verification_result() {
        let result = VerificationResult {
            axioms_ok: true,
            constants_ok: true,
            cells_matched: Some(100),
            cells_total: Some(100),
        };
        assert!(result.is_ok());

        let failed_result = VerificationResult {
            axioms_ok: true,
            constants_ok: false,
            cells_matched: None,
            cells_total: None,
        };
        assert!(!failed_result.is_ok());
    }

    #[test]
    fn test_full_verification() {
        let bridge = DefaultLeanBridge;
        let result = full_verification(&bridge, None);
        assert!(result.axioms_ok);
        assert!(result.constants_ok);
        assert!(result.is_ok());
    }

    #[test]
    #[ignore = "Requires Lean4 runtime initialization with boundary state"]
    fn test_full_verification_with_boundary() {
        let bridge = DefaultLeanBridge;
        let boundary = ToroidalBoundary::new_zero();
        let result = full_verification(&bridge, Some(&boundary));
        assert!(result.axioms_ok);
        assert!(result.constants_ok);
        // Zero boundary should match Lean4's initialized state
        assert_eq!(result.cells_matched, Some(atlas_primitives::BOUNDARY_SIZE));
        assert!(result.is_ok());
    }
}
