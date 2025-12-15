//! Categorical Executor Trait
//!
//! The core trait for executing categorical programs on the toroidal boundary.
//!
//! ## Zero-Copy Contract
//!
//! All execution methods take `&mut ToroidalBoundary` references.
//! Mutations are performed in-place with no allocation.
//!
//! ## Categorical Purity
//!
//! All computation is categorical - every operation is a morphism in the
//! program category. There are no fallbacks to non-categorical techniques.

use crate::program::{Instruction, Program};
use crate::{
    BoundaryMutation, ExecutionError, ExecutionResult, Res96, ToroidalBoundary, RESONANCE_COUNT,
};
use atlas_primitives::Cell;

/// Result of program execution.
#[derive(Debug, Clone, Default)]
pub struct ProgramResult {
    /// Number of mutations executed
    pub mutations_executed: usize,
    /// Final total budget (for verification)
    pub final_budget: i64,
    /// Whether conservation was maintained
    pub conservation_verified: bool,
}

impl ProgramResult {
    /// Create a new program result.
    #[must_use]
    pub const fn new(
        mutations_executed: usize,
        final_budget: i64,
        conservation_verified: bool,
    ) -> Self {
        Self {
            mutations_executed,
            final_budget,
            conservation_verified,
        }
    }
}

/// Core trait for categorical execution.
///
/// Backends implement this trait to provide execution of categorical programs.
/// This trait defines the abstract interface - no SIMD intrinsics are allowed
/// in this trait definition.
///
/// ## Zero-Copy Contract
///
/// All execution methods take `&mut` references and perform in-place mutation.
/// Implementations MUST NOT allocate during execution.
///
/// ## Thread Safety
///
/// Implementations must be `Send + Sync` to enable concurrent use.
pub trait CategoricalExecutor: Send + Sync {
    /// Get the backend identifier.
    fn name(&self) -> &'static str;

    /// Execute a single mutation IN-PLACE.
    ///
    /// This is the fundamental operation. All other execution methods
    /// are built on top of this.
    ///
    /// # Arguments
    ///
    /// * `boundary` - Mutable reference to the boundary state
    /// * `mutation` - The mutation to apply
    ///
    /// # Errors
    ///
    /// Returns an error if the mutation is invalid (e.g., cell out of bounds).
    fn execute_mutation(
        &self,
        boundary: &mut ToroidalBoundary,
        mutation: &BoundaryMutation,
    ) -> ExecutionResult<()>;

    /// Execute a batch of mutations IN-PLACE.
    ///
    /// The default implementation executes mutations sequentially.
    /// Backends may override this to parallelize across triality sectors.
    ///
    /// # Arguments
    ///
    /// * `boundary` - Mutable reference to the boundary state
    /// * `mutations` - Slice of mutations to apply
    ///
    /// # Errors
    ///
    /// Returns an error if any mutation fails.
    fn execute_batch(
        &self,
        boundary: &mut ToroidalBoundary,
        mutations: &[BoundaryMutation],
    ) -> ExecutionResult<()> {
        for mutation in mutations {
            self.execute_mutation(boundary, mutation)?;
        }
        Ok(())
    }

    /// Execute a compiled program.
    ///
    /// Programs are pre-validated, so no allocation should occur during
    /// execution.
    ///
    /// # Arguments
    ///
    /// * `boundary` - Mutable reference to the boundary state
    /// * `program` - The program to execute
    ///
    /// # Errors
    ///
    /// Returns an error if execution fails.
    fn execute_program(
        &self,
        boundary: &mut ToroidalBoundary,
        program: &Program,
    ) -> ExecutionResult<ProgramResult>;

    /// Verify that the conservation law holds.
    ///
    /// # Arguments
    ///
    /// * `boundary` - Reference to the boundary state
    /// * `expected` - Expected total budget
    ///
    /// # Errors
    ///
    /// Returns an error if the actual budget doesn't match expected.
    fn verify_conservation(
        &self,
        boundary: &ToroidalBoundary,
        expected: i64,
    ) -> ExecutionResult<()> {
        let actual = self.total_budget(boundary);
        if actual != expected {
            Err(ExecutionError::ConservationViolation { expected, actual })
        } else {
            Ok(())
        }
    }

    /// Compute the total budget of the boundary.
    ///
    /// This sums the signed budget values of all 12,288 cells.
    fn total_budget(&self, boundary: &ToroidalBoundary) -> i64;

    /// Get the optimal batch size for this backend.
    ///
    /// This is a hint for callers to batch operations efficiently.
    fn optimal_batch_size(&self) -> usize {
        1024
    }
}

/// Execute a single instruction on the boundary.
///
/// This is a helper function for executing instructions during program execution.
pub fn execute_instruction<E: CategoricalExecutor + ?Sized>(
    executor: &E,
    boundary: &mut ToroidalBoundary,
    instruction: &Instruction,
) -> ExecutionResult<usize> {
    match instruction {
        Instruction::Mutation(mutation) => {
            executor.execute_mutation(boundary, mutation)?;
            Ok(1)
        }
        Instruction::Batch(mutations) => {
            executor.execute_batch(boundary, mutations)?;
            Ok(mutations.len())
        }
        Instruction::SectorBatch { mutations, .. } => {
            executor.execute_batch(boundary, mutations)?;
            Ok(mutations.len())
        }
        Instruction::SubProgram(program) => {
            let result = executor.execute_program(boundary, program)?;
            Ok(result.mutations_executed)
        }
        Instruction::Conditional {
            condition,
            threshold,
            if_true,
            if_false,
        } => {
            let cell_value = boundary.get(*condition).value() as u8;
            if cell_value < *threshold {
                execute_instruction(executor, boundary, if_true)
            } else if let Some(else_branch) = if_false {
                execute_instruction(executor, boundary, else_branch)
            } else {
                Ok(0)
            }
        }
        Instruction::Loop { count, body } => {
            let mut total = 0;
            for _ in 0..*count {
                for instr in body {
                    total += execute_instruction(executor, boundary, instr)?;
                }
            }
            Ok(total)
        }
        Instruction::Fused(op) => {
            // Default: decompose fused op into individual mutations
            // Backends may override with optimized implementations
            execute_fused_op_default(executor, boundary, op)?;
            Ok(1)
        }
    }
}

use crate::program::FusedOp;

/// Default implementation for fused operations.
///
/// This decomposes fused operations into individual mutations.
/// Backends may override with optimized implementations.
fn execute_fused_op_default<E: CategoricalExecutor + ?Sized>(
    executor: &E,
    boundary: &mut ToroidalBoundary,
    op: &FusedOp,
) -> ExecutionResult<()> {
    match op {
        FusedOp::MatMul {
            a_start,
            b_start,
            c_start,
            m,
            k,
            n,
        } => {
            // C[i,j] += Σ A[i,l] * B[l,j] (mod 96)
            for i in 0..*m {
                for j in 0..*n {
                    let c_idx = c_start.index() + (i * n + j) as usize;
                    let c_cell = Cell::from_index(c_idx);

                    for l in 0..*k {
                        let a_idx = a_start.index() + (i * k + l) as usize;
                        let b_idx = b_start.index() + (l * n + j) as usize;

                        let a_val = boundary.get(Cell::from_index(a_idx)).value();
                        let b_val = boundary.get(Cell::from_index(b_idx)).value();

                        // Product mod 96
                        let product = ((a_val * b_val) % RESONANCE_COUNT) as i8;

                        // Add to C[i,j]
                        executor.execute_mutation(
                            boundary,
                            &BoundaryMutation::Add {
                                cell: c_cell,
                                delta: product,
                            },
                        )?;
                    }
                }
            }
            Ok(())
        }
        FusedOp::Elementwise { input, output, op } => {
            use crate::program::ElementwiseOp;

            let count = input.count().min(output.count());
            for i in 0..count {
                let in_cell = Cell::from_index(input.start.index() + i);
                let out_cell = Cell::from_index(output.start.index() + i);
                let in_val = boundary.get(in_cell).value();

                let out_val = match op {
                    ElementwiseOp::Mirror => {
                        if in_val == 0 {
                            0
                        } else {
                            RESONANCE_COUNT - in_val
                        }
                    }
                    ElementwiseOp::Double => (in_val * 2) % RESONANCE_COUNT,
                    ElementwiseOp::Square => (in_val * in_val) % RESONANCE_COUNT,
                    ElementwiseOp::Identity => in_val,
                };

                executor.execute_mutation(
                    boundary,
                    &BoundaryMutation::Set {
                        cell: out_cell,
                        value: Res96::new(out_val),
                    },
                )?;
            }
            Ok(())
        }
        FusedOp::Reduce { input, output, op } => {
            use crate::program::ReductionOp;

            let mut acc: u64 = match op {
                ReductionOp::Sum => 0,
                ReductionOp::Product => 1,
                ReductionOp::Min => RESONANCE_COUNT,
                ReductionOp::Max => 0,
            };

            for i in 0..input.count() {
                let cell = Cell::from_index(input.start.index() + i);
                let val = boundary.get(cell).value();

                acc = match op {
                    ReductionOp::Sum => (acc + val) % RESONANCE_COUNT,
                    ReductionOp::Product => (acc * val) % RESONANCE_COUNT,
                    ReductionOp::Min => acc.min(val),
                    ReductionOp::Max => acc.max(val),
                };
            }

            executor.execute_mutation(
                boundary,
                &BoundaryMutation::Set {
                    cell: *output,
                    value: Res96::new(acc),
                },
            )?;
            Ok(())
        }
        FusedOp::Custom { .. } => Err(ExecutionError::UnsupportedOperation {
            operation: "custom fused op",
        }),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_program_result() {
        let result = ProgramResult::new(42, 1000, true);
        assert_eq!(result.mutations_executed, 42);
        assert_eq!(result.final_budget, 1000);
        assert!(result.conservation_verified);
    }
}
