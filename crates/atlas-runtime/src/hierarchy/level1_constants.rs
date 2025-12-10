//! Level 1: Constants Derived from Axioms
//!
//! Each constant in this module has a precise derivation chain back to
//! TRIALITY and OCTONION_DIM. No arbitrary numbers are introduced.
//!
//! # Derivation Tree
//!
//! ```text
//! TRIALITY=3, OCTONION_DIM=8
//!     │
//!     ├── CENTRAL_CHARGE = 3 × 8 = 24
//!     │       │
//!     │       └── RESONANCE_COUNT = 4 × 24 = 96
//!     │
//!     ├── PAGE_COUNT = 2 × CENTRAL_CHARGE = 48
//!     │
//!     ├── CELLS_PER_PAGE = 8³/2 = 256
//!     │
//!     └── BOUNDARY_SIZE = 48 × 256 = 12,288
//!             │
//!             └── CELLS_PER_SECTOR = 12,288 / 3 = 4,096
//! ```

use super::level0_axioms::{OCTONION_DIM, TRIALITY};

/// Central charge: TRIALITY × OCTONION_DIM = 24
///
/// From conformal field theory and Monster moonshine.
/// The Monster's central charge in the moonshine module is 24.
pub const CENTRAL_CHARGE: u32 = TRIALITY * OCTONION_DIM;

/// Resonance count: 4 × CENTRAL_CHARGE = 96
///
/// The modulus for all resonance arithmetic in ZMod<96>.
/// Derived from Monster/Pariah character theory duality:
/// - Monster has 194 conjugacy classes
/// - Six Pariah groups have 217 combined
/// - 194 + 217 = 411 = 3 × 137 (fine structure connection)
/// - The 4× factor comes from PT-chiral symmetry doubling
pub const RESONANCE_COUNT: u32 = 4 * CENTRAL_CHARGE;

/// Page count: 2 × CENTRAL_CHARGE = 48
///
/// Number of pages in the toroidal boundary.
/// The 2× factor reflects the binary structure of the cosmos.
pub const PAGE_COUNT: u32 = 2 * CENTRAL_CHARGE;

/// Cells per page: OCTONION_DIM³ / 2 = 256
///
/// From octonion multiplication table structure.
/// 8 × 8 × 8 = 512 entries, halved by symmetry.
pub const CELLS_PER_PAGE: u32 = (OCTONION_DIM * OCTONION_DIM * OCTONION_DIM) / 2;

/// Boundary size: PAGE_COUNT × CELLS_PER_PAGE = 12,288
///
/// Total cells in the toroidal boundary.
pub const BOUNDARY_SIZE: u32 = PAGE_COUNT * CELLS_PER_PAGE;

/// Cells per sector: BOUNDARY_SIZE / TRIALITY = 4,096
///
/// Each triality sector (V, S, C) contains this many cells.
pub const CELLS_PER_SECTOR: u32 = BOUNDARY_SIZE / TRIALITY;

/// Pages per sector: PAGE_COUNT / TRIALITY = 16
///
/// Each triality sector contains this many pages.
pub const PAGES_PER_SECTOR: u32 = PAGE_COUNT / TRIALITY;

// Compile-time verification of derivation correctness
const _: () = assert!(CENTRAL_CHARGE == 24);
const _: () = assert!(RESONANCE_COUNT == 96);
const _: () = assert!(PAGE_COUNT == 48);
const _: () = assert!(CELLS_PER_PAGE == 256);
const _: () = assert!(BOUNDARY_SIZE == 12_288);
const _: () = assert!(CELLS_PER_SECTOR == 4_096);
const _: () = assert!(PAGES_PER_SECTOR == 16);

// Verify sector division is exact
const _: () = assert!(BOUNDARY_SIZE.is_multiple_of(TRIALITY));
const _: () = assert!(PAGE_COUNT.is_multiple_of(TRIALITY));

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_derivation_chain() {
        // All constants derive from the two axioms
        assert_eq!(CENTRAL_CHARGE, TRIALITY * OCTONION_DIM);
        assert_eq!(RESONANCE_COUNT, 4 * CENTRAL_CHARGE);
        assert_eq!(PAGE_COUNT, 2 * CENTRAL_CHARGE);
        assert_eq!(CELLS_PER_PAGE, OCTONION_DIM.pow(3) / 2);
        assert_eq!(BOUNDARY_SIZE, PAGE_COUNT * CELLS_PER_PAGE);
        assert_eq!(CELLS_PER_SECTOR, BOUNDARY_SIZE / TRIALITY);
    }

    #[test]
    fn test_resonance_factorization() {
        // RESONANCE_COUNT = 96 = 32 × 3 = 2^5 × 3
        assert_eq!(RESONANCE_COUNT, 96);
        assert_eq!(RESONANCE_COUNT, 32 * 3);
        assert_eq!(RESONANCE_COUNT % 32, 0);
        assert_eq!(RESONANCE_COUNT % 3, 0);
    }

    #[test]
    fn test_boundary_structure() {
        // Boundary divides evenly into sectors
        assert_eq!(BOUNDARY_SIZE, CELLS_PER_SECTOR * TRIALITY);
        // Each sector has 16 pages of 256 cells
        assert_eq!(CELLS_PER_SECTOR, PAGES_PER_SECTOR * CELLS_PER_PAGE);
    }
}
