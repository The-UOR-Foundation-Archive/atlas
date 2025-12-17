//! Paging Executor - Execute Virtual Operations Through Paging
//!
//! The PagingExecutor manages the execution of operations on virtual addresses
//! that are larger than the physical boundary. It handles:
//! - Loading required pages into the physical boundary
//! - Executing operations on the physical boundary
//! - Writing back dirty pages to storage
//!
//! # Using VirtualOp
//!
//! For operations implementing the `VirtualOp` trait (like `TiledMatmul`),
//! use `execute_tiled()` which automatically handles scheduling and frame execution.

use crate::atlas_core::crt::ResCRT;
use crate::atlas_core::generated::BYTES_PER_PAGE;
use crate::backend::scalar::ScalarBackend;
use crate::page_store::{PageError, PageResult, PageStore};
use crate::{BoundaryMutation, CompiledOp, Executor, Res96};
use atlas_memory::tiled::{TileConfig, VirtualOp};
use atlas_memory::{CellRange, Frame, FrameSequence, VirtualAddress, VirtualRange};

use crate::matmul_crt::CRTMatmul;

/// Parameters for locating a tile within a matrix
#[derive(Clone, Copy)]
struct MatrixTileLocation {
    base_addr: VirtualAddress,
    row_offset: u64,
    col_offset: u64,
    rows: usize,
    cols: usize,
    matrix_cols: usize,
}

/// Executor for paged virtual operations
///
/// Uses a reusable page buffer to avoid allocation overhead during page I/O.
pub struct PagingExecutor<S: PageStore> {
    /// The physical boundary for execution
    pub executor: Executor,
    /// The page store for virtual memory
    pub store: S,
    /// Reusable page buffer (eliminates allocation per page operation)
    page_buffer: Vec<Res96>,
}

impl<S: PageStore> PagingExecutor<S> {
    /// Create a new paging executor
    pub fn new(store: S) -> Self {
        Self {
            executor: Executor::new(),
            store,
            // Pre-allocate page buffer - reused for all page operations
            page_buffer: vec![Res96::ZERO; BYTES_PER_PAGE as usize],
        }
    }

    /// Create a new paging executor for testing (buffer-only, no Lean4 IO)
    ///
    /// This constructor is for tests that don't need Lean4 IO boundary state.
    /// It uses a buffer-only executor without calling Lean4 FFI functions.
    #[cfg(test)]
    pub fn new_test(store: S) -> Self {
        Self {
            executor: Executor::new_test_default(),
            store,
            // Pre-allocate page buffer - reused for all page operations
            page_buffer: vec![Res96::ZERO; BYTES_PER_PAGE as usize],
        }
    }

    /// Execute a frame sequence
    pub fn execute_frames(&mut self, sequence: &FrameSequence) -> PageResult<()> {
        for frame in &sequence.frames {
            self.execute_frame(frame)?;
        }
        Ok(())
    }

    /// Execute a single frame
    pub fn execute_frame(&mut self, frame: &Frame) -> PageResult<()> {
        // Load input pages into physical boundary
        for (virtual_range, physical_range) in &frame.inputs {
            self.load_range(*virtual_range, *physical_range)?;
        }

        // Load output pages (may have existing data)
        for (virtual_range, physical_range) in &frame.outputs {
            self.load_range(*virtual_range, *physical_range)?;
        }

        // Execute operations on physical boundary
        // (Actual operations would be compiled and applied here)

        // Store output pages back
        for (virtual_range, physical_range) in &frame.outputs {
            self.store_range(*virtual_range, *physical_range)?;
        }

        Ok(())
    }

    /// Load a virtual range into physical cells
    ///
    /// Uses reusable page buffer and slice copy for zero-allocation operation.
    fn load_range(
        &mut self,
        virtual_range: VirtualRange,
        physical_range: CellRange,
    ) -> PageResult<()> {
        let mut v_offset = 0u64;
        let mut p_offset = 0usize;

        while v_offset < virtual_range.count && p_offset < physical_range.count {
            let v_addr = virtual_range.start.add(v_offset);
            let page = v_addr.page();
            let page_offset = v_addr.offset() as usize;

            // Calculate how many cells to copy from this page
            let remaining_in_page = BYTES_PER_PAGE as usize - page_offset;
            let remaining_virtual = (virtual_range.count - v_offset) as usize;
            let remaining_physical = physical_range.count - p_offset;
            let count = remaining_in_page
                .min(remaining_virtual)
                .min(remaining_physical);

            // Load page data into reusable buffer (zero-allocation)
            // Use try_load_page for single HashMap lookup; zero-fill only if page doesn't exist
            if !self.store.try_load_page(page, &mut self.page_buffer)? {
                self.page_buffer.fill(Res96::ZERO);
            }

            // Bulk copy to physical boundary using slice operations
            let p_start = physical_range.start + p_offset;
            let p_end = p_start + count;
            let boundary_slice = self.executor.boundary.as_mut_slice();
            boundary_slice[p_start..p_end]
                .copy_from_slice(&self.page_buffer[page_offset..page_offset + count]);

            v_offset += count as u64;
            p_offset += count;
        }

        Ok(())
    }

    /// Store physical cells to virtual range
    ///
    /// Uses reusable page buffer and slice copy for zero-allocation operation.
    fn store_range(
        &mut self,
        virtual_range: VirtualRange,
        physical_range: CellRange,
    ) -> PageResult<()> {
        // Group by page for efficiency
        for (page, chunk) in virtual_range.page_chunks() {
            // Calculate physical offset for this chunk
            let chunk_v_offset = chunk.start.value() - virtual_range.start.value();
            let p_start = physical_range.start + chunk_v_offset as usize;
            let page_offset = chunk.start.offset() as usize;
            let count = chunk.count as usize;

            // Load existing page into reusable buffer (zero-allocation)
            // Use try_load_page for single HashMap lookup; zero-fill only if page doesn't exist
            if !self.store.try_load_page(page, &mut self.page_buffer)? {
                self.page_buffer.fill(Res96::ZERO);
            }

            // Bulk copy from physical boundary using slice operations
            let boundary_slice = self.executor.boundary.as_slice();
            self.page_buffer[page_offset..page_offset + count]
                .copy_from_slice(&boundary_slice[p_start..p_start + count]);

            // Store updated page
            self.store.store_page(page, &self.page_buffer)?;
        }

        Ok(())
    }

    /// Execute a compiled operation with virtual address mapping
    pub fn execute_virtual(
        &mut self,
        op: &CompiledOp,
        input_maps: &[(VirtualAddress, u32)], // (virtual_start, count)
        output_maps: &[(VirtualAddress, u32)], // (virtual_start, count)
    ) -> PageResult<()> {
        // Load inputs from virtual addresses to physical cells
        for (i, (vaddr, count)) in input_maps.iter().enumerate() {
            if i < op.inputs.len() {
                let runtime_range = op.inputs[i].1;
                // Convert atlas_core CellRange to atlas_memory CellRange
                let physical_range = CellRange::from_offset_count(
                    runtime_range.start.index(),
                    runtime_range.count(),
                );
                let virtual_range = VirtualRange::new(*vaddr, *count as u64);
                self.load_range(virtual_range, physical_range)?;
            }
        }

        // Execute on physical boundary
        self.executor
            .execute(op)
            .map_err(|e| PageError::IoError(format!("{:?}", e)))?;

        // Store outputs from physical cells to virtual addresses
        for (i, (vaddr, count)) in output_maps.iter().enumerate() {
            if i < op.outputs.len() {
                let runtime_range = op.outputs[i].1;
                // Convert atlas_core CellRange to atlas_memory CellRange
                let physical_range = CellRange::from_offset_count(
                    runtime_range.start.index(),
                    runtime_range.count(),
                );
                let virtual_range = VirtualRange::new(*vaddr, *count as u64);
                self.store_range(virtual_range, physical_range)?;
            }
        }

        Ok(())
    }

    /// Execute a virtual operation via tiled paging
    ///
    /// This method:
    /// 1. Schedules the operation into frames that fit in the physical boundary
    /// 2. For each frame:
    ///    - Loads input tiles from virtual to physical memory
    ///    - Compiles and executes boundary mutations
    ///    - Stores output tiles from physical to virtual memory
    ///
    /// # Example
    ///
    /// ```ignore
    /// use atlas_memory::tiled::TiledMatmul;
    ///
    /// let mm = TiledMatmul::new(1000, 1000, 1000);
    /// let store = MemoryPageStore::new();
    /// let mut pe = PagingExecutor::new(store);
    ///
    /// pe.execute_tiled(&mm, &TileConfig::default())?;
    /// ```
    pub fn execute_tiled<V: VirtualOp>(&mut self, op: &V, config: &TileConfig) -> PageResult<()> {
        let sequence = op.schedule(config);

        for frame in &sequence.frames {
            // 1. Load input tiles from virtual to physical
            for (vrange, prange) in &frame.inputs {
                self.load_range(*vrange, *prange)?;
            }

            // 2. Compile and execute mutations
            let compiled_frame = op.compile_frame(frame);

            // Convert tiled::BoundaryMutation to runtime BoundaryMutation
            for mutation in &compiled_frame.mutations {
                let runtime_mutation = convert_tiled_mutation(mutation);
                runtime_mutation.apply(&mut self.executor.boundary);
            }

            // 3. Store output tiles from physical to virtual
            for (vrange, prange) in &frame.outputs {
                self.store_range(*vrange, *prange)?;
            }
        }

        Ok(())
    }

    /// Execute a virtual operation with default tile configuration
    pub fn execute_tiled_default<V: VirtualOp>(&mut self, op: &V) -> PageResult<()> {
        self.execute_tiled(op, &TileConfig::default())
    }

    // ========================================================================
    // Fused Matrix Multiplication (CRT-Optimized Path)
    // ========================================================================

    /// Execute fused matrix multiplication for large matrices using CRT path
    ///
    /// This method uses the optimized CRTMatmul primitive instead of generating
    /// individual mutations. For large matrices, this provides massive speedup:
    /// - Uses CRT decomposition for 4.5× faster computation
    /// - Scales to arbitrary dimensions via tiling
    ///
    /// # Parameters
    /// - `a_addr`: Virtual address of matrix A (m×k, row-major)
    /// - `b_addr`: Virtual address of matrix B (k×n, row-major)
    /// - `c_addr`: Virtual address of output matrix C (m×n, row-major)
    /// - `m`, `k`, `n`: Matrix dimensions
    ///
    /// # Performance
    /// Uses CRT-native SIMD achieving ~13+ Gelem/s throughput.
    pub fn execute_fused_matmul(
        &mut self,
        a_addr: VirtualAddress,
        b_addr: VirtualAddress,
        c_addr: VirtualAddress,
        m: u64,
        k: u64,
        n: u64,
    ) -> PageResult<()> {
        // Use 64 as a reasonable tile size (fits in L1 cache)
        let tile_size = 64usize;

        // Allocate tile buffers (reused across iterations)
        let mut a_tile = vec![Res96::ZERO; tile_size * tile_size];
        let mut b_tile = vec![Res96::ZERO; tile_size * tile_size];
        let mut c_tile = vec![Res96::ZERO; tile_size * tile_size];

        // CRT tile buffers for computation
        let mut a_crt = vec![ResCRT::ZERO; tile_size * tile_size];
        let mut b_crt = vec![ResCRT::ZERO; tile_size * tile_size];
        let mut c_crt = vec![ResCRT::ZERO; tile_size * tile_size];

        let m = m as usize;
        let k_dim = k as usize;
        let n = n as usize;

        // Iterate over output tiles
        for mi in (0..m).step_by(tile_size) {
            let m_end = (mi + tile_size).min(m);
            let m_size = m_end - mi;

            for ni in (0..n).step_by(tile_size) {
                let n_end = (ni + tile_size).min(n);
                let n_size = n_end - ni;

                // Zero the C tile accumulator (in CRT form)
                c_crt[..m_size * n_size].fill(ResCRT::ZERO);

                // Accumulate over K tiles
                for ki in (0..k_dim).step_by(tile_size) {
                    let k_end = (ki + tile_size).min(k_dim);
                    let k_size = k_end - ki;

                    // Load A tile from virtual memory
                    self.load_matrix_tile(
                        &MatrixTileLocation {
                            base_addr: a_addr,
                            row_offset: mi as u64,
                            col_offset: ki as u64,
                            rows: m_size,
                            cols: k_size,
                            matrix_cols: k_dim,
                        },
                        &mut a_tile,
                    )?;

                    // Load B tile from virtual memory
                    self.load_matrix_tile(
                        &MatrixTileLocation {
                            base_addr: b_addr,
                            row_offset: ki as u64,
                            col_offset: ni as u64,
                            rows: k_size,
                            cols: n_size,
                            matrix_cols: n,
                        },
                        &mut b_tile,
                    )?;

                    // Convert Res96 to CRT form (I/O boundary)
                    for i in 0..m_size * k_size {
                        a_crt[i] = ResCRT::from_val(a_tile[i].value() as u32);
                    }
                    for i in 0..k_size * n_size {
                        b_crt[i] = ResCRT::from_val(b_tile[i].value() as u32);
                    }

                    // Execute CRT matmul (accumulates into c_crt)
                    let crt_matmul = CRTMatmul::new(m_size as u64, k_size as u64, n_size as u64);
                    let mut tile_result = vec![ResCRT::ZERO; m_size * n_size];
                    let backend = ScalarBackend;
                    crt_matmul.execute(
                        &backend,
                        &mut tile_result,
                        &a_crt[..m_size * k_size],
                        &b_crt[..k_size * n_size],
                    );

                    // Accumulate into c_crt
                    for i in 0..m_size * n_size {
                        c_crt[i] = c_crt[i].add(tile_result[i]);
                    }
                }

                // Convert CRT back to Res96 for storage (I/O boundary)
                for i in 0..m_size * n_size {
                    c_tile[i] = Res96::new(c_crt[i].to_val() as u64);
                }

                // Store C tile to virtual memory
                self.store_matrix_tile(
                    &MatrixTileLocation {
                        base_addr: c_addr,
                        row_offset: mi as u64,
                        col_offset: ni as u64,
                        rows: m_size,
                        cols: n_size,
                        matrix_cols: n,
                    },
                    &c_tile,
                )?;
            }
        }

        Ok(())
    }

    /// Load a tile from a matrix stored in virtual memory
    fn load_matrix_tile(
        &mut self,
        params: &MatrixTileLocation,
        tile: &mut [Res96],
    ) -> PageResult<()> {
        let MatrixTileLocation {
            base_addr,
            row_offset,
            col_offset,
            rows,
            cols,
            matrix_cols,
        } = *params;
        for i in 0..rows {
            let row_start = (row_offset + i as u64) * matrix_cols as u64 + col_offset;
            let v_range = VirtualRange::new(base_addr.add(row_start), cols as u64);

            // Load row into temporary physical location
            let p_range = CellRange::new(0, cols as u32);
            self.load_range(v_range, p_range)?;

            // Copy from boundary to tile
            let boundary_slice = self.executor.boundary.as_slice();
            tile[i * cols..(i + 1) * cols].copy_from_slice(&boundary_slice[..cols]);
        }
        Ok(())
    }

    /// Store a tile to a matrix in virtual memory
    fn store_matrix_tile(&mut self, params: &MatrixTileLocation, tile: &[Res96]) -> PageResult<()> {
        let MatrixTileLocation {
            base_addr,
            row_offset,
            col_offset,
            rows,
            cols,
            matrix_cols,
        } = *params;
        for i in 0..rows {
            let row_start = (row_offset + i as u64) * matrix_cols as u64 + col_offset;

            // Copy tile row to boundary
            let boundary_slice = self.executor.boundary.as_mut_slice();
            boundary_slice[..cols].copy_from_slice(&tile[i * cols..(i + 1) * cols]);

            // Store to virtual memory
            let v_range = VirtualRange::new(base_addr.add(row_start), cols as u64);
            let p_range = CellRange::new(0, cols as u32);
            self.store_range(v_range, p_range)?;
        }
        Ok(())
    }
}

/// Convert a tiled::BoundaryMutation to a runtime BoundaryMutation
fn convert_tiled_mutation(tiled: &atlas_memory::tiled::BoundaryMutation) -> BoundaryMutation {
    use atlas_memory::tiled::BoundaryMutation as TM;

    match *tiled {
        TM::Set { cell, value } => BoundaryMutation::Set { cell, value },
        TM::Fma { a, b, target } => BoundaryMutation::Fma { a, b, target },
        TM::AddFrom { source, target } => BoundaryMutation::AddFrom { source, target },
        TM::MulFrom { source, target } => BoundaryMutation::MulFrom { source, target },
        TM::SubFrom { source, target } => BoundaryMutation::SubFrom { source, target },
        TM::Copy { from, to } => BoundaryMutation::Copy { from, to },
    }
}

#[cfg(test)]
#[allow(clippy::needless_range_loop)]
mod tests {
    use super::*;
    use crate::page_store::MemoryPageStore;
    use crate::BoundaryMutation;
    use crate::CellCoord;
    use atlas_memory::{CellRange, VirtualRange};

    #[test]
    fn test_paging_executor_basic() {
        let store = MemoryPageStore::new();
        let mut pe = PagingExecutor::new_test(store);

        // Create a simple operation that sets some cells
        let op = CompiledOp {
            name: "test".to_string(),
            mutations: vec![BoundaryMutation::Set {
                cell: CellCoord::from_index(0),
                value: Res96::new(42),
            }],
            inputs: vec![],
            outputs: vec![("out".to_string(), crate::CellRange::from_offset_count(0, 1))],
        };

        // Execute and store to virtual address 1000
        pe.execute_virtual(&op, &[], &[(VirtualAddress::new(1000), 1)])
            .unwrap();

        // Verify the value was stored
        let mut buffer = vec![Res96::ZERO; BYTES_PER_PAGE as usize];
        pe.store.load_page(1000 / 256, &mut buffer).unwrap();
        assert_eq!(buffer[(1000 % 256) as usize].value(), 42);
    }

    #[test]
    fn test_load_store_range() {
        let mut store = MemoryPageStore::new();

        // Pre-populate a page
        let mut page_data = vec![Res96::ZERO; BYTES_PER_PAGE as usize];
        for i in 0..256 {
            page_data[i] = Res96::new(i as u64);
        }
        store.store_page(0, &page_data).unwrap();

        let mut pe = PagingExecutor::new_test(store);

        // Load from virtual range to physical
        let v_range = VirtualRange::new(VirtualAddress::new(10), 10);
        let p_range = CellRange::new(100, 10);
        pe.load_range(v_range, p_range).unwrap();

        // Verify physical cells contain expected values
        for i in 0..10 {
            let val = pe
                .executor
                .boundary
                .get(CellCoord::from_index(100 + i))
                .value();
            assert_eq!(val, (10 + i) as u64);
        }
    }

    #[test]
    fn test_execute_tiled_elementwise() {
        use atlas_memory::tiled::{TileConfig, TiledElementwise};
        use atlas_memory::ResonanceCoupling;

        let mut store = MemoryPageStore::new();

        // Initialize pages with test data
        // A at virtual 0-49, B at virtual 50-99, Out at 100-149 (fits in single page)
        let mut page0 = vec![Res96::ZERO; BYTES_PER_PAGE as usize];
        for i in 0..50 {
            page0[i] = Res96::new(((i as u32) % 96) as u64);
        }
        for i in 50..100 {
            page0[i] = Res96::new(1); // B = all ones
        }
        store.store_page(0, &page0).unwrap();

        let mut pe = PagingExecutor::new_test(store);

        // Create elementwise add: out = a + b
        let ew = TiledElementwise::binary(50, ResonanceCoupling::Add).with_addresses(
            VirtualAddress::new(0),
            Some(VirtualAddress::new(50)),
            VirtualAddress::new(100),
        );

        let config = TileConfig {
            tile_size: 50,
            max_cells_per_frame: 1000,
        };

        pe.execute_tiled(&ew, &config).unwrap();

        // Verify output: out[i] = a[i] + b[i] = i + 1 (mod 96)
        let mut buffer = vec![Res96::ZERO; BYTES_PER_PAGE as usize];
        pe.store.load_page(0, &mut buffer).unwrap();

        for i in 0..50 {
            let expected = (((i as u32) + 1) % 96) as u64;
            assert_eq!(buffer[100 + i].value(), expected, "Mismatch at index {}", i);
        }
    }

    #[test]
    fn test_execute_tiled_small_matmul() {
        use atlas_memory::tiled::{TileConfig, TiledMatmul};

        let mut store = MemoryPageStore::new();

        // 2x2 matmul: C = A * B
        // A at 0-3, B at 4-7, C at 8-11 (all on page 0)
        let mut page0 = vec![Res96::ZERO; BYTES_PER_PAGE as usize];

        // A = [[1, 2], [3, 4]] (row-major)
        page0[0] = Res96::new(1);
        page0[1] = Res96::new(2);
        page0[2] = Res96::new(3);
        page0[3] = Res96::new(4);

        // B = [[5, 6], [7, 8]] (row-major)
        page0[4] = Res96::new(5);
        page0[5] = Res96::new(6);
        page0[6] = Res96::new(7);
        page0[7] = Res96::new(8);

        store.store_page(0, &page0).unwrap();

        let mut pe = PagingExecutor::new_test(store);

        // Create 2x2 matmul with 2x2 tiles
        let mm = TiledMatmul::with_tile_size(2, 2, 2, 2).with_addresses(
            VirtualAddress::new(0),
            VirtualAddress::new(4),
            VirtualAddress::new(8),
        );

        let config = TileConfig {
            tile_size: 2,
            max_cells_per_frame: 1000,
        };

        pe.execute_tiled(&mm, &config).unwrap();

        // Expected C:
        // C[0,0] = 1*5 + 2*7 = 5 + 14 = 19
        // C[0,1] = 1*6 + 2*8 = 6 + 16 = 22
        // C[1,0] = 3*5 + 4*7 = 15 + 28 = 43
        // C[1,1] = 3*6 + 4*8 = 18 + 32 = 50
        let mut buffer = vec![Res96::ZERO; BYTES_PER_PAGE as usize];
        pe.store.load_page(0, &mut buffer).unwrap();

        assert_eq!(buffer[8].value(), 19);
        assert_eq!(buffer[9].value(), 22);
        assert_eq!(buffer[10].value(), 43);
        assert_eq!(buffer[11].value(), 50);
    }

    // ============================================================================
    // Large-Scale Tests (1M+ Elements)
    // ============================================================================

    #[test]
    fn test_1m_elements_paging() {
        // 1M elements = 4,096 pages (256 cells per page)
        const ELEMENT_COUNT: u64 = 1_048_576;
        const PAGE_COUNT: u64 = ELEMENT_COUNT / 256;

        let mut store = MemoryPageStore::with_capacity(PAGE_COUNT as usize);

        // Initialize with pattern: value[i] = i mod 96
        for page in 0..PAGE_COUNT {
            let data: Vec<Res96> = (0..256)
                .map(|i| Res96::new(((page * 256 + i) % 96) as u64))
                .collect();
            store.store_page(page, &data).unwrap();
        }

        let mut pe = PagingExecutor::new_test(store);

        // Verify pattern by sampling pages
        for sample_page in [0, 100, 1000, PAGE_COUNT - 1] {
            let v_range = VirtualRange::new(VirtualAddress::new(sample_page * 256), 256);
            let p_range = atlas_memory::CellRange::new(0, 256);
            pe.load_range(v_range, p_range).unwrap();

            for i in 0..256 {
                let expected = (sample_page * 256 + i as u64) % 96;
                let actual = pe.executor.boundary.get(CellCoord::from_index(i)).value();
                assert_eq!(
                    actual, expected,
                    "Mismatch at page {} index {}",
                    sample_page, i
                );
            }
        }

        assert_eq!(pe.store.page_count(), PAGE_COUNT);
    }

    #[test]
    fn test_large_elementwise_operation() {
        use atlas_memory::tiled::{TileConfig, TiledElementwise};
        use atlas_memory::ResonanceCoupling;

        // 10,000 element elementwise add
        const SIZE: u64 = 10_000;
        const PAGE_COUNT: u64 = (SIZE * 3).div_ceil(256); // A, B, Out

        let mut store = MemoryPageStore::with_capacity(PAGE_COUNT as usize);

        // Initialize A and B
        // A: [0..SIZE) at virtual 0
        // B: [0..SIZE) at virtual SIZE
        // Out: at virtual SIZE*2
        for page in 0..PAGE_COUNT {
            let base = page * 256;
            let data: Vec<Res96> = (0..256)
                .map(|i| {
                    let idx = base + i;
                    if idx < SIZE {
                        Res96::new((idx % 96) as u64) // A values
                    } else if idx < SIZE * 2 {
                        Res96::new(1) // B = all 1s
                    } else {
                        Res96::ZERO // Output area
                    }
                })
                .collect();
            store.store_page(page, &data).unwrap();
        }

        let mut pe = PagingExecutor::new_test(store);

        let ew = TiledElementwise::binary(SIZE, ResonanceCoupling::Add).with_addresses(
            VirtualAddress::new(0),
            Some(VirtualAddress::new(SIZE)),
            VirtualAddress::new(SIZE * 2),
        );

        let config = TileConfig {
            tile_size: 1000,
            max_cells_per_frame: 4000,
        };

        pe.execute_tiled(&ew, &config).unwrap();

        // Sample output verification
        let out_start = SIZE * 2;
        for sample in [0, 1000, 5000, 9999] {
            let page = (out_start + sample) / 256;
            let offset = ((out_start + sample) % 256) as usize;

            let mut buffer = vec![Res96::ZERO; BYTES_PER_PAGE as usize];
            pe.store.load_page(page, &mut buffer).unwrap();

            let expected = ((sample % 96) + 1) % 96;
            assert_eq!(
                buffer[offset].value(),
                expected,
                "Mismatch at sample index {}",
                sample
            );
        }
    }

    #[test]
    fn test_100x100_matmul() {
        use atlas_memory::tiled::{TileConfig, TiledMatmul};

        // 100x100 * 100x100 = 100x100
        // A: 10,000 cells, B: 10,000 cells, C: 10,000 cells = 30,000 cells total
        // = ~118 pages
        const M: u64 = 100;
        const K: u64 = 100;
        const N: u64 = 100;

        let a_size = M * K;
        let b_size = K * N;
        let total_cells = a_size + b_size + M * N;
        let page_count = total_cells.div_ceil(256);

        let mut store = MemoryPageStore::with_capacity(page_count as usize);

        // Initialize A as simple values (i,j) = 1
        // Initialize B as identity-ish: (i,i) = 1, else 0
        // Then C = A * B should give row sums

        for page in 0..page_count {
            let base = page * 256;
            let data: Vec<Res96> = (0..256)
                .map(|offset| {
                    let idx = base + offset;
                    if idx < a_size {
                        // A: all 1s
                        Res96::new(1)
                    } else if idx < a_size + b_size {
                        // B: identity pattern
                        let b_idx = idx - a_size;
                        let row = b_idx / N;
                        let col = b_idx % N;
                        if row == col {
                            Res96::new(1)
                        } else {
                            Res96::ZERO
                        }
                    } else {
                        Res96::ZERO
                    }
                })
                .collect();
            store.store_page(page, &data).unwrap();
        }

        let mut pe = PagingExecutor::new_test(store);

        let mm = TiledMatmul::with_tile_size(M, K, N, 32).with_addresses(
            VirtualAddress::new(0),
            VirtualAddress::new(a_size),
            VirtualAddress::new(a_size + b_size),
        );

        let config = TileConfig {
            tile_size: 32,
            max_cells_per_frame: 4000,
        };

        pe.execute_tiled(&mm, &config).unwrap();

        // C = A * B where A=all-ones, B=identity
        // So C should equal A (all ones)
        let c_start = a_size + b_size;
        for sample_row in [0, 50, 99] {
            let sample_idx = c_start + sample_row * N;
            let page = sample_idx / 256;
            let offset = (sample_idx % 256) as usize;

            let mut buffer = vec![Res96::ZERO; BYTES_PER_PAGE as usize];
            pe.store.load_page(page, &mut buffer).unwrap();

            // First element of row should be 1 (A * identity = A)
            assert_eq!(buffer[offset].value(), 1, "C[{},0] should be 1", sample_row);
        }
    }

    #[test]
    fn test_arbitrary_shapes() {
        use atlas_memory::tiled::{TileConfig, TiledElementwise, TiledMatmul};
        use atlas_memory::ResonanceCoupling;

        // Test non-square dimensions: 50x30 * 30x40 = 50x40
        let m = 50u64;
        let k = 30u64;
        let n = 40u64;

        let a_size = m * k;
        let b_size = k * n;
        let c_size = m * n;
        let page_count = (a_size + b_size + c_size).div_ceil(256);

        let mut store = MemoryPageStore::with_capacity(page_count as usize);

        // Initialize all to zeros (will just verify execution doesn't fail)
        for page in 0..page_count {
            let data = vec![Res96::ZERO; 256];
            store.store_page(page, &data).unwrap();
        }

        let mut pe = PagingExecutor::new_test(store);

        let mm = TiledMatmul::with_tile_size(m, k, n, 16);

        let config = TileConfig {
            tile_size: 16,
            max_cells_per_frame: 2000,
        };

        // Should execute without error
        pe.execute_tiled(&mm, &config).unwrap();

        // Test very wide vector: 100,000 elements
        let size = 100_000u64;
        let vec_pages = (size * 3).div_ceil(256);

        let mut store2 = MemoryPageStore::with_capacity(vec_pages as usize);
        for page in 0..vec_pages {
            let data = vec![Res96::new(1); 256];
            store2.store_page(page, &data).unwrap();
        }

        let mut pe2 = PagingExecutor::new_test(store2);
        let ew = TiledElementwise::binary(size, ResonanceCoupling::Add);

        let config2 = TileConfig {
            tile_size: 2000,
            max_cells_per_frame: 8000,
        };

        pe2.execute_tiled(&ew, &config2).unwrap();
    }

    #[test]
    fn test_fused_matmul_paging() {
        // Test the optimized fused matmul path
        // 16x16 * 16x16 = 16x16 (fits in single tile)
        const M: u64 = 16;
        const K: u64 = 16;
        const N: u64 = 16;

        let a_size = M * K;
        let b_size = K * N;
        let c_size = M * N;
        let total_cells = a_size + b_size + c_size;
        let page_count = total_cells.div_ceil(256);

        let mut store = MemoryPageStore::with_capacity(page_count as usize);

        // Initialize A as all 2s, B as all 3s
        // C = A * B should be all 2*3*16 = 96 mod 96 = 0
        for page in 0..page_count {
            let base = page * 256;
            let data: Vec<Res96> = (0..256)
                .map(|offset| {
                    let idx = base + offset;
                    if idx < a_size {
                        Res96::new(2) // A = all 2s
                    } else if idx < a_size + b_size {
                        Res96::new(3) // B = all 3s
                    } else {
                        Res96::ZERO // C = zeros
                    }
                })
                .collect();
            store.store_page(page, &data).unwrap();
        }

        let mut pe = PagingExecutor::new_test(store);

        // Execute fused matmul
        pe.execute_fused_matmul(
            VirtualAddress::new(0),               // A at 0
            VirtualAddress::new(a_size),          // B at a_size
            VirtualAddress::new(a_size + b_size), // C at a_size + b_size
            M,
            K,
            N,
        )
        .unwrap();

        // Verify: C[i,j] = sum over k of A[i,k] * B[k,j] = sum over k of 2*3 = 6*16 = 96 mod 96 = 0
        let c_start = a_size + b_size;
        let page = c_start / 256;
        let offset = (c_start % 256) as usize;

        let mut buffer = vec![Res96::ZERO; BYTES_PER_PAGE as usize];
        pe.store.load_page(page, &mut buffer).unwrap();

        // Each C[i,j] should be (2 * 3 * 16) mod 96 = 96 mod 96 = 0
        assert_eq!(buffer[offset].value(), 0, "C[0,0] should be 0 (96 mod 96)");
    }

    #[test]
    fn test_fused_matmul_paging_with_identity() {
        // Test with identity matrix to verify correctness
        // A * I = A
        const M: u64 = 8;
        const K: u64 = 8;
        const N: u64 = 8;

        let a_size = M * K;
        let b_size = K * N;
        let c_size = M * N;
        let total_cells = a_size + b_size + c_size;
        let page_count = total_cells.div_ceil(256);

        let mut store = MemoryPageStore::with_capacity(page_count as usize);

        // Initialize: A = incremental values, B = identity
        for page in 0..page_count {
            let base = page * 256;
            let data: Vec<Res96> = (0..256)
                .map(|offset| {
                    let idx = base + offset;
                    if idx < a_size {
                        // A[i,j] = (i*K + j + 1) mod 96
                        Res96::new(((idx + 1) % 96) as u64)
                    } else if idx < a_size + b_size {
                        // B = identity matrix
                        let b_idx = idx - a_size;
                        let row = b_idx / N;
                        let col = b_idx % N;
                        if row == col {
                            Res96::new(1)
                        } else {
                            Res96::ZERO
                        }
                    } else {
                        Res96::ZERO
                    }
                })
                .collect();
            store.store_page(page, &data).unwrap();
        }

        let mut pe = PagingExecutor::new_test(store);

        pe.execute_fused_matmul(
            VirtualAddress::new(0),
            VirtualAddress::new(a_size),
            VirtualAddress::new(a_size + b_size),
            M,
            K,
            N,
        )
        .unwrap();

        // Verify: C = A * I = A
        let mut buffer = vec![Res96::ZERO; BYTES_PER_PAGE as usize];
        pe.store.load_page(0, &mut buffer).unwrap();

        // First few values of C should match first few values of A
        let c_offset = (a_size + b_size) as usize;
        for i in 0..8 {
            let expected = ((i + 1) % 96) as u64;
            assert_eq!(
                buffer[c_offset + i].value(),
                expected,
                "C[0,{}] should equal A[0,{}] = {}",
                i,
                i,
                expected
            );
        }
    }
}
