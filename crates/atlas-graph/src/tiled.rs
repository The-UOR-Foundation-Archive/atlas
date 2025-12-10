//! Tiled Virtual Operations
//!
//! This module provides tiled operation descriptors for virtual address spaces
//! larger than the physical boundary. Operations are decomposed into tiles that
//! fit within the physical boundary and can be executed via paging.
//!
//! # Architecture
//!
//! Virtual operations describe computations on large tensors:
//! - `TiledMatmul`: Matrix multiplication decomposed into tiles
//! - `TiledElementwise`: Element-wise operations on large vectors
//!
//! The `VirtualOp` trait defines how operations are scheduled and compiled:
//! - `schedule()` decomposes the operation into frames that fit in the physical boundary
//! - `compile_frame()` generates boundary mutations for a specific frame
//!
//! The actual execution is handled by cosmos-runtime's `PagingExecutor`.

use crate::ResonanceCoupling;
use atlas_core::boundary::{CellCoord, CellRange};
use atlas_core::generated::BOUNDARY_SIZE;
use atlas_core::r#virtual::{VirtualAddress, VirtualRange};

/// Maximum cells available for tiled operations (excluding compensators)
pub const USABLE_CELLS: u32 = BOUNDARY_SIZE - 256;

/// Tile size that fits comfortably in physical boundary
/// Uses roughly 1/3 of usable space for each of A, B, C tiles
pub const DEFAULT_TILE_SIZE: u32 = 64;

// ============================================================================
// VirtualOp Trait and Supporting Types
// ============================================================================

/// Configuration for scheduling tiled operations
#[derive(Clone, Copy, Debug)]
pub struct TileConfig {
    /// Size of each tile (in cells per dimension for 2D, total for 1D)
    pub tile_size: u32,
    /// Maximum physical cells to use per frame
    pub max_cells_per_frame: u32,
}

impl Default for TileConfig {
    fn default() -> Self {
        Self {
            tile_size: DEFAULT_TILE_SIZE,
            max_cells_per_frame: USABLE_CELLS,
        }
    }
}

/// A frame of execution - represents work that fits in the physical boundary
#[derive(Clone, Debug)]
pub struct VirtualFrame {
    /// Frame sequence number
    pub sequence: u32,
    /// Virtual-to-physical input mappings
    pub inputs: Vec<(VirtualRange, CellRange)>,
    /// Virtual-to-physical output mappings
    pub outputs: Vec<(VirtualRange, CellRange)>,
    /// Operation metadata (indices for matmul tiles, etc.)
    pub metadata: FrameMetadata,
}

/// Metadata for a frame describing what operation to perform
#[derive(Clone, Debug)]
pub enum FrameMetadata {
    /// Matrix multiply-accumulate frame
    MatmulAccum {
        /// Tile indices (mi, ki, ni)
        tile_indices: (u64, u64, u64),
        /// Actual dimensions of tiles
        a_rows: u64,
        a_cols: u64,
        b_cols: u64,
        /// Tile size used for physical layout
        tile_size: u32,
    },
    /// Element-wise operation frame
    Elementwise {
        /// Tile index
        tile_index: u64,
        /// Element count in this tile
        count: u64,
        /// The coupling operation
        coupling: ResonanceCoupling,
        /// Tile size used for physical layout
        tile_size: u32,
        /// Whether this is a binary operation
        is_binary: bool,
    },
    /// Initialize output to zero
    ZeroInit {
        /// Cell range to zero
        range: CellRange,
    },
}

/// A sequence of frames for a virtual operation
#[derive(Clone, Debug)]
pub struct VirtualFrameSequence {
    /// Name of the operation
    pub name: String,
    /// Frames to execute in order
    pub frames: Vec<VirtualFrame>,
}

impl VirtualFrameSequence {
    /// Create a new empty frame sequence
    pub fn new(name: impl Into<String>) -> Self {
        Self {
            name: name.into(),
            frames: Vec::new(),
        }
    }

    /// Add a frame
    pub fn push(&mut self, frame: VirtualFrame) {
        self.frames.push(frame);
    }

    /// Number of frames
    pub fn len(&self) -> usize {
        self.frames.len()
    }

    /// Check if empty
    pub fn is_empty(&self) -> bool {
        self.frames.is_empty()
    }
}

/// Compiled boundary mutations for a frame
#[derive(Clone, Debug)]
pub struct CompiledFrame {
    /// Frame name
    pub name: String,
    /// Mutations to apply
    pub mutations: Vec<BoundaryMutation>,
    /// Input ranges
    pub inputs: Vec<(String, CellRange)>,
    /// Output ranges
    pub outputs: Vec<(String, CellRange)>,
}

/// Boundary mutation (matching cosmos-runtime's type)
#[derive(Clone, Copy, Debug)]
pub enum BoundaryMutation {
    /// Set cell to value
    Set {
        cell: CellCoord,
        value: atlas_core::generated::Res96,
    },
    /// Fused multiply-add: target += a * b (mod 96)
    Fma {
        a: CellCoord,
        b: CellCoord,
        target: CellCoord,
    },
    /// Add source to target
    AddFrom {
        source: CellCoord,
        target: CellCoord,
    },
    /// Multiply source to target
    MulFrom {
        source: CellCoord,
        target: CellCoord,
    },
    /// Subtract source from target
    SubFrom {
        source: CellCoord,
        target: CellCoord,
    },
    /// Copy from source to target
    Copy { from: CellCoord, to: CellCoord },
}

/// Trait for virtual operations that can be scheduled and compiled
///
/// A VirtualOp represents an operation on data larger than the physical boundary.
/// It can be decomposed into frames (schedule) and each frame can be compiled
/// to boundary mutations (compile_frame).
pub trait VirtualOp {
    /// Decompose the operation into frames that fit in the physical boundary
    fn schedule(&self, config: &TileConfig) -> VirtualFrameSequence;

    /// Compile a single frame to boundary mutations
    ///
    /// This generates the actual mutations to apply to the physical boundary
    /// after input data has been loaded.
    fn compile_frame(&self, frame: &VirtualFrame) -> CompiledFrame;

    /// Total number of virtual cells required by this operation
    fn total_cells(&self) -> u64;

    /// Operation name for debugging
    fn name(&self) -> &str;
}

/// A tiled matrix multiplication: C = A * B
///
/// Matrices are stored in row-major order in virtual address space.
/// The operation is decomposed into tiles of size `tile_size x tile_size`.
#[derive(Clone, Debug)]
pub struct TiledMatmul {
    /// Rows in A and C
    pub m: u64,
    /// Columns in A, rows in B
    pub k: u64,
    /// Columns in B and C
    pub n: u64,
    /// Tile size for decomposition
    pub tile_size: u32,
    /// Virtual address of matrix A
    pub a_start: VirtualAddress,
    /// Virtual address of matrix B
    pub b_start: VirtualAddress,
    /// Virtual address of matrix C (output)
    pub c_start: VirtualAddress,
}

impl TiledMatmul {
    /// Create a new tiled matmul with default tile size
    pub fn new(m: u64, k: u64, n: u64) -> Self {
        Self::with_tile_size(m, k, n, DEFAULT_TILE_SIZE)
    }

    /// Create with custom tile size
    pub fn with_tile_size(m: u64, k: u64, n: u64, tile_size: u32) -> Self {
        // Default allocation: A at 0, B after A, C after B
        let a_size = m * k;
        let b_size = k * n;
        Self {
            m,
            k,
            n,
            tile_size,
            a_start: VirtualAddress::new(0),
            b_start: VirtualAddress::new(a_size),
            c_start: VirtualAddress::new(a_size + b_size),
        }
    }

    /// Set virtual addresses for matrices
    pub fn with_addresses(
        mut self,
        a: VirtualAddress,
        b: VirtualAddress,
        c: VirtualAddress,
    ) -> Self {
        self.a_start = a;
        self.b_start = b;
        self.c_start = c;
        self
    }

    /// Total cells for matrix A
    pub fn a_size(&self) -> u64 {
        self.m * self.k
    }

    /// Total cells for matrix B
    pub fn b_size(&self) -> u64 {
        self.k * self.n
    }

    /// Total cells for matrix C
    pub fn c_size(&self) -> u64 {
        self.m * self.n
    }

    /// Total virtual cells needed
    pub fn total_cells(&self) -> u64 {
        self.a_size() + self.b_size() + self.c_size()
    }

    /// Number of tiles in M dimension
    pub fn m_tiles(&self) -> u64 {
        self.m.div_ceil(self.tile_size as u64)
    }

    /// Number of tiles in K dimension
    pub fn k_tiles(&self) -> u64 {
        self.k.div_ceil(self.tile_size as u64)
    }

    /// Number of tiles in N dimension
    pub fn n_tiles(&self) -> u64 {
        self.n.div_ceil(self.tile_size as u64)
    }

    /// Total number of tile operations (outer product tiles)
    pub fn tile_count(&self) -> u64 {
        self.m_tiles() * self.k_tiles() * self.n_tiles()
    }

    /// Get virtual range for a tile of A at (mi, ki)
    pub fn a_tile(&self, mi: u64, ki: u64) -> TileDescriptor {
        let row_start = mi * self.tile_size as u64;
        let col_start = ki * self.tile_size as u64;
        let rows = if row_start >= self.m {
            0
        } else {
            ((row_start + self.tile_size as u64).min(self.m)) - row_start
        };
        let cols = if col_start >= self.k {
            0
        } else {
            ((col_start + self.tile_size as u64).min(self.k)) - col_start
        };

        TileDescriptor {
            start: self.a_start.add(row_start * self.k + col_start),
            rows,
            cols,
            stride: self.k,
        }
    }

    /// Get virtual range for a tile of B at (ki, ni)
    pub fn b_tile(&self, ki: u64, ni: u64) -> TileDescriptor {
        let row_start = ki * self.tile_size as u64;
        let col_start = ni * self.tile_size as u64;
        let rows = if row_start >= self.k {
            0
        } else {
            ((row_start + self.tile_size as u64).min(self.k)) - row_start
        };
        let cols = if col_start >= self.n {
            0
        } else {
            ((col_start + self.tile_size as u64).min(self.n)) - col_start
        };

        TileDescriptor {
            start: self.b_start.add(row_start * self.n + col_start),
            rows,
            cols,
            stride: self.n,
        }
    }

    /// Get virtual range for a tile of C at (mi, ni)
    pub fn c_tile(&self, mi: u64, ni: u64) -> TileDescriptor {
        let row_start = mi * self.tile_size as u64;
        let col_start = ni * self.tile_size as u64;
        let rows = if row_start >= self.m {
            0
        } else {
            ((row_start + self.tile_size as u64).min(self.m)) - row_start
        };
        let cols = if col_start >= self.n {
            0
        } else {
            ((col_start + self.tile_size as u64).min(self.n)) - col_start
        };

        TileDescriptor {
            start: self.c_start.add(row_start * self.n + col_start),
            rows,
            cols,
            stride: self.n,
        }
    }
}

/// Descriptor for a 2D tile in virtual memory
#[derive(Clone, Debug)]
pub struct TileDescriptor {
    /// Start address of the tile
    pub start: VirtualAddress,
    /// Number of rows
    pub rows: u64,
    /// Number of columns
    pub cols: u64,
    /// Stride (columns in the full matrix)
    pub stride: u64,
}

impl TileDescriptor {
    /// Total elements in this tile
    pub fn size(&self) -> u64 {
        self.rows * self.cols
    }

    /// Get the virtual address of element at (row, col)
    pub fn element(&self, row: u64, col: u64) -> VirtualAddress {
        self.start.add(row * self.stride + col)
    }

    /// Get virtual ranges for each row (non-contiguous access)
    pub fn row_ranges(&self) -> Vec<VirtualRange> {
        (0..self.rows)
            .map(|r| VirtualRange::new(self.element(r, 0), self.cols))
            .collect()
    }
}

/// A tiled element-wise operation on a large vector
///
/// The vector is processed in chunks that fit in the physical boundary.
#[derive(Clone, Debug)]
pub struct TiledElementwise {
    /// Total size of the vector
    pub size: u64,
    /// Virtual address of input A
    pub a_start: VirtualAddress,
    /// Virtual address of input B (for binary ops)
    pub b_start: Option<VirtualAddress>,
    /// Virtual address of output
    pub out_start: VirtualAddress,
    /// The coupling operation
    pub coupling: ResonanceCoupling,
    /// Elements per tile
    pub tile_size: u32,
}

impl TiledElementwise {
    /// Create a unary element-wise operation (e.g., negate)
    pub fn unary(size: u64, coupling: ResonanceCoupling) -> Self {
        Self {
            size,
            a_start: VirtualAddress::new(0),
            b_start: None,
            out_start: VirtualAddress::new(size),
            coupling,
            tile_size: USABLE_CELLS / 2, // Half for input, half for output
        }
    }

    /// Create a binary element-wise operation (e.g., add, mul)
    pub fn binary(size: u64, coupling: ResonanceCoupling) -> Self {
        Self {
            size,
            a_start: VirtualAddress::new(0),
            b_start: Some(VirtualAddress::new(size)),
            out_start: VirtualAddress::new(size * 2),
            coupling,
            tile_size: USABLE_CELLS / 3, // Third for each of A, B, out
        }
    }

    /// Set virtual addresses
    pub fn with_addresses(
        mut self,
        a: VirtualAddress,
        b: Option<VirtualAddress>,
        out: VirtualAddress,
    ) -> Self {
        self.a_start = a;
        self.b_start = b;
        self.out_start = out;
        self
    }

    /// Number of tiles needed
    pub fn tile_count(&self) -> u64 {
        self.size.div_ceil(self.tile_size as u64)
    }

    /// Get the range for tile i of input A
    pub fn a_tile(&self, i: u64) -> VirtualRange {
        self.a_tile_with_size(i, self.tile_size)
    }

    /// Get the range for tile i of input A with custom tile size
    pub fn a_tile_with_size(&self, i: u64, tile_size: u32) -> VirtualRange {
        let start = i * tile_size as u64;
        let count = if start >= self.size {
            0
        } else {
            (self.size - start).min(tile_size as u64)
        };
        VirtualRange::new(self.a_start.add(start), count)
    }

    /// Get the range for tile i of input B (if binary)
    pub fn b_tile(&self, i: u64) -> Option<VirtualRange> {
        self.b_tile_with_size(i, self.tile_size)
    }

    /// Get the range for tile i of input B with custom tile size
    pub fn b_tile_with_size(&self, i: u64, tile_size: u32) -> Option<VirtualRange> {
        self.b_start.map(|b| {
            let start = i * tile_size as u64;
            let count = if start >= self.size {
                0
            } else {
                (self.size - start).min(tile_size as u64)
            };
            VirtualRange::new(b.add(start), count)
        })
    }

    /// Get the range for tile i of output
    pub fn out_tile(&self, i: u64) -> VirtualRange {
        self.out_tile_with_size(i, self.tile_size)
    }

    /// Get the range for tile i of output with custom tile size
    pub fn out_tile_with_size(&self, i: u64, tile_size: u32) -> VirtualRange {
        let start = i * tile_size as u64;
        let count = if start >= self.size {
            0
        } else {
            (self.size - start).min(tile_size as u64)
        };
        VirtualRange::new(self.out_start.add(start), count)
    }

    /// Total virtual cells needed
    pub fn total_virtual_cells(&self) -> u64 {
        let b_size = if self.b_start.is_some() { self.size } else { 0 };
        self.size + b_size + self.size // a + b (optional) + out
    }
}

// ============================================================================
// VirtualOp Implementations
// ============================================================================

impl VirtualOp for TiledMatmul {
    fn schedule(&self, config: &TileConfig) -> VirtualFrameSequence {
        let mut sequence =
            VirtualFrameSequence::new(format!("matmul_{}x{}x{}", self.m, self.k, self.n));

        let tile_size = config.tile_size.min(self.tile_size);
        let mut frame_seq = 0u32;

        // Physical memory layout:
        // - A tile: cells [0..tile_size²)
        // - B tile: cells [tile_size²..2*tile_size²)
        // - C tile: cells [2*tile_size²..3*tile_size²)
        let a_phys_start = 0u32;
        let b_phys_start = tile_size * tile_size;
        let c_phys_start = 2 * tile_size * tile_size;

        // Iterate over output tiles (m, n)
        for mi in 0..self.m_tiles() {
            for ni in 0..self.n_tiles() {
                // For each output tile, iterate over k tiles to accumulate
                for ki in 0..self.k_tiles() {
                    let a_desc = self.a_tile(mi, ki);
                    let b_desc = self.b_tile(ki, ni);
                    let c_desc = self.c_tile(mi, ni);

                    let a_rows = a_desc.rows;
                    let a_cols = a_desc.cols;
                    let b_cols = b_desc.cols;

                    // Create mappings from virtual to physical
                    // For 2D tiles we linearize row by row
                    let mut inputs = Vec::new();
                    let mut outputs = Vec::new();

                    // Map A tile rows
                    for r in 0..a_rows {
                        let v_start = a_desc.element(r, 0);
                        let v_range = VirtualRange::new(v_start, a_cols);
                        let p_start = a_phys_start + (r as u32) * tile_size;
                        let p_range = CellRange::new(p_start, a_cols as u32);
                        inputs.push((v_range, p_range));
                    }

                    // Map B tile rows
                    for r in 0..b_desc.rows {
                        let v_start = b_desc.element(r, 0);
                        let v_range = VirtualRange::new(v_start, b_cols);
                        let p_start = b_phys_start + (r as u32) * tile_size;
                        let p_range = CellRange::new(p_start, b_cols as u32);
                        inputs.push((v_range, p_range));
                    }

                    // Map C tile (both input for accumulation and output)
                    for r in 0..c_desc.rows {
                        let v_start = c_desc.element(r, 0);
                        let v_range = VirtualRange::new(v_start, c_desc.cols);
                        let p_start = c_phys_start + (r as u32) * tile_size;
                        let p_range = CellRange::new(p_start, c_desc.cols as u32);

                        // C is both input (for accumulation) and output
                        if ki > 0 {
                            // After first k iteration, load existing C values
                            inputs.push((v_range, p_range));
                        }
                        outputs.push((v_range, p_range));
                    }

                    let frame = VirtualFrame {
                        sequence: frame_seq,
                        inputs,
                        outputs,
                        metadata: FrameMetadata::MatmulAccum {
                            tile_indices: (mi, ki, ni),
                            a_rows,
                            a_cols,
                            b_cols,
                            tile_size,
                        },
                    };

                    sequence.push(frame);
                    frame_seq += 1;
                }
            }
        }

        sequence
    }

    fn compile_frame(&self, frame: &VirtualFrame) -> CompiledFrame {
        use atlas_core::generated::Res96;

        let mut mutations = Vec::new();

        if let FrameMetadata::MatmulAccum {
            tile_indices: (_mi, ki, _ni),
            a_rows,
            a_cols,
            b_cols,
            tile_size,
        } = frame.metadata
        {
            let a_phys_start = 0u32;
            let b_phys_start = tile_size * tile_size;
            let c_phys_start = 2 * tile_size * tile_size;

            // If first k iteration, zero the C tile first
            if ki == 0 {
                for r in 0..a_rows {
                    for c in 0..b_cols {
                        let c_idx = c_phys_start + (r as u32) * tile_size + c as u32;
                        mutations.push(BoundaryMutation::Set {
                            cell: CellCoord::from_index(c_idx),
                            value: Res96::ZERO,
                        });
                    }
                }
            }

            // Generate FMA mutations: C[i,j] += A[i,k] * B[k,j]
            for i in 0..a_rows {
                for j in 0..b_cols {
                    for k in 0..a_cols {
                        let a_idx = a_phys_start + (i as u32) * tile_size + k as u32;
                        let b_idx = b_phys_start + (k as u32) * tile_size + j as u32;
                        let c_idx = c_phys_start + (i as u32) * tile_size + j as u32;

                        mutations.push(BoundaryMutation::Fma {
                            a: CellCoord::from_index(a_idx),
                            b: CellCoord::from_index(b_idx),
                            target: CellCoord::from_index(c_idx),
                        });
                    }
                }
            }
        }

        CompiledFrame {
            name: format!("matmul_frame_{}", frame.sequence),
            mutations,
            inputs: vec![],
            outputs: vec![],
        }
    }

    fn total_cells(&self) -> u64 {
        self.a_size() + self.b_size() + self.c_size()
    }

    fn name(&self) -> &str {
        "TiledMatmul"
    }
}

impl VirtualOp for TiledElementwise {
    fn schedule(&self, config: &TileConfig) -> VirtualFrameSequence {
        let mut sequence = VirtualFrameSequence::new(format!("elementwise_{}", self.size));

        let tile_size = config.tile_size.min(self.tile_size);
        let num_tiles = self.size.div_ceil(tile_size as u64);

        // Physical memory layout for binary op:
        // - A tile: cells [0..tile_size)
        // - B tile: cells [tile_size..2*tile_size)
        // - Out tile: cells [2*tile_size..3*tile_size)
        let a_phys_start = 0u32;
        let b_phys_start = tile_size;
        let out_phys_start = if self.b_start.is_some() {
            2 * tile_size
        } else {
            tile_size
        };

        for tile_idx in 0..num_tiles {
            let a_range = self.a_tile_with_size(tile_idx, tile_size);
            let count = a_range.count;

            let mut inputs = Vec::new();
            let mut outputs = Vec::new();

            // Map A tile
            inputs.push((a_range, CellRange::new(a_phys_start, count as u32)));

            // Map B tile (if binary)
            if let Some(b_range) = self.b_tile_with_size(tile_idx, tile_size) {
                inputs.push((b_range, CellRange::new(b_phys_start, count as u32)));
            }

            // Map output tile
            let out_range = self.out_tile_with_size(tile_idx, tile_size);
            outputs.push((out_range, CellRange::new(out_phys_start, count as u32)));

            let frame = VirtualFrame {
                sequence: tile_idx as u32,
                inputs,
                outputs,
                metadata: FrameMetadata::Elementwise {
                    tile_index: tile_idx,
                    count,
                    coupling: self.coupling,
                    tile_size,
                    is_binary: self.b_start.is_some(),
                },
            };

            sequence.push(frame);
        }

        sequence
    }

    fn compile_frame(&self, frame: &VirtualFrame) -> CompiledFrame {
        let mut mutations = Vec::new();

        if let FrameMetadata::Elementwise {
            count,
            coupling,
            tile_size,
            is_binary,
            ..
        } = frame.metadata
        {
            let a_phys_start = 0u32;
            let b_phys_start = tile_size;
            let out_phys_start = if is_binary { 2 * tile_size } else { tile_size };

            for i in 0..count as u32 {
                let a_cell = CellCoord::from_index(a_phys_start + i);
                let out_cell = CellCoord::from_index(out_phys_start + i);

                if is_binary {
                    // Binary operation
                    let b_cell = CellCoord::from_index(b_phys_start + i);

                    // First copy A to output
                    mutations.push(BoundaryMutation::Copy {
                        from: a_cell,
                        to: out_cell,
                    });

                    // Then apply coupling with B
                    match coupling {
                        ResonanceCoupling::Add => {
                            mutations.push(BoundaryMutation::AddFrom {
                                source: b_cell,
                                target: out_cell,
                            });
                        }
                        ResonanceCoupling::Sub => {
                            mutations.push(BoundaryMutation::SubFrom {
                                source: b_cell,
                                target: out_cell,
                            });
                        }
                        ResonanceCoupling::Mul => {
                            mutations.push(BoundaryMutation::MulFrom {
                                source: b_cell,
                                target: out_cell,
                            });
                        }
                        _ => {
                            // For Xor, Carry - copy for now
                            mutations.push(BoundaryMutation::Copy {
                                from: a_cell,
                                to: out_cell,
                            });
                        }
                    }
                } else {
                    // Unary operation - just copy (for Sub coupling, could negate)
                    mutations.push(BoundaryMutation::Copy {
                        from: a_cell,
                        to: out_cell,
                    });
                }
            }
        }

        CompiledFrame {
            name: format!("elementwise_frame_{}", frame.sequence),
            mutations,
            inputs: vec![],
            outputs: vec![],
        }
    }

    fn total_cells(&self) -> u64 {
        self.total_virtual_cells()
    }

    fn name(&self) -> &str {
        "TiledElementwise"
    }
}

/// A tile execution frame descriptor
///
/// Describes which tiles need to be loaded and what operation to perform.
#[derive(Clone, Debug)]
pub struct TileFrame {
    /// Frame sequence number
    pub sequence: u32,
    /// Tiles to load from virtual memory
    pub load_tiles: Vec<TileDescriptor>,
    /// Tiles to store to virtual memory after execution
    pub store_tiles: Vec<TileDescriptor>,
    /// Description of the operation to perform
    pub operation: TileOperation,
}

/// The operation to perform on loaded tiles
#[derive(Clone, Debug)]
pub enum TileOperation {
    /// Matrix multiplication: C += A * B
    MatmulAccumulate,
    /// Element-wise operation
    Elementwise(ResonanceCoupling),
    /// Initialize output to zero
    ZeroInit,
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_tiled_matmul_dimensions() {
        // 128x128 matmul with 64x64 tiles
        let mm = TiledMatmul::new(128, 128, 128);

        assert_eq!(mm.m_tiles(), 2);
        assert_eq!(mm.k_tiles(), 2);
        assert_eq!(mm.n_tiles(), 2);
        assert_eq!(mm.tile_count(), 8); // 2*2*2
    }

    #[test]
    fn test_tiled_matmul_non_divisible() {
        // 100x50 * 50x75 with 64x64 tiles
        let mm = TiledMatmul::with_tile_size(100, 50, 75, 64);

        assert_eq!(mm.m_tiles(), 2); // ceil(100/64)
        assert_eq!(mm.k_tiles(), 1); // ceil(50/64)
        assert_eq!(mm.n_tiles(), 2); // ceil(75/64)
    }

    #[test]
    fn test_tile_descriptor() {
        let mm = TiledMatmul::new(128, 128, 128);

        // First tile of A
        let a_tile = mm.a_tile(0, 0);
        assert_eq!(a_tile.rows, 64);
        assert_eq!(a_tile.cols, 64);
        assert_eq!(a_tile.stride, 128);
        assert_eq!(a_tile.start.val(), 0);

        // Second tile of A (along k dimension)
        let a_tile = mm.a_tile(0, 1);
        assert_eq!(a_tile.start.val(), 64); // Offset by 64 columns
    }

    #[test]
    fn test_tiled_elementwise() {
        // Binary operation on 10000 elements
        let ew = TiledElementwise::binary(10000, ResonanceCoupling::Add);

        assert!(ew.tile_count() > 1); // Should need multiple tiles
        assert!(ew.b_start.is_some());

        // First tile
        let a0 = ew.a_tile(0);
        assert!(a0.count <= ew.tile_size as u64);

        // Last tile may be smaller
        let last = ew.tile_count() - 1;
        let a_last = ew.a_tile(last);
        assert!(a_last.count > 0);
    }

    #[test]
    fn test_tile_elements() {
        let mm = TiledMatmul::with_tile_size(4, 4, 4, 2);

        // A is 4x4 starting at 0
        // Tile (0,0) covers rows 0-1, cols 0-1
        let tile = mm.a_tile(0, 0);
        assert_eq!(tile.element(0, 0).val(), 0);
        assert_eq!(tile.element(0, 1).val(), 1);
        assert_eq!(tile.element(1, 0).val(), 4); // Next row
        assert_eq!(tile.element(1, 1).val(), 5);
    }

    // ============================================================================
    // VirtualOp Tests
    // ============================================================================

    #[test]
    fn test_virtualop_matmul_schedule() {
        let mm = TiledMatmul::with_tile_size(4, 4, 4, 2);
        let config = TileConfig::default();

        let sequence = mm.schedule(&config);

        // 4x4 matmul with 2x2 tiles: 2*2*2 = 8 frames
        assert_eq!(sequence.len(), 8);
        assert_eq!(sequence.name, "matmul_4x4x4");

        // First frame should be for tile (0,0,0)
        let frame0 = &sequence.frames[0];
        assert_eq!(frame0.sequence, 0);

        // Should have input mappings for A and B tiles
        assert!(!frame0.inputs.is_empty());
        assert!(!frame0.outputs.is_empty());
    }

    #[test]
    fn test_virtualop_matmul_compile_frame() {
        let mm = TiledMatmul::with_tile_size(2, 2, 2, 2);
        let config = TileConfig::default();

        let sequence = mm.schedule(&config);

        // First frame (only one for 2x2 with 2x2 tiles)
        let frame = &sequence.frames[0];
        let compiled = mm.compile_frame(frame);

        // Should have zero initialization + FMA mutations
        // Zero: 2*2 = 4 cells
        // FMA: 2*2*2 = 8 operations
        assert!(!compiled.mutations.is_empty());

        // Count FMA mutations
        let fma_count = compiled
            .mutations
            .iter()
            .filter(|m| matches!(m, BoundaryMutation::Fma { .. }))
            .count();
        assert_eq!(fma_count, 8); // 2*2*2 = 8 FMAs
    }

    #[test]
    fn test_virtualop_elementwise_schedule() {
        let ew = TiledElementwise::binary(1000, ResonanceCoupling::Add);
        let config = TileConfig {
            tile_size: 256,
            max_cells_per_frame: USABLE_CELLS,
        };

        let sequence = ew.schedule(&config);

        // 1000 elements with 256 tile size: ceil(1000/256) = 4 frames
        assert_eq!(sequence.len(), 4);

        // First frame
        let frame0 = &sequence.frames[0];
        assert_eq!(frame0.inputs.len(), 2); // A and B
        assert_eq!(frame0.outputs.len(), 1); // Out
    }

    #[test]
    fn test_virtualop_elementwise_compile_frame() {
        let ew = TiledElementwise::binary(100, ResonanceCoupling::Add);
        let config = TileConfig {
            tile_size: 100,
            max_cells_per_frame: USABLE_CELLS,
        };

        let sequence = ew.schedule(&config);
        let frame = &sequence.frames[0];
        let compiled = ew.compile_frame(frame);

        // Should have Copy + AddFrom for each element
        // 100 elements * 2 mutations = 200
        assert_eq!(compiled.mutations.len(), 200);

        // First should be Copy, second should be AddFrom
        assert!(matches!(
            compiled.mutations[0],
            BoundaryMutation::Copy { .. }
        ));
        assert!(matches!(
            compiled.mutations[1],
            BoundaryMutation::AddFrom { .. }
        ));
    }

    #[test]
    fn test_virtualop_total_cells() {
        let mm = TiledMatmul::new(100, 50, 75);
        assert_eq!(mm.total_cells(), 100 * 50 + 50 * 75 + 100 * 75);

        let ew = TiledElementwise::binary(1000, ResonanceCoupling::Add);
        assert_eq!(ew.total_cells(), 3000); // a + b + out
    }

    #[test]
    fn test_virtualop_trait_object() {
        // Verify the trait can be used as a trait object
        fn schedule_op(op: &dyn VirtualOp) -> usize {
            let config = TileConfig::default();
            op.schedule(&config).len()
        }

        let mm = TiledMatmul::with_tile_size(4, 4, 4, 2);
        let ew = TiledElementwise::binary(100, ResonanceCoupling::Add);

        assert_eq!(schedule_op(&mm), 8);
        assert!(schedule_op(&ew) > 0);
    }
}
