//! Core Types for Atlas
//!
//! These types represent the fundamental structures of the computational cosmos:
//! - **Page**: Coordinate in ℤ/48
//! - **Byte**: Coordinate in ℤ/256
//! - **Res96**: Resonance value in ℤ/96
//! - **Cell**: Boundary cell (Page, Byte) pair
//!
//! All types are backed by Lean4 constants.

use serde::{Deserialize, Serialize};
use std::fmt;

/// Page coordinate (ℤ/48)
#[derive(Debug, Copy, Clone, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub struct Page(pub u64);

impl Page {
    /// Create a new Page, wrapping modulo 48
    #[must_use]
    pub fn new(value: u64) -> Self {
        Page(value % crate::constants::PAGES)
    }

    /// Get the underlying value
    #[must_use]
    pub fn value(self) -> u64 {
        self.0
    }
}

impl fmt::Display for Page {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "Page({})", self.0)
    }
}

/// Byte coordinate (ℤ/256)
#[derive(Debug, Copy, Clone, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub struct Byte(pub u64);

impl Byte {
    /// Create a new Byte, wrapping modulo 256
    #[must_use]
    pub fn new(value: u64) -> Self {
        Byte(value % crate::constants::BYTES)
    }

    /// Get the underlying value
    #[must_use]
    pub fn value(self) -> u64 {
        self.0
    }
}

impl fmt::Display for Byte {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "Byte({})", self.0)
    }
}

/// Resonance value (ℤ/96)
#[derive(Debug, Copy, Clone, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub struct Res96(pub u64);

impl Res96 {
    /// Create a new Res96, wrapping modulo 96
    #[must_use]
    pub fn new(value: u64) -> Self {
        Res96(value % crate::constants::RESONANCE)
    }

    /// Get the underlying value
    #[must_use]
    pub fn value(self) -> u64 {
        self.0
    }

    /// Create from unsigned budget value
    #[must_use]
    pub fn from_budget(value: u64) -> Self {
        Self::new(value)
    }

    /// Create from signed budget value in range [-47, 47]
    ///
    /// Maps signed budget to Res96:
    /// - Positive budgets [0, 47] → [0, 47]
    /// - Negative budgets [-47, -1] → [49, 95]
    #[must_use]
    pub fn from_signed_budget(budget: i8) -> Self {
        if budget >= 0 {
            Self::new(budget as u64)
        } else {
            // Negative budget: map to [49, 95]
            Self::new((96 + budget as i64) as u64)
        }
    }

    /// Mirror operation: 96 - value
    #[must_use]
    pub fn mirror(self) -> Self {
        Res96(crate::constants::RESONANCE - self.0)
    }

    /// Crush: maps [0,48) → true, [48,96) → false
    #[must_use]
    pub fn crush(self) -> bool {
        self.0 < 48
    }

    /// Get budget value (alias for value)
    #[must_use]
    pub fn budget(self) -> u64 {
        self.0
    }

    /// Get signed budget in range [-48, 47]
    ///
    /// Maps Res96 value to signed budget:
    /// - [0, 47] → [0, 47] (positive budgets)
    /// - [48, 95] → [-48, -1] (negative budgets)
    #[must_use]
    pub fn signed_budget(self) -> i8 {
        if self.0 < 48 {
            self.0 as i8
        } else {
            // [48, 95] → [-48, -1]
            // value 48 → budget -48
            // value 95 → budget -1
            (self.0 as i8).wrapping_sub(96)
        }
    }

    /// Zero resonance
    pub const ZERO: Self = Res96(0);
}

impl fmt::Display for Res96 {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "Res96({})", self.0)
    }
}

impl Default for Res96 {
    fn default() -> Self {
        Self::ZERO
    }
}

/// Boundary cell (Page, Byte) coordinate pair
#[derive(Debug, Copy, Clone, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub struct Cell {
    /// Page coordinate
    pub page: Page,
    /// Byte coordinate
    pub byte: Byte,
}

impl Cell {
    /// Create a new cell
    #[must_use]
    pub fn new(page: Page, byte: Byte) -> Self {
        Cell { page, byte }
    }

    /// Create cell from raw values
    #[must_use]
    pub fn from_coords(page: u64, byte: u64) -> Self {
        Cell {
            page: Page::new(page),
            byte: Byte::new(byte),
        }
    }

    /// Get linear index in boundary (0..12288)
    #[must_use]
    pub fn to_index(self) -> usize {
        (self.page.value() * crate::constants::BYTES + self.byte.value()) as usize
    }

    /// Get linear index in boundary (alias for to_index)
    #[must_use]
    pub fn index(self) -> usize {
        self.to_index()
    }

    /// Create cell from linear index
    #[must_use]
    pub fn from_index(idx: usize) -> Self {
        let idx = idx % crate::constants::BOUNDARY_SIZE;
        let page = (idx as u64) / crate::constants::BYTES;
        let byte = (idx as u64) % crate::constants::BYTES;
        Cell::from_coords(page, byte)
    }
}

impl fmt::Display for Cell {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "Cell({}, {})", self.page.0, self.byte.0)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_page_wrapping() {
        assert_eq!(Page::new(0).value(), 0);
        assert_eq!(Page::new(47).value(), 47);
        assert_eq!(Page::new(48).value(), 0);
        assert_eq!(Page::new(49).value(), 1);
    }

    #[test]
    fn test_byte_wrapping() {
        assert_eq!(Byte::new(0).value(), 0);
        assert_eq!(Byte::new(255).value(), 255);
        assert_eq!(Byte::new(256).value(), 0);
        assert_eq!(Byte::new(257).value(), 1);
    }

    #[test]
    fn test_res96_wrapping() {
        assert_eq!(Res96::new(0).value(), 0);
        assert_eq!(Res96::new(95).value(), 95);
        assert_eq!(Res96::new(96).value(), 0);
        assert_eq!(Res96::new(97).value(), 1);
    }

    #[test]
    fn test_cell_index_conversion() {
        let cell = Cell::from_coords(0, 0);
        assert_eq!(cell.to_index(), 0);

        let cell = Cell::from_coords(1, 0);
        assert_eq!(cell.to_index(), 256);

        let cell = Cell::from_index(0);
        assert_eq!(cell.page.value(), 0);
        assert_eq!(cell.byte.value(), 0);

        let cell = Cell::from_index(256);
        assert_eq!(cell.page.value(), 1);
        assert_eq!(cell.byte.value(), 0);

        // Round-trip
        for idx in [0, 1, 256, 257, 12287] {
            let cell = Cell::from_index(idx);
            assert_eq!(cell.to_index(), idx);
        }
    }
}
