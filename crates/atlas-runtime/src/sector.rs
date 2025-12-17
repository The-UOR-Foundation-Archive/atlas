//! Sector Analysis for Parallel Execution
//!
//! The toroidal boundary is divided into three triality sectors (V, S, C),
//! each containing 16 pages (4096 cells). This module analyzes which sectors
//! are accessed by mutations, enabling parallel execution of sector-local operations.
//!
//! # Optimizations
//!
//! This module uses allocation-free sector pattern analysis via the `SectorPattern`
//! enum, avoiding the HashSet allocations that would occur with per-mutation analysis.

use crate::atlas_core::boundary::CellCoord;
use crate::atlas_core::generated::{Res96, TrialityIndex, CELLS_PER_SECTOR, RESONANCE_COUNT};

use crate::BoundaryMutation;
use ahash::AHashSet;

// ============================================================================
// Allocation-Free Sector Pattern Analysis
// ============================================================================

/// Sector access pattern for a mutation - zero allocation
///
/// This enum represents the sector locality of a mutation without any
/// heap allocations. It is designed to be `Copy` and computed inline.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum SectorPattern {
    /// No sector access (empty mutation)
    None,
    /// Single sector write-only (e.g., Set)
    WriteOnly(TrialityIndex),
    /// Single sector read-write (e.g., Add, Mirror)
    ReadWrite(TrialityIndex),
    /// Cross-sector access (reads and/or writes span multiple sectors)
    CrossSector,
}

impl SectorPattern {
    /// Check if this pattern is local to a single sector
    #[inline]
    pub const fn is_local(self) -> Option<TrialityIndex> {
        match self {
            SectorPattern::WriteOnly(s) | SectorPattern::ReadWrite(s) => Some(s),
            SectorPattern::CrossSector | SectorPattern::None => None,
        }
    }
}

/// Get the sector for a cell index - const compatible
#[inline]
pub const fn index_sector(idx: usize) -> TrialityIndex {
    if idx < CELLS_PER_SECTOR {
        TrialityIndex::V
    } else if idx < 2 * CELLS_PER_SECTOR {
        TrialityIndex::S
    } else {
        TrialityIndex::C
    }
}

/// Get the sector for a cell coordinate
#[inline]
pub fn cell_sector(coord: CellCoord) -> TrialityIndex {
    index_sector(coord.index())
}

impl BoundaryMutation {
    /// Get sector locality pattern - zero allocations
    ///
    /// This is the optimized path for determining sector locality.
    /// It avoids HashSet allocations by returning a compact enum.
    #[inline]
    pub fn sector_pattern(&self) -> SectorPattern {
        match *self {
            BoundaryMutation::Set { cell, .. } => SectorPattern::WriteOnly(cell_sector(cell)),
            BoundaryMutation::Add { cell, .. }
            | BoundaryMutation::Sub { cell, .. }
            | BoundaryMutation::Mirror { cell } => SectorPattern::ReadWrite(cell_sector(cell)),
            BoundaryMutation::Copy { from, to } => {
                let from_s = cell_sector(from);
                let to_s = cell_sector(to);
                if from_s == to_s {
                    SectorPattern::ReadWrite(from_s)
                } else {
                    SectorPattern::CrossSector
                }
            }
            BoundaryMutation::AddFrom { source, target }
            | BoundaryMutation::MulFrom { source, target }
            | BoundaryMutation::SubFrom { source, target }
            | BoundaryMutation::Xor { source, target } => {
                let src_s = cell_sector(source);
                let tgt_s = cell_sector(target);
                if src_s == tgt_s {
                    SectorPattern::ReadWrite(src_s)
                } else {
                    SectorPattern::CrossSector
                }
            }
            BoundaryMutation::Fma { a, b, target } => {
                let a_s = cell_sector(a);
                let b_s = cell_sector(b);
                let t_s = cell_sector(target);
                if a_s == b_s && b_s == t_s {
                    SectorPattern::ReadWrite(a_s)
                } else {
                    SectorPattern::CrossSector
                }
            }
            BoundaryMutation::CarryFrom {
                source,
                target,
                carry_to,
            } => {
                let src_s = cell_sector(source);
                let tgt_s = cell_sector(target);
                let carry_s = carry_to.map(cell_sector);

                if src_s != tgt_s {
                    SectorPattern::CrossSector
                } else if let Some(c_s) = carry_s {
                    if c_s == src_s {
                        SectorPattern::ReadWrite(src_s)
                    } else {
                        SectorPattern::CrossSector
                    }
                } else {
                    SectorPattern::ReadWrite(src_s)
                }
            }
            BoundaryMutation::Swap { cell_a, cell_b } => {
                let a_s = cell_sector(cell_a);
                let b_s = cell_sector(cell_b);
                if a_s == b_s {
                    SectorPattern::ReadWrite(a_s)
                } else {
                    SectorPattern::CrossSector
                }
            }
            BoundaryMutation::Mul { cell, .. } => SectorPattern::ReadWrite(cell_sector(cell)),
            BoundaryMutation::Transfer { source, target, .. } => {
                let src_s = cell_sector(source);
                let tgt_s = cell_sector(target);
                if src_s == tgt_s {
                    SectorPattern::ReadWrite(src_s)
                } else {
                    SectorPattern::CrossSector
                }
            }
            BoundaryMutation::NoOp => SectorPattern::None,
        }
    }

    /// Check if this mutation is local to a single sector - optimized
    ///
    /// This uses the allocation-free `sector_pattern()` method.
    #[inline]
    pub fn is_sector_local(&self) -> Option<TrialityIndex> {
        self.sector_pattern().is_local()
    }

    /// Analyze which sectors this mutation accesses - allocating version
    ///
    /// This method is kept for compatibility but `sector_pattern()` is preferred
    /// for performance-critical code paths.
    pub fn sector_access(&self) -> SectorAccess {
        let mut access = SectorAccess::default();

        match self {
            BoundaryMutation::Set { cell, .. } => {
                access.writes.insert(cell_sector(*cell));
            }
            BoundaryMutation::Add { cell, .. } | BoundaryMutation::Sub { cell, .. } => {
                let sector = cell_sector(*cell);
                access.reads.insert(sector);
                access.writes.insert(sector);
            }
            BoundaryMutation::Mirror { cell } => {
                let sector = cell_sector(*cell);
                access.reads.insert(sector);
                access.writes.insert(sector);
            }
            BoundaryMutation::Copy { from, to } => {
                access.reads.insert(cell_sector(*from));
                access.writes.insert(cell_sector(*to));
            }
            BoundaryMutation::AddFrom { source, target }
            | BoundaryMutation::MulFrom { source, target }
            | BoundaryMutation::SubFrom { source, target }
            | BoundaryMutation::Xor { source, target } => {
                access.reads.insert(cell_sector(*source));
                access.reads.insert(cell_sector(*target));
                access.writes.insert(cell_sector(*target));
            }
            BoundaryMutation::Fma { a, b, target } => {
                access.reads.insert(cell_sector(*a));
                access.reads.insert(cell_sector(*b));
                access.reads.insert(cell_sector(*target));
                access.writes.insert(cell_sector(*target));
            }
            BoundaryMutation::CarryFrom {
                source,
                target,
                carry_to,
            } => {
                access.reads.insert(cell_sector(*source));
                access.reads.insert(cell_sector(*target));
                access.writes.insert(cell_sector(*target));
                if let Some(carry) = carry_to {
                    access.writes.insert(cell_sector(*carry));
                }
            }
            BoundaryMutation::Swap { cell_a, cell_b } => {
                access.reads.insert(cell_sector(*cell_a));
                access.reads.insert(cell_sector(*cell_b));
                access.writes.insert(cell_sector(*cell_a));
                access.writes.insert(cell_sector(*cell_b));
            }
            BoundaryMutation::Mul { cell, .. } => {
                let sector = cell_sector(*cell);
                access.reads.insert(sector);
                access.writes.insert(sector);
            }
            BoundaryMutation::Transfer { source, target, .. } => {
                access.reads.insert(cell_sector(*source));
                access.reads.insert(cell_sector(*target));
                access.writes.insert(cell_sector(*source));
                access.writes.insert(cell_sector(*target));
            }
            BoundaryMutation::NoOp => {
                // No sector access
            }
        }

        access
    }
}

// ============================================================================
// Legacy SectorAccess (kept for compatibility)
// ============================================================================

/// Sector access pattern for a mutation - allocating version (uses fast AHash)
#[derive(Clone, Debug, Default)]
pub struct SectorAccess {
    /// Sectors read from
    pub reads: AHashSet<TrialityIndex>,
    /// Sectors written to
    pub writes: AHashSet<TrialityIndex>,
}

impl SectorAccess {
    /// Check if this access is local to a single sector
    pub fn is_local(&self) -> Option<TrialityIndex> {
        if self.reads.len() <= 1 && self.writes.len() <= 1 {
            let read_sector = self.reads.iter().next();
            let write_sector = self.writes.iter().next();

            match (read_sector, write_sector) {
                (None, None) => Some(TrialityIndex::V),
                (Some(&r), None) => Some(r),
                (None, Some(&w)) => Some(w),
                (Some(&r), Some(&w)) if r == w => Some(r),
                _ => None,
            }
        } else {
            None
        }
    }

    /// Check if this access only reads (no writes)
    pub fn is_read_only(&self) -> bool {
        self.writes.is_empty()
    }

    /// Merge another access pattern into this one
    pub fn merge(&mut self, other: &SectorAccess) {
        for &r in &other.reads {
            self.reads.insert(r);
        }
        for &w in &other.writes {
            self.writes.insert(w);
        }
    }
}

// ============================================================================
// Optimized Sector Partition
// ============================================================================

/// Partitioned mutations for parallel execution
pub struct SectorPartition {
    /// Mutations local to sector V
    pub sector_v: Vec<BoundaryMutation>,
    /// Mutations local to sector S
    pub sector_s: Vec<BoundaryMutation>,
    /// Mutations local to sector C
    pub sector_c: Vec<BoundaryMutation>,
    /// Mutations that cross sector boundaries
    pub cross_sector: Vec<BoundaryMutation>,
}

impl SectorPartition {
    /// Partition mutations by sector locality - optimized with capacity hints
    ///
    /// Uses the allocation-free `is_sector_local()` method and pre-allocates
    /// vectors with estimated capacity to reduce reallocations.
    pub fn new(mutations: &[BoundaryMutation]) -> Self {
        let n = mutations.len();
        // Estimate ~1/3 per sector, small cross-sector fraction
        let sector_cap = (n / 3).max(16);
        let cross_cap = (n / 10).max(8);

        let mut partition = SectorPartition {
            sector_v: Vec::with_capacity(sector_cap),
            sector_s: Vec::with_capacity(sector_cap),
            sector_c: Vec::with_capacity(sector_cap),
            cross_sector: Vec::with_capacity(cross_cap),
        };

        for mutation in mutations {
            // Uses optimized is_sector_local() - no HashSet allocation
            match mutation.is_sector_local() {
                Some(TrialityIndex::V) => partition.sector_v.push(*mutation),
                Some(TrialityIndex::S) => partition.sector_s.push(*mutation),
                Some(TrialityIndex::C) => partition.sector_c.push(*mutation),
                None => partition.cross_sector.push(*mutation),
            }
        }

        partition
    }

    /// Count total mutations
    pub fn total(&self) -> usize {
        self.sector_v.len() + self.sector_s.len() + self.sector_c.len() + self.cross_sector.len()
    }

    /// Count sector-local mutations
    pub fn local_count(&self) -> usize {
        self.sector_v.len() + self.sector_s.len() + self.sector_c.len()
    }

    /// Ratio of sector-local mutations (0.0 to 1.0)
    pub fn locality_ratio(&self) -> f64 {
        let total = self.total();
        if total == 0 {
            1.0
        } else {
            self.local_count() as f64 / total as f64
        }
    }

    /// Check if all mutations are in a single sector
    pub fn single_sector(&self) -> Option<TrialityIndex> {
        if self.cross_sector.is_empty() {
            let v_empty = self.sector_v.is_empty();
            let s_empty = self.sector_s.is_empty();
            let c_empty = self.sector_c.is_empty();

            match (v_empty, s_empty, c_empty) {
                (false, true, true) => Some(TrialityIndex::V),
                (true, false, true) => Some(TrialityIndex::S),
                (true, true, false) => Some(TrialityIndex::C),
                (true, true, true) => Some(TrialityIndex::V), // Empty = default to V
                _ => None,
            }
        } else {
            None
        }
    }
}

// ============================================================================
// Parallel Execution Utilities (for External Backends)
// ============================================================================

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
                    let carry = if src_val >= 48 { 1 } else { 0 };
                    let tgt_val = sector[tgt_idx].value();
                    sector[tgt_idx] = Res96::new((tgt_val + carry) % RESONANCE_COUNT);

                    // Apply carry to optional third cell if specified
                    if let Some(carry_cell) = carry_to {
                        if let Some(carry_idx) = carry_cell.index().checked_sub(offset) {
                            if carry_idx < sector.len() {
                                let carry_val = sector[carry_idx].value();
                                sector[carry_idx] =
                                    Res96::new((carry_val + carry) % RESONANCE_COUNT);
                            }
                        }
                    }
                }
            }
        }
        BoundaryMutation::Swap { cell_a, cell_b } => {
            if let (Some(a_idx), Some(b_idx)) = (
                cell_a.index().checked_sub(offset),
                cell_b.index().checked_sub(offset),
            ) {
                if a_idx < sector.len() && b_idx < sector.len() {
                    sector.swap(a_idx, b_idx);
                }
            }
        }
        BoundaryMutation::Mul { cell, scalar } => {
            if let Some(idx) = cell.index().checked_sub(offset) {
                if idx < sector.len() {
                    let current = sector[idx].value();
                    sector[idx] = Res96::new((current * scalar as u64) % RESONANCE_COUNT);
                }
            }
        }
        BoundaryMutation::Transfer {
            source,
            target,
            amount,
        } => {
            if let (Some(src_idx), Some(tgt_idx)) = (
                source.index().checked_sub(offset),
                target.index().checked_sub(offset),
            ) {
                if src_idx < sector.len() && tgt_idx < sector.len() {
                    let src_val = sector[src_idx].value() as i32;
                    let tgt_val = sector[tgt_idx].value() as i32;
                    let amt = amount as i32;
                    sector[src_idx] =
                        Res96::new(((src_val - amt).rem_euclid(RESONANCE_COUNT as i32)) as u64);
                    sector[tgt_idx] =
                        Res96::new(((tgt_val + amt).rem_euclid(RESONANCE_COUNT as i32)) as u64);
                }
            }
        }
        BoundaryMutation::NoOp => {}
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::atlas_core::generated::Res96;

    fn cell(idx: u32) -> CellCoord {
        CellCoord::from_index(idx as usize)
    }

    #[test]
    fn test_index_sector() {
        // Sector V: cells 0-4095
        assert_eq!(index_sector(0), TrialityIndex::V);
        assert_eq!(index_sector(4095), TrialityIndex::V);

        // Sector S: cells 4096-8191
        assert_eq!(index_sector(4096), TrialityIndex::S);
        assert_eq!(index_sector(8191), TrialityIndex::S);

        // Sector C: cells 8192-12287
        assert_eq!(index_sector(8192), TrialityIndex::C);
        assert_eq!(index_sector(12287), TrialityIndex::C);
    }

    #[test]
    fn test_sector_pattern() {
        // Set is WriteOnly
        let set_v = BoundaryMutation::Set {
            cell: cell(100),
            value: Res96::new(42),
        };
        assert_eq!(
            set_v.sector_pattern(),
            SectorPattern::WriteOnly(TrialityIndex::V)
        );

        // Add is ReadWrite
        let add_s = BoundaryMutation::Add {
            cell: cell(5000),
            delta: 1,
        };
        assert_eq!(
            add_s.sector_pattern(),
            SectorPattern::ReadWrite(TrialityIndex::S)
        );

        // Copy within sector is ReadWrite
        let copy_vv = BoundaryMutation::Copy {
            from: cell(100),
            to: cell(200),
        };
        assert_eq!(
            copy_vv.sector_pattern(),
            SectorPattern::ReadWrite(TrialityIndex::V)
        );

        // Copy across sectors is CrossSector
        let copy_vs = BoundaryMutation::Copy {
            from: cell(100),
            to: cell(5000),
        };
        assert_eq!(copy_vs.sector_pattern(), SectorPattern::CrossSector);
    }

    #[test]
    fn test_sector_local_mutations() {
        // Mutation within sector V
        let set_v = BoundaryMutation::Set {
            cell: cell(100),
            value: Res96::new(42),
        };
        assert_eq!(set_v.is_sector_local(), Some(TrialityIndex::V));

        // Mutation within sector S
        let set_s = BoundaryMutation::Set {
            cell: cell(5000),
            value: Res96::new(42),
        };
        assert_eq!(set_s.is_sector_local(), Some(TrialityIndex::S));

        // Cross-sector copy
        let copy_vs = BoundaryMutation::Copy {
            from: cell(100),
            to: cell(5000),
        };
        assert_eq!(copy_vs.is_sector_local(), None);
    }

    #[test]
    fn test_partition() {
        let mutations = vec![
            BoundaryMutation::Set {
                cell: cell(100),
                value: Res96::new(1),
            },
            BoundaryMutation::Set {
                cell: cell(5000),
                value: Res96::new(2),
            },
            BoundaryMutation::Set {
                cell: cell(9000),
                value: Res96::new(3),
            },
            BoundaryMutation::Copy {
                from: cell(100),
                to: cell(5000),
            },
        ];

        let partition = SectorPartition::new(&mutations);

        assert_eq!(partition.sector_v.len(), 1);
        assert_eq!(partition.sector_s.len(), 1);
        assert_eq!(partition.sector_c.len(), 1);
        assert_eq!(partition.cross_sector.len(), 1);
        assert_eq!(partition.total(), 4);
        assert_eq!(partition.local_count(), 3);
        assert!((partition.locality_ratio() - 0.75).abs() < 0.001);
    }

    #[test]
    fn test_partition_single_sector() {
        // All mutations in sector V
        let mutations = vec![
            BoundaryMutation::Set {
                cell: cell(100),
                value: Res96::new(1),
            },
            BoundaryMutation::Set {
                cell: cell(200),
                value: Res96::new(2),
            },
            BoundaryMutation::Set {
                cell: cell(300),
                value: Res96::new(3),
            },
        ];

        let partition = SectorPartition::new(&mutations);
        assert_eq!(partition.single_sector(), Some(TrialityIndex::V));

        // Mixed sectors
        let mixed = vec![
            BoundaryMutation::Set {
                cell: cell(100),
                value: Res96::new(1),
            },
            BoundaryMutation::Set {
                cell: cell(5000),
                value: Res96::new(2),
            },
        ];

        let partition2 = SectorPartition::new(&mixed);
        assert_eq!(partition2.single_sector(), None);
    }

    #[test]
    fn test_fma_sector_pattern() {
        // All in same sector
        let fma_local = BoundaryMutation::Fma {
            a: cell(100),
            b: cell(200),
            target: cell(300),
        };
        assert_eq!(
            fma_local.sector_pattern(),
            SectorPattern::ReadWrite(TrialityIndex::V)
        );

        // Different sectors
        let fma_cross = BoundaryMutation::Fma {
            a: cell(100),
            b: cell(5000),
            target: cell(300),
        };
        assert_eq!(fma_cross.sector_pattern(), SectorPattern::CrossSector);
    }
}
