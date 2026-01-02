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
//! # Triality-Aligned Memory Layout
//!
//! The boundary is structured to exploit the triality property (TRIALITY = 3):
//!
//! ```text
//! ToroidalBoundary
//! ├── sector_v: TrialitySector  [cells 0..4096)      - Vector sector (32KB, fits L1)
//! ├── sector_s: TrialitySector  [cells 4096..8192)   - Spinor sector (32KB, fits L1)
//! └── sector_c: TrialitySector  [cells 8192..12288)  - Conjugate sector (32KB, fits L1)
//! ```
//!
//! Each sector is independently mutable, enabling true 3-way parallelism.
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
//!
//! # Performance
//!
//! When the `mimalloc` feature is enabled, this crate uses the mimalloc allocator
//! for improved performance in multi-threaded workloads.

// Optional mimalloc global allocator for improved performance
#[cfg(feature = "mimalloc")]
#[global_allocator]
static GLOBAL: mimalloc::MiMalloc = mimalloc::MiMalloc;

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
pub mod sector;
pub mod virtual_boundary;

// QuTypes algebraic system (Phase 4)
pub mod qutype;

// Categorical execution system (Phase 5)
pub mod backend;
pub mod builder;
pub mod executor;
pub mod lean_bridge;
pub mod program;

// Re-export categorical execution types
pub use backend::{AtlasBackend, ScalarBackend};
pub use builder::ProgramBuilder;
pub use executor::CategoricalExecutor;
pub use lean_bridge::{full_verification, DefaultLeanBridge, LeanVerified, VerificationResult};
pub use program::{ElementwiseOp, FusedOp, Instruction, Program, ReductionOp};

// Import Lean4-backed primitives
pub use atlas_primitives::{Byte, Cell, Page, Res96, BOUNDARY_SIZE, BYTES, PAGES, RESONANCE};

// Serde for serialization
use serde::Serialize;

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

/// Number of cells per triality sector (4,096)
pub const CELLS_PER_SECTOR: usize = 4096;

/// Triality sector - a cache-aligned region of 4,096 cells (32KB)
///
/// Each sector corresponds to one of the three triality indices (V, S, C).
/// The 32KB size is chosen to fit exactly in L1 cache on most modern CPUs.
#[repr(C, align(64))]
#[derive(Clone)]
pub struct TrialitySector {
    /// The 4,096 resonance cells in this sector
    pub cells: [Res96; CELLS_PER_SECTOR],
}

impl Serialize for TrialitySector {
    fn serialize<S>(&self, serializer: S) -> Result<S::Ok, S::Error>
    where
        S: serde::Serializer,
    {
        // Serialize cells as a sequence (works for any size array)
        use serde::ser::SerializeSeq;
        let mut seq = serializer.serialize_seq(Some(CELLS_PER_SECTOR))?;
        for cell in &self.cells {
            seq.serialize_element(cell)?;
        }
        seq.end()
    }
}

impl std::fmt::Debug for TrialitySector {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("TrialitySector")
            .field("cells", &format!("[Res96; {}]", CELLS_PER_SECTOR))
            .finish()
    }
}

impl Default for TrialitySector {
    fn default() -> Self {
        Self {
            cells: [Res96::new(0); CELLS_PER_SECTOR],
        }
    }
}

impl TrialitySector {
    /// Create a new sector initialized to zeros
    #[inline]
    pub fn new_zero() -> Self {
        Self::default()
    }

    /// Create a new sector initialized to a specific value
    #[inline]
    pub fn new_filled(value: Res96) -> Self {
        Self {
            cells: [value; CELLS_PER_SECTOR],
        }
    }

    /// Get the cell value at a local index (0..4096)
    #[inline]
    pub fn get(&self, local_idx: usize) -> Res96 {
        self.cells[local_idx]
    }

    /// Set the cell value at a local index (0..4096)
    #[inline]
    pub fn set(&mut self, local_idx: usize, value: Res96) {
        self.cells[local_idx] = value;
    }

    /// Calculate the budget sum for this sector (scalar implementation)
    #[inline]
    pub fn sector_budget(&self) -> i64 {
        #[cfg(all(target_arch = "x86_64", target_feature = "avx2"))]
        {
            self.sector_budget_simd()
        }
        #[cfg(not(all(target_arch = "x86_64", target_feature = "avx2")))]
        {
            self.sector_budget_scalar()
        }
    }

    /// Scalar implementation of sector budget calculation (fallback for non-AVX2 systems)
    #[allow(dead_code)]
    #[inline]
    fn sector_budget_scalar(&self) -> i64 {
        let mut total = 0i64;
        for cell in &self.cells {
            let budget = if cell.value() < 48 {
                cell.value() as i64
            } else {
                (cell.value() as i64) - 96
            };
            total += budget;
        }
        total
    }

    /// SIMD implementation of sector budget calculation using AVX2
    ///
    /// Processes 4 Res96 values (each 8 bytes = u64) per iteration.
    /// Converts each value to signed budget: [0,47] → [0,47], [48,95] → [-48,-1]
    #[cfg(all(target_arch = "x86_64", target_feature = "avx2"))]
    #[inline]
    fn sector_budget_simd(&self) -> i64 {
        use std::arch::x86_64::*;

        unsafe {
            // Constants for SIMD comparison and conversion
            let threshold = _mm256_set1_epi64x(48);
            let subtract = _mm256_set1_epi64x(96);

            let mut acc = _mm256_setzero_si256();

            // Process 4 u64 values at a time (256 bits / 64 bits = 4)
            for chunk in self.cells.chunks_exact(4) {
                // Load 4 Res96 values (they're stored as u64)
                let vals = _mm256_loadu_si256(chunk.as_ptr() as *const __m256i);

                // Create mask: all 1s where value >= 48
                let mask =
                    _mm256_cmpgt_epi64(vals, _mm256_sub_epi64(threshold, _mm256_set1_epi64x(1)));

                // Conditionally subtract 96: if val >= 48, result = val - 96
                let adjustment = _mm256_and_si256(mask, subtract);
                let signed_vals = _mm256_sub_epi64(vals, adjustment);

                // Accumulate
                acc = _mm256_add_epi64(acc, signed_vals);
            }

            // Horizontal sum of the 4 i64 values in acc
            let mut result = [0i64; 4];
            _mm256_storeu_si256(result.as_mut_ptr() as *mut __m256i, acc);
            result[0] + result[1] + result[2] + result[3]
        }
    }

    /// Get a slice view of the sector
    #[inline]
    pub fn as_slice(&self) -> &[Res96] {
        &self.cells
    }

    /// Get a mutable slice view of the sector
    #[inline]
    pub fn as_mut_slice(&mut self) -> &mut [Res96] {
        &mut self.cells
    }
}

// Re-export types from atlas_core
pub use atlas_core::crt::ResCRT;
pub use atlas_core::crt_packed::ResCRTPacked;
pub use atlas_core::generated::TrialityIndex;

// ============================================================================
// Packed Triality Sector (1-byte per cell, 4KB per sector)
// ============================================================================

/// Packed triality sector - a cache-aligned region of 4,096 packed CRT cells (4KB)
///
/// Uses 1-byte `ResCRTPacked` representation for 8× memory reduction compared
/// to `TrialitySector` (4KB vs 32KB). The entire boundary fits in L2 cache.
///
/// # Memory Layout
/// ```text
/// PackedTrialitySector: 4,096 bytes (4KB)
/// ├── cells[0..4096]: ResCRTPacked (1 byte each)
/// └── Total: 4KB (fits in L1 cache with room to spare)
/// ```
#[repr(C, align(64))]
#[derive(Clone)]
pub struct PackedTrialitySector {
    /// The 4,096 packed CRT cells in this sector
    pub cells: [ResCRTPacked; CELLS_PER_SECTOR],
}

impl std::fmt::Debug for PackedTrialitySector {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("PackedTrialitySector")
            .field("cells", &format!("[ResCRTPacked; {}]", CELLS_PER_SECTOR))
            .finish()
    }
}

impl Default for PackedTrialitySector {
    fn default() -> Self {
        Self {
            cells: [ResCRTPacked::ZERO; CELLS_PER_SECTOR],
        }
    }
}

impl PackedTrialitySector {
    /// Create a new sector initialized to zeros
    #[inline]
    pub fn new_zero() -> Self {
        Self::default()
    }

    /// Create a new sector initialized to a specific value
    #[inline]
    pub fn new_filled(value: ResCRTPacked) -> Self {
        Self {
            cells: [value; CELLS_PER_SECTOR],
        }
    }

    /// Get the cell value at a local index (0..4096)
    #[inline]
    pub fn get(&self, local_idx: usize) -> ResCRTPacked {
        self.cells[local_idx]
    }

    /// Set the cell value at a local index (0..4096)
    #[inline]
    pub fn set(&mut self, local_idx: usize, value: ResCRTPacked) {
        self.cells[local_idx] = value;
    }

    /// Convert from a standard TrialitySector
    pub fn from_sector(sector: &TrialitySector) -> Self {
        let mut packed = Self::new_zero();
        for (i, &cell) in sector.cells.iter().enumerate() {
            packed.cells[i] = ResCRTPacked::from_val(cell.value() as u32);
        }
        packed
    }

    /// Convert to a standard TrialitySector
    pub fn to_sector(&self) -> TrialitySector {
        let mut sector = TrialitySector::new_zero();
        for (i, &cell) in self.cells.iter().enumerate() {
            sector.cells[i] = Res96::new(cell.to_val() as u64);
        }
        sector
    }

    /// Get a slice view of the sector
    #[inline]
    pub fn as_slice(&self) -> &[ResCRTPacked] {
        &self.cells
    }

    /// Get a mutable slice view of the sector
    #[inline]
    pub fn as_mut_slice(&mut self) -> &mut [ResCRTPacked] {
        &mut self.cells
    }

    /// SIMD Fused Multiply-Add: target[i] += a[i] * k (mod 96)
    ///
    /// Processes 32 packed CRT elements per AVX2 register iteration.
    /// Uses the packed CRT format: [r32: bits 0-4][r3: bits 5-6]
    ///
    /// # Performance
    /// - 32 elements per 256-bit AVX2 register
    /// - 8× throughput compared to Res96-based FMA
    #[cfg(all(target_arch = "x86_64", target_feature = "avx2"))]
    pub fn fma_scalar_simd(&mut self, a: &PackedTrialitySector, k: ResCRTPacked) {
        use std::arch::x86_64::*;

        // Extract k components for broadcast
        let k_r32 = k.r32() as u16;
        let k_r3 = k.r3() as u16;

        unsafe {
            // Process 32 bytes at a time (32 packed elements per AVX2 register)
            for (target_chunk, a_chunk) in self
                .cells
                .chunks_exact_mut(32)
                .zip(a.cells.chunks_exact(32))
            {
                // Load 32 packed values
                let target_vec = _mm256_loadu_si256(target_chunk.as_ptr() as *const __m256i);
                let a_vec = _mm256_loadu_si256(a_chunk.as_ptr() as *const __m256i);

                // Process as 16-bit values for safe multiplication
                // Split into low and high 128-bit lanes
                let a_lo = _mm256_unpacklo_epi8(a_vec, _mm256_setzero_si256());
                let a_hi = _mm256_unpackhi_epi8(a_vec, _mm256_setzero_si256());
                let t_lo = _mm256_unpacklo_epi8(target_vec, _mm256_setzero_si256());
                let t_hi = _mm256_unpackhi_epi8(target_vec, _mm256_setzero_si256());

                // Extract r32 and r3 components from a (as 16-bit)
                let mask_r32 = _mm256_set1_epi16(0x1F);
                let a_r32_lo = _mm256_and_si256(a_lo, mask_r32);
                let a_r32_hi = _mm256_and_si256(a_hi, mask_r32);
                let a_r3_lo = _mm256_and_si256(_mm256_srli_epi16(a_lo, 5), _mm256_set1_epi16(0x03));
                let a_r3_hi = _mm256_and_si256(_mm256_srli_epi16(a_hi, 5), _mm256_set1_epi16(0x03));

                // Extract r32 and r3 from target
                let t_r32_lo = _mm256_and_si256(t_lo, mask_r32);
                let t_r32_hi = _mm256_and_si256(t_hi, mask_r32);
                let t_r3_lo = _mm256_and_si256(_mm256_srli_epi16(t_lo, 5), _mm256_set1_epi16(0x03));
                let t_r3_hi = _mm256_and_si256(_mm256_srli_epi16(t_hi, 5), _mm256_set1_epi16(0x03));

                // Broadcast k components
                let k_r32_vec = _mm256_set1_epi16(k_r32 as i16);
                let k_r3_vec = _mm256_set1_epi16(k_r3 as i16);

                // Compute product mod 32: (a_r32 * k_r32) & 31
                let prod_r32_lo =
                    _mm256_and_si256(_mm256_mullo_epi16(a_r32_lo, k_r32_vec), mask_r32);
                let prod_r32_hi =
                    _mm256_and_si256(_mm256_mullo_epi16(a_r32_hi, k_r32_vec), mask_r32);

                // Compute product mod 3: using lookup for 3×3 multiplication table
                // For mod-3: (a*k) % 3 where a,k ∈ {0,1,2}
                // We use: result = (a_r3 * k_r3) % 3
                // Since max product is 2*2=4, we can use: (prod >= 3) ? prod - 3 : prod
                let prod_r3_lo = _mm256_mullo_epi16(a_r3_lo, k_r3_vec);
                let prod_r3_hi = _mm256_mullo_epi16(a_r3_hi, k_r3_vec);
                let three = _mm256_set1_epi16(3);
                let prod_r3_lo = _mm256_sub_epi16(
                    prod_r3_lo,
                    _mm256_and_si256(_mm256_cmpgt_epi16(prod_r3_lo, _mm256_set1_epi16(2)), three),
                );
                let prod_r3_hi = _mm256_sub_epi16(
                    prod_r3_hi,
                    _mm256_and_si256(_mm256_cmpgt_epi16(prod_r3_hi, _mm256_set1_epi16(2)), three),
                );

                // Add to target: (t_r32 + prod_r32) & 31, (t_r3 + prod_r3) % 3
                let sum_r32_lo =
                    _mm256_and_si256(_mm256_add_epi16(t_r32_lo, prod_r32_lo), mask_r32);
                let sum_r32_hi =
                    _mm256_and_si256(_mm256_add_epi16(t_r32_hi, prod_r32_hi), mask_r32);

                let sum_r3_lo = _mm256_add_epi16(t_r3_lo, prod_r3_lo);
                let sum_r3_hi = _mm256_add_epi16(t_r3_hi, prod_r3_hi);
                let sum_r3_lo = _mm256_sub_epi16(
                    sum_r3_lo,
                    _mm256_and_si256(_mm256_cmpgt_epi16(sum_r3_lo, _mm256_set1_epi16(2)), three),
                );
                let sum_r3_hi = _mm256_sub_epi16(
                    sum_r3_hi,
                    _mm256_and_si256(_mm256_cmpgt_epi16(sum_r3_hi, _mm256_set1_epi16(2)), three),
                );

                // Pack result: r32 | (r3 << 5)
                let result_lo = _mm256_or_si256(sum_r32_lo, _mm256_slli_epi16(sum_r3_lo, 5));
                let result_hi = _mm256_or_si256(sum_r32_hi, _mm256_slli_epi16(sum_r3_hi, 5));

                // Pack 16-bit back to 8-bit
                let result = _mm256_packus_epi16(result_lo, result_hi);

                // Fix lane ordering from packus
                let result = _mm256_permute4x64_epi64(result, 0b11011000);

                // Store result
                _mm256_storeu_si256(target_chunk.as_mut_ptr() as *mut __m256i, result);
            }
        }
    }

    /// Scalar fallback for FMA operation
    #[cfg(not(all(target_arch = "x86_64", target_feature = "avx2")))]
    pub fn fma_scalar_simd(&mut self, a: &PackedTrialitySector, k: ResCRTPacked) {
        self.fma_scalar(a, k);
    }

    /// Scalar FMA: target\[i\] += a\[i\] * k (mod 96)
    pub fn fma_scalar(&mut self, a: &PackedTrialitySector, k: ResCRTPacked) {
        let k_r32 = k.r32() as u16;
        let k_r3 = k.r3() as u16;

        for (t, &a_val) in self.cells.iter_mut().zip(a.cells.iter()) {
            let a_r32 = a_val.r32() as u16;
            let a_r3 = a_val.r3() as u16;
            let t_r32 = t.r32() as u16;
            let t_r3 = t.r3() as u16;

            // product mod 32
            let prod_r32 = (a_r32 * k_r32) & 31;
            // product mod 3
            let prod_r3 = (a_r3 * k_r3) % 3;

            // sum mod 32
            let sum_r32 = ((t_r32 + prod_r32) & 31) as u8;
            // sum mod 3
            let sum_r3 = ((t_r3 + prod_r3) % 3) as u8;

            *t = ResCRTPacked::new(sum_r32, sum_r3);
        }
    }
}

// ============================================================================
// Packed Toroidal Boundary (12KB total, fits in L2 cache)
// ============================================================================

/// Packed Toroidal Boundary - Ultra-compact triality-aligned memory layout
///
/// Uses 1-byte `ResCRTPacked` representation for 8× memory reduction.
/// The entire boundary (12KB) fits comfortably in L2 cache (256KB typical).
///
/// # Memory Layout (Phase 6 Optimized)
/// ```text
/// Box<[PackedTrialitySector; 3]>  (12KB contiguous, single allocation)
/// ├── sectors[0]: PackedTrialitySector [V]  - cells 0..4096    (4KB)
/// ├── sectors[1]: PackedTrialitySector [S]  - cells 4096..8192 (4KB)
/// └── sectors[2]: PackedTrialitySector [C]  - cells 8192..12288 (4KB)
/// ```
///
/// # Performance Benefits
/// - 8× smaller than ToroidalBoundary (12KB vs 96KB)
/// - 32 elements per AVX2 register (vs 4 for Res96)
/// - Entire boundary fits in L2 cache
/// - Enables vectorized batch operations
/// - Single contiguous allocation eliminates pointer indirection
#[derive(Debug, Clone)]
pub struct PackedToroidalBoundary {
    /// All three triality sectors in contiguous memory (V, S, C)
    sectors: Box<[PackedTrialitySector; 3]>,
}

impl PackedToroidalBoundary {
    /// Create a new boundary initialized to zeros
    pub fn new_zero() -> Self {
        Self {
            sectors: Box::new([
                PackedTrialitySector::new_zero(),
                PackedTrialitySector::new_zero(),
                PackedTrialitySector::new_zero(),
            ]),
        }
    }

    /// Convert from a standard ToroidalBoundary
    pub fn from_boundary(boundary: &ToroidalBoundary) -> Self {
        Self {
            sectors: Box::new([
                PackedTrialitySector::from_sector(boundary.sector_v()),
                PackedTrialitySector::from_sector(boundary.sector_s()),
                PackedTrialitySector::from_sector(boundary.sector_c()),
            ]),
        }
    }

    /// Convert to a standard ToroidalBoundary
    pub fn to_boundary(&self) -> ToroidalBoundary {
        ToroidalBoundary {
            sectors: Box::new([
                self.sectors[0].to_sector(),
                self.sectors[1].to_sector(),
                self.sectors[2].to_sector(),
            ]),
        }
    }

    /// Get resonance value at cell
    #[inline]
    pub fn get(&self, cell: Cell) -> ResCRTPacked {
        let idx = cell.index();
        let local_idx = TrialityIndex::to_local_index(idx);
        let sector_idx = TrialityIndex::from_cell_index(idx) as usize;
        self.sectors[sector_idx].get(local_idx)
    }

    /// Set resonance value at cell
    #[inline]
    pub fn set(&mut self, cell: Cell, value: ResCRTPacked) {
        let idx = cell.index();
        let local_idx = TrialityIndex::to_local_index(idx);
        let sector_idx = TrialityIndex::from_cell_index(idx) as usize;
        self.sectors[sector_idx].set(local_idx, value);
    }

    /// Get a reference to a specific sector
    #[inline]
    pub fn sector(&self, index: TrialityIndex) -> &PackedTrialitySector {
        &self.sectors[index as usize]
    }

    /// Get a mutable reference to a specific sector
    #[inline]
    pub fn sector_mut(&mut self, index: TrialityIndex) -> &mut PackedTrialitySector {
        &mut self.sectors[index as usize]
    }

    /// Get mutable references to all three sectors simultaneously
    #[inline]
    pub fn sectors_mut(
        &mut self,
    ) -> (
        &mut PackedTrialitySector,
        &mut PackedTrialitySector,
        &mut PackedTrialitySector,
    ) {
        let [v, s, c] = &mut *self.sectors;
        (v, s, c)
    }

    /// Get reference to sector V (Vector)
    #[inline]
    pub fn sector_v(&self) -> &PackedTrialitySector {
        &self.sectors[0]
    }

    /// Get reference to sector S (Spinor)
    #[inline]
    pub fn sector_s(&self) -> &PackedTrialitySector {
        &self.sectors[1]
    }

    /// Get reference to sector C (Conjugate)
    #[inline]
    pub fn sector_c(&self) -> &PackedTrialitySector {
        &self.sectors[2]
    }
}

/// Extension methods for TrialityIndex
impl TrialityIndex {
    /// Get the triality index for a given cell index
    #[inline]
    pub const fn from_cell_index(idx: usize) -> Self {
        if idx < CELLS_PER_SECTOR {
            TrialityIndex::V
        } else if idx < 2 * CELLS_PER_SECTOR {
            TrialityIndex::S
        } else {
            TrialityIndex::C
        }
    }

    /// Get the start index for this sector
    #[inline]
    pub const fn start_index(self) -> usize {
        (self as usize) * CELLS_PER_SECTOR
    }

    /// Get the end index (exclusive) for this sector
    #[inline]
    pub const fn end_index(self) -> usize {
        ((self as usize) + 1) * CELLS_PER_SECTOR
    }

    /// Convert a global cell index to a local sector index
    #[inline]
    pub const fn to_local_index(global_idx: usize) -> usize {
        global_idx % CELLS_PER_SECTOR
    }
}

/// Toroidal Boundary - Triality-aligned memory layout for optimal cache utilization
///
/// The boundary is divided into three independent sectors (V, S, C), each
/// containing 4,096 cells (32KB). This structure:
///
/// - Fits each sector in L1 cache (32KB typical)
/// - Enables true 3-way parallelism (sectors are independently mutable)
/// - Exploits the mathematical triality structure (TRIALITY = 3)
/// - Prevents false sharing via cache-line alignment
/// - Single contiguous allocation eliminates pointer indirection
///
/// # Memory Layout (Phase 6 Optimized)
/// ```text
/// Box<[TrialitySector; 3]>  (96KB contiguous, single allocation)
/// ├── sectors[0]: TrialitySector [V]  - cells 0..4096    (32KB)
/// ├── sectors[1]: TrialitySector [S]  - cells 4096..8192 (32KB)
/// └── sectors[2]: TrialitySector [C]  - cells 8192..12288 (32KB)
/// ```
#[derive(Debug, Clone, Serialize)]
pub struct ToroidalBoundary {
    /// All three triality sectors in contiguous memory (V, S, C)
    ///
    /// Public for direct sector access in performance-critical paths.
    /// Use `sector_v()`, `sector_s()`, `sector_c()` for named access.
    pub sectors: Box<[TrialitySector; 3]>,
}

impl ToroidalBoundary {
    /// Create a new boundary initialized with Atlas orbit pattern
    pub fn new_atlas() -> Self {
        use atlas_primitives::compute_orbit;
        let orbit = compute_orbit();
        let value = Res96::new(orbit.index() as u64);

        Self {
            sectors: Box::new([
                TrialitySector::new_filled(value),
                TrialitySector::new_filled(value),
                TrialitySector::new_filled(value),
            ]),
        }
    }

    /// Create a new boundary initialized to zeros
    pub fn new_zero() -> Self {
        Self {
            sectors: Box::new([
                TrialitySector::new_zero(),
                TrialitySector::new_zero(),
                TrialitySector::new_zero(),
            ]),
        }
    }

    /// Create a new boundary for testing (buffer-only, no Lean4 IO)
    #[cfg(test)]
    pub fn new_test() -> Self {
        Self::new_zero()
    }

    /// Get resonance value at cell
    #[inline]
    pub fn get(&self, cell: Cell) -> Res96 {
        let idx = cell.index();
        let local_idx = TrialityIndex::to_local_index(idx);
        let sector_idx = TrialityIndex::from_cell_index(idx) as usize;
        self.sectors[sector_idx].get(local_idx)
    }

    /// Set resonance value at cell
    #[inline]
    pub fn set(&mut self, cell: Cell, value: Res96) {
        let idx = cell.index();
        let local_idx = TrialityIndex::to_local_index(idx);
        let sector_idx = TrialityIndex::from_cell_index(idx) as usize;
        self.sectors[sector_idx].set(local_idx, value);
    }

    /// Get a reference to a specific sector
    #[inline]
    pub fn sector(&self, index: TrialityIndex) -> &TrialitySector {
        &self.sectors[index as usize]
    }

    /// Get a mutable reference to a specific sector
    #[inline]
    pub fn sector_mut(&mut self, index: TrialityIndex) -> &mut TrialitySector {
        &mut self.sectors[index as usize]
    }

    /// Get mutable references to all three sectors simultaneously
    ///
    /// This enables true parallel execution across sectors using Rayon.
    #[inline]
    pub fn sectors_mut(
        &mut self,
    ) -> (
        &mut TrialitySector,
        &mut TrialitySector,
        &mut TrialitySector,
    ) {
        let [v, s, c] = &mut *self.sectors;
        (v, s, c)
    }

    /// Get reference to sector V (Vector)
    #[inline]
    pub fn sector_v(&self) -> &TrialitySector {
        &self.sectors[0]
    }

    /// Get reference to sector S (Spinor)
    #[inline]
    pub fn sector_s(&self) -> &TrialitySector {
        &self.sectors[1]
    }

    /// Get reference to sector C (Conjugate)
    #[inline]
    pub fn sector_c(&self) -> &TrialitySector {
        &self.sectors[2]
    }

    /// Get mutable reference to sector V (Vector)
    #[inline]
    pub fn sector_v_mut(&mut self) -> &mut TrialitySector {
        &mut self.sectors[0]
    }

    /// Get mutable reference to sector S (Spinor)
    #[inline]
    pub fn sector_s_mut(&mut self) -> &mut TrialitySector {
        &mut self.sectors[1]
    }

    /// Get mutable reference to sector C (Conjugate)
    #[inline]
    pub fn sector_c_mut(&mut self) -> &mut TrialitySector {
        &mut self.sectors[2]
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
    ///
    /// This implementation processes each sector independently,
    /// maximizing cache locality (each sector fits in L1).
    pub fn total_budget(&self) -> i64 {
        // Process each sector independently for cache locality
        self.sectors[0].sector_budget()
            + self.sectors[1].sector_budget()
            + self.sectors[2].sector_budget()
    }

    /// Get read-only slice view of the boundary buffer
    ///
    /// Note: This creates a temporary Vec for compatibility with legacy code.
    /// For performance-critical code, access sectors directly via `sector()`.
    #[inline]
    pub fn as_slice(&self) -> Vec<Res96> {
        let mut buffer = Vec::with_capacity(BOUNDARY_SIZE);
        buffer.extend_from_slice(&self.sectors[0].cells);
        buffer.extend_from_slice(&self.sectors[1].cells);
        buffer.extend_from_slice(&self.sectors[2].cells);
        buffer
    }

    /// Iterate over all cells in the boundary without allocation
    ///
    /// This is the preferred method for iterating over the boundary
    /// as it avoids the 96KB allocation of `as_slice()`.
    #[inline]
    pub fn iter(&self) -> impl Iterator<Item = Res96> + '_ {
        self.sectors[0]
            .cells
            .iter()
            .chain(self.sectors[1].cells.iter())
            .chain(self.sectors[2].cells.iter())
            .copied()
    }

    /// Sync buffer to Lean4 boundary state
    pub fn sync_to_lean(&self) {
        for idx in 0..BOUNDARY_SIZE {
            let cell = Cell::from_index(idx);
            atlas_primitives::boundary::set_cell(cell, self.get(cell));
        }
    }

    /// Sync Lean4 boundary state to buffer
    pub fn sync_from_lean(&mut self) {
        for idx in 0..BOUNDARY_SIZE {
            let cell = Cell::from_index(idx);
            self.set(cell, atlas_primitives::boundary::get_cell(cell));
        }
    }

    /// Apply a batch of mutations with automatic parallelism based on locality
    ///
    /// For sector-local operations, processes each sector independently.
    /// Cross-sector operations are processed sequentially.
    #[cfg(feature = "parallel")]
    pub fn apply_batch_parallel(&mut self, mutations: &[BoundaryMutation]) {
        use sector::SectorPartition;

        // Partition mutations by sector
        let partition = SectorPartition::new(mutations);

        // Process sector-local mutations in parallel using the sectors_mut() method
        let (sector_v, sector_s, sector_c) = self.sectors_mut();

        rayon::join(
            || {
                rayon::join(
                    || {
                        for mutation in &partition.sector_v {
                            apply_mutation_to_sector_slice(
                                &mut sector_v.cells,
                                mutation,
                                0, // V sector offset
                            );
                        }
                    },
                    || {
                        for mutation in &partition.sector_s {
                            apply_mutation_to_sector_slice(
                                &mut sector_s.cells,
                                mutation,
                                CELLS_PER_SECTOR, // S sector offset
                            );
                        }
                    },
                )
            },
            || {
                for mutation in &partition.sector_c {
                    apply_mutation_to_sector_slice(
                        &mut sector_c.cells,
                        mutation,
                        2 * CELLS_PER_SECTOR, // C sector offset
                    );
                }
            },
        );

        // Process cross-sector mutations sequentially
        for mutation in &partition.cross_sector {
            mutation.apply(self);
        }
    }

    /// Apply a batch of mutations to a single sector (L1-hot path)
    ///
    /// This is the optimized path for when all mutations target the same sector.
    /// The entire sector fits in L1 cache (32KB), maximizing throughput.
    pub fn apply_batch_to_sector(&mut self, mutations: &[BoundaryMutation], sector: TrialityIndex) {
        let sector_slice = &mut self.sectors[sector as usize].cells;
        let offset = sector.start_index();

        for mutation in mutations {
            apply_mutation_to_sector_slice(sector_slice, mutation, offset);
        }
    }

    /// Calculate total budget using parallel sector summation
    #[cfg(feature = "parallel")]
    pub fn total_budget_parallel(&self) -> i64 {
        let ((v_budget, s_budget), c_budget) = rayon::join(
            || {
                rayon::join(
                    || self.sectors[0].sector_budget(),
                    || self.sectors[1].sector_budget(),
                )
            },
            || self.sectors[2].sector_budget(),
        );
        v_budget + s_budget + c_budget
    }
}

/// Apply a mutation to a sector slice using local addressing
///
/// This is a helper for parallel execution where we have direct access to
/// sector slices. The offset is subtracted from global cell indices to
/// convert to local sector indices.
#[inline]
fn apply_mutation_to_sector_slice(
    sector: &mut [Res96; CELLS_PER_SECTOR],
    mutation: &BoundaryMutation,
    offset: usize,
) {
    match *mutation {
        BoundaryMutation::Set { cell, value } => {
            if let Some(idx) = cell.index().checked_sub(offset) {
                if idx < CELLS_PER_SECTOR {
                    sector[idx] = value;
                }
            }
        }
        BoundaryMutation::Add { cell, delta } => {
            if let Some(idx) = cell.index().checked_sub(offset) {
                if idx < CELLS_PER_SECTOR {
                    let current = sector[idx];
                    let new_val = ((current.value() as i32 + delta as i32).rem_euclid(96)) as u64;
                    sector[idx] = Res96::new(new_val);
                }
            }
        }
        BoundaryMutation::Sub { cell, delta } => {
            if let Some(idx) = cell.index().checked_sub(offset) {
                if idx < CELLS_PER_SECTOR {
                    let current = sector[idx];
                    let new_val = ((current.value() as i32 - delta as i32).rem_euclid(96)) as u64;
                    sector[idx] = Res96::new(new_val);
                }
            }
        }
        BoundaryMutation::Mirror { cell } => {
            if let Some(idx) = cell.index().checked_sub(offset) {
                if idx < CELLS_PER_SECTOR {
                    sector[idx] = sector[idx].mirror();
                }
            }
        }
        BoundaryMutation::Copy { from, to } => {
            if let (Some(from_idx), Some(to_idx)) = (
                from.index().checked_sub(offset),
                to.index().checked_sub(offset),
            ) {
                if from_idx < CELLS_PER_SECTOR && to_idx < CELLS_PER_SECTOR {
                    sector[to_idx] = sector[from_idx];
                }
            }
        }
        BoundaryMutation::AddFrom { source, target } => {
            if let (Some(src_idx), Some(tgt_idx)) = (
                source.index().checked_sub(offset),
                target.index().checked_sub(offset),
            ) {
                if src_idx < CELLS_PER_SECTOR && tgt_idx < CELLS_PER_SECTOR {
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
                if src_idx < CELLS_PER_SECTOR && tgt_idx < CELLS_PER_SECTOR {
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
                if src_idx < CELLS_PER_SECTOR && tgt_idx < CELLS_PER_SECTOR {
                    let src_val = sector[src_idx].value();
                    let tgt_val = sector[tgt_idx].value();
                    let new_val = ((tgt_val as i32 - src_val as i32).rem_euclid(96)) as u64;
                    sector[tgt_idx] = Res96::new(new_val);
                }
            }
        }
        BoundaryMutation::Xor { source, target } => {
            if let (Some(src_idx), Some(tgt_idx)) = (
                source.index().checked_sub(offset),
                target.index().checked_sub(offset),
            ) {
                if src_idx < CELLS_PER_SECTOR
                    && tgt_idx < CELLS_PER_SECTOR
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
                if a_idx < CELLS_PER_SECTOR
                    && b_idx < CELLS_PER_SECTOR
                    && tgt_idx < CELLS_PER_SECTOR
                {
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
                if src_idx < CELLS_PER_SECTOR && tgt_idx < CELLS_PER_SECTOR {
                    let src_val = sector[src_idx].value();
                    let tgt_val = sector[tgt_idx].value();
                    let sum = src_val + tgt_val;
                    sector[tgt_idx] = Res96::new(sum % RESONANCE_COUNT);

                    if let Some(carry) = carry_to {
                        if let Some(carry_idx) = carry.index().checked_sub(offset) {
                            if carry_idx < CELLS_PER_SECTOR && sum >= RESONANCE_COUNT {
                                let carry_val = sector[carry_idx].value();
                                sector[carry_idx] = Res96::new((carry_val + 1) % RESONANCE_COUNT);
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
                if a_idx < CELLS_PER_SECTOR && b_idx < CELLS_PER_SECTOR {
                    sector.swap(a_idx, b_idx);
                }
            }
        }
        BoundaryMutation::Mul { cell, scalar } => {
            if let Some(idx) = cell.index().checked_sub(offset) {
                if idx < CELLS_PER_SECTOR {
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
                if src_idx < CELLS_PER_SECTOR && tgt_idx < CELLS_PER_SECTOR {
                    let src_val = sector[src_idx].value() as i32;
                    let tgt_val = sector[tgt_idx].value() as i32;
                    sector[src_idx] = Res96::new((src_val - amount as i32).rem_euclid(96) as u64);
                    sector[tgt_idx] = Res96::new((tgt_val + amount as i32).rem_euclid(96) as u64);
                }
            }
        }
        BoundaryMutation::NoOp => {
            // No operation
        }
    }
}

// ============================================================================
// Branchless Mutation Application (Phase 8 Optimization)
// ============================================================================

/// Branchless modular addition in mod-96 space
///
/// Uses a single conditional subtract instead of division/modulo.
/// Formula: `result = (a + b) - 96 * (a + b >= 96)`
#[inline(always)]
const fn mod96_add(a: u64, b: u64) -> u64 {
    let sum = a + b;
    // Branchless: subtract 96 if sum >= 96
    let overflow = (sum >= 96) as u64;
    sum - overflow * 96
}

/// Branchless modular subtraction in mod-96 space
///
/// Handles wrap-around without division.
/// Formula: `result = (a - b + 96) mod 96`
#[inline(always)]
const fn mod96_sub(a: u64, b: u64) -> u64 {
    // Add 96 before subtracting to ensure non-negative intermediate
    let diff = a + 96 - b;
    // Branchless: subtract 96 if diff >= 96
    let overflow = (diff >= 96) as u64;
    diff - overflow * 96
}

/// Branchless mirror operation: 96 - x (wraps 96 to 0)
///
/// For x in [0, 95], mirror(x) = 96 - x, but we handle x=0 specially
/// since mirror(0) = 0 (96 mod 96).
#[inline(always)]
const fn mod96_mirror(x: u64) -> u64 {
    // When x = 0: (96 - 0) = 96, and 96 * (96 == 96) = 96, so 96 - 96 = 0
    // When x > 0: (96 - x) < 96, and 96 * false = 0, so 96 - x
    let raw = 96 - x;
    let is_96 = (raw == 96) as u64;
    raw - 96 * is_96
}

/// Branchless modular multiplication in mod-96 space
///
/// For products up to 95*95 = 9025, uses conditional subtraction.
#[inline(always)]
const fn mod96_mul(a: u64, b: u64) -> u64 {
    let product = a * b;
    // For products < 9216, we can use up to 96 subtractions of 96
    // But a smarter approach: product mod 96 directly
    // Since this is const fn and products are bounded, we can use simple modulo
    product % 96
}

/// Apply a mutation to a sector slice using branchless arithmetic
///
/// This is the **optimized** version that assumes the mutation has already been
/// validated for this sector (via sector partitioning). It uses:
/// - Direct index computation (no checked_sub)
/// - Branchless modular arithmetic
/// - Minimal branching in the match
///
/// # Safety
/// Caller must ensure the mutation's cell indices are valid for this sector.
/// This is guaranteed when using `SectorPartition::new()` to pre-filter mutations.
#[inline]
pub fn apply_mutation_to_sector_branchless(
    sector: &mut [Res96; CELLS_PER_SECTOR],
    mutation: &BoundaryMutation,
    offset: usize,
) {
    match *mutation {
        BoundaryMutation::Set { cell, value } => {
            let idx = cell.index().wrapping_sub(offset);
            if idx < CELLS_PER_SECTOR {
                sector[idx] = value;
            }
        }
        BoundaryMutation::Add { cell, delta } => {
            let idx = cell.index().wrapping_sub(offset);
            if idx < CELLS_PER_SECTOR {
                let current = sector[idx].value();
                // Handle negative delta with wrapping
                let new_val = if delta >= 0 {
                    mod96_add(current, delta as u64)
                } else {
                    mod96_sub(current, (-delta) as u64)
                };
                sector[idx] = Res96::new(new_val);
            }
        }
        BoundaryMutation::Sub { cell, delta } => {
            let idx = cell.index().wrapping_sub(offset);
            if idx < CELLS_PER_SECTOR {
                let current = sector[idx].value();
                // Handle negative delta with wrapping
                let new_val = if delta >= 0 {
                    mod96_sub(current, delta as u64)
                } else {
                    mod96_add(current, (-delta) as u64)
                };
                sector[idx] = Res96::new(new_val);
            }
        }
        BoundaryMutation::Mirror { cell } => {
            let idx = cell.index().wrapping_sub(offset);
            if idx < CELLS_PER_SECTOR {
                let current = sector[idx].value();
                sector[idx] = Res96::new(mod96_mirror(current));
            }
        }
        BoundaryMutation::Copy { from, to } => {
            let from_idx = from.index().wrapping_sub(offset);
            let to_idx = to.index().wrapping_sub(offset);
            if from_idx < CELLS_PER_SECTOR && to_idx < CELLS_PER_SECTOR {
                sector[to_idx] = sector[from_idx];
            }
        }
        BoundaryMutation::AddFrom { source, target } => {
            let src_idx = source.index().wrapping_sub(offset);
            let tgt_idx = target.index().wrapping_sub(offset);
            if src_idx < CELLS_PER_SECTOR && tgt_idx < CELLS_PER_SECTOR {
                let src_val = sector[src_idx].value();
                let tgt_val = sector[tgt_idx].value();
                sector[tgt_idx] = Res96::new(mod96_add(src_val, tgt_val));
            }
        }
        BoundaryMutation::MulFrom { source, target } => {
            let src_idx = source.index().wrapping_sub(offset);
            let tgt_idx = target.index().wrapping_sub(offset);
            if src_idx < CELLS_PER_SECTOR && tgt_idx < CELLS_PER_SECTOR {
                let src_val = sector[src_idx].value();
                let tgt_val = sector[tgt_idx].value();
                sector[tgt_idx] = Res96::new(mod96_mul(src_val, tgt_val));
            }
        }
        BoundaryMutation::SubFrom { source, target } => {
            let src_idx = source.index().wrapping_sub(offset);
            let tgt_idx = target.index().wrapping_sub(offset);
            if src_idx < CELLS_PER_SECTOR && tgt_idx < CELLS_PER_SECTOR {
                let src_val = sector[src_idx].value();
                let tgt_val = sector[tgt_idx].value();
                sector[tgt_idx] = Res96::new(mod96_sub(tgt_val, src_val));
            }
        }
        BoundaryMutation::Xor { source, target } => {
            let src_idx = source.index().wrapping_sub(offset);
            let tgt_idx = target.index().wrapping_sub(offset);
            if src_idx < CELLS_PER_SECTOR && tgt_idx < CELLS_PER_SECTOR {
                let src_val = sector[src_idx].value();
                let tgt_val = sector[tgt_idx].value();
                // Xor flips the target if crush values differ
                // crush: < 48 → 0, >= 48 → 1
                let src_crush = (src_val >= 48) as u64;
                let tgt_crush = (tgt_val >= 48) as u64;
                // Branchless: apply mirror if crush values differ
                let flip = (src_crush ^ tgt_crush) * (95 - 2 * tgt_val);
                // When flip == 0: tgt_val + 0 = tgt_val (no change)
                // When flip == (95 - 2*tgt_val): tgt_val + flip = 95 - tgt_val (mirror)
                sector[tgt_idx] = Res96::new((tgt_val as i64 + flip as i64) as u64);
            }
        }
        BoundaryMutation::Fma { a, b, target } => {
            let a_idx = a.index().wrapping_sub(offset);
            let b_idx = b.index().wrapping_sub(offset);
            let tgt_idx = target.index().wrapping_sub(offset);
            if a_idx < CELLS_PER_SECTOR && b_idx < CELLS_PER_SECTOR && tgt_idx < CELLS_PER_SECTOR {
                let a_val = sector[a_idx].value();
                let b_val = sector[b_idx].value();
                let tgt_val = sector[tgt_idx].value();
                let product = mod96_mul(a_val, b_val);
                sector[tgt_idx] = Res96::new(mod96_add(tgt_val, product));
            }
        }
        BoundaryMutation::CarryFrom {
            source,
            target,
            carry_to,
        } => {
            let src_idx = source.index().wrapping_sub(offset);
            let tgt_idx = target.index().wrapping_sub(offset);
            if src_idx < CELLS_PER_SECTOR && tgt_idx < CELLS_PER_SECTOR {
                let src_val = sector[src_idx].value();
                let tgt_val = sector[tgt_idx].value();
                let sum = src_val + tgt_val;
                let overflow = (sum >= 96) as u64;
                sector[tgt_idx] = Res96::new(sum - overflow * 96);

                if let Some(carry) = carry_to {
                    let carry_idx = carry.index().wrapping_sub(offset);
                    if carry_idx < CELLS_PER_SECTOR {
                        let carry_val = sector[carry_idx].value();
                        // Branchless: add overflow (0 or 1)
                        sector[carry_idx] = Res96::new(mod96_add(carry_val, overflow));
                    }
                }
            }
        }
        BoundaryMutation::Swap { cell_a, cell_b } => {
            let a_idx = cell_a.index().wrapping_sub(offset);
            let b_idx = cell_b.index().wrapping_sub(offset);
            if a_idx < CELLS_PER_SECTOR && b_idx < CELLS_PER_SECTOR {
                sector.swap(a_idx, b_idx);
            }
        }
        BoundaryMutation::Mul { cell, scalar } => {
            let idx = cell.index().wrapping_sub(offset);
            if idx < CELLS_PER_SECTOR {
                let current = sector[idx].value();
                sector[idx] = Res96::new(mod96_mul(current, scalar as u64));
            }
        }
        BoundaryMutation::Transfer {
            source,
            target,
            amount,
        } => {
            let src_idx = source.index().wrapping_sub(offset);
            let tgt_idx = target.index().wrapping_sub(offset);
            if src_idx < CELLS_PER_SECTOR && tgt_idx < CELLS_PER_SECTOR {
                let src_val = sector[src_idx].value();
                let tgt_val = sector[tgt_idx].value();
                // Handle signed amount with branchless arithmetic
                if amount >= 0 {
                    sector[src_idx] = Res96::new(mod96_sub(src_val, amount as u64));
                    sector[tgt_idx] = Res96::new(mod96_add(tgt_val, amount as u64));
                } else {
                    let neg_amount = (-amount) as u64;
                    sector[src_idx] = Res96::new(mod96_add(src_val, neg_amount));
                    sector[tgt_idx] = Res96::new(mod96_sub(tgt_val, neg_amount));
                }
            }
        }
        BoundaryMutation::NoOp => {
            // No operation
        }
    }
}

/// Apply a batch of mutations to a sector using branchless operations
///
/// This is the optimized batch application path that uses branchless arithmetic
/// for maximum throughput on pre-partitioned mutations.
#[inline]
pub fn apply_batch_to_sector_branchless(
    sector: &mut [Res96; CELLS_PER_SECTOR],
    mutations: &[BoundaryMutation],
    offset: usize,
) {
    for mutation in mutations {
        apply_mutation_to_sector_branchless(sector, mutation, offset);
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

// Note: ResCRT and ResCRTPacked are re-exported at the top of the file
#[cfg(feature = "mmap")]
pub use page_store::MmapPageStore;
pub use page_store::{MemoryPageStore, PageError, PageResult, PageStore, PAGE_SIZE_BYTES};

// Note: PagingExecutor has been temporarily disabled (depends on moved backend)
// pub use paging_executor::PagingExecutor;
pub use sector::{
    apply_mutation_to_sector, apply_to_sector, SectorAccess, SectorPartition, SectorPattern,
};

// Note: TrialityIndex, TrialitySector, and CELLS_PER_SECTOR are already
// defined directly in this module and don't need to be re-exported.
pub use virtual_boundary::VirtualBoundary;

// Fusion operations for O(1) activation composition
pub use fusion::{
    apply_class_map,
    class_representative,
    compose_class_maps,
    extract_class_from_f32,
    identity_map,
    // Additional operation maps for O(1) lookup performance
    ABS_MAP,
    CLASS_REPRESENTATIVES,
    EXP_MAP,
    GELU_MAP,
    NEG_MAP,
    RELU_MAP,
    RESONANCE_CLASSES,
    RSQRT_MAP,
    SIGMOID_MAP,
    SQRT_MAP,
    TANH_MAP,
};

// ============================================================================
// CRT Batch Operations
// ============================================================================

/// Fused multiply-add for CRT batch: `target[i] += a[i] * k (mod 96)`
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

/// Fused multiply-add for packed CRT batch: `target[i] += a[i] * k (mod 96)`
///
/// This is the **high-performance** variant using 1-byte packed CRT representation.
/// Achieves 2× throughput over `fma_scalar_crt_batch` by packing 32 elements per
/// AVX2 register instead of 16.
///
/// # Performance
/// - **AVX2**: 32 elements per 256-bit register (2× vs ResCRT)
/// - **Memory**: 1 byte per element vs 2 bytes (50% bandwidth)
/// - **Expected throughput**: 1.4+ Gelem/s (vs ~720 Melem/s for ResCRT)
///
/// # Arguments
/// * `target` - Mutable slice to accumulate results (packed CRT format)
/// * `a` - Input values to multiply by scalar k (packed CRT format)
/// * `k` - Scalar packed CRT value to multiply with each element of a
#[inline]
pub fn fma_scalar_packed_batch(target: &mut [ResCRTPacked], a: &[ResCRTPacked], k: ResCRTPacked) {
    debug_assert_eq!(target.len(), a.len(), "target and a must have same length");

    #[cfg(all(target_arch = "x86_64", target_feature = "avx2"))]
    {
        fma_scalar_packed_batch_avx2(target, a, k);
    }

    #[cfg(not(all(target_arch = "x86_64", target_feature = "avx2")))]
    {
        fma_scalar_packed_batch_scalar(target, a, k);
    }
}

/// Scalar fallback for packed FMA batch
#[inline]
fn fma_scalar_packed_batch_scalar(
    target: &mut [ResCRTPacked],
    a: &[ResCRTPacked],
    k: ResCRTPacked,
) {
    let k_r32 = k.r32() as u16;
    let k_r3 = k.r3() as u16;

    for (t, &a_val) in target.iter_mut().zip(a.iter()) {
        let a_r32 = a_val.r32() as u16;
        let a_r3 = a_val.r3() as u16;
        let t_r32 = t.r32() as u16;
        let t_r3 = t.r3() as u16;

        // product mod 32
        let prod_r32 = (a_r32 * k_r32) & 31;
        // product mod 3
        let prod_r3 = (a_r3 * k_r3) % 3;

        // sum mod 32
        let sum_r32 = ((t_r32 + prod_r32) & 31) as u8;
        // sum mod 3
        let sum_r3 = ((t_r3 + prod_r3) % 3) as u8;

        *t = ResCRTPacked::new(sum_r32, sum_r3);
    }
}

/// AVX2 implementation for packed FMA batch - 32 elements per iteration
#[cfg(all(target_arch = "x86_64", target_feature = "avx2"))]
#[inline]
fn fma_scalar_packed_batch_avx2(target: &mut [ResCRTPacked], a: &[ResCRTPacked], k: ResCRTPacked) {
    use std::arch::x86_64::*;

    let k_r32 = k.r32() as u16;
    let k_r3 = k.r3() as u16;

    // Process 32 elements at a time (32 bytes per AVX2 register)
    let chunks = target.len() / 32;
    let remainder = target.len() % 32;

    unsafe {
        let mask_r32 = _mm256_set1_epi16(0x1F);
        let k_r32_vec = _mm256_set1_epi16(k_r32 as i16);
        let k_r3_vec = _mm256_set1_epi16(k_r3 as i16);
        let three = _mm256_set1_epi16(3);
        let two = _mm256_set1_epi16(2);

        for i in 0..chunks {
            let base = i * 32;
            let target_ptr = target.as_mut_ptr().add(base) as *mut __m256i;
            let a_ptr = a.as_ptr().add(base) as *const __m256i;

            // Load 32 packed values
            let target_vec = _mm256_loadu_si256(target_ptr);
            let a_vec = _mm256_loadu_si256(a_ptr);

            // Unpack bytes to 16-bit for safe multiplication
            let a_lo = _mm256_unpacklo_epi8(a_vec, _mm256_setzero_si256());
            let a_hi = _mm256_unpackhi_epi8(a_vec, _mm256_setzero_si256());
            let t_lo = _mm256_unpacklo_epi8(target_vec, _mm256_setzero_si256());
            let t_hi = _mm256_unpackhi_epi8(target_vec, _mm256_setzero_si256());

            // Extract r32 and r3 components
            let a_r32_lo = _mm256_and_si256(a_lo, mask_r32);
            let a_r32_hi = _mm256_and_si256(a_hi, mask_r32);
            let a_r3_lo = _mm256_and_si256(_mm256_srli_epi16(a_lo, 5), _mm256_set1_epi16(0x03));
            let a_r3_hi = _mm256_and_si256(_mm256_srli_epi16(a_hi, 5), _mm256_set1_epi16(0x03));

            let t_r32_lo = _mm256_and_si256(t_lo, mask_r32);
            let t_r32_hi = _mm256_and_si256(t_hi, mask_r32);
            let t_r3_lo = _mm256_and_si256(_mm256_srli_epi16(t_lo, 5), _mm256_set1_epi16(0x03));
            let t_r3_hi = _mm256_and_si256(_mm256_srli_epi16(t_hi, 5), _mm256_set1_epi16(0x03));

            // Compute product mod 32: (a_r32 * k_r32) & 31
            let prod_r32_lo = _mm256_and_si256(_mm256_mullo_epi16(a_r32_lo, k_r32_vec), mask_r32);
            let prod_r32_hi = _mm256_and_si256(_mm256_mullo_epi16(a_r32_hi, k_r32_vec), mask_r32);

            // Compute product mod 3
            let prod_r3_lo = _mm256_mullo_epi16(a_r3_lo, k_r3_vec);
            let prod_r3_hi = _mm256_mullo_epi16(a_r3_hi, k_r3_vec);
            let prod_r3_lo = _mm256_sub_epi16(
                prod_r3_lo,
                _mm256_and_si256(_mm256_cmpgt_epi16(prod_r3_lo, two), three),
            );
            let prod_r3_hi = _mm256_sub_epi16(
                prod_r3_hi,
                _mm256_and_si256(_mm256_cmpgt_epi16(prod_r3_hi, two), three),
            );

            // Add to target: (t_r32 + prod_r32) & 31
            let sum_r32_lo = _mm256_and_si256(_mm256_add_epi16(t_r32_lo, prod_r32_lo), mask_r32);
            let sum_r32_hi = _mm256_and_si256(_mm256_add_epi16(t_r32_hi, prod_r32_hi), mask_r32);

            // (t_r3 + prod_r3) % 3
            let sum_r3_lo = _mm256_add_epi16(t_r3_lo, prod_r3_lo);
            let sum_r3_hi = _mm256_add_epi16(t_r3_hi, prod_r3_hi);
            let sum_r3_lo = _mm256_sub_epi16(
                sum_r3_lo,
                _mm256_and_si256(_mm256_cmpgt_epi16(sum_r3_lo, two), three),
            );
            let sum_r3_hi = _mm256_sub_epi16(
                sum_r3_hi,
                _mm256_and_si256(_mm256_cmpgt_epi16(sum_r3_hi, two), three),
            );

            // Pack result: r32 | (r3 << 5)
            let result_lo = _mm256_or_si256(sum_r32_lo, _mm256_slli_epi16(sum_r3_lo, 5));
            let result_hi = _mm256_or_si256(sum_r32_hi, _mm256_slli_epi16(sum_r3_hi, 5));

            // Pack 16-bit back to 8-bit
            let result = _mm256_packus_epi16(result_lo, result_hi);

            // Fix lane ordering from packus (swaps middle lanes)
            let result = _mm256_permute4x64_epi64(result, 0b11011000);

            // Store result
            _mm256_storeu_si256(target_ptr, result);
        }
    }

    // Handle remainder with scalar
    if remainder > 0 {
        let start = chunks * 32;
        fma_scalar_packed_batch_scalar(&mut target[start..], &a[start..], k);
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
    /// Swap resonance between two cells (budget-preserving)
    Swap {
        cell_a: CellCoord,
        cell_b: CellCoord,
    },
    /// Multiply cell by scalar (cell *= scalar mod 96)
    Mul { cell: CellCoord, scalar: u8 },
    /// Transfer amount from source to target (budget-preserving)
    /// source -= amount, target += amount (mod 96)
    Transfer {
        source: CellCoord,
        target: CellCoord,
        amount: i8,
    },
    /// No operation (useful for padding/alignment)
    NoOp,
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
            BoundaryMutation::Swap { cell_a, cell_b } => {
                let val_a = boundary.get(cell_a);
                let val_b = boundary.get(cell_b);
                boundary.set(cell_a, val_b);
                boundary.set(cell_b, val_a);
            }
            BoundaryMutation::Mul { cell, scalar } => {
                let current = boundary.get(cell).value();
                let new_val = (current * scalar as u64) % RESONANCE_COUNT;
                boundary.set(cell, Res96::new(new_val));
            }
            BoundaryMutation::Transfer {
                source,
                target,
                amount,
            } => {
                let src_val = boundary.get(source).value() as i32;
                let tgt_val = boundary.get(target).value() as i32;
                let new_src = (src_val - amount as i32).rem_euclid(96) as u64;
                let new_tgt = (tgt_val + amount as i32).rem_euclid(96) as u64;
                boundary.set(source, Res96::new(new_src));
                boundary.set(target, Res96::new(new_tgt));
            }
            BoundaryMutation::NoOp => {
                // No operation
            }
        }
    }

    /// Check if this mutation preserves the total budget.
    ///
    /// Budget-preserving mutations maintain the sum of signed budgets
    /// across all cells.
    #[must_use]
    pub const fn is_conserving(&self) -> bool {
        matches!(
            self,
            BoundaryMutation::Swap { .. }
                | BoundaryMutation::Transfer { .. }
                | BoundaryMutation::Mirror { .. }
                | BoundaryMutation::NoOp
        )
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
    ConservationViolation { expected: i64, actual: i64 },
    /// Cell range out of bounds
    OutOfBounds { index: u32 },
    /// Compensation overflow - budget delta too large for compensator region
    CompensationOverflow { remaining: i64 },
    /// Unsupported operation attempted
    UnsupportedOperation {
        /// Description of the unsupported operation
        operation: &'static str,
    },
}

/// Result type for execution operations
pub type ExecutionResult<T> = Result<T, ExecutionError>;

impl ExecutionError {
    /// Log this error with appropriate tracing level
    #[cfg(feature = "tracing")]
    pub fn log(&self) {
        match self {
            ExecutionError::ConservationViolation { expected, actual } => {
                tracing::error!(
                    expected_budget = %expected,
                    actual_budget = %actual,
                    delta = %(actual - expected),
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
            ExecutionError::UnsupportedOperation { operation } => {
                tracing::error!(
                    operation = %operation,
                    "Unsupported operation"
                );
            }
        }
    }
}

// ============================================================================
// Resonance Codec: Optimal Base-96 Encoding
// ============================================================================

/// Constants derived from representation theory for optimal encoding
///
/// The resonance space ℤ₉₆ admits a CRT decomposition: ℤ₉₆ ≅ ℤ₃₂ × ℤ₃
/// This enables efficient base-96 encoding with ~6.585 bits per cell.
pub mod codec_constants {
    /// Bits of information per resonance cell: log₂(96) ≈ 6.585
    pub const BITS_PER_CELL: f64 = 6.584962500721156;

    /// Fundamental encoding quantum: 12 bytes input
    /// Chosen because 12 × 8 = 96 bits aligns with the resonance count.
    pub const QUANTUM_BYTES: usize = 12;

    /// Cells required for one quantum: 15 cells output
    /// Capacity: 15 × 6.585 = 98.78 bits > 96 bits input
    /// Efficiency: 96 / 98.78 = 97.2%
    pub const QUANTUM_CELLS: usize = 15;

    /// Calculate number of cells needed to encode n bytes
    ///
    /// Uses the quantum: ⌈n / 12⌉ × 15 cells
    #[inline]
    #[must_use]
    #[allow(clippy::manual_div_ceil)] // div_ceil is not const fn in stable Rust
    pub const fn cells_for_bytes(n: usize) -> usize {
        // ⌈n / 12⌉ × 15
        ((n + QUANTUM_BYTES - 1) / QUANTUM_BYTES) * QUANTUM_CELLS
    }

    /// Calculate number of bytes that fit in n cells
    ///
    /// Uses the quantum: ⌊n / 15⌋ × 12 bytes
    #[inline]
    #[must_use]
    pub const fn bytes_for_cells(n: usize) -> usize {
        // ⌊n / 15⌋ × 12
        (n / QUANTUM_CELLS) * QUANTUM_BYTES
    }

    /// Maximum bytes per sector: ⌊4096 / 15⌋ × 12 = 3,276 bytes
    pub const MAX_BYTES_PER_SECTOR: usize = bytes_for_cells(super::CELLS_PER_SECTOR);

    /// Maximum bytes per boundary: 3 sectors × 3,276 = 9,828 bytes
    pub const MAX_BYTES_PER_BOUNDARY: usize = MAX_BYTES_PER_SECTOR * 3;
}

/// Resonance Codec - Optimal base-96 encoding for the Computational Cosmos
///
/// Encodes arbitrary byte data into resonance cells using the full 96-state
/// space, achieving ~6.585 bits per cell (vs 1 bit with naive binary encoding).
///
/// # Representation Theory
///
/// The codec exploits the CRT decomposition ℤ₉₆ ≅ ℤ₃₂ × ℤ₃:
/// - Each byte sequence is treated as a base-256 number
/// - Converted to base-96 representation
/// - Each digit stored in one packed CRT cell
///
/// # Encoding Quantum
///
/// The fundamental unit is 12 bytes → 15 cells:
/// - 12 bytes = 96 bits of input
/// - 15 cells × 6.585 bits = 98.78 bits of capacity
/// - Efficiency: 97.2%
///
/// # Example
///
/// ```no_run
/// use atlas_runtime::{ResonanceCodec, PackedTrialitySector, codec_constants};
///
/// let data = vec![0xDE, 0xAD, 0xBE, 0xEF];
/// let mut sector = PackedTrialitySector::new_zero();
///
/// let cells_written = ResonanceCodec::encode(&data, &mut sector, 0);
/// let decoded = ResonanceCodec::decode(&sector, 0, data.len());
///
/// assert_eq!(data, decoded);
/// ```
pub struct ResonanceCodec;

impl ResonanceCodec {
    /// Encode bytes into a packed triality sector
    ///
    /// Returns the number of cells written.
    /// Internally uses optimal implementation (SIMD when available).
    ///
    /// # Arguments
    /// * `data` - Byte slice to encode
    /// * `sector` - Target packed triality sector
    /// * `offset` - Starting cell index within sector
    ///
    /// # Panics
    /// Panics if `offset + cells_for_bytes(data.len()) > CELLS_PER_SECTOR`
    pub fn encode(data: &[u8], sector: &mut PackedTrialitySector, offset: usize) -> usize {
        if data.is_empty() {
            return 0;
        }

        let cells_needed = codec_constants::cells_for_bytes(data.len());
        assert!(
            offset + cells_needed <= CELLS_PER_SECTOR,
            "Encoding would overflow sector: offset={}, cells_needed={}, sector_size={}",
            offset,
            cells_needed,
            CELLS_PER_SECTOR
        );

        // Process full quanta
        let full_quanta = data.len() / codec_constants::QUANTUM_BYTES;
        let remainder = data.len() % codec_constants::QUANTUM_BYTES;

        let mut cell_idx = offset;

        // Encode full 12-byte quanta
        for i in 0..full_quanta {
            let start = i * codec_constants::QUANTUM_BYTES;
            let chunk: [u8; 12] = data[start..start + 12].try_into().unwrap();
            let mut cells = [ResCRTPacked::ZERO; 15];
            encode_quantum(&chunk, &mut cells);

            for (j, &cell) in cells.iter().enumerate() {
                sector.set(cell_idx + j, cell);
            }
            cell_idx += codec_constants::QUANTUM_CELLS;
        }

        // Encode remainder (if any)
        if remainder > 0 {
            let mut padded = [0u8; 12];
            padded[..remainder]
                .copy_from_slice(&data[full_quanta * codec_constants::QUANTUM_BYTES..]);
            let mut cells = [ResCRTPacked::ZERO; 15];
            encode_quantum(&padded, &mut cells);

            for (j, &cell) in cells.iter().enumerate() {
                sector.set(cell_idx + j, cell);
            }
        }

        cells_needed
    }

    /// Decode cells back to bytes
    ///
    /// # Arguments
    /// * `sector` - Source packed triality sector
    /// * `offset` - Starting cell index within sector
    /// * `byte_len` - Number of bytes to decode
    ///
    /// # Returns
    /// Vector containing the decoded bytes
    pub fn decode(sector: &PackedTrialitySector, offset: usize, byte_len: usize) -> Vec<u8> {
        let mut result = vec![0u8; byte_len];
        Self::decode_into(sector, offset, &mut result);
        result
    }

    /// Decode cells from a sector into caller-provided buffer
    ///
    /// This is the zero-allocation decode interface. The caller provides
    /// a buffer of the exact size needed.
    ///
    /// # Arguments
    /// * `sector` - Source packed triality sector
    /// * `offset` - Starting cell index within sector
    /// * `output` - Destination buffer (must be sized for expected bytes)
    ///
    /// # Returns
    /// Number of bytes written to output
    pub fn decode_into(sector: &PackedTrialitySector, offset: usize, output: &mut [u8]) -> usize {
        let byte_len = output.len();
        if byte_len == 0 {
            return 0;
        }

        // Process full quanta
        let full_quanta = byte_len / codec_constants::QUANTUM_BYTES;
        let remainder = byte_len % codec_constants::QUANTUM_BYTES;

        let mut cell_idx = offset;
        let mut out_idx = 0;

        // Decode full 12-byte quanta
        for _ in 0..full_quanta {
            let mut cells = [ResCRTPacked::ZERO; 15];
            for (j, cell) in cells.iter_mut().enumerate() {
                *cell = sector.get(cell_idx + j);
            }
            cell_idx += codec_constants::QUANTUM_CELLS;

            let mut quantum_output = [0u8; 12];
            decode_quantum(&cells, &mut quantum_output);
            output[out_idx..out_idx + 12].copy_from_slice(&quantum_output);
            out_idx += 12;
        }

        // Decode remainder (if any)
        if remainder > 0 {
            let mut cells = [ResCRTPacked::ZERO; 15];
            for (j, cell) in cells.iter_mut().enumerate() {
                *cell = sector.get(cell_idx + j);
            }

            let mut quantum_output = [0u8; 12];
            decode_quantum(&cells, &mut quantum_output);
            output[out_idx..out_idx + remainder].copy_from_slice(&quantum_output[..remainder]);
            out_idx += remainder;
        }

        out_idx
    }

    /// Encode data into the full boundary using all 3 triality sectors
    ///
    /// Data is distributed across V, S, C sectors for maximum capacity.
    /// Returns the number of bytes encoded.
    ///
    /// # Maximum Capacity
    /// - Per sector: 3,276 bytes
    /// - Full boundary: 9,828 bytes
    pub fn encode_boundary(data: &[u8], boundary: &mut PackedToroidalBoundary) -> usize {
        let sector_capacity = codec_constants::MAX_BYTES_PER_SECTOR;
        let total_capacity = codec_constants::MAX_BYTES_PER_BOUNDARY;

        // Truncate to max capacity
        let bytes_to_encode = data.len().min(total_capacity);
        let data = &data[..bytes_to_encode];

        // Split data across sectors (each sector gets at most sector_capacity)
        let v_end = sector_capacity.min(data.len());
        let s_end = (sector_capacity * 2).min(data.len());

        let data_v = &data[..v_end];
        let data_s = &data[v_end..s_end];
        let data_c = &data[s_end..];

        let (v, s, c) = boundary.sectors_mut();

        if !data_v.is_empty() {
            Self::encode(data_v, v, 0);
        }
        if !data_s.is_empty() {
            Self::encode(data_s, s, 0);
        }
        if !data_c.is_empty() {
            Self::encode(data_c, c, 0);
        }

        bytes_to_encode
    }

    /// Decode the full boundary back to bytes
    ///
    /// # Arguments
    /// * `boundary` - Source packed toroidal boundary
    /// * `byte_len` - Total number of bytes to decode
    pub fn decode_boundary(boundary: &PackedToroidalBoundary, byte_len: usize) -> Vec<u8> {
        let mut result = vec![0u8; byte_len];
        Self::decode_boundary_into(boundary, &mut result);
        result
    }

    /// Decode the full boundary into caller-provided buffer
    ///
    /// This is the zero-allocation decode interface for boundaries.
    /// The caller provides a buffer of the exact size needed.
    ///
    /// # Arguments
    /// * `boundary` - Source packed toroidal boundary
    /// * `output` - Destination buffer (must be sized for expected bytes)
    ///
    /// # Returns
    /// Number of bytes written to output
    pub fn decode_boundary_into(boundary: &PackedToroidalBoundary, output: &mut [u8]) -> usize {
        let byte_len = output.len();
        if byte_len == 0 {
            return 0;
        }

        let sector_capacity = codec_constants::MAX_BYTES_PER_SECTOR;
        let mut out_idx = 0;

        // Decode from sector V
        let v_bytes = byte_len.min(sector_capacity);
        if v_bytes > 0 {
            Self::decode_into(
                boundary.sector_v(),
                0,
                &mut output[out_idx..out_idx + v_bytes],
            );
            out_idx += v_bytes;
        }

        // Decode from sector S
        let remaining = byte_len.saturating_sub(sector_capacity);
        let s_bytes = remaining.min(sector_capacity);
        if s_bytes > 0 {
            Self::decode_into(
                boundary.sector_s(),
                0,
                &mut output[out_idx..out_idx + s_bytes],
            );
            out_idx += s_bytes;
        }

        // Decode from sector C
        let remaining = remaining.saturating_sub(sector_capacity);
        let c_bytes = remaining.min(sector_capacity);
        if c_bytes > 0 {
            Self::decode_into(
                boundary.sector_c(),
                0,
                &mut output[out_idx..out_idx + c_bytes],
            );
            out_idx += c_bytes;
        }

        out_idx
    }
}

/// Encode 12 bytes into 15 packed CRT cells (internal implementation)
///
/// Uses Horner's method for base-96 conversion with magic division
/// (5-10× faster than u128 native division).
#[inline]
fn encode_quantum(input: &[u8; 12], output: &mut [ResCRTPacked; 15]) {
    use compute::crt::extract_digit96_fast;

    // Interpret input as 96-bit little-endian integer
    let mut value = u128::from_le_bytes([
        input[0], input[1], input[2], input[3], input[4], input[5], input[6], input[7], input[8],
        input[9], input[10], input[11], 0, 0, 0, 0,
    ]);

    // Convert to base-96 representation using magic division
    for cell in output.iter_mut() {
        let digit = extract_digit96_fast(&mut value);
        *cell = ResCRTPacked::from_val(digit as u32);
    }
}

/// Decode 15 packed CRT cells back to 12 bytes (internal implementation)
///
/// Uses Horner's method for base-96 to binary conversion.
#[inline]
fn decode_quantum(input: &[ResCRTPacked; 15], output: &mut [u8; 12]) {
    // Horner's method: accumulate in base-96
    let mut value: u128 = 0;
    for &cell in input.iter().rev() {
        value = value * 96 + cell.to_val() as u128;
    }

    let bytes = value.to_le_bytes();
    output.copy_from_slice(&bytes[..12]);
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
            expected: 100,
            actual: 95,
        };
        err.log(); // Should not panic

        let err2 = ExecutionError::OutOfBounds { index: 12288 };
        err2.log(); // Should not panic

        let err3 = ExecutionError::CompensationOverflow { remaining: 1000 };
        err3.log(); // Should not panic

        // Note: This test works with or without an active subscriber
        // The log() methods use tracing macros that are no-ops without a subscriber
    }

    // ========================================================================
    // Branchless Modular Arithmetic Tests (Phase 8)
    // ========================================================================

    #[test]
    fn test_mod96_add() {
        // Basic addition
        assert_eq!(mod96_add(10, 20), 30);
        assert_eq!(mod96_add(0, 0), 0);
        assert_eq!(mod96_add(0, 95), 95);

        // Wrap-around
        assert_eq!(mod96_add(50, 50), 4); // 100 - 96 = 4
        assert_eq!(mod96_add(95, 1), 0);
        assert_eq!(mod96_add(95, 95), 94); // 190 - 96 = 94

        // Exhaustive check for all pairs in range
        for a in 0..96u64 {
            for b in 0..96u64 {
                let expected = (a + b) % 96;
                let actual = mod96_add(a, b);
                assert_eq!(
                    actual, expected,
                    "mod96_add({}, {}) = {} but expected {}",
                    a, b, actual, expected
                );
            }
        }
    }

    #[test]
    fn test_mod96_sub() {
        // Basic subtraction
        assert_eq!(mod96_sub(30, 10), 20);
        assert_eq!(mod96_sub(50, 0), 50);
        assert_eq!(mod96_sub(0, 0), 0);

        // Wrap-around (negative result)
        assert_eq!(mod96_sub(10, 30), 76); // 10 - 30 + 96 = 76
        assert_eq!(mod96_sub(0, 1), 95);
        assert_eq!(mod96_sub(0, 95), 1);

        // Exhaustive check
        for a in 0..96u64 {
            for b in 0..96u64 {
                let expected = ((a as i64 - b as i64).rem_euclid(96)) as u64;
                let actual = mod96_sub(a, b);
                assert_eq!(
                    actual, expected,
                    "mod96_sub({}, {}) = {} but expected {}",
                    a, b, actual, expected
                );
            }
        }
    }

    #[test]
    fn test_mod96_mirror() {
        // Mirror is (96 - x) mod 96
        assert_eq!(mod96_mirror(0), 0); // 96 - 0 = 96 ≡ 0 (mod 96)
        assert_eq!(mod96_mirror(95), 1); // 96 - 95 = 1
        assert_eq!(mod96_mirror(47), 49); // 96 - 47 = 49
        assert_eq!(mod96_mirror(48), 48); // 96 - 48 = 48
        assert_eq!(mod96_mirror(10), 86); // 96 - 10 = 86

        // Exhaustive check
        for x in 0..96u64 {
            let expected = (96 - x) % 96;
            assert_eq!(mod96_mirror(x), expected);
        }
    }

    #[test]
    fn test_mod96_mul() {
        // Basic multiplication
        assert_eq!(mod96_mul(5, 7), 35);
        assert_eq!(mod96_mul(0, 50), 0);
        assert_eq!(mod96_mul(50, 0), 0);
        assert_eq!(mod96_mul(1, 95), 95);

        // Wrap-around
        assert_eq!(mod96_mul(10, 10), 4); // 100 % 96 = 4
        assert_eq!(mod96_mul(12, 8), 0); // 96 % 96 = 0

        // Exhaustive check for all pairs
        for a in 0..96u64 {
            for b in 0..96u64 {
                let expected = (a * b) % 96;
                let actual = mod96_mul(a, b);
                assert_eq!(
                    actual, expected,
                    "mod96_mul({}, {}) = {} but expected {}",
                    a, b, actual, expected
                );
            }
        }
    }

    #[test]
    fn test_branchless_mutation_equivalence() {
        // Test that branchless mutations produce same results as original
        let mut boundary_orig = ToroidalBoundary::new_test();
        let mut boundary_branchless = ToroidalBoundary::new_test();

        // Initialize with some test values
        for i in 0..100 {
            let cell = CellCoord::from_index(i);
            let val = Res96::new((i as u64 * 17 + 5) % 96);
            boundary_orig.set(cell, val);
            boundary_branchless.set(cell, val);
        }

        // Test Set
        let set_mut = BoundaryMutation::Set {
            cell: CellCoord::from_index(10),
            value: Res96::new(42),
        };
        apply_mutation_to_sector_slice(&mut boundary_orig.sectors[0].cells, &set_mut, 0);
        apply_mutation_to_sector_branchless(&mut boundary_branchless.sectors[0].cells, &set_mut, 0);
        assert_eq!(
            boundary_orig.get(CellCoord::from_index(10)),
            boundary_branchless.get(CellCoord::from_index(10))
        );

        // Test Add
        let add_mut = BoundaryMutation::Add {
            cell: CellCoord::from_index(20),
            delta: 50,
        };
        apply_mutation_to_sector_slice(&mut boundary_orig.sectors[0].cells, &add_mut, 0);
        apply_mutation_to_sector_branchless(&mut boundary_branchless.sectors[0].cells, &add_mut, 0);
        assert_eq!(
            boundary_orig.get(CellCoord::from_index(20)),
            boundary_branchless.get(CellCoord::from_index(20))
        );

        // Test Mirror
        let mirror_mut = BoundaryMutation::Mirror {
            cell: CellCoord::from_index(30),
        };
        apply_mutation_to_sector_slice(&mut boundary_orig.sectors[0].cells, &mirror_mut, 0);
        apply_mutation_to_sector_branchless(
            &mut boundary_branchless.sectors[0].cells,
            &mirror_mut,
            0,
        );
        assert_eq!(
            boundary_orig.get(CellCoord::from_index(30)),
            boundary_branchless.get(CellCoord::from_index(30))
        );

        // Test AddFrom
        let addfrom_mut = BoundaryMutation::AddFrom {
            source: CellCoord::from_index(5),
            target: CellCoord::from_index(40),
        };
        apply_mutation_to_sector_slice(&mut boundary_orig.sectors[0].cells, &addfrom_mut, 0);
        apply_mutation_to_sector_branchless(
            &mut boundary_branchless.sectors[0].cells,
            &addfrom_mut,
            0,
        );
        assert_eq!(
            boundary_orig.get(CellCoord::from_index(40)),
            boundary_branchless.get(CellCoord::from_index(40))
        );

        // Test MulFrom
        let mulfrom_mut = BoundaryMutation::MulFrom {
            source: CellCoord::from_index(3),
            target: CellCoord::from_index(50),
        };
        apply_mutation_to_sector_slice(&mut boundary_orig.sectors[0].cells, &mulfrom_mut, 0);
        apply_mutation_to_sector_branchless(
            &mut boundary_branchless.sectors[0].cells,
            &mulfrom_mut,
            0,
        );
        assert_eq!(
            boundary_orig.get(CellCoord::from_index(50)),
            boundary_branchless.get(CellCoord::from_index(50))
        );

        // Test FMA
        let fma_mut = BoundaryMutation::Fma {
            a: CellCoord::from_index(1),
            b: CellCoord::from_index(2),
            target: CellCoord::from_index(60),
        };
        apply_mutation_to_sector_slice(&mut boundary_orig.sectors[0].cells, &fma_mut, 0);
        apply_mutation_to_sector_branchless(&mut boundary_branchless.sectors[0].cells, &fma_mut, 0);
        assert_eq!(
            boundary_orig.get(CellCoord::from_index(60)),
            boundary_branchless.get(CellCoord::from_index(60))
        );
    }

    // ============================================================================
    // Resonance Codec Tests
    // ============================================================================

    #[test]
    fn test_quantum_roundtrip() {
        let input = [
            0xDE, 0xAD, 0xBE, 0xEF, 0xCA, 0xFE, 0xBA, 0xBE, 0x12, 0x34, 0x56, 0x78,
        ];
        let mut cells = [ResCRTPacked::ZERO; 15];
        let mut output = [0u8; 12];

        encode_quantum(&input, &mut cells);
        decode_quantum(&cells, &mut output);

        assert_eq!(input, output);
    }

    #[test]
    fn test_quantum_all_zeros() {
        let input = [0u8; 12];
        let mut cells = [ResCRTPacked::ZERO; 15];
        let mut output = [0u8; 12];

        encode_quantum(&input, &mut cells);
        decode_quantum(&cells, &mut output);

        assert_eq!(input, output);
    }

    #[test]
    fn test_quantum_all_ones() {
        let input = [0xFF; 12];
        let mut cells = [ResCRTPacked::ZERO; 15];
        let mut output = [0u8; 12];

        encode_quantum(&input, &mut cells);
        decode_quantum(&cells, &mut output);

        assert_eq!(input, output);
    }

    #[test]
    fn test_codec_sector_roundtrip() {
        let data = vec![0xAB; 1000]; // 1KB of test data
        let mut sector = PackedTrialitySector::new_zero();

        let cells_written = ResonanceCodec::encode(&data, &mut sector, 0);
        let decoded = ResonanceCodec::decode(&sector, 0, data.len());

        assert_eq!(data, decoded);
        assert_eq!(cells_written, codec_constants::cells_for_bytes(1000));
    }

    #[test]
    fn test_codec_boundary_roundtrip() {
        let data = vec![0x42; 8000]; // 8KB of test data
        let mut boundary = PackedToroidalBoundary::new_zero();

        let bytes_encoded = ResonanceCodec::encode_boundary(&data, &mut boundary);
        let decoded = ResonanceCodec::decode_boundary(&boundary, data.len());

        assert_eq!(bytes_encoded, 8000);
        assert_eq!(data, decoded);
    }

    #[test]
    fn test_codec_empty_input() {
        let data: Vec<u8> = vec![];
        let mut sector = PackedTrialitySector::new_zero();
        let cells = ResonanceCodec::encode(&data, &mut sector, 0);
        assert_eq!(cells, 0);

        let decoded = ResonanceCodec::decode(&sector, 0, 0);
        assert!(decoded.is_empty());
    }

    #[test]
    fn test_codec_partial_quantum() {
        // Less than 12 bytes should still work
        let data = vec![0x01, 0x02, 0x03, 0x04, 0x05];
        let mut sector = PackedTrialitySector::new_zero();

        ResonanceCodec::encode(&data, &mut sector, 0);
        let decoded = ResonanceCodec::decode(&sector, 0, 5);

        assert_eq!(data, decoded);
    }

    #[test]
    fn test_codec_all_byte_values() {
        // Ensure all 256 byte values encode/decode correctly
        let data: Vec<u8> = (0..=255).collect();
        let mut sector = PackedTrialitySector::new_zero();

        ResonanceCodec::encode(&data, &mut sector, 0);
        let decoded = ResonanceCodec::decode(&sector, 0, 256);

        assert_eq!(data, decoded);
    }

    #[test]
    fn test_codec_multiple_quanta() {
        // Test exact multiple of quantum size (12 bytes)
        let data: Vec<u8> = (0..36).collect(); // 3 quanta = 36 bytes
        let mut sector = PackedTrialitySector::new_zero();

        let cells = ResonanceCodec::encode(&data, &mut sector, 0);
        let decoded = ResonanceCodec::decode(&sector, 0, 36);

        assert_eq!(data, decoded);
        assert_eq!(cells, 45); // 3 quanta × 15 cells = 45
    }

    #[test]
    fn test_codec_constants() {
        // Verify codec constants are consistent
        assert_eq!(codec_constants::QUANTUM_BYTES, 12);
        assert_eq!(codec_constants::QUANTUM_CELLS, 15);

        // Verify cells_for_bytes
        assert_eq!(codec_constants::cells_for_bytes(0), 0);
        assert_eq!(codec_constants::cells_for_bytes(1), 15);
        assert_eq!(codec_constants::cells_for_bytes(12), 15);
        assert_eq!(codec_constants::cells_for_bytes(13), 30);
        assert_eq!(codec_constants::cells_for_bytes(24), 30);
        assert_eq!(codec_constants::cells_for_bytes(25), 45);

        // Verify bytes_for_cells
        assert_eq!(codec_constants::bytes_for_cells(0), 0);
        assert_eq!(codec_constants::bytes_for_cells(14), 0);
        assert_eq!(codec_constants::bytes_for_cells(15), 12);
        assert_eq!(codec_constants::bytes_for_cells(29), 12);
        assert_eq!(codec_constants::bytes_for_cells(30), 24);
    }

    #[test]
    fn test_codec_max_capacity() {
        // Verify max capacity constants
        assert_eq!(codec_constants::MAX_BYTES_PER_SECTOR, 3276);
        assert_eq!(codec_constants::MAX_BYTES_PER_BOUNDARY, 9828);
    }

    #[test]
    fn test_codec_with_offset() {
        let data = vec![0x55; 24]; // 2 quanta
        let mut sector = PackedTrialitySector::new_zero();

        // Encode at offset 100
        ResonanceCodec::encode(&data, &mut sector, 100);
        let decoded = ResonanceCodec::decode(&sector, 100, 24);

        assert_eq!(data, decoded);
    }

    #[test]
    fn test_codec_cross_sector_boundary() {
        // Fill the entire boundary across all 3 sectors
        let data: Vec<u8> = (0..9000).map(|i| (i % 256) as u8).collect();
        let mut boundary = PackedToroidalBoundary::new_zero();

        let bytes_encoded = ResonanceCodec::encode_boundary(&data, &mut boundary);
        let decoded = ResonanceCodec::decode_boundary(&boundary, data.len());

        assert_eq!(bytes_encoded, 9000);
        assert_eq!(data, decoded);
    }

    #[test]
    fn test_codec_boundary_capacity_limit() {
        // Try to encode more than boundary capacity
        let data = vec![0xAA; 15000]; // More than MAX_BYTES_PER_BOUNDARY
        let mut boundary = PackedToroidalBoundary::new_zero();

        let bytes_encoded = ResonanceCodec::encode_boundary(&data, &mut boundary);

        // Should only encode up to capacity
        assert_eq!(bytes_encoded, codec_constants::MAX_BYTES_PER_BOUNDARY);
    }
}
