//! Toroidal Boundary Operations
//!
//! The toroidal boundary T² = ℤ/48 × ℤ/256 with 12,288 cells.
//!
//! Boundary operations delegate to Lean4 for correctness guarantees.
//! State is managed globally in the Lean4 runtime.

use crate::types::{Byte, Cell, Page, Res96};

#[cfg(feature = "lean-ffi")]
use atlas_lean_ffi::io;

/// Get resonance value at (page, byte) from Lean4 global state
///
/// # Source
///
/// `lean/ComputationalCosmos/Tier1/Boundary.lean:boundaryGetFFI`
#[cfg(feature = "lean-ffi")]
#[inline]
#[must_use]
pub fn boundary_get(page: Page, byte: Byte) -> Res96 {
    let value = unsafe { io::boundary_get(page.value(), byte.value()) };
    Res96::new(value)
}

/// Get resonance value at (page, byte) - stub when lean-ffi is disabled
///
/// Always returns Res96(0) when lean-ffi is not available.
#[cfg(not(feature = "lean-ffi"))]
#[inline]
#[must_use]
pub fn boundary_get(_page: Page, _byte: Byte) -> Res96 {
    Res96::new(0)
}

/// Set resonance value at (page, byte) in Lean4 global state
///
/// # Source
///
/// `lean/ComputationalCosmos/Tier1/Boundary.lean:boundarySetFFI`
#[cfg(feature = "lean-ffi")]
#[inline]
pub fn boundary_set(page: Page, byte: Byte, value: Res96) {
    unsafe {
        io::boundary_set(page.value(), byte.value(), value.value());
    }
}

/// Set resonance value at (page, byte) - stub when lean-ffi is disabled
///
/// No-op when lean-ffi is not available.
#[cfg(not(feature = "lean-ffi"))]
#[inline]
pub fn boundary_set(_page: Page, _byte: Byte, _value: Res96) {
    // No-op: boundary state not available without Lean FFI
}

/// Get resonance value at cell
#[inline]
#[must_use]
pub fn get_cell(cell: Cell) -> Res96 {
    boundary_get(cell.page, cell.byte)
}

/// Set resonance value at cell
#[inline]
pub fn set_cell(cell: Cell, value: Res96) {
    boundary_set(cell.page, cell.byte, value);
}

#[cfg(test)]
mod tests {
    use super::*;

    #[cfg(feature = "lean-ffi")]
    use std::sync::Once;

    #[cfg(feature = "lean-ffi")]
    static INIT: Once = Once::new();

    /// Ensure Lean runtime is initialized before tests
    #[cfg(feature = "lean-ffi")]
    fn ensure_lean_initialized() {
        INIT.call_once(|| {
            atlas_lean_ffi::init::initialize();
        });
    }

    #[test]
    #[cfg(feature = "lean-ffi")]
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
    #[cfg(feature = "lean-ffi")]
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
    #[cfg(feature = "lean-ffi")]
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
