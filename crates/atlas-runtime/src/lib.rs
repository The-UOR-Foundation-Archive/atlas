//! Zero-copy execution engine for the Computational Cosmos
//!
//! This crate provides the runtime executor that applies compiled
//! boundary mutations to the toroidal boundary state.
//!
//! # Key Features
//! - All operations are in-place mutations (zero allocation)
//! - Conservation law is verified after each operation
//! - Input/output encoding converts external data to resonance patterns
//! - Parallel execution using sector-based partitioning (with `parallel` feature)
//! - Virtual boundary paging for large tensor operations
//!
//! # Architecture (Phase 8 Hierarchical Model)
//!
//! ```text
//! hierarchy/         - First-principles definitions (constants, algebra, spatial)
//! compute/           - Implementation layer (CRT decomposition, SIMD kernels)
//! ```
//!
//! Import from hierarchy for constants and types.
//! Import from compute for optimized operations.
//!
//! # Tracing
//!
//! This crate emits structured tracing events when the `tracing` feature is enabled (on by default).
//! To capture tracing output, initialize a subscriber in your application:
//!
//! ```ignore
//! use tracing_subscriber::{fmt, EnvFilter};
//!
//! tracing_subscriber::fmt()
//!     .with_env_filter(EnvFilter::from_default_env())
//!     .init();
//! ```
//!
//! Control verbosity with the `RUST_LOG` environment variable:
//! ```bash
//! RUST_LOG=atlas_runtime=debug cargo run
//! ```
//!
//! See the [docs/TRACING.md](../../../docs/TRACING.md) guide for more details.

// Compatibility shim for atlas_core
pub mod atlas_core;

// Phase 8: Hierarchical first-principles modules
pub mod compute;
pub mod hierarchy;

// Fusion module for O(1) activation composition
pub mod fusion;

// CRT-native modules (Phase 12-15)
// Note: CRT I/O functions (to_crt, from_crt) have been removed.
// Use `ResCRT::from_val()` and `ResCRT::to_val()` methods directly from hologram-backend.

// Existing modules
pub mod conserved_mutations;
pub mod frame;
pub mod page_store;

// Note: paging_executor depends on Executor and ComputeBackend which have been moved
// pub mod paging_executor;
// Note: parallel module implements methods on Executor which has been moved
// pub mod parallel;
pub mod sector;
pub mod virtual_boundary;

// Import Lean4-backed primitives
pub use atlas_primitives::{Byte, Cell, Page, Res96, BOUNDARY_SIZE, BYTES, PAGES, RESONANCE};

// Type alias for backward compatibility
pub type CellCoord = Cell;
/// Resonance count constant for backward compatibility
pub const RESONANCE_COUNT: u64 = RESONANCE;
/// Cell range type
pub use atlas_core::boundary::CellRange;
/// Compensator start index
pub const COMPENSATOR_START: usize = 12000;
/// Number of compensators
pub const COMPENSATOR_COUNT: u32 = 288;

/// Toroidal Boundary - Lean4-backed global state with local buffer
///
/// This type wraps the Lean4 global boundary state with a local buffer for bulk operations.
/// The buffer is synchronized with Lean4 state on demand.
#[derive(Debug, Clone)]
pub struct ToroidalBoundary {
    /// Local buffer for bulk operations
    buffer: Vec<Res96>,
}

impl ToroidalBoundary {
    /// Create a new boundary initialized with Atlas orbit pattern
    pub fn new_atlas() -> Self {
        // Initialize all cells to orbit 0
        use atlas_primitives::compute_orbit;
        let orbit = compute_orbit();
        let value = Res96::new(orbit.index() as u64);

        // Initialize both buffer and Lean4 state
        // Sync to Lean4 would happen here, but causes segfault without proper initialization
        // For now, just use buffer-only mode
        Self {
            buffer: vec![value; BOUNDARY_SIZE],
        }
    }

    /// Create a new boundary initialized to zeros
    pub fn new_zero() -> Self {
        // Initialize both buffer and Lean4 state
        // Sync to Lean4 would happen here, but causes segfault without proper initialization
        // For now, just use buffer-only mode
        Self {
            buffer: vec![Res96::new(0); BOUNDARY_SIZE],
        }
    }

    /// Create a new boundary for testing (buffer-only, no Lean4 IO)
    ///
    /// This constructor is for tests that don't need Lean4 IO boundary state.
    /// It initializes only the local buffer without calling Lean4 FFI functions.
    #[cfg(test)]
    pub fn new_test() -> Self {
        Self {
            buffer: vec![Res96::new(0); BOUNDARY_SIZE],
        }
    }

    /// Get resonance value at cell
    #[inline]
    pub fn get(&self, cell: Cell) -> Res96 {
        self.buffer[cell.index()]
    }

    /// Set resonance value at cell
    #[inline]
    pub fn set(&mut self, cell: Cell, value: Res96) {
        self.buffer[cell.index()] = value;
    }

    /// Reset compensators to budget 0
    ///
    /// Note: Compensators are managed within the Lean4 global boundary state.
    /// This function is intentionally a no-op since the Lean4 implementation
    /// doesn't expose separate compensator management through the FFI interface.
    pub fn reset_compensators(&mut self) {
        // Intentionally empty - compensators are managed in Lean4
    }

    /// Calculate total budget across all boundary cells
    ///
    /// Sums the signed budget values of all cells in the boundary.
    /// Budget values are in range [-47, 47] mapped from Res96 [0, 95].
    pub fn total_budget(&self) -> i64 {
        let mut total = 0i64;
        for idx in 0..BOUNDARY_SIZE {
            let cell = Cell::from_index(idx);
            let value = self.get(cell);
            // Convert Res96 to signed budget:
            // [0, 47] → [0, 47]
            // [48, 95] → [-48, -1]
            let budget = if value.value() < 48 {
                value.value() as i64
            } else {
                (value.value() as i64) - 96
            };
            total += budget;
        }
        total
    }

    /// Get read-only slice view of the boundary buffer
    #[inline]
    pub fn as_slice(&self) -> &[Res96] {
        &self.buffer
    }

    /// Get mutable slice view of the boundary buffer
    #[inline]
    pub fn as_mut_slice(&mut self) -> &mut [Res96] {
        &mut self.buffer
    }

    /// Sync buffer to Lean4 boundary state
    pub fn sync_to_lean(&self) {
        for idx in 0..BOUNDARY_SIZE {
            let cell = Cell::from_index(idx);
            atlas_primitives::boundary::set_cell(cell, self.buffer[idx]);
        }
    }

    /// Sync Lean4 boundary state to buffer
    pub fn sync_from_lean(&mut self) {
        for idx in 0..BOUNDARY_SIZE {
            let cell = Cell::from_index(idx);
            self.buffer[idx] = atlas_primitives::boundary::get_cell(cell);
        }
    }
}

// ===========================================
// Public API - Types Only (Backend moved to hologram-backend)
// ===========================================

// Backend trait and implementations have been moved to hologram-backend.
// Use `hologram_backend::ComputeBackend` for execution backends.

// ===========================================
// Core Exports (Non-backend)
// ===========================================

pub use conserved_mutations::*;
pub use frame::{Frame, FrameSequence, TileConfig};

// Re-export CRT types for external use
pub use atlas_core::crt::ResCRT;
pub use atlas_core::crt_packed::ResCRTPacked;
#[cfg(feature = "mmap")]
pub use page_store::MmapPageStore;
pub use page_store::{MemoryPageStore, PageError, PageResult, PageStore, PAGE_SIZE_BYTES};

// Note: PagingExecutor has been temporarily disabled (depends on moved backend)
// pub use paging_executor::PagingExecutor;
pub use sector::{SectorAccess, SectorPartition, SectorPattern};
pub use virtual_boundary::VirtualBoundary;

// Fusion operations for O(1) activation composition
pub use fusion::{
    apply_class_map, class_representative, compose_class_maps, extract_class_from_f32,
    identity_map, CLASS_REPRESENTATIVES, GELU_MAP, RELU_MAP, RESONANCE_CLASSES, SIGMOID_MAP,
    TANH_MAP,
};

// ============================================================================
// CRT Batch Operations
// ============================================================================

/// Fused multiply-add for CRT batch: `target\[i\] += a\[i\] * k (mod 96)`
///
/// This is a scalar implementation for computing FMA operations on CRT values.
/// For optimized SIMD implementations, use the hologram-backend crate.
///
/// # Arguments
/// * `target` - Mutable slice to accumulate results
/// * `a` - Input values to multiply by scalar k
/// * `k` - Scalar CRT value to multiply with each element of a
#[inline]
pub fn fma_scalar_crt_batch(target: &mut [ResCRT], a: &[ResCRT], k: ResCRT) {
    debug_assert_eq!(target.len(), a.len(), "target and a must have same length");

    for (t, &a_val) in target.iter_mut().zip(a.iter()) {
        let product = a_val.mul(k);
        *t = t.add(product);
    }
}

/// A mutation to the boundary state
///
/// All mutations are applied in-place without allocation.
#[derive(Clone, Copy, Debug)]
pub enum BoundaryMutation {
    /// Set cell to specific resonance
    Set { cell: CellCoord, value: Res96 },
    /// Add delta to cell's resonance (mod 96)
    Add { cell: CellCoord, delta: i8 },
    /// Subtract delta from cell's resonance (mod 96)
    Sub { cell: CellCoord, delta: i8 },
    /// Apply mirror involution to cell (r ↦ 96-r)
    Mirror { cell: CellCoord },
    /// Copy resonance from one cell to another
    Copy { from: CellCoord, to: CellCoord },
    /// Add source cell's resonance to target (target += source mod 96)
    AddFrom {
        source: CellCoord,
        target: CellCoord,
    },
    /// Multiply source cell's resonance to target (target *= source mod 96)
    MulFrom {
        source: CellCoord,
        target: CellCoord,
    },
    /// Fused multiply-add: target += a * b (mod 96)
    Fma {
        a: CellCoord,
        b: CellCoord,
        target: CellCoord,
    },
    /// Subtract source cell's resonance from target (target -= source mod 96)
    SubFrom {
        source: CellCoord,
        target: CellCoord,
    },
    /// XOR-like coupling: if crush(source) != crush(target), mirror target
    Xor {
        source: CellCoord,
        target: CellCoord,
    },
    /// Carry propagation: target += source, if overflow propagate to carry_to
    CarryFrom {
        source: CellCoord,
        target: CellCoord,
        carry_to: Option<CellCoord>,
    },
}

impl BoundaryMutation {
    /// Apply mutation in-place to boundary
    #[inline]
    pub fn apply(&self, boundary: &mut ToroidalBoundary) {
        match *self {
            BoundaryMutation::Set { cell, value } => {
                boundary.set(cell, value);
            }
            BoundaryMutation::Add { cell, delta } => {
                let current = boundary.get(cell);
                let new_val = ((current.value() as i32 + delta as i32).rem_euclid(96)) as u64;
                boundary.set(cell, Res96::new(new_val));
            }
            BoundaryMutation::Sub { cell, delta } => {
                let current = boundary.get(cell);
                let new_val = ((current.value() as i32 - delta as i32).rem_euclid(96)) as u64;
                boundary.set(cell, Res96::new(new_val));
            }
            BoundaryMutation::Mirror { cell } => {
                let current = boundary.get(cell);
                boundary.set(cell, current.mirror());
            }
            BoundaryMutation::Copy { from, to } => {
                let value = boundary.get(from);
                boundary.set(to, value);
            }
            BoundaryMutation::AddFrom { source, target } => {
                let src_val = boundary.get(source).value();
                let tgt_val = boundary.get(target).value();
                let new_val = (src_val + tgt_val) % RESONANCE_COUNT;
                boundary.set(target, Res96::new(new_val));
            }
            BoundaryMutation::MulFrom { source, target } => {
                let src_val = boundary.get(source).value();
                let tgt_val = boundary.get(target).value();
                let new_val = (src_val * tgt_val) % RESONANCE_COUNT;
                boundary.set(target, Res96::new(new_val));
            }
            BoundaryMutation::Fma { a, b, target } => {
                let a_val = boundary.get(a).value();
                let b_val = boundary.get(b).value();
                let tgt_val = boundary.get(target).value();
                let new_val = (tgt_val + a_val * b_val) % RESONANCE_COUNT;
                boundary.set(target, Res96::new(new_val));
            }
            BoundaryMutation::SubFrom { source, target } => {
                let src_val = boundary.get(source).value();
                let tgt_val = boundary.get(target).value();
                let new_val = ((tgt_val as i32 - src_val as i32).rem_euclid(96)) as u64;
                boundary.set(target, Res96::new(new_val));
            }
            BoundaryMutation::Xor { source, target } => {
                let src = boundary.get(source);
                let tgt = boundary.get(target);
                // XOR: if crush values differ, mirror target
                if src.crush() != tgt.crush() {
                    boundary.set(target, tgt.mirror());
                }
            }
            BoundaryMutation::CarryFrom {
                source,
                target,
                carry_to,
            } => {
                let src_val = boundary.get(source).value();
                let tgt_val = boundary.get(target).value();
                let sum = src_val + tgt_val;
                let new_val = sum % RESONANCE_COUNT;
                boundary.set(target, Res96::new(new_val));
                // Propagate carry if overflow occurred
                if let Some(carry_cell) = carry_to {
                    if sum >= RESONANCE_COUNT {
                        let carry_val = boundary.get(carry_cell).value();
                        boundary.set(carry_cell, Res96::new((carry_val + 1) % RESONANCE_COUNT));
                    }
                }
            }
        }
    }
}

/// Apply a batch of mutations efficiently
#[inline]
pub fn apply_batch(boundary: &mut ToroidalBoundary, mutations: &[BoundaryMutation]) {
    for mutation in mutations {
        mutation.apply(boundary);
    }
}

/// Compiled operation ready for execution
pub struct CompiledOp {
    /// Name of the operation
    pub name: String,
    /// Sequence of mutations to apply
    pub mutations: Vec<BoundaryMutation>,
    /// Input cell ranges (name → range)
    pub inputs: Vec<(String, CellRange)>,
    /// Output cell ranges (name → range)
    pub outputs: Vec<(String, CellRange)>,
}

// Note: Executor has been removed from atlas-runtime.
// The Executor depends on ComputeBackend trait which has been moved to hologram-backend.
// For execution with backends, integrate atlas-runtime with hologram-backend in your application.

/// Execution errors
#[derive(Clone, Debug)]
pub enum ExecutionError {
    /// Conservation law violated
    ConservationViolation { initial: i64, final_budget: i64 },
    /// Cell range out of bounds
    OutOfBounds { index: u32 },
    /// Compensation overflow - budget delta too large for compensator region
    CompensationOverflow { remaining: i64 },
}

impl ExecutionError {
    /// Log this error with appropriate tracing level
    #[cfg(feature = "tracing")]
    pub fn log(&self) {
        match self {
            ExecutionError::ConservationViolation {
                initial,
                final_budget,
            } => {
                tracing::error!(
                    initial_budget = %initial,
                    final_budget = %final_budget,
                    delta = %(final_budget - initial),
                    "Conservation law violated"
                );
            }
            ExecutionError::OutOfBounds { index } => {
                tracing::error!(cell_index = %index, "Cell index out of bounds");
            }
            ExecutionError::CompensationOverflow { remaining } => {
                tracing::error!(
                    remaining_delta = %remaining,
                    "Compensation overflow - budget delta too large"
                );
            }
        }
    }
}

// ============================================================================
// Encoding/Decoding: Convert external data to/from resonance patterns
// ============================================================================

/// Encode a u8 value as 8 resonance cells (1 bit per cell)
/// Each cell is set to 0 (bit=0) or 1 (bit=1)
pub fn encode_u8(value: u8, boundary: &mut ToroidalBoundary, start: usize) {
    for bit in 0..8usize {
        let cell = CellCoord::from_index(start + bit);
        let bit_val = (value >> bit) & 1;
        boundary.set(cell, Res96::new(bit_val as u64));
    }
}

/// Decode 8 resonance cells back to a u8 value
/// Uses crush to extract bits (crush(r) = r < 48, maps to bool)
pub fn decode_u8(boundary: &ToroidalBoundary, start: usize) -> u8 {
    let mut value: u8 = 0;
    for bit in 0..8usize {
        let cell = CellCoord::from_index(start + bit);
        let res = boundary.get(cell);
        // Use crush: values 0-47 = true (bit 0), 48-95 = false
        // But for encoding, we use 0 = bit 0, 1 = bit 1
        if res.value() % 2 == 1 {
            value |= 1 << bit;
        }
    }
    value
}

/// Encode a u32 value as 32 resonance cells
pub fn encode_u32(value: u32, boundary: &mut ToroidalBoundary, start: usize) {
    for bit in 0..32usize {
        let cell = CellCoord::from_index(start + bit);
        let bit_val = (value >> bit) & 1;
        boundary.set(cell, Res96::new(bit_val as u64));
    }
}

/// Decode 32 resonance cells back to a u32 value
pub fn decode_u32(boundary: &ToroidalBoundary, start: usize) -> u32 {
    let mut value: u32 = 0;
    for bit in 0..32usize {
        let cell = CellCoord::from_index(start + bit);
        let res = boundary.get(cell);
        if res.value() % 2 == 1 {
            value |= 1 << bit;
        }
    }
    value
}

/// Encode an i32 value as 32 resonance cells (two's complement)
pub fn encode_i32(value: i32, boundary: &mut ToroidalBoundary, start: usize) {
    encode_u32(value as u32, boundary, start);
}

/// Decode 32 resonance cells back to an i32 value
pub fn decode_i32(boundary: &ToroidalBoundary, start: usize) -> i32 {
    decode_u32(boundary, start) as i32
}

// ============================================================================
// Tests
// ============================================================================

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_mutation_set() {
        let mut boundary = ToroidalBoundary::new_test();
        let cell = CellCoord::from_index(100);

        BoundaryMutation::Set {
            cell,
            value: Res96::new(42),
        }
        .apply(&mut boundary);
        assert_eq!(boundary.get(cell).value(), 42);
    }

    #[test]
    fn test_mutation_add() {
        let mut boundary = ToroidalBoundary::new_test();
        let cell = CellCoord::from_index(100);
        boundary.set(cell, Res96::new(40));

        BoundaryMutation::Add { cell, delta: 10 }.apply(&mut boundary);
        assert_eq!(boundary.get(cell).value(), 50);

        // Test wrap-around
        BoundaryMutation::Add { cell, delta: 50 }.apply(&mut boundary);
        assert_eq!(boundary.get(cell).value(), 4); // (50 + 50) % 96 = 4
    }

    #[test]
    fn test_mutation_mirror() {
        let mut boundary = ToroidalBoundary::new_test();
        let cell = CellCoord::from_index(100);
        boundary.set(cell, Res96::new(10));

        BoundaryMutation::Mirror { cell }.apply(&mut boundary);
        assert_eq!(boundary.get(cell).value(), 86); // 96 - 10 = 86

        // Mirror is involution
        BoundaryMutation::Mirror { cell }.apply(&mut boundary);
        assert_eq!(boundary.get(cell).value(), 10);
    }

    #[test]
    fn test_mutation_fma() {
        let mut boundary = ToroidalBoundary::new_test();
        let a = CellCoord::from_index(0);
        let b = CellCoord::from_index(1);
        let target = CellCoord::from_index(2);

        boundary.set(a, Res96::new(5));
        boundary.set(b, Res96::new(7));
        boundary.set(target, Res96::new(10));

        // target = 10 + 5 * 7 = 10 + 35 = 45
        BoundaryMutation::Fma { a, b, target }.apply(&mut boundary);
        assert_eq!(boundary.get(target).value(), 45);
    }

    #[test]
    fn test_encode_decode_u8() {
        let mut boundary = ToroidalBoundary::new_test();

        encode_u8(0x5A, &mut boundary, 0);
        assert_eq!(decode_u8(&boundary, 0), 0x5A);

        encode_u8(0xFF, &mut boundary, 8);
        assert_eq!(decode_u8(&boundary, 8), 0xFF);

        encode_u8(0x00, &mut boundary, 16);
        assert_eq!(decode_u8(&boundary, 16), 0x00);
    }

    #[test]
    fn test_encode_decode_u32() {
        let mut boundary = ToroidalBoundary::new_test();

        encode_u32(0xDEADBEEF, &mut boundary, 0);
        assert_eq!(decode_u32(&boundary, 0), 0xDEADBEEF);

        encode_u32(0x12345678, &mut boundary, 32);
        assert_eq!(decode_u32(&boundary, 32), 0x12345678);
    }

    #[test]
    fn test_encode_decode_i32() {
        let mut boundary = ToroidalBoundary::new_test();

        encode_i32(-1, &mut boundary, 0);
        assert_eq!(decode_i32(&boundary, 0), -1);

        encode_i32(-12345, &mut boundary, 32);
        assert_eq!(decode_i32(&boundary, 32), -12345);

        encode_i32(12345, &mut boundary, 64);
        assert_eq!(decode_i32(&boundary, 64), 12345);
    }

    #[test]
    #[ignore = "Executor moved to hologram-backend integration layer"]
    fn test_executor_conservation() {
        // This test has been disabled because Executor depends on ComputeBackend
        // which has been moved to hologram-backend.
        // For executor tests, see hologram-backend integration tests.
    }

    #[test]
    fn test_mutation_sub_from() {
        let mut boundary = ToroidalBoundary::new_test();
        let source = CellCoord::from_index(0);
        let target = CellCoord::from_index(1);

        boundary.set(source, Res96::new(10));
        boundary.set(target, Res96::new(30));

        // target = 30 - 10 = 20
        BoundaryMutation::SubFrom { source, target }.apply(&mut boundary);
        assert_eq!(boundary.get(target).value(), 20);

        // Test wrap-around: target = 20 - 30 = -10 mod 96 = 86
        boundary.set(source, Res96::new(30));
        BoundaryMutation::SubFrom { source, target }.apply(&mut boundary);
        assert_eq!(boundary.get(target).value(), 86);
    }

    #[test]
    fn test_mutation_xor() {
        let mut boundary = ToroidalBoundary::new_test();
        let source = CellCoord::from_index(0);
        let target = CellCoord::from_index(1);

        // crush(10) = true (10 < 48), crush(60) = false (60 >= 48)
        // Since crush values differ, target should be mirrored
        boundary.set(source, Res96::new(10));
        boundary.set(target, Res96::new(60));

        BoundaryMutation::Xor { source, target }.apply(&mut boundary);
        assert_eq!(boundary.get(target).value(), 36); // mirror(60) = 96 - 60 = 36

        // Now crush(10) = true, crush(36) = true (36 < 48)
        // Since crush values are the same, target should NOT be mirrored
        BoundaryMutation::Xor { source, target }.apply(&mut boundary);
        assert_eq!(boundary.get(target).value(), 36); // unchanged
    }

    #[test]
    fn test_mutation_carry_from() {
        let mut boundary = ToroidalBoundary::new_test();
        let source = CellCoord::from_index(0);
        let target = CellCoord::from_index(1);
        let carry = CellCoord::from_index(2);

        // No overflow: 30 + 40 = 70 < 96
        boundary.set(source, Res96::new(40));
        boundary.set(target, Res96::new(30));
        boundary.set(carry, Res96::new(0));

        BoundaryMutation::CarryFrom {
            source,
            target,
            carry_to: Some(carry),
        }
        .apply(&mut boundary);
        assert_eq!(boundary.get(target).value(), 70);
        assert_eq!(boundary.get(carry).value(), 0); // no carry

        // With overflow: 70 + 50 = 120 >= 96, so target = 24, carry += 1
        boundary.set(source, Res96::new(50));
        BoundaryMutation::CarryFrom {
            source,
            target,
            carry_to: Some(carry),
        }
        .apply(&mut boundary);
        assert_eq!(boundary.get(target).value(), 24); // 120 % 96 = 24
        assert_eq!(boundary.get(carry).value(), 1); // carry incremented

        // Without carry_to: 24 + 80 = 104 >= 96, target = 8, no carry propagation
        boundary.set(source, Res96::new(80));
        BoundaryMutation::CarryFrom {
            source,
            target,
            carry_to: None,
        }
        .apply(&mut boundary);
        assert_eq!(boundary.get(target).value(), 8); // 104 % 96 = 8
    }

    #[test]
    #[cfg(feature = "tracing")]
    fn test_error_logging() {
        // Test that error logging methods work correctly
        // This verifies the tracing instrumentation on error types

        // Test ExecutionError logging
        let err = ExecutionError::ConservationViolation {
            initial: 100,
            final_budget: 95,
        };
        err.log(); // Should not panic

        let err2 = ExecutionError::OutOfBounds { index: 12288 };
        err2.log(); // Should not panic

        let err3 = ExecutionError::CompensationOverflow { remaining: 1000 };
        err3.log(); // Should not panic

        // Note: This test works with or without an active subscriber
        // The log() methods use tracing macros that are no-ops without a subscriber
    }
}
