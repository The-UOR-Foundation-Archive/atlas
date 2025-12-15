//! Lean4 Boundary State Operations (Verification Only)
//!
//! The toroidal boundary T² = ℤ/48 × ℤ/256 with 12,288 cells.
//!
//! ## Important: Verification-Only API
//!
//! These functions access Lean4's global boundary state, NOT the Rust
//! `ToroidalBoundary` struct. They are intended for:
//!
//! 1. **Verification**: Comparing Rust state against Lean4 formal proofs
//! 2. **Synchronization**: Syncing Rust state to/from Lean4 for debugging
//!
//! **For execution**, use `ToroidalBoundary` from `atlas-runtime` instead.
//! It provides zero-overhead direct array access.
//!
//! ## Platform Support
//!
//! - **Native**: Full Lean4 FFI operations
//! - **WASM**: Stub implementations (FFI unavailable)
//!
//! ## Source
//!
//! - `lean/ComputationalCosmos/Tier1/Boundary.lean`

use crate::types::{Byte, Cell, Page, Res96};

#[cfg(not(target_arch = "wasm32"))]
use atlas_lean_ffi::io;

/// Get resonance value at (page, byte) from Lean4 global state.
///
/// **NOTE**: This reads from Lean4's boundary state, NOT from `ToroidalBoundary`.
/// Use only for verification. Hot paths should use `ToroidalBoundary::get()`.
///
/// # Platform Behavior
///
/// - **Native**: Reads from Lean4's global boundary state
/// - **WASM**: Returns `Res96::ZERO` (Lean4 FFI unavailable)
///
/// # Source
///
/// `lean/ComputationalCosmos/Tier1/Boundary.lean:boundaryGetFFI`
#[cfg(not(target_arch = "wasm32"))]
#[inline]
#[must_use]
pub fn boundary_get(page: Page, byte: Byte) -> Res96 {
    let value = unsafe { io::boundary_get(page.value(), byte.value()) };
    Res96::new(value)
}

/// Get resonance value at (page, byte) - WASM stub.
///
/// Returns `Res96::ZERO` since Lean4 FFI is unavailable on WASM.
#[cfg(target_arch = "wasm32")]
#[inline]
#[must_use]
pub fn boundary_get(_page: Page, _byte: Byte) -> Res96 {
    Res96::ZERO
}

/// Set resonance value at (page, byte) in Lean4 global state.
///
/// **NOTE**: This writes to Lean4's boundary state, NOT to `ToroidalBoundary`.
/// Use only for verification. Hot paths should use `ToroidalBoundary::set()`.
///
/// # Platform Behavior
///
/// - **Native**: Writes to Lean4's global boundary state
/// - **WASM**: No-op (Lean4 FFI unavailable)
///
/// # Source
///
/// `lean/ComputationalCosmos/Tier1/Boundary.lean:boundarySetFFI`
#[cfg(not(target_arch = "wasm32"))]
#[inline]
pub fn boundary_set(page: Page, byte: Byte, value: Res96) {
    unsafe {
        io::boundary_set(page.value(), byte.value(), value.value());
    }
}

/// Set resonance value at (page, byte) - WASM stub.
///
/// No-op since Lean4 FFI is unavailable on WASM.
#[cfg(target_arch = "wasm32")]
#[inline]
pub fn boundary_set(_page: Page, _byte: Byte, _value: Res96) {
    // WASM stub - no-op
}

/// Get resonance value at cell from Lean4 global state.
///
/// **NOTE**: This reads from Lean4's boundary state, NOT from `ToroidalBoundary`.
/// Use only for verification.
#[inline]
#[must_use]
pub fn get_cell(cell: Cell) -> Res96 {
    boundary_get(cell.page, cell.byte)
}

/// Set resonance value at cell in Lean4 global state.
///
/// **NOTE**: This writes to Lean4's boundary state, NOT to `ToroidalBoundary`.
/// Use only for verification.
#[inline]
pub fn set_cell(cell: Cell, value: Res96) {
    boundary_set(cell.page, cell.byte, value);
}

/// Tests for native target only (require Lean4 FFI)
#[cfg(all(test, not(target_arch = "wasm32")))]
mod tests {
    use super::*;
    use std::sync::Once;

    static INIT: Once = Once::new();

    /// Ensure Lean runtime is initialized before tests
    fn ensure_lean_initialized() {
        INIT.call_once(|| {
            atlas_lean_ffi::init::initialize();
        });
    }

    #[test]
    #[ignore = "Requires Lean IO boundary state initialization - complex Init library dependencies"]
    fn test_boundary_operations() {
        ensure_lean_initialized();
        let page = Page::new(0);
        let byte = Byte::new(0);

        // Set a value
        boundary_set(page, byte, Res96::new(42));

        // Get it back
        let value = boundary_get(page, byte);
        assert_eq!(value.value(), 42);
    }

    #[test]
    #[ignore = "Requires Lean IO boundary operations"]
    fn test_cell_operations() {
        ensure_lean_initialized();
        let cell = Cell::from_coords(1, 10);

        // Set and get through cell interface
        set_cell(cell, Res96::new(77));
        let value = get_cell(cell);
        assert_eq!(value.value(), 77);
    }

    #[test]
    #[ignore = "Requires Lean IO boundary operations"]
    fn test_modular_arithmetic() {
        ensure_lean_initialized();
        let page = Page::new(5);
        let byte = Byte::new(100);

        // Values should wrap at 96
        boundary_set(page, byte, Res96::new(200));
        let value = boundary_get(page, byte);
        assert_eq!(value.value(), 200 % 96);
    }
}
