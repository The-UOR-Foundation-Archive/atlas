//! Toroidal Boundary Operations
//!
//! The toroidal boundary T² = ℤ/48 × ℤ/256 with 12,288 cells.
//!
//! Boundary operations delegate to Lean4 for correctness guarantees.
//! State is managed globally in the Lean4 runtime.

use crate::types::{Page, Byte, Res96, Cell};
use atlas_lean_ffi::io;

/// Get resonance value at (page, byte) from Lean4 global state
///
/// # Source
///
/// `lean/ComputationalCosmos/Tier1/Boundary.lean:boundaryGetFFI`
#[inline]
#[must_use]
pub fn boundary_get(page: Page, byte: Byte) -> Res96 {
    let value = unsafe { io::boundary_get(page.value(), byte.value()) };
    Res96::new(value)
}

/// Set resonance value at (page, byte) in Lean4 global state
///
/// # Source
///
/// `lean/ComputationalCosmos/Tier1/Boundary.lean:boundarySetFFI`
#[inline]
pub fn boundary_set(page: Page, byte: Byte, value: Res96) {
    unsafe {
        io::boundary_set(page.value(), byte.value(), value.value());
    }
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

    #[test]
    fn test_boundary_operations() {
        let page = Page::new(0);
        let byte = Byte::new(0);

        // Set a value
        boundary_set(page, byte, Res96::new(42));

        // Get it back
        let value = boundary_get(page, byte);
        assert_eq!(value.value(), 42);
    }

    #[test]
    fn test_cell_operations() {
        let cell = Cell::from_coords(1, 10);

        // Set and get through cell interface
        set_cell(cell, Res96::new(77));
        let value = get_cell(cell);
        assert_eq!(value.value(), 77);
    }

    #[test]
    fn test_modular_arithmetic() {
        let page = Page::new(5);
        let byte = Byte::new(100);

        // Values should wrap at 96
        boundary_set(page, byte, Res96::new(200));
        let value = boundary_get(page, byte);
        assert_eq!(value.value(), 200 % 96);
    }
}
