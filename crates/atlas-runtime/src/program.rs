//! Program Types for Categorical Execution
//!
//! This module defines the `Program` type and related structures for
//! representing compiled categorical programs.
//!
//! ## Zero-Copy Design
//!
//! Programs are compiled once and executed many times with no allocation.
//! Instructions reference cells by index, not by pointer, enabling SIMD.
//!
//! ## Categorical Purity
//!
//! All instructions are categorical morphisms. Every instruction transforms
//! boundary state via ℤ/96ℤ arithmetic ONLY. There are no escape hatches.

use crate::atlas_core::boundary::CellRange;
use crate::BoundaryMutation;
use ahash::AHashMap;
use atlas_primitives::{Cell, Res96};

/// Compiled program - immutable after construction.
///
/// Programs are pre-validated at construction time, so no allocation
/// should occur during execution.
#[derive(Debug, Clone)]
pub struct Program {
    /// Program name (for debugging/logging)
    name: String,
    /// Instructions to execute
    instructions: Vec<Instruction>,
    /// Named input cell ranges (uses fast AHash)
    inputs: AHashMap<String, CellRange>,
    /// Named output cell ranges (uses fast AHash)
    outputs: AHashMap<String, CellRange>,
    /// Expected budget delta (must be 0 for conservation)
    expected_budget_delta: i64,
}

impl Program {
    /// Create a new program.
    ///
    /// # Arguments
    ///
    /// * `name` - Program name for debugging
    /// * `instructions` - List of instructions to execute
    #[must_use]
    pub fn new(name: impl Into<String>, instructions: Vec<Instruction>) -> Self {
        Self {
            name: name.into(),
            instructions,
            inputs: AHashMap::new(),
            outputs: AHashMap::new(),
            expected_budget_delta: 0,
        }
    }

    /// Get the program name.
    #[must_use]
    pub fn name(&self) -> &str {
        &self.name
    }

    /// Get the instructions.
    #[must_use]
    pub fn instructions(&self) -> &[Instruction] {
        &self.instructions
    }

    /// Get named inputs.
    #[must_use]
    pub fn inputs(&self) -> &AHashMap<String, CellRange> {
        &self.inputs
    }

    /// Get named outputs.
    #[must_use]
    pub fn outputs(&self) -> &AHashMap<String, CellRange> {
        &self.outputs
    }

    /// Get the expected budget delta.
    #[must_use]
    pub fn expected_budget_delta(&self) -> i64 {
        self.expected_budget_delta
    }

    /// Add a named input range.
    pub fn with_input(mut self, name: impl Into<String>, range: CellRange) -> Self {
        self.inputs.insert(name.into(), range);
        self
    }

    /// Add a named output range.
    pub fn with_output(mut self, name: impl Into<String>, range: CellRange) -> Self {
        self.outputs.insert(name.into(), range);
        self
    }

    /// Set the expected budget delta.
    pub fn with_budget_delta(mut self, delta: i64) -> Self {
        self.expected_budget_delta = delta;
        self
    }

    /// Check if the program is conservation-preserving.
    ///
    /// A program preserves conservation if its expected budget delta is 0.
    #[must_use]
    pub fn is_conserving(&self) -> bool {
        self.expected_budget_delta == 0
    }

    /// Get the number of instructions.
    #[must_use]
    pub fn instruction_count(&self) -> usize {
        self.instructions.len()
    }

    /// Check if the program is empty.
    #[must_use]
    pub fn is_empty(&self) -> bool {
        self.instructions.is_empty()
    }
}

impl Default for Program {
    fn default() -> Self {
        Self::new("empty", Vec::new())
    }
}

/// Program instruction types.
///
/// All instructions are categorical morphisms. Every instruction transforms
/// boundary state via ℤ/96ℤ arithmetic ONLY.
#[derive(Debug, Clone)]
pub enum Instruction {
    /// Single categorical mutation (atomic operation).
    Mutation(BoundaryMutation),

    /// Parallel composition of mutations.
    ///
    /// These mutations may be executed in parallel if they affect
    /// disjoint sectors.
    Batch(Vec<BoundaryMutation>),

    /// Sequential composition with another program.
    SubProgram(Box<Program>),

    /// Categorical conditional (crush-based branching).
    ///
    /// The condition is evaluated via κ (crush): value < threshold → true branch.
    Conditional {
        /// Cell to test
        condition: Cell,
        /// Threshold for comparison (crush: value < threshold)
        threshold: u8,
        /// Branch to execute if condition is true
        if_true: Box<Instruction>,
        /// Optional branch to execute if condition is false
        if_false: Option<Box<Instruction>>,
    },

    /// Fixed iteration (may be unrolled at compile time).
    Loop {
        /// Number of iterations
        count: u32,
        /// Body of the loop
        body: Vec<Instruction>,
    },

    /// Sector-local batch (enables triality-parallel execution).
    SectorBatch {
        /// Target sector (0 = V, 1 = S, 2 = C)
        sector: u8,
        /// Mutations within this sector
        mutations: Vec<BoundaryMutation>,
    },

    /// Fused operation hint.
    ///
    /// Backends MAY optimize these operations, but MUST produce
    /// identical results to naive sequential execution.
    Fused(FusedOp),
}

impl Instruction {
    /// Create a set instruction.
    #[must_use]
    pub fn set(cell: Cell, value: u8) -> Self {
        Instruction::Mutation(BoundaryMutation::Set {
            cell,
            value: Res96::new(value as u64),
        })
    }

    /// Create an add instruction.
    #[must_use]
    pub fn add(cell: Cell, delta: i8) -> Self {
        Instruction::Mutation(BoundaryMutation::Add { cell, delta })
    }

    /// Create a swap instruction.
    #[must_use]
    pub fn swap(cell_a: Cell, cell_b: Cell) -> Self {
        Instruction::Mutation(BoundaryMutation::Swap { cell_a, cell_b })
    }

    /// Create a transfer instruction.
    #[must_use]
    pub fn transfer(source: Cell, target: Cell, amount: i8) -> Self {
        Instruction::Mutation(BoundaryMutation::Transfer {
            source,
            target,
            amount,
        })
    }

    /// Create a no-op instruction.
    #[must_use]
    pub fn noop() -> Self {
        Instruction::Mutation(BoundaryMutation::NoOp)
    }

    /// Check if this instruction is conserving.
    #[must_use]
    pub fn is_conserving(&self) -> bool {
        match self {
            Instruction::Mutation(m) => m.is_conserving(),
            Instruction::Batch(mutations) => mutations.iter().all(|m| m.is_conserving()),
            Instruction::SubProgram(p) => p.is_conserving(),
            Instruction::Conditional {
                if_true, if_false, ..
            } => if_true.is_conserving() && if_false.as_ref().is_none_or(|f| f.is_conserving()),
            Instruction::Loop { body, .. } => body.iter().all(|i| i.is_conserving()),
            Instruction::SectorBatch { mutations, .. } => {
                mutations.iter().all(|m| m.is_conserving())
            }
            Instruction::Fused(_) => {
                // Fused ops may or may not be conserving depending on the operation
                false
            }
        }
    }
}

/// Fused operations for backend optimization.
///
/// These are HINTS for optimization. Backends MUST produce identical
/// results to naive sequential execution. No IEEE floating-point or
/// non-categorical fallbacks allowed.
#[derive(Debug, Clone)]
pub enum FusedOp {
    /// Matrix multiplication in ℤ/96ℤ.
    ///
    /// C\[i,j\] += Σ A\[i,k\] * B\[k,j\] (mod 96)
    MatMul {
        /// Start cell for matrix A
        a_start: Cell,
        /// Start cell for matrix B
        b_start: Cell,
        /// Start cell for matrix C (result)
        c_start: Cell,
        /// Number of rows in A / rows in C
        m: u32,
        /// Number of columns in A / rows in B
        k: u32,
        /// Number of columns in B / columns in C
        n: u32,
    },

    /// Elementwise operation in ℤ/96ℤ.
    ///
    /// output\[i\] = op(input\[i\]) (mod 96)
    Elementwise {
        /// Input cell range
        input: CellRange,
        /// Output cell range
        output: CellRange,
        /// Operation to apply
        op: ElementwiseOp,
    },

    /// Reduction operation in ℤ/96ℤ.
    ///
    /// output = reduce(input[0..n]) (mod 96)
    Reduce {
        /// Input cell range
        input: CellRange,
        /// Output cell
        output: Cell,
        /// Reduction operation
        op: ReductionOp,
    },

    /// Custom backend-specific operation.
    ///
    /// Must still be purely categorical (ℤ/96ℤ arithmetic only).
    Custom {
        /// Operation identifier
        id: u32,
        /// Input cell ranges
        inputs: Vec<CellRange>,
        /// Output cell ranges
        outputs: Vec<CellRange>,
    },
}

/// Elementwise operations.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ElementwiseOp {
    /// Mirror: x → 96 - x (mod 96)
    Mirror,
    /// Double: x → 2x (mod 96)
    Double,
    /// Square: x → x² (mod 96)
    Square,
    /// Identity: x → x
    Identity,
}

/// Reduction operations.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ReductionOp {
    /// Sum all values (mod 96)
    Sum,
    /// Product of all values (mod 96)
    Product,
    /// Minimum value
    Min,
    /// Maximum value
    Max,
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_program_creation() {
        let program = Program::new("test", vec![Instruction::set(Cell::from_index(0), 42)]);
        assert_eq!(program.name(), "test");
        assert_eq!(program.instruction_count(), 1);
        assert!(!program.is_empty());
    }

    #[test]
    fn test_program_with_inputs_outputs() {
        let program = Program::new("io_test", vec![])
            .with_input("a", CellRange::new(Cell::from_index(0), 10))
            .with_output("b", CellRange::new(Cell::from_index(100), 10));

        assert!(program.inputs().contains_key("a"));
        assert!(program.outputs().contains_key("b"));
    }

    #[test]
    fn test_instruction_is_conserving() {
        // Conserving instructions
        assert!(Instruction::swap(Cell::from_index(0), Cell::from_index(1)).is_conserving());
        assert!(Instruction::transfer(Cell::from_index(0), Cell::from_index(1), 5).is_conserving());
        assert!(Instruction::noop().is_conserving());

        // Non-conserving instructions
        assert!(!Instruction::set(Cell::from_index(0), 42).is_conserving());
        assert!(!Instruction::add(Cell::from_index(0), 5i8).is_conserving());
    }

    #[test]
    fn test_program_is_conserving() {
        let conserving = Program::new(
            "conserving",
            vec![
                Instruction::swap(Cell::from_index(0), Cell::from_index(1)),
                Instruction::transfer(Cell::from_index(2), Cell::from_index(3), 10),
            ],
        );
        assert!(conserving.is_conserving());

        let non_conserving = Program::new(
            "non_conserving",
            vec![Instruction::set(Cell::from_index(0), 42)],
        )
        .with_budget_delta(42);
        assert!(!non_conserving.is_conserving());
    }

    #[test]
    fn test_batch_conserving() {
        let batch = Instruction::Batch(vec![
            BoundaryMutation::Swap {
                cell_a: Cell::from_index(0),
                cell_b: Cell::from_index(1),
            },
            BoundaryMutation::NoOp,
        ]);
        assert!(batch.is_conserving());

        let non_conserving_batch = Instruction::Batch(vec![
            BoundaryMutation::Swap {
                cell_a: Cell::from_index(0),
                cell_b: Cell::from_index(1),
            },
            BoundaryMutation::Set {
                cell: Cell::from_index(2),
                value: Res96::new(10),
            },
        ]);
        assert!(!non_conserving_batch.is_conserving());
    }

    #[test]
    fn test_default_program() {
        let program = Program::default();
        assert!(program.is_empty());
        assert_eq!(program.name(), "empty");
    }
}
