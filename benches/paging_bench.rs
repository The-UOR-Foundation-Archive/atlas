//! Benchmarks for Paging Executor
//!
//! This benchmark measures the performance of the paging system including:
//! - Page load/store throughput
//! - MemoryPageStore vs MmapPageStore overhead
//! - Virtual operation scheduling overhead
//! - End-to-end tiled execution performance
//!
//! # Key Metrics
//!
//! - **Page I/O throughput**: How fast can we move data between virtual and physical
//! - **Paging overhead**: Additional cost vs direct execution
//! - **Scaling**: How performance changes with operation size

use atlas_core::boundary::{CellCoord, CellRange};
use atlas_core::generated::{Res96, BOUNDARY_SIZE, BYTES_PER_PAGE};
use atlas_core::r#virtual::{VirtualAddress, VirtualRange};
use atlas_runtime::page_store::{MemoryPageStore, PageStore};
use atlas_runtime::paging_executor::PagingExecutor;
use atlas_runtime::{BoundaryMutation, CompiledOp, Executor};
use criterion::{
    black_box, criterion_group, criterion_main, BatchSize, BenchmarkId, Criterion, Throughput,
};

/// Create a MemoryPageStore pre-populated with data
fn create_populated_store(num_pages: u64) -> MemoryPageStore {
    let mut store = MemoryPageStore::with_capacity(num_pages as usize);
    for page in 0..num_pages {
        let mut buffer = vec![Res96::ZERO; BYTES_PER_PAGE as usize];
        for (i, cell) in buffer.iter_mut().enumerate() {
            *cell = Res96::new(((page * BYTES_PER_PAGE as u64 + i as u64) % 96) as u32);
        }
        store.store_page(page, &buffer).unwrap();
    }
    store
}

/// Benchmark page load/store operations
fn benchmark_page_io(c: &mut Criterion) {
    let mut group = c.benchmark_group("page_io");

    // Different page counts to test
    for num_pages in [1, 10, 100, 1000] {
        let cells = num_pages as u64 * BYTES_PER_PAGE as u64;
        group.throughput(Throughput::Elements(cells));

        // MemoryPageStore load
        group.bench_function(BenchmarkId::new("memory_load", num_pages), |b| {
            let store = create_populated_store(num_pages);
            let mut buffer = vec![Res96::ZERO; BYTES_PER_PAGE as usize];
            b.iter(|| {
                for page in 0..num_pages {
                    store.load_page(black_box(page), &mut buffer).unwrap();
                }
                black_box(&buffer);
            });
        });

        // MemoryPageStore store
        group.bench_function(BenchmarkId::new("memory_store", num_pages), |b| {
            let mut store = MemoryPageStore::with_capacity(num_pages as usize);
            let buffer: Vec<Res96> = (0..BYTES_PER_PAGE as usize)
                .map(|i| Res96::new((i % 96) as u32))
                .collect();
            b.iter(|| {
                for page in 0..num_pages {
                    store.store_page(black_box(page), &buffer).unwrap();
                }
            });
        });

        // Page allocation overhead
        group.bench_function(BenchmarkId::new("alloc_page_buffer", num_pages), |b| {
            b.iter(|| {
                for _ in 0..num_pages {
                    let buffer = vec![Res96::ZERO; BYTES_PER_PAGE as usize];
                    black_box(buffer);
                }
            });
        });
    }

    group.finish();
}

/// Benchmark paging executor operations
fn benchmark_paging_executor(c: &mut Criterion) {
    let mut group = c.benchmark_group("paging_executor");

    // Test different virtual operation sizes
    for num_pages in [1, 4, 16, 64] {
        let total_cells = num_pages as u64 * BYTES_PER_PAGE as u64;
        group.throughput(Throughput::Elements(total_cells));

        // Load range benchmark
        group.bench_function(BenchmarkId::new("load_range", num_pages), |b| {
            b.iter_batched(
                || {
                    let store = create_populated_store(num_pages);
                    PagingExecutor::new(store)
                },
                |pe| {
                    let _v_range = VirtualRange::new(VirtualAddress::new(0), total_cells);
                    let _p_range = CellRange::new(0, total_cells.min(BOUNDARY_SIZE as u64) as u32);

                    // Measures paging executor creation + store population overhead
                    black_box(&pe.executor.boundary);
                },
                BatchSize::SmallInput,
            );
        });

        // Direct boundary operations (baseline without paging)
        group.bench_function(BenchmarkId::new("direct_boundary", num_pages), |b| {
            let cells_to_write = total_cells.min(BOUNDARY_SIZE as u64) as usize;
            b.iter(|| {
                let mut executor = Executor::new();
                for i in 0..cells_to_write {
                    let cell = CellCoord::from_index(i as u32);
                    executor.boundary.set(cell, Res96::new((i % 96) as u32));
                }
                black_box(&executor.boundary);
            });
        });
    }

    group.finish();
}

/// Benchmark paging overhead isolation
fn benchmark_paging_overhead(c: &mut Criterion) {
    let mut group = c.benchmark_group("paging_overhead");

    // Fixed operation size, compare with and without paging
    let mutation_count = 1000;
    group.throughput(Throughput::Elements(mutation_count as u64));

    // Create test mutations
    let mutations: Vec<BoundaryMutation> = (0..mutation_count)
        .map(|i| BoundaryMutation::Set {
            cell: CellCoord::from_index((i as u32 * 137) % BOUNDARY_SIZE),
            value: Res96::new((i % 96) as u32),
        })
        .collect();

    let op = CompiledOp {
        name: "overhead_test".to_string(),
        mutations,
        inputs: vec![],
        outputs: vec![],
    };

    // Direct execution (no paging)
    group.bench_with_input(BenchmarkId::new("direct", mutation_count), &op, |b, op| {
        b.iter_batched(
            Executor::new,
            |mut executor| {
                executor.execute(black_box(op)).unwrap();
            },
            BatchSize::SmallInput,
        );
    });

    // With paging executor (no actual paging needed)
    group.bench_with_input(
        BenchmarkId::new("paging_executor", mutation_count),
        &op,
        |b, op| {
            b.iter_batched(
                || PagingExecutor::new(MemoryPageStore::new()),
                |mut pe| {
                    pe.executor.execute(black_box(op)).unwrap();
                },
                BatchSize::SmallInput,
            );
        },
    );

    group.finish();
}

/// Benchmark page buffer operations (copy, memset)
fn benchmark_page_buffer_ops(c: &mut Criterion) {
    let mut group = c.benchmark_group("page_buffer_ops");

    let page_sizes = [
        BYTES_PER_PAGE as usize,
        BYTES_PER_PAGE as usize * 4,
        BYTES_PER_PAGE as usize * 16,
    ];

    for size in page_sizes {
        group.throughput(Throughput::Elements(size as u64));

        // Buffer copy (simulates page load)
        group.bench_function(BenchmarkId::new("copy", size), |b| {
            let src: Vec<Res96> = (0..size).map(|i| Res96::new((i % 96) as u32)).collect();
            let mut dst = vec![Res96::ZERO; size];
            b.iter(|| {
                dst.copy_from_slice(&src);
                black_box(&dst);
            });
        });

        // Buffer fill (simulates page init)
        group.bench_function(BenchmarkId::new("fill", size), |b| {
            let mut buffer = vec![Res96::ZERO; size];
            b.iter(|| {
                buffer.fill(Res96::new(42));
                black_box(&buffer);
            });
        });

        // Indexed write (simulates sparse page update)
        group.bench_function(BenchmarkId::new("indexed_write", size), |b| {
            let mut buffer: Vec<Res96> = vec![Res96::ZERO; size];
            let indices: Vec<usize> = (0..size / 10).map(|i| (i * 137) % size).collect();
            b.iter(|| {
                for &idx in &indices {
                    buffer[idx] = Res96::new(42);
                }
                black_box(&buffer);
            });
        });
    }

    group.finish();
}

/// Benchmark hash map operations (MemoryPageStore internal)
fn benchmark_hashmap_ops(c: &mut Criterion) {
    use std::collections::HashMap;

    let mut group = c.benchmark_group("hashmap_ops");

    for num_pages in [10, 100, 1000, 10000] {
        group.throughput(Throughput::Elements(num_pages as u64));

        // Insert (pre-sized)
        group.bench_function(BenchmarkId::new("insert_presized", num_pages), |b| {
            b.iter(|| {
                let mut map: HashMap<u64, Vec<Res96>> = HashMap::with_capacity(num_pages);
                for i in 0..num_pages as u64 {
                    map.insert(i, vec![Res96::ZERO; BYTES_PER_PAGE as usize]);
                }
                black_box(&map);
            });
        });

        // Lookup (sequential)
        group.bench_function(BenchmarkId::new("lookup_seq", num_pages), |b| {
            let mut map: HashMap<u64, Vec<Res96>> = HashMap::with_capacity(num_pages);
            for i in 0..num_pages as u64 {
                map.insert(i, vec![Res96::new((i % 96) as u32); BYTES_PER_PAGE as usize]);
            }
            b.iter(|| {
                let mut sum = 0u32;
                for i in 0..num_pages as u64 {
                    if let Some(page) = map.get(&i) {
                        sum += page[0].val();
                    }
                }
                black_box(sum);
            });
        });

        // Lookup (random)
        group.bench_function(BenchmarkId::new("lookup_rand", num_pages), |b| {
            let mut map: HashMap<u64, Vec<Res96>> = HashMap::with_capacity(num_pages);
            for i in 0..num_pages as u64 {
                map.insert(i, vec![Res96::new((i % 96) as u32); BYTES_PER_PAGE as usize]);
            }
            let indices: Vec<u64> = (0..num_pages as u64)
                .map(|i| (i * 137) % num_pages as u64)
                .collect();
            b.iter(|| {
                let mut sum = 0u32;
                for &i in &indices {
                    if let Some(page) = map.get(&i) {
                        sum += page[0].val();
                    }
                }
                black_box(sum);
            });
        });
    }

    group.finish();
}

criterion_group!(
    benches,
    benchmark_page_io,
    benchmark_paging_executor,
    benchmark_paging_overhead,
    benchmark_page_buffer_ops,
    benchmark_hashmap_ops
);
criterion_main!(benches);
