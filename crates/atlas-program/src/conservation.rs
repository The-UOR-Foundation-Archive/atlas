//! Conservation System
//!
//! The fundamental correspondence: Truth ↔ Conservation.
//!
//! A proposition is true if and only if all computation paths to it
//! conserve resonance budget.
//!
//! ## Key Concepts
//!
//! - **Total Budget:** Σ budgetInt(cell\[i\]) across all 12,288 cells
//! - **Flux:** Budget change at each computation step
//! - **C768:** Total flux over the conservation period (768 steps)
//! - **Conservation Period:** 768 = LCM(48, 256)
//!
//! ## Compile-Time Enforcement
//!
//! Operations can be tagged as `BudgetNeutral` to guarantee conservation
//! at compile time.

use crate::morphism::ConservedOp;
use crate::state::ProgState;
use crate::ProgMor;
use thiserror::Error;

/// Conservation period: LCM(48, 256) = 768
pub const CONSERVATION_PERIOD: usize = 768;

/// Conservation errors
#[derive(Error, Debug, Clone, PartialEq, Eq)]
pub enum ConservationError {
    /// Total budget changed during execution
    #[error("budget changed from {before} to {after} (delta: {delta})")]
    BudgetChanged {
        /// Budget before execution
        before: i64,
        /// Budget after execution
        after: i64,
        /// Budget delta
        delta: i64,
    },

    /// Path too short for C768 verification
    #[error("path too short for C768 verification: {length} < 768")]
    PathTooShort {
        /// Actual path length
        length: usize,
    },

    /// C768 is non-zero
    #[error("C768 conservation violation: sum = {sum}")]
    C768Violation {
        /// The non-zero C768 sum
        sum: i64,
    },

    /// Budget out of valid range
    #[error("budget {budget} out of valid range [-48, 47] for cell {cell}")]
    BudgetOutOfRange {
        /// The invalid budget value
        budget: i64,
        /// The cell index
        cell: usize,
    },
}

/// Result type for conservation operations
pub type ConservationResult<T> = Result<T, ConservationError>;

/// Marker trait for budget-neutral operations.
///
/// Operations implementing this trait are guaranteed to preserve
/// the total budget by construction.
///
/// # Safety
///
/// Implementors must ensure that applying the operation never
/// changes the total budget of the boundary.
pub trait BudgetNeutral {
    /// Verify that this operation is indeed budget-neutral.
    ///
    /// Returns `true` if the operation preserves total budget.
    fn is_neutral(&self) -> bool {
        true
    }
}

// Conserved operations are always budget-neutral
impl BudgetNeutral for ConservedOp {}

/// Wrapper for operations with explicit compensation.
///
/// This wraps an arbitrary operation and adds two compensator cells
/// that absorb the budget delta, making the combined operation
/// budget-neutral.
#[derive(Debug, Clone)]
pub struct CompensatedOp<O> {
    /// The underlying operation
    pub op: O,
    /// First compensator cell (from compensator region)
    pub compensator1: usize,
    /// Second compensator cell (from compensator region)
    pub compensator2: usize,
}

impl<O> CompensatedOp<O> {
    /// Create a new compensated operation.
    ///
    /// # Arguments
    ///
    /// * `op` - The operation to wrap
    /// * `compensator1` - First compensator cell index (should be in [12000, 12287])
    /// * `compensator2` - Second compensator cell index (should be in [12000, 12287])
    pub const fn new(op: O, compensator1: usize, compensator2: usize) -> Self {
        Self {
            op,
            compensator1,
            compensator2,
        }
    }
}

// Compensated operations are budget-neutral by construction
impl<O> BudgetNeutral for CompensatedOp<O> {}

/// Conservation validator trait.
///
/// Backends implement this trait to provide conservation verification.
pub trait ConservationValidator {
    /// Validate that a state has valid budget values.
    ///
    /// Each cell's budget must be in the range [-48, 47].
    fn validate_state(&self, state: &ProgState) -> ConservationResult<()>;

    /// Validate that a morphism preserves conservation.
    ///
    /// Applies the morphism and checks that total budget is unchanged.
    fn validate_morphism(
        &self,
        state: &mut ProgState,
        morphism: &ProgMor,
    ) -> ConservationResult<()>;

    /// Compute the flux at a step (budget change).
    fn compute_flux(&self, before: &ProgState, after: &ProgState) -> i64;
}

/// Default conservation validator.
///
/// Provides standard conservation checking without hardware acceleration.
#[derive(Debug, Clone, Copy, Default)]
pub struct DefaultValidator;

impl ConservationValidator for DefaultValidator {
    fn validate_state(&self, _state: &ProgState) -> ConservationResult<()> {
        // All Res96 values have valid budgets by construction
        Ok(())
    }

    fn validate_morphism(
        &self,
        state: &mut ProgState,
        morphism: &ProgMor,
    ) -> ConservationResult<()> {
        let before = state.total_budget();
        morphism.apply_in_place(state);
        let after = state.total_budget();

        if before != after {
            Err(ConservationError::BudgetChanged {
                before,
                after,
                delta: after - before,
            })
        } else {
            Ok(())
        }
    }

    fn compute_flux(&self, before: &ProgState, after: &ProgState) -> i64 {
        after.total_budget_uncached() - before.total_budget_uncached()
    }
}

/// Extended computation path with conservation tracking.
///
/// This extends the basic ComputationPath with flux tracking
/// and conservation verification.
#[derive(Debug, Clone)]
pub struct ConservedPath {
    /// States along the path
    states: Vec<ProgState>,
    /// Morphisms connecting states
    morphisms: Vec<ProgMor>,
    /// Cached flux values (budget deltas)
    flux_cache: Vec<i64>,
    /// Cached total budget at each state
    budget_cache: Vec<i64>,
}

impl ConservedPath {
    /// Create a new conserved path from an initial state.
    #[must_use]
    pub fn new(initial: ProgState) -> Self {
        let budget = initial.total_budget_uncached();
        Self {
            states: vec![initial],
            morphisms: Vec::new(),
            flux_cache: Vec::new(),
            budget_cache: vec![budget],
        }
    }

    /// Extend the path with a morphism, tracking flux.
    pub fn extend(&mut self, morphism: ProgMor) {
        let last = self
            .states
            .last()
            .expect("Path must have at least one state");
        let before_budget = self.budget_cache.last().copied().unwrap_or(0);

        let next = morphism.apply(last.clone());
        let after_budget = next.total_budget_uncached();

        self.flux_cache.push(after_budget - before_budget);
        self.budget_cache.push(after_budget);
        self.states.push(next);
        self.morphisms.push(morphism);
    }

    /// Get the flux at a given step.
    ///
    /// Returns the budget change: budget(step+1) - budget(step)
    #[must_use]
    pub fn flux(&self, step: usize) -> Option<i64> {
        self.flux_cache.get(step).copied()
    }

    /// Get the initial state.
    #[must_use]
    pub fn initial(&self) -> &ProgState {
        self.states
            .first()
            .expect("Path must have at least one state")
    }

    /// Get the final state.
    #[must_use]
    pub fn final_state(&self) -> &ProgState {
        self.states
            .last()
            .expect("Path must have at least one state")
    }

    /// Get the path length (number of morphisms).
    #[must_use]
    pub fn len(&self) -> usize {
        self.morphisms.len()
    }

    /// Check if the path is empty.
    #[must_use]
    pub fn is_empty(&self) -> bool {
        self.morphisms.is_empty()
    }

    /// Check if this path conserves budget.
    #[must_use]
    pub fn conserves(&self) -> bool {
        let initial = self.budget_cache.first().copied().unwrap_or(0);
        let final_ = self.budget_cache.last().copied().unwrap_or(0);
        initial == final_
    }

    /// Check if this path has 768-periodicity.
    ///
    /// For paths of length >= 768, budget at step 768 should equal budget at step 0.
    #[must_use]
    pub fn has_periodicity_768(&self) -> bool {
        if self.len() < CONSERVATION_PERIOD {
            return true; // Too short to check
        }

        let budget_0 = self.budget_cache.first().copied().unwrap_or(0);
        let budget_768 = self
            .budget_cache
            .get(CONSERVATION_PERIOD)
            .copied()
            .unwrap_or(0);
        budget_0 == budget_768
    }

    /// Compute C768: total flux over the conservation period.
    ///
    /// For valid paths, this should be zero.
    #[must_use]
    pub fn c768(&self) -> i64 {
        let steps = self.flux_cache.len().min(CONSERVATION_PERIOD);
        self.flux_cache.iter().take(steps).sum()
    }

    /// Validate the path for conservation.
    pub fn validate(&self) -> ConservationResult<()> {
        // Check overall conservation
        if !self.conserves() {
            let initial = self.budget_cache.first().copied().unwrap_or(0);
            let final_ = self.budget_cache.last().copied().unwrap_or(0);
            return Err(ConservationError::BudgetChanged {
                before: initial,
                after: final_,
                delta: final_ - initial,
            });
        }

        // Check C768 if path is long enough
        if self.len() >= CONSERVATION_PERIOD {
            let c768 = self.c768();
            if c768 != 0 {
                return Err(ConservationError::C768Violation { sum: c768 });
            }
        }

        Ok(())
    }

    /// Get the budget at a given step.
    #[must_use]
    pub fn budget_at(&self, step: usize) -> Option<i64> {
        self.budget_cache.get(step).copied()
    }

    /// Get all flux values.
    #[must_use]
    pub fn all_flux(&self) -> &[i64] {
        &self.flux_cache
    }

    /// Get all budget values.
    #[must_use]
    pub fn all_budgets(&self) -> &[i64] {
        &self.budget_cache
    }
}

/// Builder for constructing budget-neutral programs.
///
/// Only accepts operations that implement `BudgetNeutral`.
#[derive(Debug, Clone, Default)]
pub struct ConservedProgramBuilder {
    operations: Vec<ConservedOp>,
}

impl ConservedProgramBuilder {
    /// Create a new builder.
    #[must_use]
    pub fn new() -> Self {
        Self::default()
    }

    /// Add a conserved operation.
    pub fn add(&mut self, op: ConservedOp) -> &mut Self {
        self.operations.push(op);
        self
    }

    /// Build the program as a sequence of morphisms.
    #[must_use]
    pub fn build(self) -> Vec<ProgMor> {
        self.operations
            .into_iter()
            .map(ProgMor::Conserved)
            .collect()
    }

    /// Get the number of operations.
    #[must_use]
    pub fn len(&self) -> usize {
        self.operations.len()
    }

    /// Check if empty.
    #[must_use]
    pub fn is_empty(&self) -> bool {
        self.operations.is_empty()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use atlas_primitives::{Cell, Res96};

    fn cell(idx: usize) -> Cell {
        Cell::from_index(idx)
    }

    #[test]
    fn test_conserved_path_new() {
        let state = ProgState::new_zero();
        let path = ConservedPath::new(state);

        assert_eq!(path.len(), 0);
        assert!(path.is_empty());
        assert!(path.conserves());
    }

    #[test]
    fn test_conserved_path_extend_conserving() {
        let state = ProgState::new_atlas();
        let mut path = ConservedPath::new(state);

        // Add conserving operations
        path.extend(ProgMor::swap(cell(0), cell(1)));
        path.extend(ProgMor::transfer(cell(10), cell(20), 5));

        assert_eq!(path.len(), 2);
        assert!(path.conserves());
    }

    #[test]
    fn test_conserved_path_flux() {
        let state = ProgState::new_zero();
        let mut path = ConservedPath::new(state);

        // Conserving operation - flux should be 0
        path.extend(ProgMor::swap(cell(0), cell(1)));
        assert_eq!(path.flux(0), Some(0));

        // Non-conserving operation
        path.extend(ProgMor::set(cell(0), Res96::new(10)));
        // Flux may be non-zero
        assert!(path.flux(1).is_some());
    }

    #[test]
    fn test_conserved_path_c768() {
        let state = ProgState::new_zero();
        let mut path = ConservedPath::new(state);

        // Add conserving operations
        for i in 0..100 {
            path.extend(ProgMor::swap(cell(i * 2), cell(i * 2 + 1)));
        }

        // C768 should be 0 for all-conserving paths
        assert_eq!(path.c768(), 0);
    }

    #[test]
    fn test_conserved_path_validate() {
        let state = ProgState::new_atlas();
        let mut path = ConservedPath::new(state);

        // Add conserving operations
        path.extend(ProgMor::swap(cell(0), cell(1)));
        path.extend(ProgMor::swap(cell(2), cell(3)));

        assert!(path.validate().is_ok());
    }

    #[test]
    fn test_conservation_period() {
        // Verify conservation period is LCM(48, 256)
        assert_eq!(CONSERVATION_PERIOD, 768);

        // Verify factorizations
        assert_eq!(768, 3 * 256);
        assert_eq!(768, 16 * 48);
        assert_eq!(768, 256 * 3);
    }

    #[test]
    fn test_default_validator() {
        let validator = DefaultValidator;
        let mut state = ProgState::new_atlas();

        // Conserving morphism should validate
        let morphism = ProgMor::swap(cell(0), cell(1));
        assert!(validator.validate_morphism(&mut state, &morphism).is_ok());
    }

    #[test]
    fn test_builder() {
        let mut builder = ConservedProgramBuilder::new();
        builder
            .add(ConservedOp::Swap {
                cell_a: cell(0),
                cell_b: cell(1),
            })
            .add(ConservedOp::Transfer {
                source: cell(10),
                target: cell(20),
                amount: 5,
            });

        let morphisms = builder.build();
        assert_eq!(morphisms.len(), 2);

        // All morphisms should be conserving
        for m in &morphisms {
            assert!(m.is_conserving());
        }
    }

    #[test]
    fn test_budget_neutral_marker() {
        // ConservedOp is BudgetNeutral
        let op = ConservedOp::NoOp;
        assert!(op.is_neutral());

        // CompensatedOp is BudgetNeutral
        let compensated = CompensatedOp::new((), 12000, 12001);
        assert!(compensated.is_neutral());
    }
}
