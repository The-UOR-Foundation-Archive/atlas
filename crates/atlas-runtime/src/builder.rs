//! Program Builder for Categorical Programs
//!
//! This module provides a fluent builder API for constructing programs.
//!
//! ## Example
//!
//! ```ignore
//! use atlas_runtime::builder::ProgramBuilder;
//! use atlas_primitives::Cell;
//!
//! let program = ProgramBuilder::new("matmul_4x4")
//!     .input("a", Cell::from_index(0), 16)
//!     .input("b", Cell::from_index(16), 16)
//!     .output("c", Cell::from_index(32), 16)
//!     .matmul(
//!         Cell::from_index(0),   // A
//!         Cell::from_index(16),  // B
//!         Cell::from_index(32),  // C
//!         4, 4, 4,               // m, k, n
//!     )
//!     .build();
//! ```

use crate::atlas_core::boundary::CellRange;
use crate::program::{ElementwiseOp, FusedOp, Instruction, Program, ReductionOp};
use crate::BoundaryMutation;
use atlas_primitives::{Cell, Res96};

/// Builder for constructing programs.
///
/// This provides a fluent API for building programs step by step.
#[derive(Debug, Clone)]
pub struct ProgramBuilder {
    name: String,
    instructions: Vec<Instruction>,
    inputs: Vec<(String, CellRange)>,
    outputs: Vec<(String, CellRange)>,
    expected_budget_delta: i64,
}

impl ProgramBuilder {
    /// Create a new program builder.
    ///
    /// # Arguments
    ///
    /// * `name` - Name for the program (used for debugging)
    #[must_use]
    pub fn new(name: impl Into<String>) -> Self {
        Self {
            name: name.into(),
            instructions: Vec::new(),
            inputs: Vec::new(),
            outputs: Vec::new(),
            expected_budget_delta: 0,
        }
    }

    /// Add a set instruction.
    #[must_use]
    pub fn set(mut self, cell: Cell, value: u8) -> Self {
        self.instructions
            .push(Instruction::Mutation(BoundaryMutation::Set {
                cell,
                value: Res96::new(value as u64),
            }));
        self
    }

    /// Add an add instruction.
    #[must_use]
    pub fn add(mut self, cell: Cell, delta: i8) -> Self {
        self.instructions
            .push(Instruction::Mutation(BoundaryMutation::Add { cell, delta }));
        self
    }

    /// Add a subtract instruction.
    #[must_use]
    pub fn sub(mut self, cell: Cell, delta: i8) -> Self {
        self.instructions
            .push(Instruction::Mutation(BoundaryMutation::Sub { cell, delta }));
        self
    }

    /// Add a swap instruction.
    #[must_use]
    pub fn swap(mut self, cell_a: Cell, cell_b: Cell) -> Self {
        self.instructions
            .push(Instruction::Mutation(BoundaryMutation::Swap {
                cell_a,
                cell_b,
            }));
        self
    }

    /// Add a mirror instruction.
    #[must_use]
    pub fn mirror(mut self, cell: Cell) -> Self {
        self.instructions
            .push(Instruction::Mutation(BoundaryMutation::Mirror { cell }));
        self
    }

    /// Add a multiply instruction.
    #[must_use]
    pub fn mul(mut self, cell: Cell, scalar: u8) -> Self {
        self.instructions
            .push(Instruction::Mutation(BoundaryMutation::Mul {
                cell,
                scalar,
            }));
        self
    }

    /// Add a transfer instruction (conserving).
    #[must_use]
    pub fn transfer(mut self, source: Cell, target: Cell, amount: i8) -> Self {
        self.instructions
            .push(Instruction::Mutation(BoundaryMutation::Transfer {
                source,
                target,
                amount,
            }));
        self
    }

    /// Add a fused multiply-add instruction.
    ///
    /// Computes: target += a * b (mod 96)
    #[must_use]
    pub fn fma(mut self, a: Cell, b: Cell, target: Cell) -> Self {
        self.instructions
            .push(Instruction::Mutation(BoundaryMutation::Fma {
                a,
                b,
                target,
            }));
        self
    }

    /// Add a no-op instruction.
    #[must_use]
    pub fn noop(mut self) -> Self {
        self.instructions
            .push(Instruction::Mutation(BoundaryMutation::NoOp));
        self
    }

    /// Add a batch of mutations.
    #[must_use]
    pub fn batch(mut self, mutations: Vec<BoundaryMutation>) -> Self {
        self.instructions.push(Instruction::Batch(mutations));
        self
    }

    /// Add a conditional instruction.
    #[must_use]
    pub fn conditional(
        mut self,
        condition: Cell,
        threshold: u8,
        if_true: Instruction,
        if_false: Option<Instruction>,
    ) -> Self {
        self.instructions.push(Instruction::Conditional {
            condition,
            threshold,
            if_true: Box::new(if_true),
            if_false: if_false.map(Box::new),
        });
        self
    }

    /// Add a loop instruction.
    #[must_use]
    pub fn loop_n(mut self, count: u32, body: Vec<Instruction>) -> Self {
        self.instructions.push(Instruction::Loop { count, body });
        self
    }

    /// Add a sector batch instruction.
    #[must_use]
    pub fn sector_batch(mut self, sector: u8, mutations: Vec<BoundaryMutation>) -> Self {
        self.instructions
            .push(Instruction::SectorBatch { sector, mutations });
        self
    }

    /// Add a matrix multiplication operation.
    #[must_use]
    pub fn matmul(
        mut self,
        a_start: Cell,
        b_start: Cell,
        c_start: Cell,
        m: u32,
        k: u32,
        n: u32,
    ) -> Self {
        self.instructions.push(Instruction::Fused(FusedOp::MatMul {
            a_start,
            b_start,
            c_start,
            m,
            k,
            n,
        }));
        self
    }

    /// Add an elementwise operation.
    #[must_use]
    pub fn elementwise(mut self, input: CellRange, output: CellRange, op: ElementwiseOp) -> Self {
        self.instructions
            .push(Instruction::Fused(FusedOp::Elementwise {
                input,
                output,
                op,
            }));
        self
    }

    /// Add a reduction operation.
    #[must_use]
    pub fn reduce(mut self, input: CellRange, output: Cell, op: ReductionOp) -> Self {
        self.instructions
            .push(Instruction::Fused(FusedOp::Reduce { input, output, op }));
        self
    }

    /// Add a sub-program.
    #[must_use]
    pub fn subprogram(mut self, program: Program) -> Self {
        self.instructions
            .push(Instruction::SubProgram(Box::new(program)));
        self
    }

    /// Declare a named input range.
    #[must_use]
    pub fn input(mut self, name: impl Into<String>, start: Cell, count: usize) -> Self {
        self.inputs
            .push((name.into(), CellRange::new(start, count)));
        self
    }

    /// Declare a named output range.
    #[must_use]
    pub fn output(mut self, name: impl Into<String>, start: Cell, count: usize) -> Self {
        self.outputs
            .push((name.into(), CellRange::new(start, count)));
        self
    }

    /// Set the expected budget delta.
    ///
    /// For conservation-preserving programs, this should be 0.
    #[must_use]
    pub fn budget_delta(mut self, delta: i64) -> Self {
        self.expected_budget_delta = delta;
        self
    }

    /// Build the program.
    #[must_use]
    pub fn build(self) -> Program {
        let mut program = Program::new(self.name, self.instructions)
            .with_budget_delta(self.expected_budget_delta);

        for (name, range) in self.inputs {
            program = program.with_input(name, range);
        }

        for (name, range) in self.outputs {
            program = program.with_output(name, range);
        }

        program
    }

    /// Get the current number of instructions.
    #[must_use]
    pub fn instruction_count(&self) -> usize {
        self.instructions.len()
    }

    /// Check if the builder has any instructions.
    #[must_use]
    pub fn is_empty(&self) -> bool {
        self.instructions.is_empty()
    }
}

impl Default for ProgramBuilder {
    fn default() -> Self {
        Self::new("unnamed")
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn cell(idx: usize) -> Cell {
        Cell::from_index(idx)
    }

    #[test]
    fn test_builder_basic() {
        let program = ProgramBuilder::new("test")
            .set(cell(0), 42)
            .add(cell(1), 5i8)
            .swap(cell(2), cell(3))
            .build();

        assert_eq!(program.name(), "test");
        assert_eq!(program.instruction_count(), 3);
    }

    #[test]
    fn test_builder_with_io() {
        let program = ProgramBuilder::new("io_test")
            .input("a", cell(0), 10)
            .output("b", cell(100), 10)
            .build();

        assert!(program.inputs().contains_key("a"));
        assert!(program.outputs().contains_key("b"));
    }

    #[test]
    fn test_builder_matmul() {
        let program = ProgramBuilder::new("matmul_4x4")
            .input("a", cell(0), 16)
            .input("b", cell(16), 16)
            .output("c", cell(32), 16)
            .matmul(cell(0), cell(16), cell(32), 4, 4, 4)
            .build();

        assert_eq!(program.instruction_count(), 1);
        assert_eq!(program.inputs().len(), 2);
        assert_eq!(program.outputs().len(), 1);
    }

    #[test]
    fn test_builder_conserving() {
        let program = ProgramBuilder::new("conserving")
            .swap(cell(0), cell(1))
            .transfer(cell(2), cell(3), 10)
            .noop()
            .build();

        assert!(program.is_conserving());
    }

    #[test]
    fn test_builder_elementwise() {
        let input = CellRange::new(cell(0), 10);
        let output = CellRange::new(cell(100), 10);

        let program = ProgramBuilder::new("elementwise")
            .elementwise(input, output, ElementwiseOp::Mirror)
            .build();

        assert_eq!(program.instruction_count(), 1);
    }

    #[test]
    fn test_builder_reduce() {
        let input = CellRange::new(cell(0), 10);
        let output = cell(100);

        let program = ProgramBuilder::new("reduce")
            .reduce(input, output, ReductionOp::Sum)
            .build();

        assert_eq!(program.instruction_count(), 1);
    }

    #[test]
    fn test_builder_loop() {
        let program = ProgramBuilder::new("loop_test")
            .loop_n(
                10,
                vec![Instruction::Mutation(BoundaryMutation::Add {
                    cell: cell(0),
                    delta: 1i8,
                })],
            )
            .build();

        assert_eq!(program.instruction_count(), 1);
    }

    #[test]
    fn test_builder_default() {
        let builder = ProgramBuilder::default();
        assert!(builder.is_empty());
        assert_eq!(builder.instruction_count(), 0);
    }
}
