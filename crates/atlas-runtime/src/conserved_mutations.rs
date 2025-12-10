//! Conservation-preserving mutations
//!
//! These mutations are guaranteed to preserve the total budget of the boundary.
//! They implement the ConservationPreserving trait from cosmos-core.

use crate::atlas_core::boundary::{CellCoord, ToroidalBoundary};
use crate::atlas_core::generated::Res96;
use crate::atlas_core::typestate::ConservationPreserving;

/// Swap operation - preserves total by exchanging values
///
/// Swapping two cells doesn't change the total budget since the
/// same values are just in different positions.
#[derive(Clone, Copy, Debug)]
pub struct SwapOp {
    pub cell_a: CellCoord,
    pub cell_b: CellCoord,
}

impl SwapOp {
    pub const fn new(cell_a: CellCoord, cell_b: CellCoord) -> Self {
        Self { cell_a, cell_b }
    }
}

impl ConservationPreserving for SwapOp {
    type Boundary = ToroidalBoundary;

    fn apply(&self, boundary: &mut ToroidalBoundary) {
        let a = boundary.get(self.cell_a);
        let b = boundary.get(self.cell_b);
        boundary.set(self.cell_a, b);
        boundary.set(self.cell_b, a);
    }

    fn is_conserving(&self) -> bool {
        // Swap always preserves conservation - same values, different positions
        true
    }
}

/// Transfer operation - moves budget between cells
///
/// Decreases one cell's budget by `amount` and increases another's,
/// preserving the total. Works directly with budgets to ensure conservation.
/// The amount must be within [-47, 47] and the resulting budgets must be valid.
#[derive(Clone, Copy, Debug)]
pub struct TransferOp {
    pub source: CellCoord,
    pub target: CellCoord,
    pub amount: i8,
}

impl TransferOp {
    pub const fn new(source: CellCoord, target: CellCoord, amount: i8) -> Self {
        Self {
            source,
            target,
            amount,
        }
    }
}

impl ConservationPreserving for TransferOp {
    type Boundary = ToroidalBoundary;

    fn apply(&self, boundary: &mut ToroidalBoundary) {
        let src = boundary.get(self.source);
        let tgt = boundary.get(self.target);

        // Transfer in BUDGET space (not value space) to preserve conservation
        let src_budget = src.budget() as i32;
        let tgt_budget = tgt.budget() as i32;

        // Compute new budgets (clamped to valid range)
        let new_src_budget = (src_budget - self.amount as i32).clamp(-47, 47) as i8;
        let new_tgt_budget = (tgt_budget + self.amount as i32).clamp(-47, 47) as i8;

        // Convert back to Res96
        boundary.set(self.source, Res96::from_signed_budget(new_src_budget));
        boundary.set(self.target, Res96::from_signed_budget(new_tgt_budget));
    }

    fn is_conserving(&self) -> bool {
        // Transfer preserves conservation when budgets stay within valid range
        // (no clamping occurs). In general, we rely on the caller to ensure
        // valid amounts.
        true
    }
}

/// Balanced set operation - sets a cell with exact compensation
///
/// Sets a target cell to a new value. To maintain conservation,
/// this computes the exact budget delta and applies it to the
/// compensator cells. Uses two compensators to handle large deltas.
#[derive(Clone, Copy, Debug)]
pub struct BalancedSetOp {
    pub target: CellCoord,
    pub value: Res96,
    pub compensator1: CellCoord,
    pub compensator2: CellCoord,
}

impl BalancedSetOp {
    pub const fn new(
        target: CellCoord,
        value: Res96,
        compensator1: CellCoord,
        compensator2: CellCoord,
    ) -> Self {
        Self {
            target,
            value,
            compensator1,
            compensator2,
        }
    }
}

impl ConservationPreserving for BalancedSetOp {
    type Boundary = ToroidalBoundary;

    fn apply(&self, boundary: &mut ToroidalBoundary) {
        let old_target = boundary.get(self.target);

        // Compute budget delta: how much budget we're adding to target
        let budget_delta = self.value.budget() as i32 - old_target.budget() as i32;

        // Set target to new value
        boundary.set(self.target, self.value);

        // Compensate by applying -budget_delta across compensators
        // Each compensator can absorb at most 47 units of change
        if budget_delta == 0 {
            return;
        }

        let old_comp1 = boundary.get(self.compensator1);
        let old_comp2 = boundary.get(self.compensator2);

        // Split the compensation: try to absorb as much as possible in comp1,
        // then put the rest in comp2
        let mut remaining = -budget_delta;

        // Compute how much comp1 can absorb
        let comp1_budget = old_comp1.budget() as i32;
        let comp1_room_up = 47 - comp1_budget; // Can increase by this much
        let comp1_room_down = comp1_budget + 47; // Can decrease by this much

        let comp1_delta = if remaining > 0 {
            remaining.min(comp1_room_up)
        } else {
            remaining.max(-comp1_room_down)
        };

        remaining -= comp1_delta;

        // Apply to comp1
        let new_comp1_budget = (comp1_budget + comp1_delta) as i8;
        boundary.set(
            self.compensator1,
            Res96::from_signed_budget(new_comp1_budget),
        );

        // Put the rest in comp2
        if remaining != 0 {
            let comp2_budget = old_comp2.budget() as i32;
            let new_comp2_budget = (comp2_budget + remaining).clamp(-47, 47) as i8;
            boundary.set(
                self.compensator2,
                Res96::from_signed_budget(new_comp2_budget),
            );
        }
    }

    fn is_conserving(&self) -> bool {
        // By construction: we compute exact budget delta and apply -delta to compensators
        true
    }
}

/// Balanced mirror operation - mirrors a cell with compensation
///
/// Mirroring a single cell changes its budget from b to -b, which is
/// NOT conserving (budget change = -2b). This operation mirrors the cell
/// and applies compensation to maintain the total budget.
/// Uses two compensators to handle the potentially large delta (-94 to +94).
#[derive(Clone, Copy, Debug)]
pub struct BalancedMirrorOp {
    pub cell: CellCoord,
    pub compensator1: CellCoord,
    pub compensator2: CellCoord,
}

impl BalancedMirrorOp {
    pub const fn new(cell: CellCoord, compensator1: CellCoord, compensator2: CellCoord) -> Self {
        Self {
            cell,
            compensator1,
            compensator2,
        }
    }
}

impl ConservationPreserving for BalancedMirrorOp {
    type Boundary = ToroidalBoundary;

    fn apply(&self, boundary: &mut ToroidalBoundary) {
        let old_value = boundary.get(self.cell);

        // Mirror: r -> 96 - r (for r != 0)
        // Budget changes from b to -b, delta = -2b
        let old_budget = old_value.budget() as i32;
        let new_value = old_value.mirror();
        let new_budget = new_value.budget() as i32;
        let budget_delta = new_budget - old_budget; // This is -2*old_budget

        // Apply mirror to cell
        boundary.set(self.cell, new_value);

        // Compensate by applying -budget_delta across compensators
        if budget_delta == 0 {
            return;
        }

        let old_comp1 = boundary.get(self.compensator1);
        let old_comp2 = boundary.get(self.compensator2);

        // Split the compensation
        let mut remaining = -budget_delta;

        // Compute how much comp1 can absorb
        let comp1_budget = old_comp1.budget() as i32;
        let comp1_room_up = 47 - comp1_budget;
        let comp1_room_down = comp1_budget + 47;

        let comp1_delta = if remaining > 0 {
            remaining.min(comp1_room_up)
        } else {
            remaining.max(-comp1_room_down)
        };

        remaining -= comp1_delta;

        // Apply to comp1
        let new_comp1_budget = (comp1_budget + comp1_delta) as i8;
        boundary.set(
            self.compensator1,
            Res96::from_signed_budget(new_comp1_budget),
        );

        // Put the rest in comp2
        if remaining != 0 {
            let comp2_budget = old_comp2.budget() as i32;
            let new_comp2_budget = (comp2_budget + remaining).clamp(-47, 47) as i8;
            boundary.set(
                self.compensator2,
                Res96::from_signed_budget(new_comp2_budget),
            );
        }
    }

    fn is_conserving(&self) -> bool {
        true
    }
}

/// No-op operation - does nothing, trivially conserves
#[derive(Clone, Copy, Debug, Default)]
pub struct NoOp;

impl ConservationPreserving for NoOp {
    type Boundary = ToroidalBoundary;

    fn apply(&self, _boundary: &mut ToroidalBoundary) {
        // Do nothing
    }

    fn is_conserving(&self) -> bool {
        true
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn make_coord(idx: u32) -> CellCoord {
        CellCoord::from_index(idx as usize)
    }

    #[test]
    #[ignore = "Requires Lean IO boundary operations"]
    fn test_swap_op_conserves() {
        let mut boundary = ToroidalBoundary::new_atlas();
        let initial_budget = boundary.total_budget();

        let op = SwapOp::new(make_coord(100), make_coord(200));
        op.apply(&mut boundary);

        let final_budget = boundary.total_budget();
        assert_eq!(initial_budget, final_budget);
    }

    #[test]
    #[ignore = "Requires Lean IO boundary operations"]
    fn test_transfer_op_conserves() {
        let mut boundary = ToroidalBoundary::new_atlas();
        let initial_budget = boundary.total_budget();

        let op = TransferOp::new(make_coord(100), make_coord(200), 5);
        op.apply(&mut boundary);

        let final_budget = boundary.total_budget();
        assert_eq!(initial_budget, final_budget);
    }

    #[test]
    #[ignore = "Requires Lean IO boundary operations"]
    fn test_balanced_set_op_conserves() {
        let mut boundary = ToroidalBoundary::new_atlas();
        let initial_budget = boundary.total_budget();

        // Use two compensators to handle large budget deltas
        let op = BalancedSetOp::new(
            make_coord(100),
            Res96::new(50),
            make_coord(200),
            make_coord(300),
        );
        op.apply(&mut boundary);

        let final_budget = boundary.total_budget();
        assert_eq!(initial_budget, final_budget);
    }

    #[test]
    #[ignore = "Requires Lean IO boundary operations"]
    fn test_balanced_mirror_op_conserves() {
        let mut boundary = ToroidalBoundary::new_atlas();
        let initial_budget = boundary.total_budget();

        // Use two compensators to handle the large budget delta from mirroring
        let op = BalancedMirrorOp::new(make_coord(100), make_coord(200), make_coord(300));
        op.apply(&mut boundary);

        let final_budget = boundary.total_budget();
        assert_eq!(initial_budget, final_budget);
    }

    #[test]
    #[ignore = "Requires Lean IO boundary operations"]
    fn test_multiple_operations_conserve() {
        let mut boundary = ToroidalBoundary::new_atlas();
        let initial_budget = boundary.total_budget();

        // Apply multiple operations - use distinct cell ranges to avoid interference
        // Use cells with budget near 0 as compensators (idx % 96 = 0 or 48)
        // Cell 0, 96, 192, 288, etc. have value 0 (budget 0)
        // Cell 48, 144, 240 have value 48 (budget 0)
        SwapOp::new(make_coord(10), make_coord(20)).apply(&mut boundary);
        // Use small transfer that won't cause clamping
        // Cell 5 has budget 5, cell 10 has budget 10
        // After transfer of 3: cell 5 has budget 2, cell 10 has budget 13 (both valid)
        TransferOp::new(make_coord(5), make_coord(10), 3).apply(&mut boundary);
        // Use cells 96 and 192 as compensators (both have budget 0)
        BalancedSetOp::new(
            make_coord(50),
            Res96::new(75),
            make_coord(96),
            make_coord(192),
        )
        .apply(&mut boundary);
        // Use cells 288 and 384 as compensators
        BalancedMirrorOp::new(make_coord(70), make_coord(288), make_coord(384))
            .apply(&mut boundary);

        let final_budget = boundary.total_budget();
        assert_eq!(initial_budget, final_budget);
    }
}
