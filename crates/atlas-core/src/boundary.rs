//! Toroidal Boundary - The 12,288-cell computational substrate
//!
//! The boundary is the fundamental computational substrate of the Cosmos.
//! It is a torus T² = ℤ/48 × ℤ/256 with 12,288 cells, each holding a
//! resonance value from Res96.
//!
//! The last 256 cells are reserved as the compensator region, used by
//! conservation-preserving operations to absorb budget deltas.

use crate::generated::{
    Byte, Page, Res96, TrialityIndex, BOUNDARY_SIZE, BYTES_PER_PAGE, PAGES_PER_SECTOR,
    RESONANCE_COUNT,
};

/// Start index of the compensator region (last 256 cells)
pub const COMPENSATOR_START: u32 = BOUNDARY_SIZE - 256;

/// Number of cells reserved for compensation
pub const COMPENSATOR_COUNT: u32 = 256;

/// A cell coordinate on the toroidal boundary
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct CellCoord {
    pub page: Page,
    pub byte: Byte,
}

impl CellCoord {
    /// Create a new cell coordinate
    #[inline]
    pub const fn new(page: Page, byte: Byte) -> Self {
        Self { page, byte }
    }

    /// Linear index in [0, 12288)
    #[inline]
    pub const fn index(self) -> u32 {
        self.page.val() * BYTES_PER_PAGE + self.byte.val()
    }

    /// From linear index
    #[inline]
    pub const fn from_index(idx: u32) -> Self {
        debug_assert!(idx < BOUNDARY_SIZE);
        Self {
            page: Page::new(idx / BYTES_PER_PAGE),
            byte: Byte::new(idx % BYTES_PER_PAGE),
        }
    }

    /// Triality sector (V, S, or C)
    /// Sector V: pages [0, PAGES_PER_SECTOR)
    /// Sector S: pages [PAGES_PER_SECTOR, 2*PAGES_PER_SECTOR)
    /// Sector C: pages [2*PAGES_PER_SECTOR, 3*PAGES_PER_SECTOR)
    #[inline]
    pub const fn sector(self) -> TrialityIndex {
        let page = self.page.val();
        if page < PAGES_PER_SECTOR {
            TrialityIndex::V
        } else if page < 2 * PAGES_PER_SECTOR {
            TrialityIndex::S
        } else {
            TrialityIndex::C
        }
    }
}

/// The 12,288-cell toroidal boundary
///
/// This is the computational substrate - a fixed-size array that is never
/// reallocated. All operations are in-place mutations.
pub struct ToroidalBoundary {
    /// Resonance value for each cell
    /// Layout: [page_0_byte_0, page_0_byte_1, ..., page_47_byte_255]
    resonance: [Res96; BOUNDARY_SIZE as usize],
}

impl ToroidalBoundary {
    /// Create with all cells set to zero resonance
    pub const fn new_zero() -> Self {
        Self {
            resonance: [Res96::ZERO; BOUNDARY_SIZE as usize],
        }
    }

    /// Create with default Atlas resonance assignment
    /// Each cell (p, b) gets resonance (p * 256 + b) mod 96
    pub fn new_atlas() -> Self {
        let mut boundary = Self::new_zero();
        for idx in 0..BOUNDARY_SIZE {
            boundary.resonance[idx as usize] = Res96::new(idx % RESONANCE_COUNT);
        }
        boundary
    }

    /// Get resonance at coordinate
    #[inline]
    pub fn get(&self, coord: CellCoord) -> Res96 {
        self.resonance[coord.index() as usize]
    }

    /// Get resonance at linear index
    #[inline]
    pub fn get_index(&self, idx: u32) -> Res96 {
        debug_assert!(idx < BOUNDARY_SIZE);
        self.resonance[idx as usize]
    }

    /// Set resonance at coordinate
    #[inline]
    pub fn set(&mut self, coord: CellCoord, value: Res96) {
        self.resonance[coord.index() as usize] = value;
    }

    /// Set resonance at linear index
    #[inline]
    pub fn set_index(&mut self, idx: u32, value: Res96) {
        debug_assert!(idx < BOUNDARY_SIZE);
        self.resonance[idx as usize] = value;
    }

    /// Get mutable reference to cell
    #[inline]
    pub fn get_mut(&mut self, coord: CellCoord) -> &mut Res96 {
        &mut self.resonance[coord.index() as usize]
    }

    /// Total budget (should be 0 for valid states)
    pub fn total_budget(&self) -> i64 {
        self.resonance.iter().map(|r| r.budget() as i64).sum()
    }

    /// Apply mirror involution to a cell
    #[inline]
    pub fn mirror_cell(&mut self, coord: CellCoord) {
        let idx = coord.index() as usize;
        self.resonance[idx] = self.resonance[idx].mirror();
    }

    /// Direct access to resonance array (for zero-copy operations)
    #[inline]
    pub fn as_slice(&self) -> &[Res96] {
        &self.resonance
    }

    /// Mutable direct access to resonance array
    #[inline]
    pub fn as_mut_slice(&mut self) -> &mut [Res96] {
        &mut self.resonance
    }

    /// Get the range of compensator cells
    #[inline]
    pub const fn compensator_region() -> CellRange {
        CellRange::new(COMPENSATOR_START, COMPENSATOR_COUNT)
    }

    /// Get the nth compensator cell (0 <= n < COMPENSATOR_COUNT)
    #[inline]
    pub fn get_compensator(&self, n: u32) -> Res96 {
        debug_assert!(n < COMPENSATOR_COUNT);
        self.resonance[(COMPENSATOR_START + n) as usize]
    }

    /// Set the nth compensator cell
    #[inline]
    pub fn set_compensator(&mut self, n: u32, value: Res96) {
        debug_assert!(n < COMPENSATOR_COUNT);
        self.resonance[(COMPENSATOR_START + n) as usize] = value;
    }

    /// Get a compensator cell coordinate
    #[inline]
    pub const fn compensator_coord(n: u32) -> CellCoord {
        debug_assert!(n < COMPENSATOR_COUNT);
        CellCoord::from_index(COMPENSATOR_START + n)
    }

    /// Reset all compensator cells to budget 0
    ///
    /// This sets all compensator cells to Res96(0), which has budget 0.
    /// Useful for initializing a fresh conservation-tracking state.
    pub fn reset_compensators(&mut self) {
        for i in 0..COMPENSATOR_COUNT {
            self.resonance[(COMPENSATOR_START + i) as usize] = Res96::ZERO;
        }
    }

    /// Total budget of compensator region only
    pub fn compensator_budget(&self) -> i64 {
        (0..COMPENSATOR_COUNT)
            .map(|i| self.resonance[(COMPENSATOR_START + i) as usize].budget() as i64)
            .sum()
    }
}

impl Default for ToroidalBoundary {
    fn default() -> Self {
        Self::new_zero()
    }
}

/// Cell range for batch operations
#[derive(Clone, Copy, Debug)]
pub struct CellRange {
    pub start: u32,
    pub count: u32,
}

impl CellRange {
    /// Create a new cell range
    #[inline]
    pub const fn new(start: u32, count: u32) -> Self {
        debug_assert!(start + count <= BOUNDARY_SIZE);
        Self { start, count }
    }

    /// Offset within the range
    #[inline]
    pub const fn offset(self, off: u32) -> u32 {
        debug_assert!(off < self.count);
        self.start + off
    }

    /// Iterator over indices in the range
    pub fn indices(self) -> impl Iterator<Item = u32> {
        self.start..self.start + self.count
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_cell_coord() {
        let coord = CellCoord::new(Page::new(10), Byte::new(100));
        assert_eq!(coord.index(), 10 * 256 + 100);

        let back = CellCoord::from_index(coord.index());
        assert_eq!(back.page.val(), 10);
        assert_eq!(back.byte.val(), 100);
    }

    #[test]
    fn test_sector() {
        assert_eq!(
            CellCoord::new(Page::new(0), Byte::new(0)).sector(),
            TrialityIndex::V
        );
        assert_eq!(
            CellCoord::new(Page::new(15), Byte::new(0)).sector(),
            TrialityIndex::V
        );
        assert_eq!(
            CellCoord::new(Page::new(16), Byte::new(0)).sector(),
            TrialityIndex::S
        );
        assert_eq!(
            CellCoord::new(Page::new(31), Byte::new(0)).sector(),
            TrialityIndex::S
        );
        assert_eq!(
            CellCoord::new(Page::new(32), Byte::new(0)).sector(),
            TrialityIndex::C
        );
        assert_eq!(
            CellCoord::new(Page::new(47), Byte::new(0)).sector(),
            TrialityIndex::C
        );
    }

    #[test]
    fn test_boundary_atlas() {
        let boundary = ToroidalBoundary::new_atlas();

        // Check first few cells
        assert_eq!(boundary.get_index(0).val(), 0);
        assert_eq!(boundary.get_index(1).val(), 1);
        assert_eq!(boundary.get_index(96).val(), 0);
        assert_eq!(boundary.get_index(97).val(), 1);
    }

    #[test]
    fn test_boundary_budget() {
        let boundary = ToroidalBoundary::new_atlas();
        // Atlas should be balanced (budget = 0)
        assert_eq!(boundary.total_budget(), 0);
    }

    #[test]
    fn test_compensator_region() {
        let mut boundary = ToroidalBoundary::new_zero();

        // Check compensator region boundaries
        let region = ToroidalBoundary::compensator_region();
        assert_eq!(region.start, COMPENSATOR_START);
        assert_eq!(region.count, COMPENSATOR_COUNT);
        assert_eq!(region.start + region.count, BOUNDARY_SIZE);

        // Test get/set compensator
        boundary.set_compensator(0, Res96::new(42));
        assert_eq!(boundary.get_compensator(0).val(), 42);

        // Test compensator_coord
        let coord = ToroidalBoundary::compensator_coord(10);
        assert_eq!(coord.index(), COMPENSATOR_START + 10);
    }

    #[test]
    fn test_reset_compensators() {
        let mut boundary = ToroidalBoundary::new_atlas();

        // Atlas has non-zero values in compensator region
        // After reset, all compensators should be budget 0
        boundary.reset_compensators();
        assert_eq!(boundary.compensator_budget(), 0);

        for i in 0..COMPENSATOR_COUNT {
            assert_eq!(boundary.get_compensator(i).budget(), 0);
        }
    }
}
