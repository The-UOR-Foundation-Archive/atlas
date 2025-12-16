//! L/R/κ Pipeline: Holographic Operators
//!
//! Three operators connect the boundary to the higher-dimensional Griess algebra.
//!
//! - **L (Lift):** Boundary → Griess\[196,884\]
//! - **R (Restrict):** Griess\[196,884\] → Boundary
//! - **κ (Crush):** Res96 → Bool
//!
//! ## Mathematical Background
//!
//! The boundary is the "holographic screen" encoding bulk information.
//! The 196,884-dimensional Griess algebra is the bulk space, containing:
//! - 12,288 direct boundary cells
//! - 36,864 triality extension cells (3 × 12,288)
//! - 147,456 octonion extension cells (12 × 12,288)
//! - 276 correction cells (C(24,2) = 24 × 23 / 2)
//!
//! Total: 12,288 + 36,864 + 147,456 + 276 = 196,884
//!
//! ## Adjunction
//!
//! L and R form an adjunction: L ⊣ R
//! - `L ∘ R = id` on boundary (for indices < 12,288)
//! - `R ∘ L ≠ id` on bulk (information loss)

use atlas_primitives::{Cell, Res96};

/// Griess algebra dimension (Monster representation)
pub const GRIESS_DIM: usize = 196_884;

/// Boundary size (holographic screen)
pub const BOUNDARY_SIZE: usize = 12_288;

/// Triality extension layers (3 × BOUNDARY_SIZE)
pub const TRIALITY_EXTENSION: usize = 36_864;

/// Octonion extension layers (12 × BOUNDARY_SIZE)
pub const OCTONION_EXTENSION: usize = 147_456;

/// Correction sector (C(24,2) = 276)
pub const CORRECTION_SECTOR: usize = 276;

/// Lift Operator: L: Boundary → Griess\[196,884\]
///
/// Embeds boundary cells into the 196,884-dimensional Griess space.
///
/// # Mapping
///
/// ```text
/// Cell(page, byte) → page * 256 + byte
/// ```
///
/// This gives a direct embedding of the boundary into the first 12,288
/// dimensions of the Griess algebra.
#[derive(Debug, Clone, Copy, Default)]
pub struct LiftOp;

impl LiftOp {
    /// Lift a boundary cell to a Griess index.
    ///
    /// # Arguments
    ///
    /// * `cell` - A cell in the boundary
    ///
    /// # Returns
    ///
    /// The corresponding index in Griess space [0, 12287]
    #[must_use]
    #[inline(always)]
    pub fn lift(cell: Cell) -> usize {
        cell.index()
    }

    /// Lift a cell with sector information.
    ///
    /// This extended lift includes the triality extension layers,
    /// allowing cells to be mapped to different regions of the bulk.
    ///
    /// # Arguments
    ///
    /// * `cell` - A cell in the boundary
    /// * `layer` - The extension layer (0 = direct, 1-3 = triality, 4-15 = octonion)
    ///
    /// # Returns
    ///
    /// The corresponding index in Griess space
    #[must_use]
    #[inline(always)]
    pub fn lift_extended(cell: Cell, layer: u8) -> usize {
        let base = cell.index();
        match layer {
            0 => base, // Direct boundary [0, 12287]
            1..=3 => BOUNDARY_SIZE + (layer as usize - 1) * BOUNDARY_SIZE + base, // Triality [12288, 49151]
            4..=15 => {
                BOUNDARY_SIZE + TRIALITY_EXTENSION + (layer as usize - 4) * BOUNDARY_SIZE + base
            } // Octonion [49152, 196607]
            _ => BOUNDARY_SIZE + TRIALITY_EXTENSION + OCTONION_EXTENSION, // Correction start
        }
    }

    /// Get the maximum Griess index for direct boundary lift.
    #[must_use]
    #[inline(always)]
    pub const fn max_direct_index() -> usize {
        BOUNDARY_SIZE - 1
    }
}

/// Restrict Operator: R: Griess\[196,884\] → Boundary
///
/// Projects bulk states back to the boundary.
///
/// # Mapping
///
/// ```text
/// idx ∈ [0, 12287]        → Cell::from_index(idx)           (direct)
/// idx ∈ [12288, 49151]    → Cell::from_index((idx - 12288) % 12288)  (triality)
/// idx ∈ [49152, 196607]   → Cell::from_index((idx - 49152) % 12288)  (octonion)
/// idx ∈ [196608, 196883]  → Cell::from_coords(0, 0)         (correction)
/// ```
#[derive(Debug, Clone, Copy, Default)]
pub struct RestrictOp;

impl RestrictOp {
    /// Restrict a Griess index to a boundary cell.
    ///
    /// # Arguments
    ///
    /// * `idx` - An index in Griess space [0, 196883]
    ///
    /// # Returns
    ///
    /// The corresponding cell in the boundary
    #[must_use]
    #[inline(always)]
    pub fn restrict(idx: usize) -> Cell {
        if idx < BOUNDARY_SIZE {
            // Direct boundary sector [0, 12287]
            Cell::from_index(idx)
        } else if idx < BOUNDARY_SIZE + TRIALITY_EXTENSION {
            // Triality extension layers [12288, 49151]
            Cell::from_index((idx - BOUNDARY_SIZE) % BOUNDARY_SIZE)
        } else if idx < BOUNDARY_SIZE + TRIALITY_EXTENSION + OCTONION_EXTENSION {
            // Octonion extension layers [49152, 196607]
            Cell::from_index((idx - BOUNDARY_SIZE - TRIALITY_EXTENSION) % BOUNDARY_SIZE)
        } else {
            // Correction sector [196608, 196883]
            // Map all correction indices to origin
            Cell::from_coords(0, 0)
        }
    }

    /// Get the layer information for a Griess index.
    ///
    /// Returns (layer, local_index) where:
    /// - layer 0 = direct boundary
    /// - layers 1-3 = triality extensions
    /// - layers 4-15 = octonion extensions
    /// - layer 16 = correction sector
    #[must_use]
    #[inline(always)]
    pub fn layer_info(idx: usize) -> (u8, usize) {
        if idx < BOUNDARY_SIZE {
            (0, idx)
        } else if idx < BOUNDARY_SIZE + TRIALITY_EXTENSION {
            let offset = idx - BOUNDARY_SIZE;
            let layer = (offset / BOUNDARY_SIZE) as u8 + 1;
            let local = offset % BOUNDARY_SIZE;
            (layer, local)
        } else if idx < BOUNDARY_SIZE + TRIALITY_EXTENSION + OCTONION_EXTENSION {
            let offset = idx - BOUNDARY_SIZE - TRIALITY_EXTENSION;
            let layer = (offset / BOUNDARY_SIZE) as u8 + 4;
            let local = offset % BOUNDARY_SIZE;
            (layer, local)
        } else {
            let local = idx - BOUNDARY_SIZE - TRIALITY_EXTENSION - OCTONION_EXTENSION;
            (16, local)
        }
    }
}

/// Crush Operator: κ: Res96 → Bool
///
/// Collapses a resonance value to a boolean.
///
/// # Definition
///
/// ```text
/// κ(r) = r < 48
/// ```
///
/// # Properties
///
/// - Preserves budget sign: positive budget → true, negative budget → false
/// - Fixed points: κ(0) = true, κ(48) = false (both have zero budget)
/// - Mirror antisymmetry: κ(r) ≠ κ(mirror(r)) for most r
#[derive(Debug, Clone, Copy, Default)]
pub struct CrushOp;

impl CrushOp {
    /// Crush a resonance value to boolean.
    ///
    /// # Arguments
    ///
    /// * `r` - A resonance value in ℤ/96ℤ
    ///
    /// # Returns
    ///
    /// `true` if r < 48, `false` otherwise
    #[must_use]
    #[inline(always)]
    pub fn crush(r: Res96) -> bool {
        r.value() < 48
    }

    /// Crush with threshold.
    ///
    /// # Arguments
    ///
    /// * `r` - A resonance value
    /// * `threshold` - The threshold value (default is 48)
    ///
    /// # Returns
    ///
    /// `true` if r < threshold
    #[must_use]
    #[inline(always)]
    pub fn crush_with_threshold(r: Res96, threshold: u8) -> bool {
        r.value() < threshold as u64
    }

    /// Crush to ternary: negative, zero, or positive budget.
    ///
    /// # Returns
    ///
    /// - `-1` if budget is negative (r ≥ 49)
    /// - `0` if budget is zero (r = 0 or r = 48)
    /// - `1` if budget is positive (r ∈ [1, 47])
    #[must_use]
    #[inline(always)]
    pub fn crush_ternary(r: Res96) -> i8 {
        let v = r.value();
        if v == 0 || v == 48 {
            0
        } else if v < 48 {
            1
        } else {
            -1
        }
    }
}

/// Verify the adjunction property: L ∘ R = id on boundary.
///
/// For any cell in the boundary, lifting then restricting returns the same cell.
#[must_use]
pub fn verify_adjunction(cell: Cell) -> bool {
    let lifted = LiftOp::lift(cell);
    let restricted = RestrictOp::restrict(lifted);
    restricted.index() == cell.index()
}

/// Verify crush preserves budget sign.
#[must_use]
pub fn verify_crush_budget_sign(r: Res96) -> bool {
    let crushed = CrushOp::crush(r);
    let budget = r.signed_budget();

    // Positive budget should crush to true
    // Negative budget should crush to false
    // Zero budget (r=0 or r=48) can go either way
    if budget > 0 {
        crushed
    } else if budget < 0 {
        !crushed
    } else {
        true // Zero budget - both are valid
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_lift_basic() {
        let cell = Cell::from_index(0);
        assert_eq!(LiftOp::lift(cell), 0);

        let cell = Cell::from_index(12287);
        assert_eq!(LiftOp::lift(cell), 12287);
    }

    #[test]
    fn test_lift_extended() {
        let cell = Cell::from_index(100);

        // Layer 0 (direct)
        assert_eq!(LiftOp::lift_extended(cell, 0), 100);

        // Layer 1 (triality)
        assert_eq!(LiftOp::lift_extended(cell, 1), BOUNDARY_SIZE + 100);

        // Layer 4 (octonion)
        assert_eq!(
            LiftOp::lift_extended(cell, 4),
            BOUNDARY_SIZE + TRIALITY_EXTENSION + 100
        );
    }

    #[test]
    fn test_restrict_direct() {
        for i in 0..100 {
            let cell = RestrictOp::restrict(i);
            assert_eq!(cell.index(), i);
        }
    }

    #[test]
    fn test_restrict_triality() {
        // Index in triality layer should wrap to boundary
        let idx = BOUNDARY_SIZE + 500;
        let cell = RestrictOp::restrict(idx);
        assert_eq!(cell.index(), 500);
    }

    #[test]
    fn test_restrict_octonion() {
        // Index in octonion layer should wrap to boundary
        let idx = BOUNDARY_SIZE + TRIALITY_EXTENSION + 1000;
        let cell = RestrictOp::restrict(idx);
        assert_eq!(cell.index(), 1000);
    }

    #[test]
    fn test_restrict_correction() {
        // All correction indices map to origin
        for i in 0..10 {
            let idx = BOUNDARY_SIZE + TRIALITY_EXTENSION + OCTONION_EXTENSION + i;
            let cell = RestrictOp::restrict(idx);
            assert_eq!(cell.index(), 0);
        }
    }

    #[test]
    fn test_adjunction() {
        // L ∘ R = id on boundary
        for i in [0, 100, 1000, 5000, 10000, 12000].iter() {
            let cell = Cell::from_index(*i);
            assert!(verify_adjunction(cell));
        }
    }

    #[test]
    fn test_crush_basic() {
        assert!(CrushOp::crush(Res96::new(0))); // 0 < 48
        assert!(CrushOp::crush(Res96::new(47))); // 47 < 48
        assert!(!CrushOp::crush(Res96::new(48))); // 48 >= 48
        assert!(!CrushOp::crush(Res96::new(95))); // 95 >= 48
    }

    #[test]
    fn test_crush_ternary() {
        assert_eq!(CrushOp::crush_ternary(Res96::new(0)), 0); // Zero budget
        assert_eq!(CrushOp::crush_ternary(Res96::new(48)), 0); // Zero budget
        assert_eq!(CrushOp::crush_ternary(Res96::new(10)), 1); // Positive
        assert_eq!(CrushOp::crush_ternary(Res96::new(80)), -1); // Negative
    }

    #[test]
    fn test_crush_budget_sign() {
        // Positive budgets
        for i in 1..48 {
            assert!(verify_crush_budget_sign(Res96::new(i)));
        }

        // Negative budgets
        for i in 49..96 {
            assert!(verify_crush_budget_sign(Res96::new(i)));
        }

        // Zero budgets
        assert!(verify_crush_budget_sign(Res96::new(0)));
        assert!(verify_crush_budget_sign(Res96::new(48)));
    }

    #[test]
    fn test_layer_info() {
        // Direct
        assert_eq!(RestrictOp::layer_info(100), (0, 100));

        // Triality layer 1
        assert_eq!(RestrictOp::layer_info(BOUNDARY_SIZE + 500), (1, 500));

        // Triality layer 3
        assert_eq!(
            RestrictOp::layer_info(BOUNDARY_SIZE + 2 * BOUNDARY_SIZE + 300),
            (3, 300)
        );

        // Octonion layer 4
        assert_eq!(
            RestrictOp::layer_info(BOUNDARY_SIZE + TRIALITY_EXTENSION + 200),
            (4, 200)
        );

        // Correction sector
        assert_eq!(
            RestrictOp::layer_info(BOUNDARY_SIZE + TRIALITY_EXTENSION + OCTONION_EXTENSION + 50),
            (16, 50)
        );
    }

    #[test]
    fn test_griess_dimensions() {
        // Verify the dimensions add up correctly
        assert_eq!(
            BOUNDARY_SIZE + TRIALITY_EXTENSION + OCTONION_EXTENSION + CORRECTION_SECTOR,
            GRIESS_DIM
        );

        // Verify triality extension = 3 × boundary
        assert_eq!(TRIALITY_EXTENSION, 3 * BOUNDARY_SIZE);

        // Verify octonion extension = 12 × boundary
        assert_eq!(OCTONION_EXTENSION, 12 * BOUNDARY_SIZE);

        // Verify correction = C(24,2)
        assert_eq!(CORRECTION_SECTOR, 24 * 23 / 2);
    }
}
