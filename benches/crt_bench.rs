//! Atlas CRT and Fusion Benchmarks
//!
//! Benchmarks for atlas primitives, runtime operations, and fusion maps.
//!
//! # What's Benchmarked
//!
//! - **CRT Operations**: ResCRT/ResCRTPacked creation, conversion, arithmetic
//! - **Res96 Operations**: Mirroring, crush, budget computations
//! - **Fusion Maps**: Activation map lookups (sigmoid, tanh, relu, gelu)
//! - **I/O Conversion**: to_crt/from_crt boundary conversion
//! - **ToroidalBoundary**: Get/set operations, total_budget computation

use atlas_primitives::Res96;
use atlas_runtime::atlas_core::crt::ResCRT;
use atlas_runtime::atlas_core::crt_packed::ResCRTPacked;
use atlas_runtime::fusion::{
    apply_class_map, class_representative, compose_class_maps, extract_class_from_f32,
    GELU_MAP, RELU_MAP, SIGMOID_MAP, TANH_MAP,
};
use atlas_runtime::io::{from_crt, to_crt};
use atlas_runtime::{Cell, ToroidalBoundary};

use criterion::{black_box, criterion_group, criterion_main, BenchmarkId, Criterion, Throughput};

// ============================================================================
// CRT Creation and Conversion Benchmarks
// ============================================================================

/// Benchmark ResCRT creation from values
fn benchmark_crt_creation(c: &mut Criterion) {
    let mut group = c.benchmark_group("crt_creation");

    let sizes = [1_000, 10_000, 100_000, 1_000_000];

    for size in sizes {
        group.throughput(Throughput::Elements(size as u64));

        // ResCRT (2-byte) creation
        group.bench_function(BenchmarkId::new("ResCRT", size), |bench| {
            bench.iter(|| {
                let v: Vec<ResCRT> = (0..size)
                    .map(|i| ResCRT::from_val(black_box(i as u32 % 96)))
                    .collect();
                v[0]
            });
        });

        // ResCRTPacked (1-byte) creation
        group.bench_function(BenchmarkId::new("ResCRTPacked", size), |bench| {
            bench.iter(|| {
                let v: Vec<ResCRTPacked> = (0..size)
                    .map(|i| ResCRTPacked::from_val(black_box(i as u32 % 96)))
                    .collect();
                v[0]
            });
        });

        // Res96 creation
        group.bench_function(BenchmarkId::new("Res96", size), |bench| {
            bench.iter(|| {
                let v: Vec<Res96> = (0..size)
                    .map(|i| Res96::new(black_box(i as u64 % 96)))
                    .collect();
                v[0]
            });
        });
    }

    group.finish();
}

/// Benchmark CRT conversion to/from values
fn benchmark_crt_conversion(c: &mut Criterion) {
    let mut group = c.benchmark_group("crt_conversion");

    let sizes = [1_000, 10_000, 100_000];

    for size in sizes {
        group.throughput(Throughput::Elements(size as u64));

        let crt_data: Vec<ResCRT> = (0..size).map(|i| ResCRT::from_val(i as u32 % 96)).collect();
        let packed_data: Vec<ResCRTPacked> =
            (0..size).map(|i| ResCRTPacked::from_val(i as u32 % 96)).collect();

        // ResCRT to value
        group.bench_function(BenchmarkId::new("ResCRT_to_val", size), |bench| {
            bench.iter(|| {
                let sum: u32 = crt_data.iter().map(|x| black_box(*x).to_val()).sum();
                sum
            });
        });

        // ResCRTPacked to value
        group.bench_function(BenchmarkId::new("ResCRTPacked_to_val", size), |bench| {
            bench.iter(|| {
                let sum: u32 = packed_data.iter().map(|x| black_box(*x).to_val()).sum();
                sum
            });
        });

        // ResCRT <-> ResCRTPacked conversion
        group.bench_function(BenchmarkId::new("CRT_to_Packed", size), |bench| {
            bench.iter(|| {
                let v: Vec<ResCRTPacked> = crt_data
                    .iter()
                    .map(|x| ResCRTPacked::from_crt(black_box(*x)))
                    .collect();
                v[0]
            });
        });

        group.bench_function(BenchmarkId::new("Packed_to_CRT", size), |bench| {
            bench.iter(|| {
                let v: Vec<ResCRT> = packed_data.iter().map(|x| black_box(*x).to_crt()).collect();
                v[0]
            });
        });
    }

    group.finish();
}

/// Benchmark CRT arithmetic operations
fn benchmark_crt_arithmetic(c: &mut Criterion) {
    let mut group = c.benchmark_group("crt_arithmetic");

    let sizes = [1_000, 10_000, 100_000];

    for size in sizes {
        group.throughput(Throughput::Elements(size as u64));

        let a: Vec<ResCRT> = (0..size).map(|i| ResCRT::from_val(i as u32 % 96)).collect();
        let b: Vec<ResCRT> = (0..size).map(|i| ResCRT::from_val((i * 7) as u32 % 96)).collect();

        // CRT addition
        group.bench_function(BenchmarkId::new("add", size), |bench| {
            bench.iter(|| {
                let v: Vec<ResCRT> = a
                    .iter()
                    .zip(b.iter())
                    .map(|(x, y)| black_box(*x).add(black_box(*y)))
                    .collect();
                v[0]
            });
        });

        // CRT multiplication
        group.bench_function(BenchmarkId::new("mul", size), |bench| {
            bench.iter(|| {
                let v: Vec<ResCRT> = a
                    .iter()
                    .zip(b.iter())
                    .map(|(x, y)| black_box(*x).mul(black_box(*y)))
                    .collect();
                v[0]
            });
        });
    }

    group.finish();
}

// ============================================================================
// Res96 Operation Benchmarks
// ============================================================================

/// Benchmark Res96 operations (mirror, crush, budget)
fn benchmark_res96_ops(c: &mut Criterion) {
    let mut group = c.benchmark_group("res96_ops");

    let sizes = [1_000, 10_000, 100_000];

    for size in sizes {
        group.throughput(Throughput::Elements(size as u64));

        let data: Vec<Res96> = (0..size).map(|i| Res96::new(i as u64 % 96)).collect();

        // Mirror operation
        group.bench_function(BenchmarkId::new("mirror", size), |bench| {
            bench.iter(|| {
                let v: Vec<Res96> = data.iter().map(|x| black_box(*x).mirror()).collect();
                v[0]
            });
        });

        // Crush operation (to bool)
        group.bench_function(BenchmarkId::new("crush", size), |bench| {
            bench.iter(|| {
                let count: usize = data.iter().filter(|x| black_box(**x).crush()).count();
                count
            });
        });

        // Signed budget
        group.bench_function(BenchmarkId::new("signed_budget", size), |bench| {
            bench.iter(|| {
                let sum: i32 = data.iter().map(|x| black_box(*x).signed_budget() as i32).sum();
                sum
            });
        });
    }

    group.finish();
}

// ============================================================================
// Fusion Map Benchmarks
// ============================================================================

/// Benchmark fusion map lookups (O(1) activation functions)
fn benchmark_fusion_maps(c: &mut Criterion) {
    let mut group = c.benchmark_group("fusion_maps");

    let sizes = [1_000, 10_000, 100_000];

    for size in sizes {
        group.throughput(Throughput::Elements(size as u64));

        // Create test data as Res96 values
        let data: Vec<Res96> = (0..size).map(|i| Res96::new(i as u64 % 96)).collect();

        // Sigmoid map lookup
        group.bench_function(BenchmarkId::new("sigmoid", size), |bench| {
            bench.iter(|| {
                let v: Vec<Res96> = data
                    .iter()
                    .map(|x| apply_class_map(&SIGMOID_MAP, black_box(*x)))
                    .collect();
                v[0]
            });
        });

        // Tanh map lookup
        group.bench_function(BenchmarkId::new("tanh", size), |bench| {
            bench.iter(|| {
                let v: Vec<Res96> = data
                    .iter()
                    .map(|x| apply_class_map(&TANH_MAP, black_box(*x)))
                    .collect();
                v[0]
            });
        });

        // ReLU map lookup
        group.bench_function(BenchmarkId::new("relu", size), |bench| {
            bench.iter(|| {
                let v: Vec<Res96> = data
                    .iter()
                    .map(|x| apply_class_map(&RELU_MAP, black_box(*x)))
                    .collect();
                v[0]
            });
        });

        // GELU map lookup
        group.bench_function(BenchmarkId::new("gelu", size), |bench| {
            bench.iter(|| {
                let v: Vec<Res96> = data
                    .iter()
                    .map(|x| apply_class_map(&GELU_MAP, black_box(*x)))
                    .collect();
                v[0]
            });
        });
    }

    group.finish();
}

/// Benchmark fusion map composition
fn benchmark_fusion_composition(c: &mut Criterion) {
    let mut group = c.benchmark_group("fusion_composition");

    // Compose two maps
    group.bench_function("compose_two", |bench| {
        bench.iter(|| compose_class_maps(black_box(&SIGMOID_MAP), black_box(&TANH_MAP)));
    });

    // Compose and apply
    let composed = compose_class_maps(&SIGMOID_MAP, &TANH_MAP);
    let data: Vec<Res96> = (0..10_000).map(|i| Res96::new(i as u64 % 96)).collect();

    group.throughput(Throughput::Elements(10_000));
    group.bench_function("apply_composed", |bench| {
        bench.iter(|| {
            let v: Vec<Res96> = data
                .iter()
                .map(|x| apply_class_map(black_box(&composed), black_box(*x)))
                .collect();
            v[0]
        });
    });

    group.finish();
}

/// Benchmark class extraction from f32
fn benchmark_class_extraction(c: &mut Criterion) {
    let mut group = c.benchmark_group("class_extraction");

    let sizes = [1_000, 10_000, 100_000];

    for size in sizes {
        group.throughput(Throughput::Elements(size as u64));

        // Generate f32 values in reasonable range
        let floats: Vec<f32> = (0..size).map(|i| (i as f32 / size as f32) * 2.0 - 1.0).collect();

        group.bench_function(BenchmarkId::new("extract_class", size), |bench| {
            bench.iter(|| {
                let v: Vec<u8> = floats
                    .iter()
                    .map(|x| extract_class_from_f32(black_box(*x)))
                    .collect();
                v[0]
            });
        });

        group.bench_function(BenchmarkId::new("class_representative", size), |bench| {
            let classes: Vec<u8> = floats.iter().map(|x| extract_class_from_f32(*x)).collect();
            bench.iter(|| {
                let v: Vec<f32> = classes
                    .iter()
                    .map(|c| class_representative(black_box(*c)))
                    .collect();
                v[0]
            });
        });
    }

    group.finish();
}

// ============================================================================
// I/O Conversion Benchmarks
// ============================================================================

/// Benchmark I/O boundary conversion (to_crt / from_crt)
fn benchmark_io_conversion(c: &mut Criterion) {
    let mut group = c.benchmark_group("io_conversion");

    let sizes = [1_000, 10_000, 100_000];

    for size in sizes {
        group.throughput(Throughput::Elements(size as u64));

        let scalar: Vec<u32> = (0..size).map(|i| i as u32 % 96).collect();
        let crt: Vec<ResCRT> = (0..size).map(|i| ResCRT::from_val(i as u32 % 96)).collect();

        group.bench_function(BenchmarkId::new("to_crt", size), |bench| {
            bench.iter(|| to_crt(black_box(&scalar)))
        });

        group.bench_function(BenchmarkId::new("from_crt", size), |bench| {
            bench.iter(|| from_crt(black_box(&crt)))
        });
    }

    group.finish();
}

// ============================================================================
// ToroidalBoundary Benchmarks
// ============================================================================

/// Benchmark ToroidalBoundary operations
fn benchmark_toroidal_boundary(c: &mut Criterion) {
    let mut group = c.benchmark_group("toroidal_boundary");

    // Get/set operations
    let iterations = 10_000;
    group.throughput(Throughput::Elements(iterations as u64));

    group.bench_function("get", |bench| {
        let boundary = ToroidalBoundary::new_test();
        let cells: Vec<Cell> = (0..iterations).map(|i| Cell::from_index(i % 12288)).collect();

        bench.iter(|| {
            let sum: u64 = cells.iter().map(|c| boundary.get(black_box(*c)).value()).sum();
            sum
        });
    });

    group.bench_function("set", |bench| {
        let mut boundary = ToroidalBoundary::new_test();
        let cells: Vec<Cell> = (0..iterations).map(|i| Cell::from_index(i % 12288)).collect();
        let values: Vec<Res96> = (0..iterations).map(|i| Res96::new(i as u64 % 96)).collect();

        bench.iter(|| {
            for (cell, val) in cells.iter().zip(values.iter()) {
                boundary.set(black_box(*cell), black_box(*val));
            }
        });
    });

    // Total budget computation
    group.bench_function("total_budget", |bench| {
        let boundary = ToroidalBoundary::new_test();

        bench.iter(|| boundary.total_budget())
    });

    group.finish();
}

// ============================================================================
// Memory Efficiency Benchmarks
// ============================================================================

/// Benchmark memory operations for different representations
fn benchmark_memory_efficiency(c: &mut Criterion) {
    let mut group = c.benchmark_group("memory_efficiency");

    let n = 1_000_000;

    // CRT: 2 bytes per element
    let crt_data: Vec<ResCRT> = (0..n).map(|i| ResCRT::from_val(i as u32 % 96)).collect();

    // Packed CRT: 1 byte per element
    let packed_data: Vec<ResCRTPacked> =
        (0..n).map(|i| ResCRTPacked::from_val(i as u32 % 96)).collect();

    // Res96: 8 bytes per element (u64)
    let res96_data: Vec<Res96> = (0..n).map(|i| Res96::new(i as u64 % 96)).collect();

    group.throughput(Throughput::Bytes((n * 2) as u64));
    group.bench_function("copy_crt_2byte", |bench| {
        let mut dst = vec![ResCRT::ZERO; n];
        bench.iter(|| {
            dst.copy_from_slice(black_box(&crt_data));
            dst[0]
        });
    });

    group.throughput(Throughput::Bytes(n as u64));
    group.bench_function("copy_packed_1byte", |bench| {
        let mut dst = vec![ResCRTPacked::ZERO; n];
        bench.iter(|| {
            dst.copy_from_slice(black_box(&packed_data));
            dst[0]
        });
    });

    group.throughput(Throughput::Bytes((n * 8) as u64));
    group.bench_function("copy_res96_8byte", |bench| {
        let mut dst = vec![Res96::ZERO; n];
        bench.iter(|| {
            dst.copy_from_slice(black_box(&res96_data));
            dst[0]
        });
    });

    group.finish();
}

criterion_group!(
    benches,
    benchmark_crt_creation,
    benchmark_crt_conversion,
    benchmark_crt_arithmetic,
    benchmark_res96_ops,
    benchmark_fusion_maps,
    benchmark_fusion_composition,
    benchmark_class_extraction,
    benchmark_io_conversion,
    benchmark_toroidal_boundary,
    benchmark_memory_efficiency,
);
criterion_main!(benches);
