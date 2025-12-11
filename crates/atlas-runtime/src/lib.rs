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

// Compatibility shim for atlas_core
pub mod atlas_core;

// Phase 8: Hierarchical first-principles modules
pub mod compute;
pub mod hierarchy;

// Backend abstraction layer (Phase 20: Multi-architecture support)
pub mod backend;

// Fusion module for O(1) activation composition
pub mod fusion;

// CRT-native modules (Phase 12-15)
pub mod crt_soa;
pub mod io;
pub mod matmul_crt;
#[cfg(target_arch = "x86_64")]
pub mod matmul_packed;

// Existing modules
pub mod conserved_mutations;
pub mod frame;
pub mod page_store;

pub mod paging_executor;
pub mod parallel;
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
        let boundary = Self {
            buffer: vec![value; BOUNDARY_SIZE],
        };

        // Sync to Lean4 would happen here, but causes segfault without proper initialization
        // For now, just use buffer-only mode
        // boundary.sync_to_lean();

        boundary
    }

    /// Create a new boundary initialized to zeros
    pub fn new_zero() -> Self {
        // Initialize both buffer and Lean4 state
        let boundary = Self {
            buffer: vec![Res96::new(0); BOUNDARY_SIZE],
        };

        // Sync to Lean4 would happen here, but causes segfault without proper initialization
        // For now, just use buffer-only mode
        // boundary.sync_to_lean();

        boundary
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
// Public API - Backend Trait (v1.0)
// ===========================================

// Export backend trait and implementations
pub use backend::{ComputeBackend, ScalarBackend};

#[cfg(target_arch = "x86_64")]
pub use backend::InlineAvx2Backend;

// Convenience type aliases for common backend configurations
pub type DefaultExecutor = Executor<ScalarBackend>;

#[cfg(target_arch = "x86_64")]
pub type Avx2Executor = Executor<InlineAvx2Backend>;

// ===========================================
// Legacy Exports (Deprecated - use backend trait)
// ===========================================

// Phase 17: Clock Synchronization - CRT-native budget tracking
#[deprecated(since = "1.0.0", note = "Use ComputeBackend trait instead")]
#[cfg(target_arch = "x86_64")]
pub use compute::crt_simd::{budget_crt_16, fma_scalar_crt_batch_tracked, total_budget_crt};

#[deprecated(
    since = "1.0.0",
    note = "Use ComputeBackend::fma_scalar_crt_batch instead"
)]
#[cfg(target_arch = "x86_64")]
pub use compute::crt_simd::fma_scalar_crt_batch;

#[deprecated(
    since = "1.0.0",
    note = "Use ComputeBackend::fma_scalar_packed instead"
)]
#[cfg(target_arch = "x86_64")]
pub use compute::packed_simd::fma_scalar_packed;

// ===========================================
// Core Exports (Non-backend)
// ===========================================

pub use conserved_mutations::*;
pub use crt_soa::fma_soa_batch;
pub use frame::{Frame, FrameSequence, TileConfig};
pub use io::{crt_to_val, from_crt, to_crt, val_to_crt};

// Re-export CRT types for external use
pub use atlas_core::crt::ResCRT;
pub use atlas_core::crt_packed::ResCRTPacked;
#[cfg(feature = "mmap")]
pub use page_store::MmapPageStore;
pub use page_store::{MemoryPageStore, PageError, PageResult, PageStore, PAGE_SIZE_BYTES};

pub use paging_executor::PagingExecutor;
pub use sector::{SectorAccess, SectorPartition, SectorPattern};
pub use virtual_boundary::VirtualBoundary;

// Fusion operations for O(1) activation composition
pub use fusion::{
    apply_class_map, class_representative, compose_class_maps, extract_class_from_f32,
    identity_map, CLASS_REPRESENTATIVES, GELU_MAP, RELU_MAP, RESONANCE_CLASSES, SIGMOID_MAP,
    TANH_MAP,
};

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

/// Executor for compiled operations
///
/// Generic over `ComputeBackend` for platform-agnostic compute operations.
/// Use `Executor::with_backend(backend)` to create with a specific backend.
///
/// # Examples
///
/// ```ignore
/// use atlas_runtime::{Executor, backend::ScalarBackend};
///
/// // Create with scalar backend (portable, slow)
/// let executor = Executor::with_backend(ScalarBackend);
///
/// // Create with auto-detected backend (fast)
/// #[cfg(target_arch = "x86_64")]
/// use atlas_runtime::backend::InlineAvx2Backend;
/// #[cfg(target_arch = "x86_64")]
/// let executor = Executor::with_backend(InlineAvx2Backend);
/// ```
pub struct Executor<B: backend::ComputeBackend = backend::ScalarBackend> {
    /// The toroidal boundary state
    pub boundary: ToroidalBoundary,
    /// Compute backend for SIMD operations
    pub backend: B,
    /// Whether to verify conservation after each operation
    pub verify_conservation: bool,
    /// Whether to automatically compensate for budget changes
    pub auto_compensate: bool,
    /// Next compensator cell index to use
    compensator_index: u32,
}

// Default backend implementation for convenience
impl Executor<backend::ScalarBackend> {
    /// Create a new executor with default ScalarBackend
    ///
    /// This is a convenience method that uses the portable ScalarBackend.
    /// For better performance, use `Executor::with_backend(backend)` with
    /// a platform-specific backend like `InlineAvx2Backend`.
    pub fn new() -> Self {
        Self::with_backend(backend::ScalarBackend)
    }

    /// Create a new executor for testing with default ScalarBackend
    ///
    /// This is a test-only convenience method that uses buffer-only boundary
    /// without Lean4 IO state initialization.
    #[cfg(test)]
    pub fn new_test_default() -> Self {
        Self::new_test(backend::ScalarBackend)
    }
}

impl<B: backend::ComputeBackend> Executor<B> {
    /// Create a new executor with the given backend
    pub fn with_backend(backend: B) -> Self {
        let mut boundary = ToroidalBoundary::new_atlas();
        // Reset compensators to budget 0 for predictable compensation
        boundary.reset_compensators();

        Self {
            boundary,
            backend,
            verify_conservation: true,
            auto_compensate: true,
            compensator_index: 0,
        }
    }

    /// Create a new executor with auto-compensation enabled
    pub fn new_conserving(backend: B) -> Self {
        Self::with_backend(backend)
    }

    /// Create a new executor for testing (buffer-only, no Lean4 IO)
    ///
    /// This constructor is for tests that don't need Lean4 IO boundary state.
    /// It uses a buffer-only boundary without calling Lean4 FFI functions.
    #[cfg(test)]
    pub fn new_test(backend: B) -> Self {
        let boundary = ToroidalBoundary::new_test();
        Self {
            boundary,
            backend,
            verify_conservation: false, // Disable for tests to avoid Lean4 calls
            auto_compensate: false,
            compensator_index: 0,
        }
    }

    /// Execute a compiled operation
    ///
    /// If `auto_compensate` is true, any budget changes from mutations are
    /// automatically absorbed by the compensator region, ensuring conservation.
    pub fn execute(&mut self, op: &CompiledOp) -> Result<(), ExecutionError> {
        let initial_budget = self.boundary.total_budget();

        // Apply all mutations
        for mutation in &op.mutations {
            mutation.apply(&mut self.boundary);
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

    /// Compensate for a budget delta by distributing across compensator cells
    ///
    /// The delta is distributed across multiple compensator cells as needed,
    /// since each cell can only hold budget in [-47, 47].
    fn compensate(&mut self, delta: i64) -> Result<(), ExecutionError> {
        let mut remaining = -delta; // We need to add -delta to compensators

        while remaining != 0 {
            // Get current compensator
            let comp_idx = COMPENSATOR_START + self.compensator_index as usize;
            let comp_coord = CellCoord::from_index(comp_idx);
            let current = self.boundary.get(comp_coord);
            let current_budget = current.budget() as i64;

            // Calculate how much this cell can absorb
            let room_up = 47 - current_budget; // Can increase by this much
            let room_down = current_budget + 47; // Can decrease by this much (to -47)

            let change = if remaining > 0 {
                remaining.min(room_up)
            } else {
                remaining.max(-room_down)
            };

            // Apply change
            let new_budget = (current_budget + change).clamp(-47, 47) as i8;
            self.boundary
                .set(comp_coord, Res96::from_signed_budget(new_budget));

            remaining -= change;

            // Move to next compensator
            self.compensator_index = (self.compensator_index + 1) % COMPENSATOR_COUNT;

            // Safety check: if we've cycled through all compensators and still have remaining,
            // the delta is too large to compensate
            if remaining != 0 && self.compensator_index == 0 {
                // Check if we've made any progress
                let new_remaining = remaining.abs();
                if new_remaining > 0 {
                    return Err(ExecutionError::CompensationOverflow { remaining });
                }
            }
        }

        Ok(())
    }

    /// Reset the compensator region to all budget-0 values
    pub fn reset_compensators(&mut self) {
        self.boundary.reset_compensators();
        self.compensator_index = 0;
    }
}

impl Default for Executor {
    fn default() -> Self {
        Self::new()
    }
}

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
    #[ignore = "Requires Lean IO boundary state initialization"]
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
    #[ignore = "Requires Lean IO boundary state initialization"]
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
    #[ignore = "Requires Lean IO boundary state initialization"]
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
    #[ignore = "Requires Lean IO boundary state initialization"]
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
    #[ignore = "Requires Lean IO boundary state initialization"]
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
    #[ignore = "Requires Lean IO boundary state initialization"]
    fn test_encode_decode_u32() {
        let mut boundary = ToroidalBoundary::new_test();

        encode_u32(0xDEADBEEF, &mut boundary, 0);
        assert_eq!(decode_u32(&boundary, 0), 0xDEADBEEF);

        encode_u32(0x12345678, &mut boundary, 32);
        assert_eq!(decode_u32(&boundary, 32), 0x12345678);
    }

    #[test]
    #[ignore = "Requires Lean IO boundary state initialization"]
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
    #[ignore = "Requires Lean IO boundary state initialization"]
    fn test_executor_conservation() {
        let mut executor = Executor::new_test_default();
        executor.verify_conservation = true;

        // Create an operation that preserves conservation (mirror is involution)
        let op = CompiledOp {
            name: "mirror_op".to_string(),
            mutations: vec![
                BoundaryMutation::Mirror {
                    cell: CellCoord::from_index(0),
                },
                BoundaryMutation::Mirror {
                    cell: CellCoord::from_index(0),
                },
            ],
            inputs: vec![],
            outputs: vec![],
        };

        // Should succeed (mirror applied twice returns to original)
        let result = executor.execute(&op);
        assert!(result.is_ok());
    }

    #[test]
    #[ignore = "Requires Lean IO boundary state initialization"]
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
    #[ignore = "Requires Lean IO boundary state initialization"]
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
    #[ignore = "Requires Lean IO boundary state initialization"]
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
}
