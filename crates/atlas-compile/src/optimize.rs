//! Mutation Optimization Pipeline
//!
//! This module provides optimization passes for boundary mutations.
//! Optimizations include:
//! - Dead mutation elimination
//! - Mutation fusion (combining adjacent mutations)
//! - Copy propagation
//! - Constant folding

use atlas_core::boundary::CellCoord;
use atlas_core::generated::Res96;
use atlas_runtime::BoundaryMutation;
use std::collections::{HashMap, HashSet};

/// Result of an optimization pass
pub struct OptimizeResult {
    /// The optimized mutations
    pub mutations: Vec<BoundaryMutation>,
    /// Number of mutations eliminated
    pub eliminated: usize,
    /// Number of mutations fused
    pub fused: usize,
}

impl OptimizeResult {
    pub fn new(mutations: Vec<BoundaryMutation>) -> Self {
        Self {
            mutations,
            eliminated: 0,
            fused: 0,
        }
    }

    pub fn with_stats(mutations: Vec<BoundaryMutation>, eliminated: usize, fused: usize) -> Self {
        Self {
            mutations,
            eliminated,
            fused,
        }
    }
}

/// Configuration for optimization passes
#[derive(Clone, Debug, Default)]
pub struct OptimizeConfig {
    /// Enable mutation fusion
    pub fusion: bool,
    /// Enable dead mutation elimination
    pub dead_elimination: bool,
    /// Enable copy propagation
    pub copy_propagation: bool,
    /// Enable constant folding
    pub constant_folding: bool,
}

impl OptimizeConfig {
    /// Create a new config with all optimizations enabled
    pub fn all() -> Self {
        Self {
            fusion: true,
            dead_elimination: true,
            copy_propagation: true,
            constant_folding: true,
        }
    }

    /// Create a new config with no optimizations
    pub fn none() -> Self {
        Self::default()
    }
}

/// Trait for optimization passes
pub trait OptimizePass {
    /// Name of this optimization pass
    fn name(&self) -> &'static str;

    /// Run the optimization pass
    fn run(&self, mutations: Vec<BoundaryMutation>) -> OptimizeResult;
}

/// Dead mutation elimination pass
///
/// Removes mutations to cells that are overwritten before being read.
/// Works by processing mutations in reverse order and tracking live cells.
/// The final write to any cell is always kept (it might be an output).
pub struct DeadMutationElimination;

impl OptimizePass for DeadMutationElimination {
    fn name(&self) -> &'static str {
        "dead_mutation_elimination"
    }

    fn run(&self, mutations: Vec<BoundaryMutation>) -> OptimizeResult {
        if mutations.is_empty() {
            return OptimizeResult::new(mutations);
        }

        // First pass: find all cells that are ever written to
        // These are all potentially live (could be outputs)
        let mut ever_written: HashSet<u32> = HashSet::new();
        for mutation in &mutations {
            let (_, writes) = get_mutation_cells(mutation);
            for cell in writes {
                ever_written.insert(cell);
            }
        }

        // Track which cells are "live" (will be read or are outputs)
        // Start with all written cells as live (final values are outputs)
        let mut live_cells: HashSet<u32> = ever_written;

        // Process in reverse to track liveness
        let mut kept: Vec<BoundaryMutation> = Vec::with_capacity(mutations.len());
        let original_len = mutations.len();

        for mutation in mutations.into_iter().rev() {
            let (reads, writes) = get_mutation_cells(&mutation);

            // Check if any written cell is live
            let any_write_live = writes.iter().any(|c| live_cells.contains(c));

            // Mutations with side effects (like carry) are always kept
            let has_side_effects = has_side_effects(&mutation);

            if any_write_live || has_side_effects || writes.is_empty() {
                // Keep this mutation
                kept.push(mutation);

                // Mark read cells as live
                for cell in reads {
                    live_cells.insert(cell);
                }

                // Written cells are no longer live (we're going backwards)
                // This marks earlier writes to the same cell as dead
                for cell in writes {
                    live_cells.remove(&cell);
                }
            }
            // Otherwise: dead mutation, skip it
        }

        // Reverse back to original order
        kept.reverse();

        let eliminated = original_len - kept.len();
        OptimizeResult::with_stats(kept, eliminated, 0)
    }
}

/// Mutation fusion pass
///
/// Combines adjacent mutations on the same cell:
/// - Add(c, d1) + Add(c, d2) -> Add(c, d1+d2)
/// - Mirror(c) + Mirror(c) -> eliminate
/// - Set(c, v) + Add(c, d) -> Set(c, v+d mod 96)
pub struct MutationFusion;

impl OptimizePass for MutationFusion {
    fn name(&self) -> &'static str {
        "mutation_fusion"
    }

    fn run(&self, mutations: Vec<BoundaryMutation>) -> OptimizeResult {
        if mutations.len() < 2 {
            return OptimizeResult::new(mutations);
        }

        let mut result: Vec<BoundaryMutation> = Vec::with_capacity(mutations.len());
        let original_len = mutations.len();

        for mutation in mutations {
            if result.is_empty() {
                result.push(mutation);
                continue;
            }

            let last = result.last().unwrap();

            // Try to fuse with the last mutation
            if let Some(fused) = try_fuse(last, &mutation) {
                result.pop();
                if let Some(m) = fused {
                    result.push(m);
                }
                // If fused is None, both mutations cancel out (e.g., mirror+mirror)
            } else {
                result.push(mutation);
            }
        }

        let fused = original_len - result.len();
        OptimizeResult::with_stats(result, 0, fused)
    }
}

/// Copy propagation pass
///
/// Tracks value sources and eliminates redundant copies.
pub struct CopyPropagation;

impl OptimizePass for CopyPropagation {
    fn name(&self) -> &'static str {
        "copy_propagation"
    }

    fn run(&self, mutations: Vec<BoundaryMutation>) -> OptimizeResult {
        // Track which cells contain copies of other cells
        let mut copy_sources: HashMap<u32, u32> = HashMap::new();
        let mut result: Vec<BoundaryMutation> = Vec::with_capacity(mutations.len());
        let mut eliminated = 0;

        for mutation in mutations {
            match &mutation {
                BoundaryMutation::Copy { from, to } => {
                    let from_idx = from.index();
                    let to_idx = to.index();

                    // If copying from a cell that's a copy of another, use the original source
                    let actual_source = copy_sources.get(&from_idx).copied().unwrap_or(from_idx);

                    if actual_source == to_idx {
                        // Copying a cell to itself (possibly through chain) - skip
                        eliminated += 1;
                    } else {
                        // Update copy tracking
                        copy_sources.insert(to_idx, actual_source);

                        // Emit optimized copy
                        if actual_source != from_idx {
                            result.push(BoundaryMutation::Copy {
                                from: CellCoord::from_index(actual_source),
                                to: *to,
                            });
                        } else {
                            result.push(mutation);
                        }
                    }
                }
                BoundaryMutation::Set { cell, .. } => {
                    // Set invalidates copy tracking for this cell
                    copy_sources.remove(&cell.index());
                    result.push(mutation);
                }
                _ => {
                    // Other mutations may invalidate copy tracking
                    let (_, writes) = get_mutation_cells(&mutation);
                    for cell in writes {
                        copy_sources.remove(&cell);
                    }
                    result.push(mutation);
                }
            }
        }

        OptimizeResult::with_stats(result, eliminated, 0)
    }
}

/// Constant folding pass
///
/// Pre-computes values where possible and converts to Set operations.
pub struct ConstantFolding;

impl OptimizePass for ConstantFolding {
    fn name(&self) -> &'static str {
        "constant_folding"
    }

    fn run(&self, mutations: Vec<BoundaryMutation>) -> OptimizeResult {
        // Track known constant values
        let mut known_values: HashMap<u32, u32> = HashMap::new();
        let mut result: Vec<BoundaryMutation> = Vec::with_capacity(mutations.len());
        let mut folded = 0;

        for mutation in mutations {
            match &mutation {
                BoundaryMutation::Set { cell, value } => {
                    known_values.insert(cell.index(), value.val());
                    result.push(mutation);
                }
                BoundaryMutation::Add { cell, delta } => {
                    let idx = cell.index();
                    if let Some(old_val) = known_values.get(&idx) {
                        // Fold the add into a set
                        let new_val = ((*old_val as i32 + *delta as i32).rem_euclid(96)) as u32;
                        known_values.insert(idx, new_val);
                        result.push(BoundaryMutation::Set {
                            cell: *cell,
                            value: Res96::new(new_val),
                        });
                        folded += 1;
                    } else {
                        // Unknown value, can't fold
                        known_values.remove(&idx);
                        result.push(mutation);
                    }
                }
                BoundaryMutation::Mirror { cell } => {
                    let idx = cell.index();
                    if let Some(old_val) = known_values.get(&idx) {
                        // Fold mirror into a set
                        let new_val = if *old_val == 0 { 0 } else { 96 - old_val };
                        known_values.insert(idx, new_val);
                        result.push(BoundaryMutation::Set {
                            cell: *cell,
                            value: Res96::new(new_val),
                        });
                        folded += 1;
                    } else {
                        // Unknown value, can't fold
                        result.push(mutation);
                    }
                }
                _ => {
                    // Other mutations invalidate known values for written cells
                    let (_, writes) = get_mutation_cells(&mutation);
                    for cell in writes {
                        known_values.remove(&cell);
                    }
                    result.push(mutation);
                }
            }
        }

        OptimizeResult::with_stats(result, 0, folded)
    }
}

/// Run all enabled optimization passes
pub fn optimize(mutations: Vec<BoundaryMutation>, config: &OptimizeConfig) -> OptimizeResult {
    let mut current = mutations;
    let original_len = current.len();
    let mut total_fused = 0;

    // Run passes in order: constant folding, copy propagation, fusion, dead elimination
    if config.constant_folding {
        let result = ConstantFolding.run(current);
        total_fused += result.fused;
        current = result.mutations;
    }

    if config.copy_propagation {
        let result = CopyPropagation.run(current);
        current = result.mutations;
    }

    if config.fusion {
        let result = MutationFusion.run(current);
        total_fused += result.fused;
        current = result.mutations;
    }

    if config.dead_elimination {
        let result = DeadMutationElimination.run(current);
        current = result.mutations;
    }

    let final_len = current.len();
    OptimizeResult {
        mutations: current,
        eliminated: original_len - final_len,
        fused: total_fused,
    }
}

// ============================================================================
// Helper functions
// ============================================================================

/// Get the cells read and written by a mutation
fn get_mutation_cells(mutation: &BoundaryMutation) -> (Vec<u32>, Vec<u32>) {
    match mutation {
        BoundaryMutation::Set { cell, .. } => (vec![], vec![cell.index()]),
        BoundaryMutation::Add { cell, .. } => (vec![cell.index()], vec![cell.index()]),
        BoundaryMutation::Sub { cell, .. } => (vec![cell.index()], vec![cell.index()]),
        BoundaryMutation::Mirror { cell } => (vec![cell.index()], vec![cell.index()]),
        BoundaryMutation::Copy { from, to } => (vec![from.index()], vec![to.index()]),
        BoundaryMutation::AddFrom { source, target } => {
            (vec![source.index(), target.index()], vec![target.index()])
        }
        BoundaryMutation::MulFrom { source, target } => {
            (vec![source.index(), target.index()], vec![target.index()])
        }
        BoundaryMutation::Fma { a, b, target } => (
            vec![a.index(), b.index(), target.index()],
            vec![target.index()],
        ),
        BoundaryMutation::SubFrom { source, target } => {
            (vec![source.index(), target.index()], vec![target.index()])
        }
        BoundaryMutation::Xor { source, target } => {
            (vec![source.index(), target.index()], vec![target.index()])
        }
        BoundaryMutation::CarryFrom {
            source,
            target,
            carry_to,
        } => {
            let reads = vec![source.index(), target.index()];
            let mut writes = vec![target.index()];
            if let Some(c) = carry_to {
                writes.push(c.index());
            }
            (reads, writes)
        }
    }
}

/// Check if a mutation has side effects beyond writing to cells
fn has_side_effects(mutation: &BoundaryMutation) -> bool {
    matches!(
        mutation,
        BoundaryMutation::CarryFrom {
            carry_to: Some(_),
            ..
        }
    )
}

/// Try to fuse two adjacent mutations
/// Returns Some(Some(fused)) if fused into one, Some(None) if they cancel, None if can't fuse
fn try_fuse(
    first: &BoundaryMutation,
    second: &BoundaryMutation,
) -> Option<Option<BoundaryMutation>> {
    match (first, second) {
        // Mirror + Mirror on same cell = cancel
        (BoundaryMutation::Mirror { cell: c1 }, BoundaryMutation::Mirror { cell: c2 })
            if c1.index() == c2.index() =>
        {
            Some(None)
        }

        // Add + Add on same cell = combine deltas
        (
            BoundaryMutation::Add {
                cell: c1,
                delta: d1,
            },
            BoundaryMutation::Add {
                cell: c2,
                delta: d2,
            },
        ) if c1.index() == c2.index() => {
            let combined = (*d1 as i16 + *d2 as i16).rem_euclid(96) as i8;
            if combined == 0 {
                Some(None)
            } else {
                Some(Some(BoundaryMutation::Add {
                    cell: *c1,
                    delta: combined,
                }))
            }
        }

        // Set + Add on same cell = Set with new value
        (BoundaryMutation::Set { cell: c1, value }, BoundaryMutation::Add { cell: c2, delta })
            if c1.index() == c2.index() =>
        {
            let new_val = ((value.val() as i32 + *delta as i32).rem_euclid(96)) as u32;
            Some(Some(BoundaryMutation::Set {
                cell: *c1,
                value: Res96::new(new_val),
            }))
        }

        // Set + Mirror on same cell = Set with mirrored value
        (BoundaryMutation::Set { cell: c1, value }, BoundaryMutation::Mirror { cell: c2 })
            if c1.index() == c2.index() =>
        {
            Some(Some(BoundaryMutation::Set {
                cell: *c1,
                value: value.mirror(),
            }))
        }

        // Set + Set on same cell = keep second Set
        (BoundaryMutation::Set { cell: c1, .. }, BoundaryMutation::Set { cell: c2, value })
            if c1.index() == c2.index() =>
        {
            Some(Some(BoundaryMutation::Set {
                cell: *c1,
                value: *value,
            }))
        }

        _ => None,
    }
}

// ============================================================================
// Tests
// ============================================================================

#[cfg(test)]
mod tests {
    use super::*;

    fn cell(idx: u32) -> CellCoord {
        CellCoord::from_index(idx)
    }

    #[test]
    fn test_mirror_fusion_cancels() {
        let mutations = vec![
            BoundaryMutation::Mirror { cell: cell(0) },
            BoundaryMutation::Mirror { cell: cell(0) },
        ];

        let result = MutationFusion.run(mutations);
        assert_eq!(result.mutations.len(), 0);
        assert_eq!(result.fused, 2);
    }

    #[test]
    fn test_add_fusion() {
        let mutations = vec![
            BoundaryMutation::Add {
                cell: cell(0),
                delta: 10,
            },
            BoundaryMutation::Add {
                cell: cell(0),
                delta: 20,
            },
        ];

        let result = MutationFusion.run(mutations);
        assert_eq!(result.mutations.len(), 1);
        match &result.mutations[0] {
            BoundaryMutation::Add { delta, .. } => assert_eq!(*delta, 30),
            _ => panic!("Expected Add"),
        }
    }

    #[test]
    fn test_set_add_fusion() {
        let mutations = vec![
            BoundaryMutation::Set {
                cell: cell(0),
                value: Res96::new(10),
            },
            BoundaryMutation::Add {
                cell: cell(0),
                delta: 5,
            },
        ];

        let result = MutationFusion.run(mutations);
        assert_eq!(result.mutations.len(), 1);
        match &result.mutations[0] {
            BoundaryMutation::Set { value, .. } => assert_eq!(value.val(), 15),
            _ => panic!("Expected Set"),
        }
    }

    #[test]
    fn test_dead_elimination() {
        let mutations = vec![
            BoundaryMutation::Set {
                cell: cell(0),
                value: Res96::new(10),
            },
            BoundaryMutation::Set {
                cell: cell(0),
                value: Res96::new(20),
            },
        ];

        let result = DeadMutationElimination.run(mutations);
        // First Set is dead (overwritten by second)
        assert_eq!(result.mutations.len(), 1);
        assert_eq!(result.eliminated, 1);
    }

    #[test]
    fn test_copy_propagation() {
        let mutations = vec![
            BoundaryMutation::Copy {
                from: cell(0),
                to: cell(1),
            },
            BoundaryMutation::Copy {
                from: cell(1),
                to: cell(2),
            },
        ];

        let result = CopyPropagation.run(mutations);
        // Second copy should be from cell(0) directly
        assert_eq!(result.mutations.len(), 2);
        match &result.mutations[1] {
            BoundaryMutation::Copy { from, .. } => assert_eq!(from.index(), 0),
            _ => panic!("Expected Copy"),
        }
    }

    #[test]
    fn test_constant_folding() {
        let mutations = vec![
            BoundaryMutation::Set {
                cell: cell(0),
                value: Res96::new(10),
            },
            BoundaryMutation::Add {
                cell: cell(0),
                delta: 5,
            },
        ];

        let result = ConstantFolding.run(mutations);
        // Add should be folded into a Set
        assert_eq!(result.mutations.len(), 2);
        match &result.mutations[1] {
            BoundaryMutation::Set { value, .. } => assert_eq!(value.val(), 15),
            _ => panic!("Expected Set"),
        }
    }

    #[test]
    fn test_optimize_all() {
        let mutations = vec![
            BoundaryMutation::Set {
                cell: cell(0),
                value: Res96::new(10),
            },
            BoundaryMutation::Add {
                cell: cell(0),
                delta: 5,
            },
            BoundaryMutation::Mirror { cell: cell(0) },
            BoundaryMutation::Mirror { cell: cell(0) },
            BoundaryMutation::Set {
                cell: cell(0),
                value: Res96::new(50),
            },
        ];

        let result = optimize(mutations, &OptimizeConfig::all());
        // Should reduce to just the final Set
        assert_eq!(result.mutations.len(), 1);
        match &result.mutations[0] {
            BoundaryMutation::Set { value, .. } => assert_eq!(value.val(), 50),
            _ => panic!("Expected Set"),
        }
    }
}
