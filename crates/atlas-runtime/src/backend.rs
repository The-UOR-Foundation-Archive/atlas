//! AtlasBackend Trait for SIMD-Enabled Execution
//!
//! This module defines the extended backend trait for backends that provide
//! SIMD primitives. Atlas provides NO implementation - backends supply
//! hardware-specific code.
//!
//! ## Hardware Delegation
//!
//! This trait defines the INTERFACE for SIMD operations. External backends
//! implement the actual intrinsics (AVX2, AVX-512, NEON, GPU).
//!
//! ## Zero-Copy Contract
//!
//! All operations take `&mut` references and perform in-place mutation.
//! No allocation during execution.

use crate::executor::{CategoricalExecutor, ProgramResult};
use crate::program::FusedOp;
use crate::{BoundaryMutation, ExecutionError, ExecutionResult, ToroidalBoundary};

/// Extended backend trait for SIMD-enabled execution.
///
/// This trait extends `CategoricalExecutor` with SIMD operation signatures.
/// Atlas provides NO implementation - backends supply hardware-specific code.
///
/// ## Associated Constants
///
/// Backends set these constants to tune for target hardware:
/// - `CRT_LANES`: Elements per SIMD register (AVX2: 16, AVX-512: 32)
/// - `PACKED_LANES`: Packed elements per register (AVX2: 32, AVX-512: 64)
pub trait AtlasBackend: CategoricalExecutor + Clone {
    /// Number of Res96 elements per SIMD register.
    ///
    /// Common values:
    /// - AVX2: 16 (256-bit / 16-bit)
    /// - AVX-512: 32 (512-bit / 16-bit)
    /// - Scalar: 1
    const CRT_LANES: usize;

    /// Number of packed elements per SIMD register.
    ///
    /// Common values:
    /// - AVX2: 32 (256-bit / 8-bit)
    /// - AVX-512: 64 (512-bit / 8-bit)
    /// - Scalar: 1
    const PACKED_LANES: usize;

    /// Declare which fused operations this backend optimizes.
    ///
    /// If this returns `true` for an operation, `execute_fused` should
    /// provide an optimized implementation that produces identical results
    /// to the default sequential implementation.
    fn supports_fused(&self, op: &FusedOp) -> bool;

    /// Execute a fused operation (if supported).
    ///
    /// This method should only be called after checking `supports_fused`.
    /// Backends MUST produce identical results to sequential execution.
    ///
    /// # Errors
    ///
    /// Returns `UnsupportedOperation` if the fused op is not supported.
    fn execute_fused(&self, boundary: &mut ToroidalBoundary, op: &FusedOp) -> ExecutionResult<()>;

    /// Get the optimal batch size for this backend.
    ///
    /// Common values:
    /// - Scalar: 1024 (fit L1 cache)
    /// - GPU: 65536 (amortize kernel launch)
    fn optimal_batch_size(&self) -> usize {
        1024
    }

    /// Get the optimal tile size for matrix operations.
    ///
    /// This affects cache efficiency for tiled algorithms.
    fn optimal_tile_size(&self) -> usize {
        64
    }
}

/// Reference scalar backend implementation.
///
/// This provides a baseline implementation without SIMD optimizations.
/// Used for correctness testing and as a reference for other backends.
#[derive(Debug, Clone, Copy, Default)]
pub struct ScalarBackend;

impl ScalarBackend {
    /// Create a new scalar backend.
    #[must_use]
    pub const fn new() -> Self {
        Self
    }
}

impl CategoricalExecutor for ScalarBackend {
    fn name(&self) -> &'static str {
        "scalar"
    }

    fn execute_mutation(
        &self,
        boundary: &mut ToroidalBoundary,
        mutation: &BoundaryMutation,
    ) -> ExecutionResult<()> {
        // Use the existing apply method from BoundaryMutation
        mutation.apply(boundary);
        Ok(())
    }

    fn execute_program(
        &self,
        boundary: &mut ToroidalBoundary,
        program: &crate::program::Program,
    ) -> ExecutionResult<ProgramResult> {
        let initial_budget = self.total_budget(boundary);
        let mut mutations_executed = 0;

        for instruction in program.instructions() {
            mutations_executed +=
                crate::executor::execute_instruction(self, boundary, instruction)?;
        }

        let final_budget = self.total_budget(boundary);
        let conservation_verified = initial_budget == final_budget;

        Ok(ProgramResult::new(
            mutations_executed,
            final_budget,
            conservation_verified,
        ))
    }

    fn total_budget(&self, boundary: &ToroidalBoundary) -> i64 {
        boundary.total_budget()
    }
}

impl AtlasBackend for ScalarBackend {
    const CRT_LANES: usize = 1;
    const PACKED_LANES: usize = 1;

    fn supports_fused(&self, _op: &FusedOp) -> bool {
        // Scalar backend doesn't optimize fused ops
        false
    }

    fn execute_fused(
        &self,
        _boundary: &mut ToroidalBoundary,
        _op: &FusedOp,
    ) -> ExecutionResult<()> {
        // Defer to default implementation in execute_instruction
        Err(ExecutionError::UnsupportedOperation {
            operation: "fused op not supported by scalar backend",
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use atlas_primitives::{Cell, Res96};

    fn cell(idx: usize) -> Cell {
        Cell::from_index(idx)
    }

    #[test]
    fn test_scalar_backend_name() {
        let backend = ScalarBackend::new();
        assert_eq!(backend.name(), "scalar");
    }

    #[test]
    fn test_scalar_backend_set() {
        let backend = ScalarBackend::new();
        let mut boundary = ToroidalBoundary::new_zero();

        backend
            .execute_mutation(
                &mut boundary,
                &BoundaryMutation::Set {
                    cell: cell(0),
                    value: Res96::new(42),
                },
            )
            .unwrap();

        assert_eq!(boundary.get(cell(0)).value(), 42);
    }

    #[test]
    fn test_scalar_backend_add() {
        let backend = ScalarBackend::new();
        let mut boundary = ToroidalBoundary::new_zero();

        boundary.set(cell(0), Res96::new(10));
        backend
            .execute_mutation(
                &mut boundary,
                &BoundaryMutation::Add {
                    cell: cell(0),
                    delta: 5,
                },
            )
            .unwrap();

        assert_eq!(boundary.get(cell(0)).value(), 15);

        // Test wrapping
        boundary.set(cell(0), Res96::new(90));
        backend
            .execute_mutation(
                &mut boundary,
                &BoundaryMutation::Add {
                    cell: cell(0),
                    delta: 10,
                },
            )
            .unwrap();

        assert_eq!(boundary.get(cell(0)).value(), 4); // (90 + 10) % 96 = 4
    }

    #[test]
    fn test_scalar_backend_constants() {
        assert_eq!(ScalarBackend::CRT_LANES, 1);
        assert_eq!(ScalarBackend::PACKED_LANES, 1);
    }

    #[test]
    fn test_scalar_backend_supports_fused() {
        let backend = ScalarBackend::new();
        let op = FusedOp::MatMul {
            a_start: cell(0),
            b_start: cell(100),
            c_start: cell(200),
            m: 4,
            k: 4,
            n: 4,
        };
        assert!(!backend.supports_fused(&op));
    }
}
