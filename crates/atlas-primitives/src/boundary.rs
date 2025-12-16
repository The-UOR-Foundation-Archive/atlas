//! Global Boundary State Operations
//!
//! The toroidal boundary T² = ℤ/48 × ℤ/256 with 12,288 cells.
//!
//! ## Platform Behavior
//!
//! | Feature | Backend | Thread Safety |
//! |---------|---------|---------------|
//! | `ffi` enabled | Lean4 FFI | Lean4 runtime |
//! | `ffi` disabled | Pure Rust | Lock-free atomics |
//!
//! ## Zero-Copy Compliance
//!
//! All operations are zero-allocation:
//! - Static storage (no heap allocation)
//! - Atomic operations (lock-free)
//! - Stack-allocated returns
//!
//! ## Usage Note
//!
//! For execution hot paths, use `ToroidalBoundary` from `atlas-runtime`.
//! This module provides a global boundary state for verification and
//! API compatibility.
//!
//! ## Source
//!
//! - `lean/ComputationalCosmos/Tier1/Boundary.lean`

use crate::constants::BYTES;
use crate::types::{Byte, Cell, Page, Res96};

#[cfg(all(feature = "ffi", not(target_arch = "wasm32")))]
use atlas_lean_ffi::io;

#[cfg(any(not(feature = "ffi"), target_arch = "wasm32"))]
use crate::constants::BOUNDARY_SIZE;

#[cfg(any(not(feature = "ffi"), target_arch = "wasm32"))]
use core::sync::atomic::{AtomicU8, Ordering};

// ============================================================================
// Pure Rust Global Boundary State (when FFI is disabled)
// ============================================================================

/// Cache-aligned global boundary state for pure Rust mode.
///
/// Mirrors Lean4's global boundary state when FFI is disabled.
/// Uses `AtomicU8` for lock-free thread-safe access (required for rayon compatibility).
///
/// # Zero-Copy Compliance
///
/// - Static allocation (no heap allocation on access)
/// - Cache-line aligned (64 bytes) for optimal memory access
/// - Lock-free atomics for parallel verification
/// - Res96 values \[0,95\] fit in u8 (no conversion overhead)
#[cfg(any(not(feature = "ffi"), target_arch = "wasm32"))]
#[repr(C, align(64))]
struct GlobalBoundary {
    cells: [AtomicU8; BOUNDARY_SIZE],
}

#[cfg(any(not(feature = "ffi"), target_arch = "wasm32"))]
impl GlobalBoundary {
    /// Create a new zero-initialized global boundary.
    ///
    /// Uses const initialization for static allocation.
    #[allow(clippy::declare_interior_mutable_const)]
    const fn new() -> Self {
        // Use a const block to create the array at compile time
        // The clippy warning is a false positive - this is the standard pattern
        // for const-initializing atomic arrays in Rust.
        const ZERO: AtomicU8 = AtomicU8::new(0);
        Self {
            cells: [ZERO; BOUNDARY_SIZE],
        }
    }
}

#[cfg(any(not(feature = "ffi"), target_arch = "wasm32"))]
static RUST_BOUNDARY: GlobalBoundary = GlobalBoundary::new();

/// Compute linear index from (page, byte) coordinates.
///
/// # Branch-Free
///
/// Uses direct arithmetic, no bounds checking (Page/Byte are always valid).
#[cfg(any(not(feature = "ffi"), target_arch = "wasm32"))]
#[inline(always)]
const fn boundary_index(page: u64, byte: u64) -> usize {
    (page * BYTES + byte) as usize
}

/// Get resonance value at (page, byte) from Lean4 global state.
///
/// # Platform Behavior
///
/// - **With FFI**: Reads from Lean4's global boundary state
/// - **Without FFI**: Reads from pure Rust global state
///
/// # Source
///
/// `lean/ComputationalCosmos/Tier1/Boundary.lean:boundaryGetFFI`
#[cfg(all(feature = "ffi", not(target_arch = "wasm32")))]
#[inline]
#[must_use]
pub fn boundary_get(page: Page, byte: Byte) -> Res96 {
    let value = unsafe { io::boundary_get(page.value(), byte.value()) };
    Res96::new(value)
}

/// Get resonance value at (page, byte) - pure Rust version.
///
/// # Zero-Copy Compliance
///
/// - No heap allocation
/// - Single atomic load (Relaxed ordering)
/// - Branch-free index computation
/// - Stack-allocated return (Res96 is Copy)
#[cfg(any(not(feature = "ffi"), target_arch = "wasm32"))]
#[inline]
#[must_use]
pub fn boundary_get(page: Page, byte: Byte) -> Res96 {
    let idx = boundary_index(page.value(), byte.value());
    // SAFETY: idx is always valid (Page/Byte are bounded types)
    let value = RUST_BOUNDARY.cells[idx].load(Ordering::Relaxed);
    // No modulo needed - stored values are already in [0,95]
    Res96::new(u64::from(value))
}

/// Set resonance value at (page, byte) in global state.
///
/// # Platform Behavior
///
/// - **With FFI**: Writes to Lean4's global boundary state
/// - **Without FFI**: Writes to pure Rust global state
///
/// # Source
///
/// `lean/ComputationalCosmos/Tier1/Boundary.lean:boundarySetFFI`
#[cfg(all(feature = "ffi", not(target_arch = "wasm32")))]
#[inline]
pub fn boundary_set(page: Page, byte: Byte, value: Res96) {
    unsafe {
        io::boundary_set(page.value(), byte.value(), value.value());
    }
}

/// Set resonance value at (page, byte) - pure Rust version.
///
/// # Zero-Copy Compliance
///
/// - No heap allocation
/// - Single atomic store (Relaxed ordering)
/// - Branch-free index computation
/// - No return value (unit)
#[cfg(any(not(feature = "ffi"), target_arch = "wasm32"))]
#[inline]
pub fn boundary_set(page: Page, byte: Byte, value: Res96) {
    let idx = boundary_index(page.value(), byte.value());
    // value.value() is already in [0,95] (Res96 invariant), fits in u8
    #[allow(clippy::cast_possible_truncation)]
    RUST_BOUNDARY.cells[idx].store(value.value() as u8, Ordering::Relaxed);
}

/// Reset the global boundary state to all zeros.
///
/// Useful for testing to ensure deterministic state.
///
/// # Platform Behavior
///
/// - **With FFI**: No-op (cannot reset Lean4 state)
/// - **Without FFI**: Resets all 12,288 cells to zero
#[cfg(any(not(feature = "ffi"), target_arch = "wasm32"))]
pub fn boundary_reset() {
    for cell in &RUST_BOUNDARY.cells {
        cell.store(0, Ordering::Relaxed);
    }
}

/// Reset the global boundary state - FFI version (no-op).
///
/// Cannot reset Lean4's global state from Rust.
#[cfg(all(feature = "ffi", not(target_arch = "wasm32")))]
pub fn boundary_reset() {
    // No-op - cannot reset Lean4's global state
}

/// Get resonance value at cell from global state.
///
/// Convenience wrapper around `boundary_get` using `Cell` coordinates.
#[inline]
#[must_use]
pub fn get_cell(cell: Cell) -> Res96 {
    boundary_get(cell.page, cell.byte)
}

/// Set resonance value at cell in global state.
///
/// Convenience wrapper around `boundary_set` using `Cell` coordinates.
#[inline]
pub fn set_cell(cell: Cell, value: Res96) {
    boundary_set(cell.page, cell.byte, value);
}

/// Tests for FFI-enabled builds only (require Lean4 FFI)
#[cfg(all(test, feature = "ffi", not(target_arch = "wasm32")))]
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

/// Tests that work without FFI (pure Rust implementation)
#[cfg(test)]
mod non_ffi_tests {
    use super::*;

    #[test]
    fn test_boundary_get_set() {
        boundary_reset();

        let page = Page::new(0);
        let byte = Byte::new(0);

        boundary_set(page, byte, Res96::new(42));
        assert_eq!(boundary_get(page, byte).value(), 42);

        boundary_reset();
    }

    #[test]
    fn test_cell_operations() {
        boundary_reset();

        let cell = Cell::from_coords(5, 100);
        set_cell(cell, Res96::new(77));
        assert_eq!(get_cell(cell).value(), 77);

        boundary_reset();
    }

    #[test]
    fn test_modular_wrapping() {
        boundary_reset();

        let page = Page::new(10);
        let byte = Byte::new(50);

        // Res96::new handles modulo
        boundary_set(page, byte, Res96::new(200));
        assert_eq!(boundary_get(page, byte).value(), 200 % 96);

        boundary_reset();
    }

    #[test]
    fn test_boundary_edges() {
        boundary_reset();

        // Test boundary edges
        let last_page = Page::new(47);
        let last_byte = Byte::new(255);

        boundary_set(last_page, last_byte, Res96::new(95));
        assert_eq!(boundary_get(last_page, last_byte).value(), 95);

        boundary_reset();
    }

    #[test]
    fn test_boundary_reset() {
        // Set a value
        let page = Page::new(20);
        let byte = Byte::new(30);
        boundary_set(page, byte, Res96::new(50));
        assert_eq!(boundary_get(page, byte).value(), 50);

        // Reset and verify it's zero
        boundary_reset();
        assert_eq!(boundary_get(page, byte).value(), 0);
    }

    #[test]
    fn test_multiple_cells() {
        boundary_reset();

        // Set multiple cells
        for i in 0..10 {
            let cell = Cell::from_index(i);
            set_cell(cell, Res96::new(i as u64));
        }

        // Verify all values
        for i in 0..10 {
            let cell = Cell::from_index(i);
            assert_eq!(get_cell(cell).value(), i as u64);
        }

        boundary_reset();
    }
}
