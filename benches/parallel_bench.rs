//! Benchmarks for Parallel vs Sequential Execution
//!
//! This benchmark compares the performance of sequential and parallel
//! execution strategies at various scales, with throughput metrics.
//!
//! # Scales
//!
//! - Small: 100-10K mutations (typical operations)
//! - Medium: 50K-100K mutations (large operations)
//! - Large: 500K-1M mutations (stress testing, partition/SIMD only)
//!
//! Note: The physical boundary has 12,288 cells, so mutations at 1M scale
//! involve repeated writes to the same cells (useful for measuring raw throughput).

use atlas_core::boundary::{CellCoord, ToroidalBoundary};
use atlas_core::generated::{Res96, TrialityIndex, CELLS_PER_SECTOR, BOUNDARY_SIZE};
use atlas_runtime::sector::SectorPartition;
use atlas_runtime::{BoundaryMutation, CompiledOp, Executor};
use criterion::{
    black_box, criterion_group, criterion_main, BatchSize, BenchmarkId, Criterion, Throughput,
};

/// Create sector-local mutations for a given sector
fn create_sector_local_mutations(sector: TrialityIndex, count: usize) -> Vec<BoundaryMutation> {
    let base = match sector {
        TrialityIndex::V => 0,
        TrialityIndex::S => CELLS_PER_SECTOR,
        TrialityIndex::C => 2 * CELLS_PER_SECTOR,
    };

    (0..count)
        .map(|i| {
            let cell = CellCoord::from_index(base + (i as u32 % CELLS_PER_SECTOR));
            BoundaryMutation::Set {
                cell,
                value: Res96::new((i % 96) as u32),
            }
        })
        .collect()
}

/// Create mutations distributed across all sectors
fn create_distributed_mutations(count: usize) -> Vec<BoundaryMutation> {
    (0..count)
        .map(|i| {
            let cell = CellCoord::from_index((i as u32 * 137) % BOUNDARY_SIZE);
            BoundaryMutation::Set {
                cell,
                value: Res96::new((i % 96) as u32),
            }
        })
        .collect()
}

/// Create cross-sector mutations (copies between sectors)
fn create_cross_sector_mutations(count: usize) -> Vec<BoundaryMutation> {
    (0..count)
        .map(|i| {
            let from_idx = i as u32 % CELLS_PER_SECTOR;
            let to_idx = CELLS_PER_SECTOR + (i as u32 % CELLS_PER_SECTOR);
            BoundaryMutation::Copy {
                from: CellCoord::from_index(from_idx),
                to: CellCoord::from_index(to_idx),
            }
        })
        .collect()
}

/// Create an executor with conservation disabled for benchmarking
fn create_benchmark_executor() -> Executor {
    let mut executor = Executor::new();
    executor.verify_conservation = false;
    executor.auto_compensate = false;
    executor
}

fn benchmark_parallel_vs_sequential(c: &mut Criterion) {
    let mut group = c.benchmark_group("parallel_vs_sequential");

    // Test different mutation counts (limited to what fits in boundary)
    for count in [100, 1000, 5000, 10000] {
        // Set throughput metric for this count
        group.throughput(Throughput::Elements(count as u64));

        // Sector-local mutations (best case for parallel)
        let mut v_mutations = create_sector_local_mutations(TrialityIndex::V, count / 3);
        let s_mutations = create_sector_local_mutations(TrialityIndex::S, count / 3);
        let c_mutations = create_sector_local_mutations(TrialityIndex::C, count / 3);
        v_mutations.extend(s_mutations);
        v_mutations.extend(c_mutations);

        let op = CompiledOp {
            name: "bench_sector_local".to_string(),
            mutations: v_mutations,
            inputs: vec![],
            outputs: vec![],
        };

        // Sequential with iter_batched - measures only execution, not setup
        group.bench_with_input(
            BenchmarkId::new("sequential/sector_local", count),
            &op,
            |b, op| {
                b.iter_batched(
                    create_benchmark_executor,
                    |mut executor| {
                        executor.execute(black_box(op)).unwrap();
                    },
                    BatchSize::SmallInput,
                );
            },
        );

        // Parallel with iter_batched (only when feature enabled)
        #[cfg(feature = "parallel")]
        group.bench_with_input(
            BenchmarkId::new("parallel/sector_local", count),
            &op,
            |b, op| {
                b.iter_batched(
                    create_benchmark_executor,
                    |mut executor| {
                        executor.execute_parallel(black_box(op)).unwrap();
                    },
                    BatchSize::SmallInput,
                );
            },
        );

        // Distributed mutations
        let distributed = create_distributed_mutations(count);
        let op = CompiledOp {
            name: "bench_distributed".to_string(),
            mutations: distributed,
            inputs: vec![],
            outputs: vec![],
        };

        group.bench_with_input(
            BenchmarkId::new("sequential/distributed", count),
            &op,
            |b, op| {
                b.iter_batched(
                    create_benchmark_executor,
                    |mut executor| {
                        executor.execute(black_box(op)).unwrap();
                    },
                    BatchSize::SmallInput,
                );
            },
        );

        #[cfg(feature = "parallel")]
        group.bench_with_input(
            BenchmarkId::new("parallel/distributed", count),
            &op,
            |b, op| {
                b.iter_batched(
                    create_benchmark_executor,
                    |mut executor| {
                        executor.execute_parallel(black_box(op)).unwrap();
                    },
                    BatchSize::SmallInput,
                );
            },
        );
    }

    group.finish();
}

fn benchmark_auto_strategy(c: &mut Criterion) {
    let mut group = c.benchmark_group("auto_strategy");

    for count in [1000, 5000, 10000] {
        group.throughput(Throughput::Elements(count as u64));

        // Mix of sector-local and cross-sector
        let mut mutations = create_sector_local_mutations(TrialityIndex::V, count / 2);
        mutations.extend(create_cross_sector_mutations(count / 2));

        let op = CompiledOp {
            name: "bench_mixed".to_string(),
            mutations,
            inputs: vec![],
            outputs: vec![],
        };

        group.bench_with_input(BenchmarkId::new("execute_auto", count), &op, |b, op| {
            b.iter_batched(
                create_benchmark_executor,
                |mut executor| {
                    executor.execute_auto(black_box(op)).unwrap();
                },
                BatchSize::SmallInput,
            );
        });
    }

    group.finish();
}

/// Benchmark individual components to identify overhead sources
fn benchmark_components(c: &mut Criterion) {
    let mut group = c.benchmark_group("components");

    // Extended to larger scales for partition/apply benchmarks
    for count in [1_000, 10_000, 50_000, 100_000, 500_000, 1_000_000] {
        group.throughput(Throughput::Elements(count as u64));

        // Note: Mutations wrap around boundary for counts > 12,288
        let mutations = create_distributed_mutations(count);

        // Benchmark 1: Partition construction (allocation-free sector pattern analysis)
        group.bench_with_input(
            BenchmarkId::new("partition_only", count),
            &mutations,
            |b, mutations| {
                b.iter(|| SectorPartition::new(black_box(mutations)));
            },
        );

        // Only run apply benchmarks for counts that fit in boundary
        if count <= BOUNDARY_SIZE as usize {
            let op = CompiledOp {
                name: "bench_apply".to_string(),
                mutations: mutations.clone(),
                inputs: vec![],
                outputs: vec![],
            };
            group.bench_with_input(BenchmarkId::new("apply_only", count), &op, |b, op| {
                let mut boundary = ToroidalBoundary::new_atlas();
                b.iter(|| {
                    for m in &op.mutations {
                        m.apply(black_box(&mut boundary));
                    }
                });
            });
        }

        // Rayon scope overhead only (empty work)
        #[cfg(feature = "parallel")]
        if count == 10_000 {
            // Only need to measure this once
            group.bench_function(BenchmarkId::new("rayon_scope_empty", count), |b| {
                b.iter(|| {
                    rayon::scope(|s| {
                        s.spawn(|_| {});
                        s.spawn(|_| {});
                        s.spawn(|_| {});
                    });
                });
            });
        }
    }

    group.finish();
}

/// Benchmark optimized fast-path execution
fn benchmark_fast_path(c: &mut Criterion) {
    let mut group = c.benchmark_group("fast_path");

    for count in [1_000, 5_000, 10_000] {
        group.throughput(Throughput::Elements(count as u64));

        // Single-sector operations (ideal for fast-path)
        let mutations = create_sector_local_mutations(TrialityIndex::V, count);
        let op = CompiledOp {
            name: "bench_single_sector".to_string(),
            mutations,
            inputs: vec![],
            outputs: vec![],
        };

        group.bench_with_input(
            BenchmarkId::new("execute_optimized", count),
            &op,
            |b, op| {
                b.iter_batched(
                    create_benchmark_executor,
                    |mut executor| {
                        executor.execute_optimized(black_box(op)).unwrap();
                    },
                    BatchSize::SmallInput,
                );
            },
        );

        group.bench_with_input(
            BenchmarkId::new("execute_sequential", count),
            &op,
            |b, op| {
                b.iter_batched(
                    create_benchmark_executor,
                    |mut executor| {
                        executor.execute(black_box(op)).unwrap();
                    },
                    BatchSize::SmallInput,
                );
            },
        );
    }

    group.finish();
}

/// Benchmark SIMD batch operations
#[cfg(feature = "simd")]
fn benchmark_simd(c: &mut Criterion) {
    use atlas_runtime::simd;

    let mut group = c.benchmark_group("simd");

    for count in [1_000, 10_000, 100_000, 1_000_000] {
        group.throughput(Throughput::Elements(count as u64));

        // Mirror operation
        group.bench_function(BenchmarkId::new("mirror_batch", count), |b| {
            let mut cells: Vec<Res96> = (0..count).map(|i| Res96::new((i % 96) as u32)).collect();
            b.iter(|| {
                simd::mirror_batch(black_box(&mut cells));
            });
        });

        // Set operation
        group.bench_function(BenchmarkId::new("set_batch", count), |b| {
            let mut cells = vec![Res96::new(0); count];
            b.iter(|| {
                simd::set_batch(black_box(&mut cells), Res96::new(42));
            });
        });

        // Add constant operation
        group.bench_function(BenchmarkId::new("add_const_batch", count), |b| {
            let mut cells: Vec<Res96> = (0..count).map(|i| Res96::new((i % 96) as u32)).collect();
            b.iter(|| {
                simd::add_const_batch(black_box(&mut cells), 10);
            });
        });

        // Element-wise add operation
        group.bench_function(BenchmarkId::new("add_batch", count), |b| {
            let mut dst: Vec<Res96> = (0..count).map(|i| Res96::new((i % 96) as u32)).collect();
            let src: Vec<Res96> = (0..count).map(|i| Res96::new(((i * 2) % 96) as u32)).collect();
            b.iter(|| {
                simd::add_batch(black_box(&mut dst), black_box(&src));
            });
        });
    }

    group.finish();
}

/// Benchmark throughput ceiling (raw memory operations)
fn benchmark_throughput_ceiling(c: &mut Criterion) {
    let mut group = c.benchmark_group("throughput_ceiling");

    for count in [10_000, 100_000, 1_000_000] {
        group.throughput(Throughput::Elements(count as u64));

        // Raw memory write (theoretical ceiling for set operations)
        group.bench_function(BenchmarkId::new("raw_write", count), |b| {
            let mut data = vec![Res96::new(0); count];
            b.iter(|| {
                for i in 0..count {
                    data[i] = Res96::new((i % 96) as u32);
                }
                black_box(&data);
            });
        });

        // Raw memory copy
        group.bench_function(BenchmarkId::new("raw_copy", count), |b| {
            let src: Vec<Res96> = (0..count).map(|i| Res96::new((i % 96) as u32)).collect();
            let mut dst = vec![Res96::new(0); count];
            b.iter(|| {
                dst.copy_from_slice(&src);
                black_box(&dst);
            });
        });

        // Modular arithmetic overhead (add with mod 96)
        group.bench_function(BenchmarkId::new("modular_add", count), |b| {
            let mut data: Vec<u32> = (0..count).map(|i| (i % 96) as u32).collect();
            b.iter(|| {
                for i in 0..count {
                    data[i] = (data[i] + 10) % 96;
                }
                black_box(&data);
            });
        });
    }

    group.finish();
}

#[cfg(feature = "simd")]
criterion_group!(
    benches,
    benchmark_parallel_vs_sequential,
    benchmark_auto_strategy,
    benchmark_components,
    benchmark_fast_path,
    benchmark_simd,
    benchmark_throughput_ceiling
);

#[cfg(not(feature = "simd"))]
criterion_group!(
    benches,
    benchmark_parallel_vs_sequential,
    benchmark_auto_strategy,
    benchmark_components,
    benchmark_fast_path,
    benchmark_throughput_ceiling
);

criterion_main!(benches);
