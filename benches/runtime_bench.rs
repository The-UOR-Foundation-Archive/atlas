//! Benchmarks for atlas-runtime operations
//!
//! Measures performance of:
//! - FMA scalar CRT batch operations
//! - ResCRT operations (add, mul, conversion)
//! - ToroidalBoundary operations
//! - Triality sector operations
//! - Packed boundary operations
//! - ResonanceCodec encode/decode operations

use criterion::{criterion_group, criterion_main, BenchmarkId, Criterion, Throughput};
use std::hint::black_box;

use atlas::prelude::{Cell, Res96, ToroidalBoundary};
use atlas::runtime::{
    apply_batch, apply_batch_to_sector_branchless, fma_scalar_crt_batch, fma_scalar_packed_batch,
    BoundaryMutation, ResCRT, ResCRTPacked, CELLS_PER_SECTOR,
};

/// Benchmark FMA scalar CRT batch at various sizes
fn bench_fma_scalar_crt_batch(c: &mut Criterion) {
    let sizes: &[usize] = &[64, 256, 1024, 4096];

    let mut group = c.benchmark_group("fma_scalar_crt_batch");

    for &size in sizes {
        group.throughput(Throughput::Elements(size as u64));

        // Create input data
        let a: Vec<ResCRT> = (0..size)
            .map(|i| ResCRT::from_val((i as u32 * 17 + 5) % 96))
            .collect();
        let k = ResCRT::from_val(7);

        group.bench_with_input(BenchmarkId::new("elements", size), &size, |b, _| {
            let mut target: Vec<ResCRT> = vec![ResCRT::ZERO; size];
            b.iter(|| {
                fma_scalar_crt_batch(&mut target, &a, k);
                black_box(&target);
            })
        });
    }

    group.finish();
}

/// Benchmark FMA scalar packed CRT batch at various sizes (2× throughput variant)
///
/// This benchmarks the high-performance packed CRT path that uses 1-byte elements
/// instead of 2-byte, achieving 32 elements per AVX2 register vs 16.
fn bench_fma_scalar_packed_batch(c: &mut Criterion) {
    let sizes: &[usize] = &[64, 256, 1024, 4096];

    let mut group = c.benchmark_group("fma_scalar_packed_batch");

    for &size in sizes {
        group.throughput(Throughput::Elements(size as u64));

        // Create input data
        let a: Vec<ResCRTPacked> = (0..size)
            .map(|i| ResCRTPacked::from_val((i as u32 * 17 + 5) % 96))
            .collect();
        let k = ResCRTPacked::from_val(7);

        group.bench_with_input(BenchmarkId::new("elements", size), &size, |b, _| {
            let mut target: Vec<ResCRTPacked> = vec![ResCRTPacked::ZERO; size];
            b.iter(|| {
                fma_scalar_packed_batch(&mut target, &a, k);
                black_box(&target);
            })
        });
    }

    group.finish();
}

/// Benchmark ResCRT arithmetic operations
fn bench_rescrt_operations(c: &mut Criterion) {
    let mut group = c.benchmark_group("rescrt_operations");

    let a = ResCRT::from_val(42);
    let b = ResCRT::from_val(37);

    // Single operations
    group.bench_function("add_single", |bench| bench.iter(|| black_box(a.add(b))));

    group.bench_function("mul_single", |bench| bench.iter(|| black_box(a.mul(b))));

    group.bench_function("from_val", |bench| {
        bench.iter(|| black_box(ResCRT::from_val(42)))
    });

    group.bench_function("to_val", |bench| bench.iter(|| black_box(a.to_val())));

    // Batch operations (100 iterations)
    group.bench_function("add_batch_100", |bench| {
        bench.iter(|| {
            let mut acc = ResCRT::ZERO;
            for _ in 0..100 {
                acc = acc.add(a);
            }
            black_box(acc)
        })
    });

    group.bench_function("mul_batch_100", |bench| {
        bench.iter(|| {
            let mut acc = ResCRT::from_val(1);
            for _ in 0..100 {
                acc = acc.mul(a);
            }
            black_box(acc)
        })
    });

    group.finish();
}

/// Benchmark ToroidalBoundary operations
fn bench_toroidal_boundary(c: &mut Criterion) {
    let mut group = c.benchmark_group("toroidal_boundary");

    group.bench_function("new_atlas", |b| {
        b.iter(|| black_box(ToroidalBoundary::new_atlas()))
    });

    group.bench_function("new_zero", |b| {
        b.iter(|| black_box(ToroidalBoundary::new_zero()))
    });

    // Get/Set operations
    let mut boundary = ToroidalBoundary::new_zero();
    let cell = Cell::from_index(1000);
    let value = Res96::new(42);

    group.bench_function("get_single", |b| b.iter(|| black_box(boundary.get(cell))));

    group.bench_function("set_single", |b| b.iter(|| boundary.set(cell, value)));

    // Sequential access pattern
    group.bench_function("sequential_read_1024", |b| {
        b.iter(|| {
            let mut sum = 0u64;
            for i in 0..1024 {
                sum = sum.wrapping_add(boundary.get(Cell::from_index(i)).value());
            }
            black_box(sum)
        })
    });

    // Random access pattern (deterministic pseudo-random)
    let indices: Vec<usize> = (0..1024).map(|i| (i * 7919) % 12288).collect();

    group.bench_function("random_read_1024", |b| {
        b.iter(|| {
            let mut sum = 0u64;
            for &idx in &indices {
                sum = sum.wrapping_add(boundary.get(Cell::from_index(idx)).value());
            }
            black_box(sum)
        })
    });

    // Total budget calculation
    group.bench_function("total_budget", |b| {
        b.iter(|| black_box(boundary.total_budget()))
    });

    group.finish();
}

/// Benchmark BoundaryMutation batch operations
fn bench_boundary_mutations(c: &mut Criterion) {
    let mut group = c.benchmark_group("boundary_mutations");

    // Batch sizes
    let batch_sizes: &[usize] = &[10, 100, 1000];

    for &size in batch_sizes {
        group.throughput(Throughput::Elements(size as u64));

        // Create mutations
        let mutations: Vec<BoundaryMutation> = (0..size)
            .map(|i| BoundaryMutation::Set {
                cell: Cell::from_index(i % 12288),
                value: Res96::new((i as u64) % 96),
            })
            .collect();

        group.bench_with_input(
            BenchmarkId::new("set_batch", size),
            &mutations,
            |b, mutations| {
                b.iter_batched(
                    ToroidalBoundary::new_zero,
                    |mut boundary| {
                        apply_batch(&mut boundary, mutations);
                        black_box(boundary)
                    },
                    criterion::BatchSize::SmallInput,
                )
            },
        );

        // FMA mutations
        let fma_mutations: Vec<BoundaryMutation> = (0..size)
            .map(|i| BoundaryMutation::Fma {
                a: Cell::from_index(i % 12288),
                b: Cell::from_index((i + 1) % 12288),
                target: Cell::from_index((i + 2) % 12288),
            })
            .collect();

        group.bench_with_input(
            BenchmarkId::new("fma_batch", size),
            &fma_mutations,
            |b, mutations| {
                b.iter_batched(
                    || {
                        let mut boundary = ToroidalBoundary::new_zero();
                        // Initialize with some values
                        for i in 0..12288 {
                            boundary.set(Cell::from_index(i), Res96::new((i as u64) % 96));
                        }
                        boundary
                    },
                    |mut boundary| {
                        apply_batch(&mut boundary, mutations);
                        black_box(boundary)
                    },
                    criterion::BatchSize::SmallInput,
                )
            },
        );

        // Branchless set mutations (sector V only)
        let sector_v_mutations: Vec<BoundaryMutation> = (0..size)
            .map(|i| BoundaryMutation::Set {
                cell: Cell::from_index(i % CELLS_PER_SECTOR), // All in sector V
                value: Res96::new((i as u64) % 96),
            })
            .collect();

        group.bench_with_input(
            BenchmarkId::new("set_batch_branchless", size),
            &sector_v_mutations,
            |b, mutations| {
                b.iter_batched(
                    ToroidalBoundary::new_zero,
                    |mut boundary| {
                        apply_batch_to_sector_branchless(
                            &mut boundary.sectors[0].cells,
                            mutations,
                            0,
                        );
                        black_box(boundary)
                    },
                    criterion::BatchSize::SmallInput,
                )
            },
        );
    }

    group.finish();
}

/// Benchmark triality sector operations
fn bench_triality_sectors(c: &mut Criterion) {
    let mut group = c.benchmark_group("triality_sectors");

    // Benchmark sector budget calculation
    let mut boundary = ToroidalBoundary::new_zero();
    // Fill with varied values
    for i in 0..12288 {
        boundary.set(Cell::from_index(i), Res96::new((i as u64 * 7) % 96));
    }

    group.bench_function("total_budget_sequential", |b| {
        b.iter(|| black_box(boundary.total_budget()))
    });

    #[cfg(feature = "parallel")]
    group.bench_function("total_budget_parallel", |b| {
        b.iter(|| black_box(boundary.total_budget_parallel()))
    });

    // Benchmark single-sector operations (L1-hot path)
    group.throughput(Throughput::Elements(1000));

    let sector_v_mutations: Vec<BoundaryMutation> = (0..1000)
        .map(|i| BoundaryMutation::Set {
            cell: Cell::from_index(i % 4096), // All in sector V
            value: Res96::new((i as u64) % 96),
        })
        .collect();

    group.bench_function("single_sector_1000", |b| {
        b.iter_batched(
            ToroidalBoundary::new_zero,
            |mut boundary| {
                boundary
                    .apply_batch_to_sector(&sector_v_mutations, atlas::runtime::TrialityIndex::V);
                black_box(boundary)
            },
            criterion::BatchSize::SmallInput,
        )
    });

    // Benchmark parallel vs sequential batch operations
    group.throughput(Throughput::Elements(3000));

    let mixed_mutations: Vec<BoundaryMutation> = (0..3000)
        .map(|i| {
            let sector = i % 3;
            let base = sector * 4096;
            BoundaryMutation::Set {
                cell: Cell::from_index(base + (i / 3) % 4096),
                value: Res96::new((i as u64) % 96),
            }
        })
        .collect();

    group.bench_function("batch_3000_sequential", |b| {
        b.iter_batched(
            ToroidalBoundary::new_zero,
            |mut boundary| {
                apply_batch(&mut boundary, &mixed_mutations);
                black_box(boundary)
            },
            criterion::BatchSize::SmallInput,
        )
    });

    #[cfg(feature = "parallel")]
    group.bench_function("batch_3000_parallel", |b| {
        b.iter_batched(
            ToroidalBoundary::new_zero,
            |mut boundary| {
                boundary.apply_batch_parallel(&mixed_mutations);
                black_box(boundary)
            },
            criterion::BatchSize::SmallInput,
        )
    });

    // Benchmark sector access patterns
    group.throughput(Throughput::Elements(4096));

    group.bench_function("sequential_sector_read", |b| {
        b.iter(|| {
            let mut sum = 0u64;
            for i in 0..4096 {
                sum = sum.wrapping_add(boundary.get(Cell::from_index(i)).value());
            }
            black_box(sum)
        })
    });

    // Read across all sectors (cache-unfriendly)
    group.bench_function("strided_cross_sector_read", |b| {
        b.iter(|| {
            let mut sum = 0u64;
            for i in 0..4096 {
                // Stride across sectors: V, S, C, V, S, C, ...
                sum = sum.wrapping_add(boundary.get(Cell::from_index(i)).value());
                sum = sum.wrapping_add(boundary.get(Cell::from_index(i + 4096)).value());
                sum = sum.wrapping_add(boundary.get(Cell::from_index(i + 8192)).value());
            }
            black_box(sum)
        })
    });

    group.finish();
}

/// Benchmark packed boundary operations
///
/// Measures the memory-efficient packed boundary (12KB vs 96KB)
fn bench_packed_boundary(c: &mut Criterion) {
    use atlas::runtime::{PackedToroidalBoundary, PackedTrialitySector, ResCRTPacked};

    let mut group = c.benchmark_group("packed_boundary");

    // Benchmark packed boundary creation
    group.bench_function("new_zero", |b| {
        b.iter(|| black_box(PackedToroidalBoundary::new_zero()))
    });

    // Benchmark conversion from standard boundary
    let standard = ToroidalBoundary::new_zero();
    group.bench_function("from_boundary", |b| {
        b.iter(|| black_box(PackedToroidalBoundary::from_boundary(&standard)))
    });

    // Benchmark conversion to standard boundary
    let packed = PackedToroidalBoundary::new_zero();
    group.bench_function("to_boundary", |b| {
        b.iter(|| black_box(packed.to_boundary()))
    });

    // Benchmark get/set operations
    let mut packed_boundary = PackedToroidalBoundary::new_zero();
    let cell = Cell::from_index(1000);
    let value = ResCRTPacked::from_val(42);

    group.bench_function("get_single", |b| {
        b.iter(|| black_box(packed_boundary.get(cell)))
    });

    group.bench_function("set_single", |b| {
        b.iter(|| packed_boundary.set(cell, value))
    });

    // Sequential access pattern - should be ~8× faster due to smaller footprint
    group.throughput(Throughput::Elements(4096));
    group.bench_function("sequential_read_4096", |b| {
        b.iter(|| {
            let mut sum = 0u32;
            for i in 0..4096 {
                sum = sum.wrapping_add(packed_boundary.get(Cell::from_index(i)).to_val());
            }
            black_box(sum)
        })
    });

    // Benchmark SIMD FMA operations
    group.throughput(Throughput::Elements(4096));

    // Create test sectors
    let a_sector = PackedTrialitySector::new_filled(ResCRTPacked::from_val(7));
    let k = ResCRTPacked::from_val(3);

    group.bench_function("fma_sector_4096_simd", |b| {
        let mut target = PackedTrialitySector::new_zero();
        b.iter(|| {
            target.fma_scalar_simd(&a_sector, k);
            black_box(&target);
        })
    });

    group.bench_function("fma_sector_4096_scalar", |b| {
        let mut target = PackedTrialitySector::new_zero();
        b.iter(|| {
            target.fma_scalar(&a_sector, k);
            black_box(&target);
        })
    });

    group.finish();
}

/// Benchmark ResonanceCodec encode/decode operations
///
/// Measures throughput of the optimal base-96 codec using representation theory.
/// The codec achieves 6.585 bits per cell (97.2% efficiency) vs binary's 1 bit.
fn bench_resonance_codec(c: &mut Criterion) {
    use atlas::runtime::{
        codec_constants, PackedToroidalBoundary, PackedTrialitySector, ResonanceCodec,
    };

    let mut group = c.benchmark_group("resonance_codec");

    // Benchmark encode at various data sizes
    let sizes: &[usize] = &[12, 120, 1200, 3000]; // 1, 10, 100 quanta, and near-max sector

    for &size in sizes {
        group.throughput(Throughput::Bytes(size as u64));

        let data: Vec<u8> = (0..size).map(|i| (i * 17 + 5) as u8).collect();

        group.bench_with_input(BenchmarkId::new("encode_sector", size), &data, |b, data| {
            let mut sector = PackedTrialitySector::new_zero();
            b.iter(|| {
                let cells = ResonanceCodec::encode(data, &mut sector, 0);
                black_box(cells);
            })
        });

        group.bench_with_input(BenchmarkId::new("decode_sector", size), &data, |b, data| {
            let mut sector = PackedTrialitySector::new_zero();
            ResonanceCodec::encode(data, &mut sector, 0);
            b.iter(|| {
                let decoded = ResonanceCodec::decode(&sector, 0, data.len());
                black_box(decoded);
            })
        });
    }

    // Benchmark encode/decode roundtrip (combined operation)
    group.throughput(Throughput::Bytes(1200));
    let data_1200: Vec<u8> = (0..1200).map(|i| (i * 17 + 5) as u8).collect();

    group.bench_function("roundtrip_1200", |b| {
        let mut sector = PackedTrialitySector::new_zero();
        b.iter(|| {
            ResonanceCodec::encode(&data_1200, &mut sector, 0);
            let decoded = ResonanceCodec::decode(&sector, 0, 1200);
            black_box(decoded);
        })
    });

    // Benchmark full boundary encode/decode (max capacity ~9828 bytes)
    let boundary_data: Vec<u8> = (0..9000).map(|i| (i * 17 + 5) as u8).collect();
    group.throughput(Throughput::Bytes(9000));

    group.bench_function("encode_boundary_9000", |b| {
        let mut boundary = PackedToroidalBoundary::new_zero();
        b.iter(|| {
            let bytes = ResonanceCodec::encode_boundary(&boundary_data, &mut boundary);
            black_box(bytes);
        })
    });

    group.bench_function("decode_boundary_9000", |b| {
        let mut boundary = PackedToroidalBoundary::new_zero();
        ResonanceCodec::encode_boundary(&boundary_data, &mut boundary);
        b.iter(|| {
            let decoded = ResonanceCodec::decode_boundary(&boundary, 9000);
            black_box(decoded);
        })
    });

    // Benchmark cells_for_bytes calculation (should be near-instant)
    group.bench_function("cells_for_bytes", |b| {
        b.iter(|| black_box(codec_constants::cells_for_bytes(1000)))
    });

    group.bench_function("bytes_for_cells", |b| {
        b.iter(|| black_box(codec_constants::bytes_for_cells(1500)))
    });

    group.finish();
}

criterion_group!(
    benches,
    bench_fma_scalar_crt_batch,
    bench_fma_scalar_packed_batch,
    bench_rescrt_operations,
    bench_toroidal_boundary,
    bench_boundary_mutations,
    bench_triality_sectors,
    bench_packed_boundary,
    bench_resonance_codec,
);

criterion_main!(benches);
