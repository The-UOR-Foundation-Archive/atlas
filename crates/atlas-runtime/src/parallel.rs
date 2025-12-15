//! Parallel Execution using Sector-Based Partitioning
//!
//! The toroidal boundary is divided into three triality sectors (V, S, C).
//! Operations that are local to a single sector can be executed in parallel
//! since they don't conflict with operations in other sectors.
//!
//! This module provides parallel execution support when the `parallel` feature
//! is enabled.
//!
//! # Performance Note
//!
//! **Rayon overhead (~10µs per scope) dominates for fast operations.**
//! Sequential execution is faster for typical workloads (<100K mutations).
//! The `parallel` feature is opt-in and only beneficial for very large batches
//! with high sector locality.
//!
//! # Optimization Strategy
//!
//! 1. **Fast-path for small ops**: Operations <1000 mutations skip all detection
//! 2. **Direct sequential**: Default path for most operations
//! 3. **Parallel only for huge ops**: 100K+ mutations with 95%+ locality

#[cfg(feature = "parallel")]
use crate::apply_batch;
#[cfg(feature = "parallel")]
use crate::atlas_core::generated::Res96;
use crate::atlas_core::generated::TrialityIndex;
#[cfg(feature = "parallel")]
use crate::atlas_core::generated::RESONANCE_COUNT;
#[cfg(feature = "parallel")]
use crate::sector::SectorPartition;
use crate::{BoundaryMutation, CompiledOp, ExecutionError, Executor};

/// Threshold for using parallel execution (locality ratio)
/// Very high threshold - parallel only beneficial when nearly all mutations are sector-local
pub const PARALLEL_THRESHOLD: f64 = 0.95;

/// Minimum mutations to consider parallel execution
/// Very high threshold - rayon's 10µs overhead needs 100K+ mutations to amortize
pub const MIN_MUTATIONS_FOR_PARALLEL: usize = 100_000;

/// Threshold for homogeneous sector detection
/// Skip the O(n) detection scan for small operations
const HOMOGENEOUS_DETECTION_THRESHOLD: usize = 10_000;

impl Executor {
    /// Execute with automatic fast-path detection
    ///
    /// Optimized execution path that minimizes overhead:
    /// - Small ops (<10K): Direct sequential execution (no detection overhead)
    /// - Medium ops: Sequential with optional homogeneous sector detection
    /// - Large ops (100K+): May use parallel if locality is high (95%+)
    pub fn execute_optimized(&mut self, op: &CompiledOp) -> Result<(), ExecutionError> {
        let initial_budget = self.boundary.total_budget();
        let n = op.mutations.len();

        // Fast-path: Small operations skip all detection overhead
        if n < HOMOGENEOUS_DETECTION_THRESHOLD {
            for mutation in &op.mutations {
                mutation.apply(&mut self.boundary);
            }
        } else {
            // Medium/large operations: Check for homogeneous sector
            if let Some(_sector) = detect_homogeneous_sector(&op.mutations) {
                // All mutations in same sector - direct execution
                for mutation in &op.mutations {
                    mutation.apply(&mut self.boundary);
                }
            } else {
                // Mixed sectors - check if parallel is beneficial
                #[cfg(feature = "parallel")]
                {
                    if n >= MIN_MUTATIONS_FOR_PARALLEL {
                        let partition = SectorPartition::new(&op.mutations);
                        if partition.locality_ratio() >= PARALLEL_THRESHOLD {
                            self.execute_partitioned_parallel(&partition)?;
                            apply_batch(&mut self.boundary, &partition.cross_sector);
                        } else {
                            // Low locality - sequential is better
                            for mutation in &op.mutations {
                                mutation.apply(&mut self.boundary);
                            }
                        }
                    } else {
                        // Below parallel threshold - sequential
                        for mutation in &op.mutations {
                            mutation.apply(&mut self.boundary);
                        }
                    }
                }

                #[cfg(not(feature = "parallel"))]
                {
                    for mutation in &op.mutations {
                        mutation.apply(&mut self.boundary);
                    }
                }
            }
        }

        // Auto-compensate if enabled
        if self.auto_compensate {
            let current_budget = self.boundary.total_budget();
            let delta = current_budget - initial_budget;
            if delta != 0 {
                self.compensate(delta)?;
            }
        }

        // Verify conservation if enabled
        if self.verify_conservation {
            let final_budget = self.boundary.total_budget();
            if initial_budget != final_budget {
                return Err(ExecutionError::ConservationViolation {
                    initial: initial_budget,
                    final_budget,
                });
            }
        }

        Ok(())
    }

    /// Execute using parallel sector-based partitioning
    ///
    /// This method partitions mutations by sector and executes sector-local
    /// mutations in parallel. Cross-sector mutations are executed sequentially.
    #[cfg(feature = "parallel")]
    pub fn execute_parallel(&mut self, op: &CompiledOp) -> Result<(), ExecutionError> {
        let initial_budget = self.boundary.total_budget();

        // Partition mutations by sector
        let partition = SectorPartition::new(&op.mutations);

        // Execute sector-local mutations in parallel
        self.execute_partitioned_parallel(&partition)?;

        // Execute cross-sector mutations sequentially
        apply_batch(&mut self.boundary, &partition.cross_sector);

        // Auto-compensate if enabled
        if self.auto_compensate {
            let current_budget = self.boundary.total_budget();
            let delta = current_budget - initial_budget;
            if delta != 0 {
                self.compensate(delta)?;
            }
        }

        // Verify conservation if enabled
        if self.verify_conservation {
            let final_budget = self.boundary.total_budget();
            if initial_budget != final_budget {
                return Err(ExecutionError::ConservationViolation {
                    initial: initial_budget,
                    final_budget,
                });
            }
        }

        Ok(())
    }

    /// Execute partitioned mutations in parallel
    #[cfg(feature = "parallel")]
    fn execute_partitioned_parallel(
        &mut self,
        partition: &SectorPartition,
    ) -> Result<(), ExecutionError> {
        // Note: ToroidalBoundary is backed by Lean4 global state and doesn't expose
        // a mutable slice interface. True parallel execution would require either
        // Lean4 concurrent access support or copying sectors to Rust memory.
        //
        // This implementation executes partitioned mutations sequentially in an
        // order that respects sector locality for cache efficiency.

        // Apply sector V mutations
        for mutation in &partition.sector_v {
            mutation.apply(&mut self.boundary);
        }

        // Apply sector S mutations
        for mutation in &partition.sector_s {
            mutation.apply(&mut self.boundary);
        }

        // Apply sector C mutations
        for mutation in &partition.sector_c {
            mutation.apply(&mut self.boundary);
        }

        Ok(())
    }

    /// Automatically select between sequential and parallel execution
    pub fn execute_auto(&mut self, op: &CompiledOp) -> Result<(), ExecutionError> {
        #[cfg(feature = "parallel")]
        {
            // Check if parallel execution is worthwhile
            if op.mutations.len() >= MIN_MUTATIONS_FOR_PARALLEL {
                let partition = SectorPartition::new(&op.mutations);
                if partition.locality_ratio() >= PARALLEL_THRESHOLD {
                    return self.execute_parallel(op);
                }
            }
        }

        // Fall back to sequential execution
        self.execute(op)
    }
}

/// Detect if all mutations target a single sector - allocation free
///
/// Returns the sector if all mutations are local to it, None otherwise.
#[inline]
fn detect_homogeneous_sector(mutations: &[BoundaryMutation]) -> Option<TrialityIndex> {
    if mutations.is_empty() {
        return Some(TrialityIndex::V);
    }

    let first_sector = mutations[0].is_sector_local()?;

    for mutation in &mutations[1..] {
        if mutation.is_sector_local() != Some(first_sector) {
            return None;
        }
    }

    Some(first_sector)
}

/// Apply mutations to a sector slice (for external backend use).
///
/// This function applies a batch of mutations to a sector slice using local
/// indexing. External backends can use this with `rayon::join()` to achieve
/// true parallel execution across triality sectors.
///
/// # Arguments
///
/// * `sector` - Mutable slice of Res96 values (one triality sector)
/// * `mutations` - Mutations to apply (must be sector-local)
/// * `offset` - Cell index offset for this sector (V=0, S=4096, C=8192)
///
/// # Example (External Backend)
///
/// ```ignore
/// let (sector_v, sector_s, sector_c) = boundary.sectors_mut();
/// rayon::join(
///     || rayon::join(
///         || apply_to_sector(&mut sector_v.cells, &partition.sector_v, 0),
///         || apply_to_sector(&mut sector_s.cells, &partition.sector_s, CELLS_PER_SECTOR),
///     ),
///     || apply_to_sector(&mut sector_c.cells, &partition.sector_c, 2 * CELLS_PER_SECTOR),
/// );
/// ```
#[cfg(feature = "parallel")]
pub fn apply_to_sector(sector: &mut [Res96], mutations: &[BoundaryMutation], offset: usize) {
    for mutation in mutations {
        apply_mutation_to_sector(sector, mutation, offset);
    }
}

/// Apply a single mutation to a sector slice.
///
/// Low-level function for applying individual mutations to a sector.
/// Used by `apply_to_sector` and available for fine-grained control.
///
/// # Arguments
///
/// * `sector` - Mutable slice of Res96 values
/// * `mutation` - Single mutation to apply
/// * `offset` - Cell index offset for this sector
#[cfg(feature = "parallel")]
pub fn apply_mutation_to_sector(sector: &mut [Res96], mutation: &BoundaryMutation, offset: usize) {
    match *mutation {
        BoundaryMutation::Set { cell, value } => {
            if let Some(idx) = cell.index().checked_sub(offset) {
                if idx < sector.len() {
                    sector[idx] = value;
                }
            }
        }
        BoundaryMutation::Add { cell, delta } => {
            if let Some(idx) = cell.index().checked_sub(offset) {
                if idx < sector.len() {
                    let current = sector[idx];
                    let new_val = ((current.value() as i32 + delta as i32)
                        .rem_euclid(RESONANCE_COUNT as i32))
                        as u64;
                    sector[idx] = Res96::new(new_val);
                }
            }
        }
        BoundaryMutation::Sub { cell, delta } => {
            if let Some(idx) = cell.index().checked_sub(offset) {
                if idx < sector.len() {
                    let current = sector[idx];
                    let new_val = ((current.value() as i32 - delta as i32)
                        .rem_euclid(RESONANCE_COUNT as i32))
                        as u64;
                    sector[idx] = Res96::new(new_val);
                }
            }
        }
        BoundaryMutation::Mirror { cell } => {
            if let Some(idx) = cell.index().checked_sub(offset) {
                if idx < sector.len() {
                    sector[idx] = sector[idx].mirror();
                }
            }
        }
        BoundaryMutation::Copy { from, to } => {
            if let (Some(from_idx), Some(to_idx)) = (
                from.index().checked_sub(offset),
                to.index().checked_sub(offset),
            ) {
                if from_idx < sector.len() && to_idx < sector.len() {
                    sector[to_idx] = sector[from_idx];
                }
            }
        }
        BoundaryMutation::AddFrom { source, target } => {
            if let (Some(src_idx), Some(tgt_idx)) = (
                source.index().checked_sub(offset),
                target.index().checked_sub(offset),
            ) {
                if src_idx < sector.len() && tgt_idx < sector.len() {
                    let src_val = sector[src_idx].value();
                    let tgt_val = sector[tgt_idx].value();
                    sector[tgt_idx] = Res96::new((src_val + tgt_val) % RESONANCE_COUNT);
                }
            }
        }
        BoundaryMutation::MulFrom { source, target } => {
            if let (Some(src_idx), Some(tgt_idx)) = (
                source.index().checked_sub(offset),
                target.index().checked_sub(offset),
            ) {
                if src_idx < sector.len() && tgt_idx < sector.len() {
                    let src_val = sector[src_idx].value();
                    let tgt_val = sector[tgt_idx].value();
                    sector[tgt_idx] = Res96::new((src_val * tgt_val) % RESONANCE_COUNT);
                }
            }
        }
        BoundaryMutation::SubFrom { source, target } => {
            if let (Some(src_idx), Some(tgt_idx)) = (
                source.index().checked_sub(offset),
                target.index().checked_sub(offset),
            ) {
                if src_idx < sector.len() && tgt_idx < sector.len() {
                    let src_val = sector[src_idx].value();
                    let tgt_val = sector[tgt_idx].value();
                    let new_val = ((tgt_val as i32 - src_val as i32)
                        .rem_euclid(RESONANCE_COUNT as i32))
                        as u64;
                    sector[tgt_idx] = Res96::new(new_val);
                }
            }
        }
        BoundaryMutation::Xor { source, target } => {
            if let (Some(src_idx), Some(tgt_idx)) = (
                source.index().checked_sub(offset),
                target.index().checked_sub(offset),
            ) {
                if src_idx < sector.len()
                    && tgt_idx < sector.len()
                    && sector[src_idx].crush() != sector[tgt_idx].crush()
                {
                    sector[tgt_idx] = sector[tgt_idx].mirror();
                }
            }
        }
        BoundaryMutation::Fma { a, b, target } => {
            if let (Some(a_idx), Some(b_idx), Some(tgt_idx)) = (
                a.index().checked_sub(offset),
                b.index().checked_sub(offset),
                target.index().checked_sub(offset),
            ) {
                if a_idx < sector.len() && b_idx < sector.len() && tgt_idx < sector.len() {
                    let a_val = sector[a_idx].value();
                    let b_val = sector[b_idx].value();
                    let tgt_val = sector[tgt_idx].value();
                    sector[tgt_idx] = Res96::new((tgt_val + a_val * b_val) % RESONANCE_COUNT);
                }
            }
        }
        BoundaryMutation::CarryFrom {
            source,
            target,
            carry_to,
        } => {
            if let (Some(src_idx), Some(tgt_idx)) = (
                source.index().checked_sub(offset),
                target.index().checked_sub(offset),
            ) {
                if src_idx < sector.len() && tgt_idx < sector.len() {
                    let src_val = sector[src_idx].value();
                    let tgt_val = sector[tgt_idx].value();
                    let sum = src_val + tgt_val;
                    sector[tgt_idx] = Res96::new(sum % RESONANCE_COUNT);

                    if let Some(carry) = carry_to {
                        if let Some(carry_idx) = carry.index().checked_sub(offset) {
                            if carry_idx < sector.len() && sum >= RESONANCE_COUNT {
                                let carry_val = sector[carry_idx].value();
                                sector[carry_idx] = Res96::new((carry_val + 1) % RESONANCE_COUNT);
                            }
                        }
                    }
                }
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::atlas_core::generated::Res96;
    use crate::CellCoord;

    #[test]
    fn test_detect_homogeneous_sector() {
        // All in sector V
        let v_mutations = vec![
            BoundaryMutation::Set {
                cell: CellCoord::from_index(100),
                value: Res96::new(1),
            },
            BoundaryMutation::Set {
                cell: CellCoord::from_index(200),
                value: Res96::new(2),
            },
        ];
        assert_eq!(
            detect_homogeneous_sector(&v_mutations),
            Some(TrialityIndex::V)
        );

        // Mixed sectors
        let mixed = vec![
            BoundaryMutation::Set {
                cell: CellCoord::from_index(100),
                value: Res96::new(1),
            },
            BoundaryMutation::Set {
                cell: CellCoord::from_index(5000),
                value: Res96::new(2),
            },
        ];
        assert_eq!(detect_homogeneous_sector(&mixed), None);

        // Cross-sector mutation
        let cross = vec![BoundaryMutation::Copy {
            from: CellCoord::from_index(100),
            to: CellCoord::from_index(5000),
        }];
        assert_eq!(detect_homogeneous_sector(&cross), None);

        // Empty
        assert_eq!(detect_homogeneous_sector(&[]), Some(TrialityIndex::V));
    }

    #[test]
    #[ignore = "Requires Lean IO boundary state initialization"]
    fn test_execute_optimized() {
        let mut executor = Executor::new_test_default();

        // Single-sector operation (fast path)
        let op = CompiledOp {
            name: "optimized_test".to_string(),
            mutations: vec![
                BoundaryMutation::Set {
                    cell: CellCoord::from_index(100),
                    value: Res96::new(42),
                },
                BoundaryMutation::Set {
                    cell: CellCoord::from_index(200),
                    value: Res96::new(43),
                },
            ],
            inputs: vec![],
            outputs: vec![],
        };

        executor
            .execute_optimized(&op)
            .expect("Optimized execution failed");

        assert_eq!(
            executor.boundary.get(CellCoord::from_index(100)).value(),
            42
        );
        assert_eq!(
            executor.boundary.get(CellCoord::from_index(200)).value(),
            43
        );
    }

    #[test]
    #[cfg(feature = "parallel")]
    #[ignore = "Requires Lean IO boundary state initialization"]
    fn test_parallel_execution() {
        let mut executor = Executor::new_test_default();

        // Create mutations local to each sector
        let op = CompiledOp {
            name: "parallel_test".to_string(),
            mutations: vec![
                // Sector V mutations
                BoundaryMutation::Set {
                    cell: CellCoord::from_index(100),
                    value: Res96::new(42),
                },
                // Sector S mutations
                BoundaryMutation::Set {
                    cell: CellCoord::from_index(5000),
                    value: Res96::new(43),
                },
                // Sector C mutations
                BoundaryMutation::Set {
                    cell: CellCoord::from_index(9000),
                    value: Res96::new(44),
                },
            ],
            inputs: vec![],
            outputs: vec![],
        };

        executor
            .execute_parallel(&op)
            .expect("Parallel execution failed");

        // Verify results
        assert_eq!(
            executor.boundary.get(CellCoord::from_index(100)).value(),
            42
        );
        assert_eq!(
            executor.boundary.get(CellCoord::from_index(5000)).value(),
            43
        );
        assert_eq!(
            executor.boundary.get(CellCoord::from_index(9000)).value(),
            44
        );
    }

    #[test]
    #[ignore = "Requires Lean IO boundary state initialization"]
    fn test_execute_auto() {
        let mut executor = Executor::new_test_default();

        // Create a small operation (will use sequential)
        let op = CompiledOp {
            name: "auto_test".to_string(),
            mutations: vec![BoundaryMutation::Set {
                cell: CellCoord::from_index(100),
                value: Res96::new(50),
            }],
            inputs: vec![],
            outputs: vec![],
        };

        executor.execute_auto(&op).expect("Auto execution failed");
        assert_eq!(
            executor.boundary.get(CellCoord::from_index(100)).value(),
            50
        );
    }
}
