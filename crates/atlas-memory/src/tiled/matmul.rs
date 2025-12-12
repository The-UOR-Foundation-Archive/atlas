//! Tiled matrix multiplication

use super::{BoundaryMutation, CompiledFrame, TileConfig, VirtualOp};
use crate::types::CellRange;
use crate::types::VirtualAddress;
use crate::types::{Frame, FrameSequence};
use atlas_primitives::Cell;

/// Tiled matrix multiplication
///
/// Computes C = A × B where matrices are stored in row-major format:
/// - A is m×k
/// - B is k×n
/// - C is m×n
///
/// Uses 3-loop blocking to decompose large matrices into tiles that fit
/// in physical memory. Supports arbitrary dimensions via partial tile handling.
#[derive(Debug, Clone)]
pub struct TiledMatmul {
    /// Number of rows in A and C
    m: u64,
    /// Number of columns in A, rows in B
    k: u64,
    /// Number of columns in B and C
    n: u64,
    /// Tile size (edge length)
    tile_size: u32,
    /// Virtual address of matrix A
    a_addr: Option<VirtualAddress>,
    /// Virtual address of matrix B
    b_addr: Option<VirtualAddress>,
    /// Virtual address of matrix C (output)
    c_addr: Option<VirtualAddress>,
}

impl TiledMatmul {
    /// Create a matrix multiplication with default tile size
    ///
    /// # Arguments
    /// * `m` - Rows in A and C
    /// * `k` - Columns in A, rows in B
    /// * `n` - Columns in B and C
    pub fn new(m: u64, k: u64, n: u64) -> Self {
        Self {
            m,
            k,
            n,
            tile_size: 64, // Default tile size
            a_addr: None,
            b_addr: None,
            c_addr: None,
        }
    }

    /// Create a matrix multiplication with custom tile size
    ///
    /// # Arguments
    /// * `m` - Rows in A and C
    /// * `k` - Columns in A, rows in B
    /// * `n` - Columns in B and C
    /// * `tile_size` - Tile edge length
    pub fn with_tile_size(m: u64, k: u64, n: u64, tile_size: u32) -> Self {
        Self {
            m,
            k,
            n,
            tile_size,
            a_addr: None,
            b_addr: None,
            c_addr: None,
        }
    }

    /// Set virtual memory addresses for input and output matrices
    ///
    /// # Arguments
    /// * `a_addr` - Virtual address of matrix A (m×k, row-major)
    /// * `b_addr` - Virtual address of matrix B (k×n, row-major)
    /// * `c_addr` - Virtual address of matrix C (m×n, row-major)
    pub fn with_addresses(
        mut self,
        a_addr: VirtualAddress,
        b_addr: VirtualAddress,
        c_addr: VirtualAddress,
    ) -> Self {
        self.a_addr = Some(a_addr);
        self.b_addr = Some(b_addr);
        self.c_addr = Some(c_addr);
        self
    }

    /// Calculate virtual address of element in row-major matrix
    fn matrix_element_addr(
        base: VirtualAddress,
        row: u64,
        col: u64,
        matrix_cols: u64,
    ) -> VirtualAddress {
        base.add(row * matrix_cols + col)
    }
}

impl VirtualOp for TiledMatmul {
    fn schedule(&self, _config: &TileConfig) -> FrameSequence {
        let mut frames = Vec::new();
        let ts = self.tile_size as u64;

        let a_base = self.a_addr.unwrap_or(VirtualAddress::new(0));
        let b_base = self.b_addr.unwrap_or(VirtualAddress::new(0));
        let c_base = self.c_addr.unwrap_or(VirtualAddress::new(0));

        // 3-loop tiling: iterate over output tiles (mi, ni), then k-dimension (ki)
        let mut mi = 0;
        while mi < self.m {
            let m_size = (self.m - mi).min(ts);

            let mut ni = 0;
            while ni < self.n {
                let n_size = (self.n - ni).min(ts);

                let mut ki = 0;
                while ki < self.k {
                    let k_size = (self.k - ki).min(ts);

                    // Calculate virtual ranges for this tile
                    // A tile: rows [mi, mi+m_size), cols [ki, ki+k_size)
                    // B tile: rows [ki, ki+k_size), cols [ni, ni+n_size)
                    // C tile: rows [mi, mi+m_size), cols [ni, ni+n_size)

                    // For row-major storage, we load each row separately
                    // since tiles are non-contiguous in virtual memory

                    // Physical allocation:
                    // C tile: 0 to m_size*n_size
                    // A tile: m_size*n_size to m_size*n_size + m_size*k_size
                    // B tile: m_size*n_size + m_size*k_size to end

                    let c_tile_size = (m_size * n_size) as u32;
                    let a_tile_size = (m_size * k_size) as u32;

                    let c_pstart = 0;
                    let a_pstart = c_tile_size;
                    let b_pstart = c_tile_size + a_tile_size;

                    // Build row-by-row ranges for each matrix tile
                    let mut inputs = Vec::new();
                    let mut outputs = Vec::new();

                    // Load A tile row-by-row
                    // A is m_size rows × k_size cols
                    for row in 0..m_size {
                        let v_addr = Self::matrix_element_addr(a_base, mi + row, ki, self.k);
                        let v_range = crate::types::VirtualRange::new(v_addr, k_size);
                        let p_start = a_pstart + (row * k_size) as u32;
                        let p_range =
                            CellRange::from_offset_count(p_start as usize, k_size as usize);
                        inputs.push((v_range, p_range));
                    }

                    // Load B tile row-by-row
                    // B is k_size rows × n_size cols
                    for row in 0..k_size {
                        let v_addr = Self::matrix_element_addr(b_base, ki + row, ni, self.n);
                        let v_range = crate::types::VirtualRange::new(v_addr, n_size);
                        let p_start = b_pstart + (row * n_size) as u32;
                        let p_range =
                            CellRange::from_offset_count(p_start as usize, n_size as usize);
                        inputs.push((v_range, p_range));
                    }

                    // Load C tile row-by-row (for accumulation)
                    // C is m_size rows × n_size cols
                    for row in 0..m_size {
                        let v_addr = Self::matrix_element_addr(c_base, mi + row, ni, self.n);
                        let v_range = crate::types::VirtualRange::new(v_addr, n_size);
                        let p_start = c_pstart + (row * n_size) as u32;
                        let p_range =
                            CellRange::from_offset_count(p_start as usize, n_size as usize);
                        inputs.push((v_range, p_range));
                    }

                    // Store C tile row-by-row
                    for row in 0..m_size {
                        let v_addr = Self::matrix_element_addr(c_base, mi + row, ni, self.n);
                        let v_range = crate::types::VirtualRange::new(v_addr, n_size);
                        let p_start = c_pstart + (row * n_size) as u32;
                        let p_range =
                            CellRange::from_offset_count(p_start as usize, n_size as usize);
                        outputs.push((v_range, p_range));
                    }

                    frames.push(Frame { inputs, outputs });

                    ki += k_size;
                }
                ni += n_size;
            }
            mi += m_size;
        }

        FrameSequence { frames }
    }

    fn compile_frame(&self, frame: &Frame) -> CompiledFrame {
        let mut mutations = Vec::new();

        // With row-by-row scheduling, inputs are structured as:
        // - First m_size ranges: A tile rows (each k_size elements)
        // - Next k_size ranges: B tile rows (each n_size elements)
        // - Next m_size ranges: C tile rows (each n_size elements)

        // Physical allocation is contiguous:
        // - A: starts at some pstart, m_size rows of k_size elements
        // - B: starts right after A, k_size rows of n_size elements
        // - C: starts at 0 (always), m_size rows of n_size elements

        if frame.inputs.is_empty() {
            return CompiledFrame { mutations };
        }

        // Find C ranges first - C is always allocated at physical position 0
        let mut c_start_idx = 0;
        for (idx, (_, prange)) in frame.inputs.iter().enumerate() {
            if prange.start == 0 {
                c_start_idx = idx;
                break;
            }
        }

        if c_start_idx == 0 {
            // C not found at position 0, something is wrong
            return CompiledFrame { mutations };
        }

        // C ranges are from c_start_idx to the end
        let c_count = frame.inputs.len() - c_start_idx;
        let m_size = c_count; // Number of C rows = m_size
        let n_size = frame.inputs[c_start_idx].1.count; // Columns in C = n_size

        // A ranges are first, find how many (should be m_size)
        let k_size = frame.inputs[0].1.count; // Columns in A = k_size

        // B ranges are between A and C
        let b_start_idx = m_size;
        let k_size_actual = c_start_idx - b_start_idx; // Number of B rows = k_size

        // Validation: k_size should match k_size_actual
        if k_size_actual == 0 || b_start_idx >= c_start_idx {
            return CompiledFrame { mutations };
        }

        // Get physical range start positions
        let a_pstart = frame.inputs[0].1.start;
        let b_pstart = frame.inputs[b_start_idx].1.start;
        let c_pstart = 0; // C always starts at 0

        // Generate FMA mutations for matrix multiplication
        // C[i,j] += A[i,k] * B[k,j]
        // Physical layout: A is row-major m_size×k_size starting at a_pstart
        //                  B is row-major k_size×n_size starting at b_pstart
        //                  C is row-major m_size×n_size starting at c_pstart
        for i in 0..m_size {
            for j in 0..n_size {
                for k in 0..k_size {
                    let a_cell = Cell::from_index(a_pstart + i * k_size + k);
                    let b_cell = Cell::from_index(b_pstart + k * n_size + j);
                    let c_cell = Cell::from_index(c_pstart + i * n_size + j);

                    mutations.push(BoundaryMutation::Fma {
                        a: a_cell,
                        b: b_cell,
                        target: c_cell,
                    });
                }
            }
        }

        CompiledFrame { mutations }
    }
}
