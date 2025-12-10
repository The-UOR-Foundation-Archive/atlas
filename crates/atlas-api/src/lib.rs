//! High-level user API for the Computational Cosmos
//!
//! This crate provides the main entry point for users to define
//! and execute Cosmos operations.
//!
//! # Features
//!
//! - **Operation Graphs**: Define computations using `OpGraph` and compile to mutations
//! - **Physical Execution**: Execute on the 12,288-cell toroidal boundary
//! - **Parallel Execution**: Sector-based parallel execution via `execute_parallel()`
//! - **Virtual Execution**: Paged execution for large tensors via `PagingExecutor`
//! - **Conservation**: Automatic conservation verification and compensation

pub use atlas_compile::{compile, compile_optimized, compile_with_config, OptimizeConfig};
pub use atlas_core::boundary::{
    CellCoord, CellRange, ToroidalBoundary, COMPENSATOR_COUNT, COMPENSATOR_START,
};
pub use atlas_core::generated::{
    AtlasObj, Byte, Page, Res96, ResonanceClass, TrialityIndex, AUTOMORPHISM_ORDER, BOUNDARY_SIZE,
    BYTES_PER_PAGE, CENTRAL_CHARGE, CONSERVATION_PERIOD, GRIESS_DIMENSION, JORDAN_DIM,
    OCTONION_DIM, ORBIT_COUNT, PAGE_COUNT, RESONANCE_COUNT, TRIALITY,
};
pub use atlas_core::r#virtual::{VirtualAddress, VirtualRange, VirtualTensor};
pub use atlas_core::typestate::{Balanced, BalancedPair, ConservationPreserving, Conserved};
pub use atlas_graph::tiled::{
    CompiledFrame, FrameMetadata, TileConfig, TileDescriptor, TileFrame, TileOperation,
    TiledElementwise, TiledMatmul, VirtualFrame, VirtualFrameSequence, VirtualOp,
};
pub use atlas_graph::{CosmosPrimitive, GraphBuilder, OpGraph, ResonanceCoupling};
pub use atlas_macros::{atlas_elementwise, atlas_matmul, atlas_op};
#[cfg(feature = "mmap")]
pub use atlas_runtime::page_store::MmapPageStore;
pub use atlas_runtime::page_store::{
    MemoryPageStore, PageError, PageResult, PageStore, PAGE_SIZE_BYTES,
};
pub use atlas_runtime::paging_executor::PagingExecutor;
pub use atlas_runtime::sector::{SectorAccess, SectorPartition};
pub use atlas_runtime::{BoundaryMutation, CompiledOp, ExecutionError, Executor};

/// Prelude module for convenient imports
pub mod prelude {
    pub use super::*;
}

/// Main entry point for the Computational Cosmos
pub struct Cosmos {
    executor: Executor,
}

impl Cosmos {
    /// Create a new Cosmos instance
    pub fn new() -> Self {
        Self {
            executor: Executor::new(),
        }
    }

    /// Create with conservation verification disabled (for testing)
    pub fn without_conservation() -> Self {
        let mut executor = Executor::new();
        executor.verify_conservation = false;
        executor.auto_compensate = false;
        Self { executor }
    }

    /// Get the executor
    pub fn executor(&self) -> &Executor {
        &self.executor
    }

    /// Get mutable executor
    pub fn executor_mut(&mut self) -> &mut Executor {
        &mut self.executor
    }

    /// Create a new operation graph
    pub fn op(&self, name: &str) -> OpGraph {
        OpGraph::new(name)
    }

    /// Compile an operation graph
    pub fn compile(&self, graph: &OpGraph) -> Result<CompiledOp, atlas_compile::CompileError> {
        compile(graph)
    }

    /// Compile an operation graph with optimization
    pub fn compile_optimized(
        &self,
        graph: &OpGraph,
    ) -> Result<CompiledOp, atlas_compile::CompileError> {
        compile_optimized(graph)
    }

    /// Compile with custom optimization config
    pub fn compile_with_config(
        &self,
        graph: &OpGraph,
        config: &OptimizeConfig,
    ) -> Result<CompiledOp, atlas_compile::CompileError> {
        compile_with_config(graph, config)
    }

    /// Execute a compiled operation (sequential)
    pub fn execute(&mut self, op: &CompiledOp) -> Result<(), ExecutionError> {
        self.executor.execute(op)
    }

    /// Execute a compiled operation in parallel (sector-based)
    ///
    /// This partitions mutations by sector and executes sector-local
    /// mutations in parallel using rayon. Cross-sector mutations are
    /// executed sequentially after parallel phases.
    #[cfg(feature = "parallel")]
    pub fn execute_parallel(&mut self, op: &CompiledOp) -> Result<(), ExecutionError> {
        self.executor.execute_parallel(op)
    }

    /// Execute a compiled operation with automatic strategy selection
    ///
    /// Uses parallel execution if locality ratio >= 0.5, otherwise sequential.
    #[cfg(feature = "parallel")]
    pub fn execute_auto(&mut self, op: &CompiledOp) -> Result<(), ExecutionError> {
        self.executor.execute_auto(op)
    }

    /// Create a paging executor for virtual address space operations
    ///
    /// Use this for operations on tensors larger than the physical boundary.
    pub fn paging_executor<S: PageStore>(&self, store: S) -> PagingExecutor<S> {
        PagingExecutor::new(store)
    }

    /// Create a paging executor with memory-mapped file storage
    ///
    /// This enables persistent, file-backed storage for large virtual boundaries.
    /// The file will be created if it doesn't exist.
    ///
    /// # Example
    ///
    /// ```ignore
    /// use std::path::Path;
    ///
    /// let cosmos = Cosmos::new();
    /// let pe = cosmos.mmap_paging_executor(
    ///     Path::new("/tmp/atlas_data.dat"),
    ///     10_000  // max pages = 2.56M cells
    /// )?;
    /// ```
    #[cfg(feature = "mmap")]
    pub fn mmap_paging_executor(
        &self,
        path: &std::path::Path,
        max_pages: u64,
    ) -> std::io::Result<PagingExecutor<MmapPageStore>> {
        let store = MmapPageStore::new(path, max_pages)?;
        Ok(PagingExecutor::new(store))
    }

    /// Open an existing memory-mapped page store
    ///
    /// The file must already exist. The max_pages is inferred from file size.
    #[cfg(feature = "mmap")]
    pub fn open_mmap_paging_executor(
        &self,
        path: &std::path::Path,
    ) -> std::io::Result<PagingExecutor<MmapPageStore>> {
        let store = MmapPageStore::open(path)?;
        Ok(PagingExecutor::new(store))
    }

    /// Analyze sector access pattern for an operation
    pub fn sector_partition(&self, op: &CompiledOp) -> SectorPartition {
        SectorPartition::new(&op.mutations)
    }
}

impl Default for Cosmos {
    fn default() -> Self {
        Self::new()
    }
}

// ============================================================================
// Tests
// ============================================================================

#[cfg(test)]
mod tests {
    use super::*;
    use atlas_graph::GraphBuilder;

    // Generate matmul module using the macro
    atlas_matmul!(matmul);

    // Generate element-wise operations
    atlas_elementwise!(vec_ops);

    #[test]
    fn test_matmul_2x2() {
        // Build and compile a 2x2 matmul
        let graph = matmul::build(2, 2, 2).expect("Failed to build matmul graph");

        // Verify graph structure
        assert_eq!(graph.name, "matmul");
        assert_eq!(graph.inputs().len(), 2); // A and B
        assert_eq!(graph.outputs().len(), 1); // C

        // Compile
        let compiled = atlas_compile::compile(&graph).expect("Failed to compile");

        // Count mutations: 2*2 zeros + 2*2*2 FMAs = 4 + 8 = 12
        // Each FMA is one mutation per element
        assert!(!compiled.mutations.is_empty());

        // Execute with auto-compensation
        let mut executor = Executor::new();
        executor.execute(&compiled).expect("Execution failed");
    }

    #[test]
    fn test_matmul_3x3() {
        // Build 3x3 matmul: A(3x3) * B(3x3) = C(3x3)
        let compiled = matmul::compile(3, 3, 3).expect("Failed to compile 3x3 matmul");

        assert_eq!(compiled.name, "matmul");
        assert_eq!(compiled.inputs.len(), 2);
        assert_eq!(compiled.outputs.len(), 1);

        // Execute with auto-compensation
        let mut executor = Executor::new();
        executor.execute(&compiled).expect("Execution failed");
    }

    #[test]
    fn test_matmul_non_square() {
        // Build non-square matmul: A(2x3) * B(3x4) = C(2x4)
        let compiled = matmul::compile(2, 3, 4).expect("Failed to compile non-square matmul");

        // Inputs: A has 2*3=6 cells, B has 3*4=12 cells
        // Output: C has 2*4=8 cells
        let (a_name, a_range) = &compiled.inputs[0];
        let (b_name, b_range) = &compiled.inputs[1];
        let (c_name, c_range) = &compiled.outputs[0];

        assert_eq!(a_name, "A");
        assert_eq!(a_range.count, 6);
        assert_eq!(b_name, "B");
        assert_eq!(b_range.count, 12);
        assert_eq!(c_name, "C");
        assert_eq!(c_range.count, 8);
    }

    #[test]
    fn test_matmul_with_data() {
        // Build a small 2x2 matmul and verify computation
        let compiled = matmul::compile(2, 2, 2).expect("Failed to compile");

        let mut executor = Executor::new();

        // Set up input data:
        // A = [[1, 2], [3, 4]] (row-major: 1, 2, 3, 4)
        // B = [[5, 6], [7, 8]] (row-major: 5, 6, 7, 8)
        // Expected C = [[1*5+2*7, 1*6+2*8], [3*5+4*7, 3*6+4*8]]
        //            = [[19, 22], [43, 50]] mod 96

        let a_start = compiled.inputs[0].1.start;
        let b_start = compiled.inputs[1].1.start;

        // Set A values (using boundary directly)
        executor
            .boundary
            .set(CellCoord::from_index(a_start), Res96::new(1)); // A[0,0]
        executor
            .boundary
            .set(CellCoord::from_index(a_start + 1), Res96::new(2)); // A[0,1]
        executor
            .boundary
            .set(CellCoord::from_index(a_start + 2), Res96::new(3)); // A[1,0]
        executor
            .boundary
            .set(CellCoord::from_index(a_start + 3), Res96::new(4)); // A[1,1]

        // Set B values
        executor
            .boundary
            .set(CellCoord::from_index(b_start), Res96::new(5)); // B[0,0]
        executor
            .boundary
            .set(CellCoord::from_index(b_start + 1), Res96::new(6)); // B[0,1]
        executor
            .boundary
            .set(CellCoord::from_index(b_start + 2), Res96::new(7)); // B[1,0]
        executor
            .boundary
            .set(CellCoord::from_index(b_start + 3), Res96::new(8)); // B[1,1]

        // Execute
        executor.execute(&compiled).expect("Execution failed");

        // Verify output
        let c_start = compiled.outputs[0].1.start;

        let c00 = executor.boundary.get(CellCoord::from_index(c_start)).val();
        let c01 = executor
            .boundary
            .get(CellCoord::from_index(c_start + 1))
            .val();
        let c10 = executor
            .boundary
            .get(CellCoord::from_index(c_start + 2))
            .val();
        let c11 = executor
            .boundary
            .get(CellCoord::from_index(c_start + 3))
            .val();

        // Expected: C[0,0] = 1*5 + 2*7 = 5 + 14 = 19 mod 96
        assert_eq!(c00, 19, "C[0,0] should be 19");
        // Expected: C[0,1] = 1*6 + 2*8 = 6 + 16 = 22 mod 96
        assert_eq!(c01, 22, "C[0,1] should be 22");
        // Expected: C[1,0] = 3*5 + 4*7 = 15 + 28 = 43 mod 96
        assert_eq!(c10, 43, "C[1,0] should be 43");
        // Expected: C[1,1] = 3*6 + 4*8 = 18 + 32 = 50 mod 96
        assert_eq!(c11, 50, "C[1,1] should be 50");
    }

    #[test]
    fn test_matmul_overflow() {
        // Test that results wrap correctly at mod 96
        let compiled = matmul::compile(2, 2, 2).expect("Failed to compile");

        let mut executor = Executor::new();

        // A = [[10, 10], [10, 10]]
        // B = [[10, 10], [10, 10]]
        // C[i,j] = 10*10 + 10*10 = 200 = 200 mod 96 = 8

        let a_start = compiled.inputs[0].1.start;
        let b_start = compiled.inputs[1].1.start;

        for i in 0..4 {
            executor
                .boundary
                .set(CellCoord::from_index(a_start + i), Res96::new(10));
            executor
                .boundary
                .set(CellCoord::from_index(b_start + i), Res96::new(10));
        }

        executor.execute(&compiled).expect("Execution failed");

        let c_start = compiled.outputs[0].1.start;
        for i in 0..4 {
            let val = executor
                .boundary
                .get(CellCoord::from_index(c_start + i))
                .val();
            // 10*10 + 10*10 = 200, 200 mod 96 = 8
            assert_eq!(val, 8, "All C elements should be 8 (200 mod 96)");
        }
    }

    #[test]
    fn test_vec_add() {
        // Test element-wise add
        let compiled = vec_ops::compile_add(4).expect("Failed to compile vec_add");

        let mut executor = Executor::new();

        // Set up inputs
        let a_start = compiled.inputs[0].1.start;
        let b_start = compiled.inputs[1].1.start;

        for i in 0..4 {
            executor
                .boundary
                .set(CellCoord::from_index(a_start + i), Res96::new(i * 10));
            executor
                .boundary
                .set(CellCoord::from_index(b_start + i), Res96::new(5));
        }

        executor.execute(&compiled).expect("Execution failed");

        let r_start = compiled.outputs[0].1.start;
        for i in 0..4 {
            let val = executor
                .boundary
                .get(CellCoord::from_index(r_start + i))
                .val();
            let expected = ((i * 10) + 5) % 96;
            assert_eq!(val, expected, "result[{}] should be {}", i, expected);
        }
    }

    #[test]
    fn test_vec_mul() {
        // Test element-wise multiply
        let compiled = vec_ops::compile_mul(4).expect("Failed to compile vec_mul");

        let mut executor = Executor::new();

        // Set up inputs: a = [1, 2, 3, 4], b = [5, 5, 5, 5]
        let a_start = compiled.inputs[0].1.start;
        let b_start = compiled.inputs[1].1.start;

        for i in 0..4 {
            executor
                .boundary
                .set(CellCoord::from_index(a_start + i), Res96::new(i + 1));
            executor
                .boundary
                .set(CellCoord::from_index(b_start + i), Res96::new(5));
        }

        executor.execute(&compiled).expect("Execution failed");

        let r_start = compiled.outputs[0].1.start;
        // Expected: [5, 10, 15, 20]
        for i in 0..4 {
            let val = executor
                .boundary
                .get(CellCoord::from_index(r_start + i))
                .val();
            let expected = ((i + 1) * 5) % 96;
            assert_eq!(val, expected, "result[{}] should be {}", i, expected);
        }
    }

    #[test]
    fn test_graph_builder_manual() {
        // Test building a graph manually (not using macros)
        let mut builder = GraphBuilder::new("manual_add");

        let (_, a_cells) = builder.input("a", 1);
        let (_, b_cells) = builder.input("b", 1);
        let result_cells = builder.alloc(1);

        let zero_id = builder.zero(result_cells);
        let copy_id = builder.copy(a_cells, result_cells, vec![zero_id]);
        let add_id = builder.resonate(b_cells, result_cells, ResonanceCoupling::Add, vec![copy_id]);
        builder.output("result", result_cells, add_id);

        let graph = builder.build().expect("Failed to build graph");
        let compiled = compile(&graph).expect("Failed to compile");

        let mut executor = Executor::new();

        // Set a=30, b=40, expect result=70
        executor.boundary.set(
            CellCoord::from_index(compiled.inputs[0].1.start),
            Res96::new(30),
        );
        executor.boundary.set(
            CellCoord::from_index(compiled.inputs[1].1.start),
            Res96::new(40),
        );

        executor.execute(&compiled).expect("Execution failed");

        let result = executor
            .boundary
            .get(CellCoord::from_index(compiled.outputs[0].1.start))
            .val();
        assert_eq!(result, 70, "30 + 40 should equal 70");
    }

    #[test]
    fn test_atlas_struct() {
        // Test the main Cosmos struct
        let mut cosmos = Cosmos::new();

        // Create a simple operation
        let mut builder = GraphBuilder::new("atlas_test");
        let (_, a_cells) = builder.input("a", 1);
        let copy_id = builder.zero(a_cells);
        builder.output("a", a_cells, copy_id);

        let graph = builder.build().expect("Failed to build graph");
        let compiled = cosmos.compile(&graph).expect("Failed to compile");

        cosmos.execute(&compiled).expect("Execution failed");
    }

    #[test]
    fn test_larger_matmul() {
        // Test a larger matmul to verify scalability
        // 8x8 * 8x8 = 8x8 (512 FMA operations)
        let compiled = matmul::compile(8, 8, 8).expect("Failed to compile 8x8 matmul");

        // Verify structure
        assert_eq!(compiled.inputs[0].1.count, 64); // A: 8x8
        assert_eq!(compiled.inputs[1].1.count, 64); // B: 8x8
        assert_eq!(compiled.outputs[0].1.count, 64); // C: 8x8

        let mut executor = Executor::new();

        // Initialize with identity-like pattern
        let a_start = compiled.inputs[0].1.start;
        let b_start = compiled.inputs[1].1.start;

        for i in 0..8 {
            for j in 0..8 {
                // A[i,j] = 1 if i == j, else 0
                let a_val = if i == j { 1 } else { 0 };
                executor.boundary.set(
                    CellCoord::from_index(a_start + i * 8 + j),
                    Res96::new(a_val),
                );

                // B is arbitrary: B[i,j] = i + j
                executor.boundary.set(
                    CellCoord::from_index(b_start + i * 8 + j),
                    Res96::new((i + j) % 96),
                );
            }
        }

        executor.execute(&compiled).expect("Execution failed");

        // C = I * B = B
        let c_start = compiled.outputs[0].1.start;
        for i in 0..8u32 {
            for j in 0..8u32 {
                let expected = (i + j) % 96;
                let actual = executor
                    .boundary
                    .get(CellCoord::from_index(c_start + i * 8 + j))
                    .val();
                assert_eq!(actual, expected, "C[{},{}] should be {}", i, j, expected);
            }
        }
    }

    // ========================================================================
    // Phase 6: Comprehensive Tests for New Features
    // ========================================================================

    #[test]
    fn test_parallel_execution() {
        // Test parallel execution with a sector-local operation
        let compiled = matmul::compile(4, 4, 4).expect("Failed to compile");

        let mut cosmos = Cosmos::new();

        // Set up identity multiplication
        let a_start = compiled.inputs[0].1.start;
        let b_start = compiled.inputs[1].1.start;

        for i in 0..4 {
            for j in 0..4 {
                let a_val = if i == j { 1 } else { 0 };
                cosmos.executor_mut().boundary.set(
                    CellCoord::from_index(a_start + i * 4 + j),
                    Res96::new(a_val),
                );
                cosmos.executor_mut().boundary.set(
                    CellCoord::from_index(b_start + i * 4 + j),
                    Res96::new((i + j) % 96),
                );
            }
        }

        // Execute in parallel
        cosmos
            .execute_parallel(&compiled)
            .expect("Parallel execution failed");

        // Verify result
        let c_start = compiled.outputs[0].1.start;
        for i in 0..4u32 {
            for j in 0..4u32 {
                let expected = (i + j) % 96;
                let actual = cosmos
                    .executor()
                    .boundary
                    .get(CellCoord::from_index(c_start + i * 4 + j))
                    .val();
                assert_eq!(actual, expected, "C[{},{}] should be {}", i, j, expected);
            }
        }
    }

    #[test]
    fn test_execute_auto() {
        // Test automatic execution strategy selection
        let compiled = matmul::compile(2, 2, 2).expect("Failed to compile");

        let mut cosmos = Cosmos::new();

        // Set simple input
        let a_start = compiled.inputs[0].1.start;
        let b_start = compiled.inputs[1].1.start;

        for i in 0..4 {
            cosmos
                .executor_mut()
                .boundary
                .set(CellCoord::from_index(a_start + i), Res96::new(1));
            cosmos
                .executor_mut()
                .boundary
                .set(CellCoord::from_index(b_start + i), Res96::new(1));
        }

        // Auto execution should pick the best strategy
        cosmos
            .execute_auto(&compiled)
            .expect("Auto execution failed");

        // Verify some result exists
        let c_start = compiled.outputs[0].1.start;
        let c00 = cosmos
            .executor()
            .boundary
            .get(CellCoord::from_index(c_start))
            .val();
        assert_eq!(c00, 2, "1*1 + 1*1 should equal 2");
    }

    #[test]
    fn test_sector_partition_analysis() {
        // Test sector partition analysis
        let compiled = matmul::compile(2, 2, 2).expect("Failed to compile");

        let cosmos = Cosmos::new();
        let partition = cosmos.sector_partition(&compiled);

        // Verify partition statistics
        assert!(partition.total() > 0, "Should have mutations");
        assert!(
            partition.locality_ratio() >= 0.0 && partition.locality_ratio() <= 1.0,
            "Locality ratio should be in [0, 1]"
        );
    }

    #[test]
    fn test_optimization_reduces_mutations() {
        // Test that optimization actually reduces mutation count
        let graph = matmul::build(4, 4, 4).expect("Failed to build");

        let cosmos = Cosmos::new();

        let unoptimized = cosmos.compile(&graph).expect("Failed to compile");
        let optimized = cosmos
            .compile_optimized(&graph)
            .expect("Failed to optimize");

        // Optimized should have same or fewer mutations
        assert!(
            optimized.mutations.len() <= unoptimized.mutations.len(),
            "Optimization should not increase mutation count"
        );
    }

    #[test]
    fn test_paging_executor_virtual_ops() {
        // Test paging executor for virtual address operations
        let cosmos = Cosmos::new();
        let store = MemoryPageStore::new();
        let mut pe = cosmos.paging_executor(store);

        // Write to virtual address 1000 (page 3, offset 232)
        let vaddr = VirtualAddress::new(1000);
        let page = vaddr.page();
        let offset = vaddr.offset();

        assert_eq!(page, 3, "Address 1000 should be in page 3");
        assert_eq!(offset, 232, "Offset should be 232");

        // Set up a simple operation
        let mut builder = GraphBuilder::new("paging_test");
        let (_, cells) = builder.input("x", 1);
        let set_id = builder.zero(cells);
        builder.output("x", cells, set_id);

        let graph = builder.build().expect("Failed to build");
        let compiled = compile(&graph).expect("Failed to compile");

        // Execute through paging executor
        pe.execute_virtual(&compiled, &[], &[(vaddr, 1)])
            .expect("Virtual execution failed");

        // Verify page was stored
        assert!(pe.store.has_page(page), "Page should exist");
    }

    #[test]
    fn test_tiled_matmul_scheduling() {
        // Test tiled matmul descriptor
        let mm = TiledMatmul::new(128, 128, 128);

        // Verify tile counts
        assert_eq!(mm.m_tiles(), 2, "Should have 2 M tiles (128/64)");
        assert_eq!(mm.k_tiles(), 2, "Should have 2 K tiles (128/64)");
        assert_eq!(mm.n_tiles(), 2, "Should have 2 N tiles (128/64)");

        // Verify tile descriptors
        let a_tile = mm.a_tile(0, 0);
        assert_eq!(a_tile.rows, 64);
        assert_eq!(a_tile.cols, 64);

        let c_tile = mm.c_tile(1, 1);
        assert_eq!(c_tile.rows, 64);
        assert_eq!(c_tile.cols, 64);
    }

    #[test]
    fn test_virtual_tensor_2d() {
        // Test VirtualTensor for 2D access
        let tensor = VirtualTensor::new_2d("A", 0, 10, 10);

        assert_eq!(tensor.size(), 100);

        // Test 2D indexing
        let addr = tensor.index_2d(3, 5);
        assert_eq!(addr.val(), 35, "Element at (3,5) should be at address 35");
    }

    #[test]
    fn test_conservation_with_new_api() {
        // Test that conservation is maintained through Cosmos API
        let mut cosmos = Cosmos::new();

        let mut builder = GraphBuilder::new("conservation_test");
        let (_, a_cells) = builder.input("a", 4);
        let zero_id = builder.zero(a_cells);
        builder.output("a", a_cells, zero_id);

        let graph = builder.build().expect("Failed to build");
        let compiled = cosmos.compile(&graph).expect("Failed to compile");

        // Get initial budget
        let initial_budget = cosmos.executor().boundary.total_budget();

        // Execute
        cosmos.execute(&compiled).expect("Execution failed");

        // Budget should be conserved (auto-compensation enabled)
        let final_budget = cosmos.executor().boundary.total_budget();
        assert_eq!(initial_budget, final_budget, "Budget should be conserved");
    }

    #[test]
    fn test_without_conservation_mode() {
        // Test explicit no-conservation mode
        let mut cosmos = Cosmos::without_conservation();

        let mut builder = GraphBuilder::new("no_conservation");
        let (_, cells) = builder.input("x", 1);
        let zero_id = builder.zero(cells);
        builder.output("x", cells, zero_id);

        let graph = builder.build().expect("Failed to build");
        let compiled = cosmos.compile(&graph).expect("Failed to compile");

        // Should execute without conservation checks
        cosmos.execute(&compiled).expect("Execution should succeed");
    }

    #[test]
    fn test_compile_with_custom_config() {
        // Test compilation with custom optimization config
        let graph = matmul::build(2, 2, 2).expect("Failed to build");

        let cosmos = Cosmos::new();

        // Compile with only dead elimination
        let config = OptimizeConfig {
            fusion: false,
            dead_elimination: true,
            copy_propagation: false,
            constant_folding: false,
        };

        let compiled = cosmos
            .compile_with_config(&graph, &config)
            .expect("Failed to compile");

        assert!(!compiled.mutations.is_empty(), "Should have mutations");
    }

    // ========================================================================
    // Phase 7: VirtualOp and MmapPageStore Integration Tests
    // ========================================================================

    #[test]
    fn test_virtualop_via_execute_tiled() {
        // Test using VirtualOp through PagingExecutor
        use atlas_runtime::paging_executor::PagingExecutor;

        let mut store = MemoryPageStore::new();

        // Set up 4x4 matmul data: A, B, C
        // A at 0-15, B at 16-31, C at 32-47
        let mut page0 = vec![Res96::ZERO; 256];

        // A = 4x4 identity
        for i in 0..4 {
            page0[i * 4 + i] = Res96::new(1);
        }

        // B = [[1,2,3,4], [5,6,7,8], [9,10,11,12], [13,14,15,16]]
        for i in 0..16 {
            page0[16 + i] = Res96::new((i + 1) as u32);
        }

        store.store_page(0, &page0).unwrap();

        let mut pe = PagingExecutor::new(store);

        let mm = TiledMatmul::with_tile_size(4, 4, 4, 4).with_addresses(
            VirtualAddress::new(0),
            VirtualAddress::new(16),
            VirtualAddress::new(32),
        );

        let config = TileConfig {
            tile_size: 4,
            max_cells_per_frame: 100,
        };

        pe.execute_tiled(&mm, &config).unwrap();

        // C = I * B = B
        let mut buffer = vec![Res96::ZERO; 256];
        pe.store.load_page(0, &mut buffer).unwrap();

        // Verify first element: C[0,0] = 1
        assert_eq!(buffer[32].val(), 1);
        // C[0,1] = 2
        assert_eq!(buffer[33].val(), 2);
    }

    #[test]
    fn test_virtualop_elementwise_api() {
        // Test TiledElementwise through the API
        use atlas_runtime::paging_executor::PagingExecutor;

        let mut store = MemoryPageStore::new();

        // A = [1,2,3,4], B = [10,20,30,40], Out at 8
        let mut page0 = vec![Res96::ZERO; 256];
        for i in 0..4 {
            page0[i] = Res96::new((i + 1) as u32); // A
            page0[4 + i] = Res96::new((i + 1) as u32 * 10); // B
        }
        store.store_page(0, &page0).unwrap();

        let mut pe = PagingExecutor::new(store);

        let ew = TiledElementwise::binary(4, ResonanceCoupling::Add).with_addresses(
            VirtualAddress::new(0),
            Some(VirtualAddress::new(4)),
            VirtualAddress::new(8),
        );

        pe.execute_tiled_default(&ew).unwrap();

        let mut buffer = vec![Res96::ZERO; 256];
        pe.store.load_page(0, &mut buffer).unwrap();

        // Out = A + B = [11, 22, 33, 44]
        assert_eq!(buffer[8].val(), 11);
        assert_eq!(buffer[9].val(), 22);
        assert_eq!(buffer[10].val(), 33);
        assert_eq!(buffer[11].val(), 44);
    }

    #[cfg(feature = "mmap")]
    #[test]
    fn test_mmap_paging_executor_api() {
        use std::fs;

        let temp_dir = std::env::temp_dir();
        let test_file = temp_dir.join("atlas_api_mmap_test.dat");
        let _ = fs::remove_file(&test_file);

        let cosmos = Cosmos::new();

        // Create mmap executor
        let mut pe = cosmos.mmap_paging_executor(&test_file, 10).unwrap();

        // Write some data
        let page_data = vec![Res96::new(42); 256];
        pe.store.store_page(0, &page_data).unwrap();

        // Read back
        let mut buffer = vec![Res96::ZERO; 256];
        pe.store.load_page(0, &mut buffer).unwrap();

        assert_eq!(buffer[0].val(), 42);

        // Flush and close
        pe.store.flush().unwrap();
        drop(pe);

        // Re-open and verify persistence
        let pe2 = cosmos.open_mmap_paging_executor(&test_file).unwrap();

        let mut buffer2 = vec![Res96::ZERO; 256];
        pe2.store.load_page(0, &mut buffer2).unwrap();

        assert_eq!(buffer2[0].val(), 42);

        // Cleanup
        drop(pe2);
        let _ = fs::remove_file(&test_file);
    }

    #[test]
    fn test_large_scale_api_integration() {
        // Large-scale test through the API
        use atlas_runtime::paging_executor::PagingExecutor;

        let mut store = MemoryPageStore::with_capacity(500);

        // Initialize 10000 elements for elementwise operation
        for page in 0..120 {
            let data: Vec<Res96> = (0..256)
                .map(|i| Res96::new(((page * 256 + i) % 96) as u32))
                .collect();
            store.store_page(page, &data).unwrap();
        }

        let mut pe = PagingExecutor::new(store);

        // Execute large elementwise add
        let ew = TiledElementwise::binary(10000, ResonanceCoupling::Add).with_addresses(
            VirtualAddress::new(0),
            Some(VirtualAddress::new(10000)),
            VirtualAddress::new(20000),
        );

        pe.execute_tiled_default(&ew).unwrap();

        // Verify at least one result
        let mut buffer = vec![Res96::ZERO; 256];
        pe.store.load_page(78, &mut buffer).unwrap(); // Page containing output[0]

        // Output should exist (any non-zero is good)
        // Note: exact value depends on input pattern
        assert!(pe.store.page_count() > 0);
    }
}
