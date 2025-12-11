//! Boundary mutations for tiled operations

use atlas_primitives::{Cell, Res96};

/// Boundary mutation operations for tiled execution
///
/// These mutations are generated during frame compilation and applied
/// to the physical boundary. This enum matches the subset of operations
/// expected by paging_executor's convert_tiled_mutation function.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum BoundaryMutation {
    /// Set cell to a specific value
    Set {
        /// Target cell
        cell: Cell,
        /// Value to set
        value: Res96,
    },

    /// Fused multiply-add: target = target + (a * b)
    Fma {
        /// First operand cell
        a: Cell,
        /// Second operand cell
        b: Cell,
        /// Target cell (accumulator)
        target: Cell,
    },

    /// Add source value to target: target = target + source
    AddFrom {
        /// Source cell to read from
        source: Cell,
        /// Target cell to add to
        target: Cell,
    },

    /// Multiply target by source: target = target * source
    MulFrom {
        /// Source cell to multiply by
        source: Cell,
        /// Target cell
        target: Cell,
    },

    /// Subtract source from target: target = target - source
    SubFrom {
        /// Source cell to subtract
        source: Cell,
        /// Target cell
        target: Cell,
    },

    /// Copy value from one cell to another
    Copy {
        /// Source cell to copy from
        from: Cell,
        /// Target cell to copy to
        to: Cell,
    },
}
