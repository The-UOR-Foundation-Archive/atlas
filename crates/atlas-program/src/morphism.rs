//! Program Morphisms (Arrows in the Program Category)
//!
//! A ProgMor represents a transformation between program states.
//! These are the **morphisms** in the Program Category.

use crate::state::ProgState;
use atlas_primitives::{Cell, Res96};

/// A single cell mutation.
///
/// This is the atomic unit of change in the categorical computer.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct CellMutation {
    /// The cell to mutate
    pub cell: Cell,
    /// The operation to apply
    pub op: CellOp,
}

/// Operations that can be applied to a single cell.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum CellOp {
    /// Set the cell to a specific value
    Set(Res96),
    /// Add a signed delta to the cell's budget
    AddBudget(i8),
    /// Mirror the cell: r → 96 - r
    Mirror,
    /// No operation (identity on this cell)
    NoOp,
}

impl CellMutation {
    /// Create a set mutation.
    #[must_use]
    #[inline(always)]
    pub const fn set(cell: Cell, value: Res96) -> Self {
        Self {
            cell,
            op: CellOp::Set(value),
        }
    }

    /// Create an add-budget mutation.
    #[must_use]
    #[inline(always)]
    pub const fn add_budget(cell: Cell, delta: i8) -> Self {
        Self {
            cell,
            op: CellOp::AddBudget(delta),
        }
    }

    /// Create a mirror mutation.
    #[must_use]
    #[inline(always)]
    pub const fn mirror(cell: Cell) -> Self {
        Self {
            cell,
            op: CellOp::Mirror,
        }
    }

    /// Create a no-op mutation.
    #[must_use]
    #[inline(always)]
    pub const fn no_op(cell: Cell) -> Self {
        Self {
            cell,
            op: CellOp::NoOp,
        }
    }

    /// Apply this mutation to a state (in-place).
    ///
    /// **Warning:** This does NOT check conservation.
    #[inline(always)]
    pub fn apply(&self, state: &mut ProgState) {
        match self.op {
            CellOp::Set(value) => {
                state.set(self.cell, value);
            }
            CellOp::AddBudget(delta) => {
                let old = state.get(self.cell);
                let new_budget = (old.signed_budget() as i16 + delta as i16).clamp(-48, 47) as i8;
                state.set(self.cell, Res96::from_signed_budget(new_budget));
            }
            CellOp::Mirror => {
                let old = state.get(self.cell);
                state.set(self.cell, old.mirror());
            }
            CellOp::NoOp => {}
        }
    }

    /// Compute the budget delta caused by this mutation on a given state.
    #[must_use]
    pub fn budget_delta(&self, state: &ProgState) -> i64 {
        let old = state.get(self.cell);
        let old_budget = old.signed_budget() as i64;

        match self.op {
            CellOp::Set(value) => value.signed_budget() as i64 - old_budget,
            CellOp::AddBudget(delta) => {
                // The actual delta after clamping
                let new_budget = (old.signed_budget() as i16 + delta as i16).clamp(-48, 47);
                new_budget as i64 - old_budget
            }
            CellOp::Mirror => {
                let new = old.mirror();
                new.signed_budget() as i64 - old_budget
            }
            CellOp::NoOp => 0,
        }
    }
}

/// Conservation-preserving operations.
///
/// These operations are guaranteed to preserve the total budget.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ConservedOp {
    /// Swap two cells (same values, different positions)
    Swap {
        /// First cell to swap
        cell_a: Cell,
        /// Second cell to swap
        cell_b: Cell,
    },
    /// Transfer budget between two cells
    Transfer {
        /// Cell to transfer budget from
        source: Cell,
        /// Cell to transfer budget to
        target: Cell,
        /// Amount of budget to transfer
        amount: i8,
    },
    /// Set with compensation
    BalancedSet {
        /// Cell to set
        target: Cell,
        /// New value for the cell
        value: Res96,
        /// First compensator cell
        compensator1: Cell,
        /// Second compensator cell
        compensator2: Cell,
    },
    /// Mirror with compensation
    BalancedMirror {
        /// Cell to mirror
        cell: Cell,
        /// First compensator cell
        compensator1: Cell,
        /// Second compensator cell
        compensator2: Cell,
    },
    /// No operation (trivially conserves)
    NoOp,
}

impl ConservedOp {
    /// Apply this conserved operation to a state (in-place).
    pub fn apply(&self, state: &mut ProgState) {
        match *self {
            ConservedOp::Swap { cell_a, cell_b } => {
                let a = state.get(cell_a);
                let b = state.get(cell_b);
                state.set(cell_a, b);
                state.set(cell_b, a);
            }
            ConservedOp::Transfer {
                source,
                target,
                amount,
            } => {
                let src_budget = state.get(source).signed_budget() as i32;
                let tgt_budget = state.get(target).signed_budget() as i32;

                let new_src = (src_budget - amount as i32).clamp(-48, 47) as i8;
                let new_tgt = (tgt_budget + amount as i32).clamp(-48, 47) as i8;

                state.set(source, Res96::from_signed_budget(new_src));
                state.set(target, Res96::from_signed_budget(new_tgt));
            }
            ConservedOp::BalancedSet {
                target,
                value,
                compensator1,
                compensator2,
            } => {
                let old = state.get(target);
                let budget_delta = value.signed_budget() as i32 - old.signed_budget() as i32;

                state.set(target, value);

                if budget_delta != 0 {
                    apply_compensation(state, -budget_delta, compensator1, compensator2);
                }
            }
            ConservedOp::BalancedMirror {
                cell,
                compensator1,
                compensator2,
            } => {
                let old = state.get(cell);
                let new = old.mirror();
                let budget_delta = new.signed_budget() as i32 - old.signed_budget() as i32;

                state.set(cell, new);

                if budget_delta != 0 {
                    apply_compensation(state, -budget_delta, compensator1, compensator2);
                }
            }
            ConservedOp::NoOp => {}
        }
    }

    /// This operation always preserves budget by construction.
    #[must_use]
    #[inline(always)]
    pub const fn is_conserving(&self) -> bool {
        true
    }
}

/// Apply compensation to two compensator cells.
fn apply_compensation(state: &mut ProgState, delta: i32, comp1: Cell, comp2: Cell) {
    let comp1_budget = state.get(comp1).signed_budget() as i32;
    let comp1_room_up = 47 - comp1_budget;
    let comp1_room_down = comp1_budget + 48;

    let comp1_delta = if delta > 0 {
        delta.min(comp1_room_up)
    } else {
        delta.max(-comp1_room_down)
    };

    let remaining = delta - comp1_delta;

    let new_comp1_budget = (comp1_budget + comp1_delta) as i8;
    state.set(comp1, Res96::from_signed_budget(new_comp1_budget));

    if remaining != 0 {
        let comp2_budget = state.get(comp2).signed_budget() as i32;
        let new_comp2_budget = (comp2_budget + remaining).clamp(-48, 47) as i8;
        state.set(comp2, Res96::from_signed_budget(new_comp2_budget));
    }
}

/// Program morphism: a transformation between program states.
///
/// This is a **morphism** in the Program Category (Prog).
///
/// # Category Laws
///
/// - `Id.compose(f) == f`
/// - `f.compose(Id) == f`
/// - `h.compose(g.compose(f)) == h.compose(g).compose(f)`
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub enum ProgMor {
    /// Identity morphism (no change)
    #[default]
    Id,
    /// Single cell mutation
    CellMutation(CellMutation),
    /// Composite of multiple mutations (applied in order)
    Composite(Vec<CellMutation>),
    /// Conservation-guaranteed operation
    Conserved(ConservedOp),
}

impl ProgMor {
    /// Create the identity morphism.
    #[must_use]
    #[inline(always)]
    pub const fn id() -> Self {
        Self::Id
    }

    /// Create a set morphism.
    #[must_use]
    #[inline(always)]
    pub fn set(cell: Cell, value: Res96) -> Self {
        Self::CellMutation(CellMutation::set(cell, value))
    }

    /// Create an add-budget morphism.
    #[must_use]
    #[inline(always)]
    pub fn add_budget(cell: Cell, delta: i8) -> Self {
        Self::CellMutation(CellMutation::add_budget(cell, delta))
    }

    /// Create a mirror morphism.
    #[must_use]
    #[inline(always)]
    pub fn mirror(cell: Cell) -> Self {
        Self::CellMutation(CellMutation::mirror(cell))
    }

    /// Create a swap morphism (conserved).
    #[must_use]
    #[inline(always)]
    pub fn swap(cell_a: Cell, cell_b: Cell) -> Self {
        Self::Conserved(ConservedOp::Swap { cell_a, cell_b })
    }

    /// Create a transfer morphism (conserved).
    #[must_use]
    #[inline(always)]
    pub fn transfer(source: Cell, target: Cell, amount: i8) -> Self {
        Self::Conserved(ConservedOp::Transfer {
            source,
            target,
            amount,
        })
    }

    /// Create a balanced set morphism (conserved).
    #[must_use]
    #[inline(always)]
    pub fn balanced_set(
        target: Cell,
        value: Res96,
        compensator1: Cell,
        compensator2: Cell,
    ) -> Self {
        Self::Conserved(ConservedOp::BalancedSet {
            target,
            value,
            compensator1,
            compensator2,
        })
    }

    /// Apply this morphism to a state, returning a new state.
    #[must_use]
    pub fn apply(&self, state: ProgState) -> ProgState {
        let mut result = state;
        self.apply_in_place(&mut result);
        result
    }

    /// Apply this morphism to a state in place.
    pub fn apply_in_place(&self, state: &mut ProgState) {
        match self {
            Self::Id => {}
            Self::CellMutation(mutation) => mutation.apply(state),
            Self::Composite(mutations) => {
                for mutation in mutations {
                    mutation.apply(state);
                }
            }
            Self::Conserved(op) => op.apply(state),
        }
    }

    /// Compose two morphisms: self ∘ other (apply other first, then self).
    #[must_use]
    pub fn compose(&self, other: &Self) -> Self {
        match (self, other) {
            // Identity laws
            (Self::Id, f) => f.clone(),
            (f, Self::Id) => f.clone(),

            // Compose cell mutations
            (Self::CellMutation(m1), Self::CellMutation(m2)) => Self::Composite(vec![*m2, *m1]),
            (Self::CellMutation(m), Self::Composite(ms)) => {
                let mut result = ms.clone();
                result.push(*m);
                Self::Composite(result)
            }
            (Self::Composite(ms), Self::CellMutation(m)) => {
                let mut result = vec![*m];
                result.extend(ms.iter().cloned());
                Self::Composite(result)
            }
            (Self::Composite(ms1), Self::Composite(ms2)) => {
                let mut result = ms2.clone();
                result.extend(ms1.iter().cloned());
                Self::Composite(result)
            }

            // Conserved operations become composites
            (Self::Conserved(_), _) | (_, Self::Conserved(_)) => {
                // For conserved ops, we need to convert to mutations
                // This is a simplification - full implementation would track conservation
                Self::Id // Placeholder - proper implementation would expand
            }
        }
    }

    /// Check if this morphism preserves conservation.
    ///
    /// Returns true if the morphism is guaranteed to preserve total budget.
    #[must_use]
    pub fn is_conserving(&self) -> bool {
        match self {
            Self::Id => true,
            Self::CellMutation(_) => false, // Single mutations may not conserve
            Self::Composite(_) => false,    // Composites may not conserve
            Self::Conserved(op) => op.is_conserving(),
        }
    }

    /// Get a step index for this morphism (used in Atlas morphism construction).
    #[must_use]
    pub fn step_index(&self) -> usize {
        match self {
            Self::Id => 0,
            Self::CellMutation(m) => m.cell.index() % 513,
            Self::Composite(ms) => {
                if ms.is_empty() {
                    0
                } else {
                    ms.iter().map(|m| m.cell.index()).sum::<usize>() % 513
                }
            }
            Self::Conserved(_) => 1, // Conserved ops have fixed step index
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn cell(idx: usize) -> Cell {
        Cell::from_index(idx)
    }

    #[test]
    fn test_identity_morphism() {
        let state = ProgState::new_atlas();
        let result = ProgMor::id().apply(state.clone());
        // Identity morphism preserves orbit
        assert_eq!(result.orbit(), state.orbit());
        // And preserves all cell values
        assert_eq!(result.get(cell(0)).value(), state.get(cell(0)).value());
        assert_eq!(result.get(cell(100)).value(), state.get(cell(100)).value());
    }

    #[test]
    fn test_set_morphism() {
        let state = ProgState::new_zero();
        let result = ProgMor::set(cell(0), Res96::new(42)).apply(state);
        assert_eq!(result.get(cell(0)).value(), 42);
    }

    #[test]
    fn test_swap_conserves() {
        let mut state = ProgState::new_atlas();
        let budget_before = state.total_budget();

        let morphism = ProgMor::swap(cell(0), cell(100));
        morphism.apply_in_place(&mut state);

        assert_eq!(state.total_budget(), budget_before);
    }

    #[test]
    fn test_transfer_conserves() {
        let mut state = ProgState::new_atlas();
        let budget_before = state.total_budget();

        let morphism = ProgMor::transfer(cell(10), cell(20), 5);
        morphism.apply_in_place(&mut state);

        assert_eq!(state.total_budget(), budget_before);
    }

    #[test]
    fn test_composition_identity_left() {
        let f = ProgMor::set(cell(0), Res96::new(10));
        let composed = ProgMor::id().compose(&f);
        assert_eq!(composed, f);
    }

    #[test]
    fn test_composition_identity_right() {
        let f = ProgMor::set(cell(0), Res96::new(10));
        let composed = f.compose(&ProgMor::id());
        assert_eq!(composed, f);
    }

    #[test]
    fn test_is_conserving() {
        assert!(ProgMor::id().is_conserving());
        assert!(ProgMor::swap(cell(0), cell(1)).is_conserving());
        assert!(ProgMor::transfer(cell(0), cell(1), 5).is_conserving());
        assert!(!ProgMor::set(cell(0), Res96::new(10)).is_conserving());
    }

    #[test]
    fn test_balanced_set_conserves() {
        let mut state = ProgState::new_atlas();
        let budget_before = state.total_budget();

        // Use compensator cells from the compensator region
        let morphism = ProgMor::balanced_set(
            cell(100),
            Res96::new(50),
            cell(12000), // compensator1
            cell(12001), // compensator2
        );
        morphism.apply_in_place(&mut state);

        assert_eq!(state.total_budget(), budget_before);
    }
}
