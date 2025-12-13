//! Benchmarks for atlas-runtime operations
//!
//! Measures performance of:
//! - FMA scalar CRT batch operations
//! - ResCRT operations (add, mul, conversion)
//! - ToroidalBoundary operations
//! - Encoding/Decoding operations

use criterion::{black_box, criterion_group, criterion_main, BenchmarkId, Criterion, Throughput};

use atlas::prelude::{Cell, Res96, ToroidalBoundary};
use atlas::runtime::{
    apply_batch, decode_u32, decode_u8, encode_u32, encode_u8, fma_scalar_crt_batch,
    BoundaryMutation, ResCRT,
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
    }

    group.finish();
}

/// Benchmark encoding/decoding operations
fn bench_encoding(c: &mut Criterion) {
    let mut group = c.benchmark_group("encoding");
    let mut boundary = ToroidalBoundary::new_zero();

    group.bench_function("encode_u8", |b| {
        b.iter(|| {
            encode_u8(black_box(0xAB), &mut boundary, 0);
        })
    });

    encode_u8(0xAB, &mut boundary, 0);
    group.bench_function("decode_u8", |b| {
        b.iter(|| black_box(decode_u8(&boundary, 0)))
    });

    group.bench_function("encode_u32", |b| {
        b.iter(|| {
            encode_u32(black_box(0xDEAD_BEEF), &mut boundary, 0);
        })
    });

    encode_u32(0xDEAD_BEEF, &mut boundary, 0);
    group.bench_function("decode_u32", |b| {
        b.iter(|| black_box(decode_u32(&boundary, 0)))
    });

    // Batch encoding
    group.throughput(Throughput::Elements(64));
    group.bench_function("encode_u32_batch_64", |b| {
        b.iter(|| {
            for i in 0..64 {
                encode_u32((i as u32) * 12345, &mut boundary, i * 32);
            }
            black_box(&boundary);
        })
    });

    group.finish();
}

criterion_group!(
    benches,
    bench_fma_scalar_crt_batch,
    bench_rescrt_operations,
    bench_toroidal_boundary,
    bench_boundary_mutations,
    bench_encoding,
);

criterion_main!(benches);
