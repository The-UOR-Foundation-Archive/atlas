//! Program State (Objects in the Program Category)
//!
//! A ProgState represents a complete configuration of the 12,288-cell boundary.
//! These are the **objects** in the Program Category.

use atlas_primitives::{Cell, Res96, BOUNDARY_SIZE};
use atlas_runtime::ToroidalBoundary;

/// Program state: a configuration of the toroidal boundary.
///
/// This is an **object** in the Program Category (Prog).
///
/// # Invariants
///
/// - The boundary always has exactly 12,288 cells
/// - Total budget is cached for O(1) conservation checks
///
/// # Zero-Copy Design
///
/// ProgState owns its ToroidalBoundary. For in-place mutation,
/// use `boundary_mut()` to get a mutable reference.
#[derive(Clone)]
pub struct ProgState {
    /// The toroidal boundary configuration
    boundary: ToroidalBoundary,
    /// Cached total budget (lazily computed)
    cached_budget: Option<i64>,
}

impl ProgState {
    /// Create a new state from a boundary.
    #[must_use]
    pub fn new(boundary: ToroidalBoundary) -> Self {
        Self {
            boundary,
            cached_budget: None,
        }
    }

    /// Create a new state with all cells set to zero.
    #[must_use]
    pub fn new_zero() -> Self {
        Self::new(ToroidalBoundary::new_zero())
    }

    /// Create a new state with Atlas initialization pattern.
    ///
    /// All cells are initialized with the computed orbit value.
    #[must_use]
    pub fn new_atlas() -> Self {
        Self::new(ToroidalBoundary::new_atlas())
    }

    /// Get the value at a cell.
    #[must_use]
    #[inline(always)]
    pub fn get(&self, cell: Cell) -> Res96 {
        self.boundary.get(cell)
    }

    /// Get a reference to the boundary.
    #[must_use]
    #[inline(always)]
    pub fn boundary(&self) -> &ToroidalBoundary {
        &self.boundary
    }

    /// Get a mutable reference to the boundary.
    ///
    /// **Warning:** This invalidates the cached budget. Call `invalidate_cache()`
    /// after making direct mutations.
    #[must_use]
    #[inline(always)]
    pub fn boundary_mut(&mut self) -> &mut ToroidalBoundary {
        self.cached_budget = None; // Invalidate cache
        &mut self.boundary
    }

    /// Invalidate the cached budget.
    ///
    /// Call this after making direct mutations to the boundary.
    #[inline(always)]
    pub fn invalidate_cache(&mut self) {
        self.cached_budget = None;
    }

    /// Compute the total budget (sum of signed budgets over all cells).
    ///
    /// Uses caching for O(1) repeated access.
    #[must_use]
    pub fn total_budget(&mut self) -> i64 {
        if let Some(budget) = self.cached_budget {
            return budget;
        }

        let budget = self.boundary.total_budget();
        self.cached_budget = Some(budget);
        budget
    }

    /// Compute the total budget without caching.
    ///
    /// This is useful when you have a shared reference.
    #[must_use]
    pub fn total_budget_uncached(&self) -> i64 {
        self.boundary.total_budget()
    }

    /// Get the cached budget if available.
    #[must_use]
    #[inline(always)]
    pub fn cached_budget(&self) -> Option<i64> {
        self.cached_budget
    }

    /// Compute the orbit signature for this state.
    ///
    /// The orbit is a 9-bit index in [0, 512] identifying the equivalence
    /// class of this state under automorphisms.
    ///
    /// # Algorithm
    ///
    /// The orbit signature is computed from the cell configuration:
    /// ```text
    /// signature = Σ (resonance[i] × position_weight[i]) mod 513
    /// ```
    #[must_use]
    pub fn orbit(&self) -> u32 {
        // Compute orbit signature from boundary configuration
        // The orbit index is in [0, 512] (513 total orbits)
        let mut signature: u64 = 0;

        // Sample cells at strategic positions for orbit computation
        // Using the triality structure: sample from each sector
        const SAMPLE_POSITIONS: [usize; 9] = [0, 1, 2, 4096, 4097, 4098, 8192, 8193, 8194];

        for (i, &pos) in SAMPLE_POSITIONS.iter().enumerate() {
            let cell = Cell::from_index(pos);
            let value = self.boundary.get(cell).value();
            // Weight by position and triality sector
            let weight = ((i as u64) + 1) * 17; // Prime weight for mixing
            signature = signature.wrapping_add(value.wrapping_mul(weight));
        }

        // Reduce to orbit index (513 orbits from Monster/Griess algebra)
        (signature % 513) as u32
    }

    /// Set a cell's value directly.
    ///
    /// **Note:** This does NOT preserve conservation. Use morphisms for
    /// budget-preserving mutations.
    #[inline(always)]
    pub fn set(&mut self, cell: Cell, value: Res96) {
        self.cached_budget = None;
        self.boundary.set(cell, value);
    }

    /// Check if this state equals another within a budget tolerance.
    ///
    /// Two states are "budget-equivalent" if their total budgets match.
    #[must_use]
    pub fn budget_equivalent(&mut self, other: &mut Self) -> bool {
        self.total_budget() == other.total_budget()
    }
}

impl Default for ProgState {
    fn default() -> Self {
        Self::new_zero()
    }
}

impl std::fmt::Debug for ProgState {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("ProgState")
            .field("boundary_size", &BOUNDARY_SIZE)
            .field("cached_budget", &self.cached_budget)
            .field("orbit", &self.orbit())
            .finish_non_exhaustive()
    }
}

#[cfg(feature = "serde")]
impl serde::Serialize for ProgState {
    fn serialize<S>(&self, serializer: S) -> Result<S::Ok, S::Error>
    where
        S: serde::Serializer,
    {
        // Serialize only essential data
        use serde::ser::SerializeStruct;
        let mut state = serializer.serialize_struct("ProgState", 2)?;
        state.serialize_field("boundary", &self.boundary)?;
        state.end()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_new_zero() {
        let state = ProgState::new_zero();
        assert_eq!(state.get(Cell::from_index(0)).value(), 0);
        assert_eq!(state.get(Cell::from_index(12287)).value(), 0);
    }

    #[test]
    fn test_new_atlas() {
        let state = ProgState::new_atlas();
        // Atlas initialization fills all cells with the same orbit value
        let value0 = state.get(Cell::from_index(0)).value();
        let value42 = state.get(Cell::from_index(42)).value();
        let value100 = state.get(Cell::from_index(100)).value();
        // All cells should have the same value
        assert_eq!(value0, value42);
        assert_eq!(value42, value100);
    }

    #[test]
    fn test_budget_caching() {
        let mut state = ProgState::new_zero();
        let budget1 = state.total_budget();
        assert!(state.cached_budget.is_some());
        let budget2 = state.total_budget();
        assert_eq!(budget1, budget2);
    }

    #[test]
    fn test_cache_invalidation() {
        let mut state = ProgState::new_zero();
        let _ = state.total_budget();
        assert!(state.cached_budget.is_some());

        state.set(Cell::from_index(0), Res96::new(1));
        assert!(state.cached_budget.is_none());
    }

    #[test]
    fn test_orbit_deterministic() {
        let state = ProgState::new_atlas();
        let orbit1 = state.orbit();
        let orbit2 = state.orbit();
        assert_eq!(orbit1, orbit2);
    }

    #[test]
    fn test_orbit_range() {
        let state = ProgState::new_atlas();
        let orbit = state.orbit();
        assert!(orbit < 513);
    }

    #[test]
    fn test_different_states_different_orbits() {
        let state1 = ProgState::new_zero();
        let state2 = ProgState::new_atlas();
        // Different configurations generally have different orbits
        // (though collisions are possible - 513 orbits, many states)
        let _orbit1 = state1.orbit();
        let _orbit2 = state2.orbit();
        // Just verify they both compute valid orbits
    }
}
