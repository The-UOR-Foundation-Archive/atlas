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
use crate::sector::SectorPartition;
use crate::{BoundaryMutation, CompiledOp, ExecutionError, Executor};
#[cfg(feature = "parallel")]
use atlas_core::generated::Res96;
use atlas_core::generated::TrialityIndex;
#[cfg(feature = "parallel")]
use atlas_core::generated::{CELLS_PER_SECTOR, RESONANCE_COUNT};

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
        // Get mutable slices for each sector
        // Sector V: cells 0..4096
        // Sector S: cells 4096..8192
        // Sector C: cells 8192..12288
        let cells = self.boundary.as_mut_slice();

        // Split into three sectors
        let (sector_v, rest) = cells.split_at_mut(CELLS_PER_SECTOR as usize);
        let (sector_s, sector_c) = rest.split_at_mut(CELLS_PER_SECTOR as usize);

        // Execute in parallel using rayon
        rayon::scope(|s| {
            s.spawn(|_| {
                apply_to_sector(sector_v, &partition.sector_v, 0);
            });
            s.spawn(|_| {
                apply_to_sector(sector_s, &partition.sector_s, CELLS_PER_SECTOR);
            });
            s.spawn(|_| {
                apply_to_sector(sector_c, &partition.sector_c, 2 * CELLS_PER_SECTOR);
            });
        });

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

/// Apply mutations to a sector slice
///
/// This is a helper function for parallel execution. It applies mutations
/// to a sector slice using local indexing (offset subtracted).
#[cfg(feature = "parallel")]
fn apply_to_sector(sector: &mut [Res96], mutations: &[BoundaryMutation], offset: u32) {
    for mutation in mutations {
        apply_mutation_to_sector(sector, mutation, offset);
    }
}

/// Apply a single mutation to a sector slice
#[cfg(feature = "parallel")]
fn apply_mutation_to_sector(sector: &mut [Res96], mutation: &BoundaryMutation, offset: u32) {
    match *mutation {
        BoundaryMutation::Set { cell, value } => {
            let idx = cell.index() - offset;
            if (idx as usize) < sector.len() {
                sector[idx as usize] = value;
            }
        }
        BoundaryMutation::Add { cell, delta } => {
            let idx = (cell.index() - offset) as usize;
            if idx < sector.len() {
                let current = sector[idx];
                let new_val = ((current.val() as i32 + delta as i32)
                    .rem_euclid(RESONANCE_COUNT as i32)) as u32;
                sector[idx] = Res96::new(new_val);
            }
        }
        BoundaryMutation::Sub { cell, delta } => {
            let idx = (cell.index() - offset) as usize;
            if idx < sector.len() {
                let current = sector[idx];
                let new_val = ((current.val() as i32 - delta as i32)
                    .rem_euclid(RESONANCE_COUNT as i32)) as u32;
                sector[idx] = Res96::new(new_val);
            }
        }
        BoundaryMutation::Mirror { cell } => {
            let idx = (cell.index() - offset) as usize;
            if idx < sector.len() {
                sector[idx] = sector[idx].mirror();
            }
        }
        BoundaryMutation::Copy { from, to } => {
            let from_idx = (from.index() - offset) as usize;
            let to_idx = (to.index() - offset) as usize;
            if from_idx < sector.len() && to_idx < sector.len() {
                sector[to_idx] = sector[from_idx];
            }
        }
        BoundaryMutation::AddFrom { source, target } => {
            let src_idx = (source.index() - offset) as usize;
            let tgt_idx = (target.index() - offset) as usize;
            if src_idx < sector.len() && tgt_idx < sector.len() {
                let src_val = sector[src_idx].val();
                let tgt_val = sector[tgt_idx].val();
                sector[tgt_idx] = Res96::new((src_val + tgt_val) % RESONANCE_COUNT);
            }
        }
        BoundaryMutation::MulFrom { source, target } => {
            let src_idx = (source.index() - offset) as usize;
            let tgt_idx = (target.index() - offset) as usize;
            if src_idx < sector.len() && tgt_idx < sector.len() {
                let src_val = sector[src_idx].val();
                let tgt_val = sector[tgt_idx].val();
                sector[tgt_idx] = Res96::new((src_val * tgt_val) % RESONANCE_COUNT);
            }
        }
        BoundaryMutation::SubFrom { source, target } => {
            let src_idx = (source.index() - offset) as usize;
            let tgt_idx = (target.index() - offset) as usize;
            if src_idx < sector.len() && tgt_idx < sector.len() {
                let src_val = sector[src_idx].val();
                let tgt_val = sector[tgt_idx].val();
                let new_val =
                    ((tgt_val as i32 - src_val as i32).rem_euclid(RESONANCE_COUNT as i32)) as u32;
                sector[tgt_idx] = Res96::new(new_val);
            }
        }
        BoundaryMutation::Xor { source, target } => {
            let src_idx = (source.index() - offset) as usize;
            let tgt_idx = (target.index() - offset) as usize;
            if src_idx < sector.len()
                && tgt_idx < sector.len()
                && sector[src_idx].crush() != sector[tgt_idx].crush()
            {
                sector[tgt_idx] = sector[tgt_idx].mirror();
            }
        }
        BoundaryMutation::Fma { a, b, target } => {
            let a_idx = (a.index() - offset) as usize;
            let b_idx = (b.index() - offset) as usize;
            let tgt_idx = (target.index() - offset) as usize;
            if a_idx < sector.len() && b_idx < sector.len() && tgt_idx < sector.len() {
                let a_val = sector[a_idx].val();
                let b_val = sector[b_idx].val();
                let tgt_val = sector[tgt_idx].val();
                sector[tgt_idx] = Res96::new((tgt_val + a_val * b_val) % RESONANCE_COUNT);
            }
        }
        BoundaryMutation::CarryFrom {
            source,
            target,
            carry_to,
        } => {
            let src_idx = (source.index() - offset) as usize;
            let tgt_idx = (target.index() - offset) as usize;
            if src_idx < sector.len() && tgt_idx < sector.len() {
                let src_val = sector[src_idx].val();
                let tgt_val = sector[tgt_idx].val();
                let sum = src_val + tgt_val;
                sector[tgt_idx] = Res96::new(sum % RESONANCE_COUNT);

                if let Some(carry) = carry_to {
                    let carry_idx = (carry.index() - offset) as usize;
                    if carry_idx < sector.len() && sum >= RESONANCE_COUNT {
                        let carry_val = sector[carry_idx].val();
                        sector[carry_idx] = Res96::new((carry_val + 1) % RESONANCE_COUNT);
                    }
                }
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::CellCoord;
    use atlas_core::generated::Res96;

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
    fn test_execute_optimized() {
        let mut executor = Executor::new();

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

        assert_eq!(executor.boundary.get(CellCoord::from_index(100)).val(), 42);
        assert_eq!(executor.boundary.get(CellCoord::from_index(200)).val(), 43);
    }

    #[test]
    #[cfg(feature = "parallel")]
    fn test_parallel_execution() {
        let mut executor = Executor::new();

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
        assert_eq!(executor.boundary.get(CellCoord::from_index(100)).val(), 42);
        assert_eq!(executor.boundary.get(CellCoord::from_index(5000)).val(), 43);
        assert_eq!(executor.boundary.get(CellCoord::from_index(9000)).val(), 44);
    }

    #[test]
    fn test_execute_auto() {
        let mut executor = Executor::new();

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
        assert_eq!(executor.boundary.get(CellCoord::from_index(100)).val(), 50);
    }
}
