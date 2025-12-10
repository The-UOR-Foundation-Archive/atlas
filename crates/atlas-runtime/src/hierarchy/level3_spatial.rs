//! Level 3: Spatial Structure of the Toroidal Boundary
//!
//! The boundary is a toroidal surface with triality symmetry:
//!
//! ```text
//! Boundary (12,288 cells):
//! ├── Sector V: cells [0, 4096)         - "Vector" triality
//! ├── Sector S: cells [4096, 8192)      - "Spinor" triality
//! └── Sector C: cells [8192, 12288)     - "Conjugate spinor" triality
//!
//! Each sector (4,096 cells = 16,384 bytes):
//! ├── Pages [0, 16): 16 pages × 256 cells = 4,096 cells
//! └── Fits in L2 cache (256KB typical)
//!
//! Compensator region (last 256 cells):
//! └── cells [12032, 12288) for conservation bookkeeping
//! ```
//!
//! # Parallelism
//!
//! Operations local to a single sector can run on V, S, C simultaneously.
//! Cross-sector operations require synchronization.

use super::level1_constants::{BOUNDARY_SIZE, CELLS_PER_PAGE, CELLS_PER_SECTOR, PAGES_PER_SECTOR};

/// Triality sectors: the three-fold spatial decomposition
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
#[repr(u8)]
pub enum Sector {
    /// Vector sector: cells [0, 4096)
    V = 0,
    /// Spinor sector: cells [4096, 8192)
    S = 1,
    /// Conjugate spinor sector: cells [8192, 12288)
    C = 2,
}

impl Sector {
    /// Get sector from cell index
    #[inline(always)]
    pub const fn from_cell_index(idx: u32) -> Self {
        if idx < CELLS_PER_SECTOR {
            Sector::V
        } else if idx < 2 * CELLS_PER_SECTOR {
            Sector::S
        } else {
            Sector::C
        }
    }

    /// Get the start cell index for this sector
    #[inline(always)]
    pub const fn start_index(self) -> u32 {
        (self as u32) * CELLS_PER_SECTOR
    }

    /// Get the end cell index for this sector (exclusive)
    #[inline(always)]
    pub const fn end_index(self) -> u32 {
        ((self as u32) + 1) * CELLS_PER_SECTOR
    }

    /// Get cell range for this sector
    #[inline(always)]
    pub const fn cell_range(self) -> (u32, u32) {
        (self.start_index(), self.end_index())
    }

    /// Check if a cell index is in this sector
    #[inline(always)]
    pub const fn contains(self, idx: u32) -> bool {
        idx >= self.start_index() && idx < self.end_index()
    }

    /// Get all three sectors
    pub const ALL: [Sector; 3] = [Sector::V, Sector::S, Sector::C];
}

/// Compensator region: last page of sector C
/// Used for conservation law bookkeeping
pub const COMPENSATOR_START: u32 = BOUNDARY_SIZE - CELLS_PER_PAGE;
pub const COMPENSATOR_END: u32 = BOUNDARY_SIZE;
pub const COMPENSATOR_SIZE: u32 = CELLS_PER_PAGE;

/// Page addressing within the boundary
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct PageAddr {
    /// Page index within boundary [0, 48)
    pub page: u32,
}

impl PageAddr {
    /// Create page address from page index
    #[inline(always)]
    pub const fn new(page: u32) -> Self {
        debug_assert!(page < super::level1_constants::PAGE_COUNT);
        Self { page }
    }

    /// Get the sector this page belongs to
    #[inline(always)]
    pub const fn sector(self) -> Sector {
        if self.page < PAGES_PER_SECTOR {
            Sector::V
        } else if self.page < 2 * PAGES_PER_SECTOR {
            Sector::S
        } else {
            Sector::C
        }
    }

    /// Get the start cell index for this page
    #[inline(always)]
    pub const fn start_cell(self) -> u32 {
        self.page * CELLS_PER_PAGE
    }

    /// Get the end cell index for this page (exclusive)
    #[inline(always)]
    pub const fn end_cell(self) -> u32 {
        (self.page + 1) * CELLS_PER_PAGE
    }

    /// Check if this is a compensator page
    #[inline(always)]
    pub const fn is_compensator(self) -> bool {
        self.start_cell() >= COMPENSATOR_START
    }
}

/// Cell addressing within the boundary
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct CellAddr {
    /// Cell index within boundary [0, 12288)
    pub index: u32,
}

impl CellAddr {
    /// Create cell address from index
    #[inline(always)]
    pub const fn new(index: u32) -> Self {
        debug_assert!(index < BOUNDARY_SIZE);
        Self { index }
    }

    /// Get the sector this cell belongs to
    #[inline(always)]
    pub const fn sector(self) -> Sector {
        Sector::from_cell_index(self.index)
    }

    /// Get the page this cell belongs to
    #[inline(always)]
    pub const fn page(self) -> PageAddr {
        PageAddr::new(self.index / CELLS_PER_PAGE)
    }

    /// Get offset within the page
    #[inline(always)]
    pub const fn page_offset(self) -> u32 {
        self.index % CELLS_PER_PAGE
    }

    /// Check if this is a compensator cell
    #[inline(always)]
    pub const fn is_compensator(self) -> bool {
        self.index >= COMPENSATOR_START
    }

    /// Toroidal wrap: ensure index stays within boundary
    #[inline(always)]
    pub const fn wrap(index: u32) -> Self {
        Self::new(index % BOUNDARY_SIZE)
    }
}

// Compile-time verification
const _: () = assert!(COMPENSATOR_START == 12032);
const _: () = assert!(COMPENSATOR_END == 12288);
const _: () = assert!(COMPENSATOR_SIZE == 256);

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_sector_ranges() {
        assert_eq!(Sector::V.start_index(), 0);
        assert_eq!(Sector::V.end_index(), 4096);

        assert_eq!(Sector::S.start_index(), 4096);
        assert_eq!(Sector::S.end_index(), 8192);

        assert_eq!(Sector::C.start_index(), 8192);
        assert_eq!(Sector::C.end_index(), 12288);
    }

    #[test]
    fn test_sector_from_cell() {
        assert_eq!(Sector::from_cell_index(0), Sector::V);
        assert_eq!(Sector::from_cell_index(4095), Sector::V);
        assert_eq!(Sector::from_cell_index(4096), Sector::S);
        assert_eq!(Sector::from_cell_index(8191), Sector::S);
        assert_eq!(Sector::from_cell_index(8192), Sector::C);
        assert_eq!(Sector::from_cell_index(12287), Sector::C);
    }

    #[test]
    fn test_sector_contains() {
        assert!(Sector::V.contains(0));
        assert!(Sector::V.contains(4095));
        assert!(!Sector::V.contains(4096));

        assert!(!Sector::S.contains(4095));
        assert!(Sector::S.contains(4096));
        assert!(Sector::S.contains(8191));
        assert!(!Sector::S.contains(8192));
    }

    #[test]
    fn test_page_addressing() {
        let page0 = PageAddr::new(0);
        assert_eq!(page0.sector(), Sector::V);
        assert_eq!(page0.start_cell(), 0);
        assert_eq!(page0.end_cell(), 256);

        let page16 = PageAddr::new(16);
        assert_eq!(page16.sector(), Sector::S);
        assert_eq!(page16.start_cell(), 4096);

        let page47 = PageAddr::new(47);
        assert_eq!(page47.sector(), Sector::C);
        assert!(page47.is_compensator());
    }

    #[test]
    fn test_cell_addressing() {
        let cell = CellAddr::new(5000);
        assert_eq!(cell.sector(), Sector::S);
        assert_eq!(cell.page().page, 19); // 5000 / 256 = 19
        assert_eq!(cell.page_offset(), 136); // 5000 % 256 = 136
    }

    #[test]
    fn test_compensator_region() {
        assert!(!CellAddr::new(12031).is_compensator());
        assert!(CellAddr::new(12032).is_compensator());
        assert!(CellAddr::new(12287).is_compensator());
    }

    #[test]
    fn test_toroidal_wrap() {
        assert_eq!(CellAddr::wrap(0).index, 0);
        assert_eq!(CellAddr::wrap(12287).index, 12287);
        assert_eq!(CellAddr::wrap(12288).index, 0);
        assert_eq!(CellAddr::wrap(12289).index, 1);
        assert_eq!(CellAddr::wrap(24576).index, 0);
    }
}
