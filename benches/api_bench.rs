//! Benchmarks for the Cosmos API
//!
//! Measures performance of:
//! - `Cosmos::new()` initialization
//! - `Cosmos::axioms()` retrieval
//! - `Cosmos::constants()` retrieval
//! - `Cosmos::matmul_large()` at various matrix sizes

use criterion::{black_box, criterion_group, criterion_main, Criterion};
#[cfg(target_arch = "x86_64")]
use criterion::{BenchmarkId, Throughput};

use atlas::Cosmos;

/// Benchmark `Cosmos::new()` initialization
fn bench_cosmos_new(c: &mut Criterion) {
    c.bench_function("cosmos_new", |b| b.iter(|| black_box(Cosmos::new())));
}

/// Benchmark `Cosmos::axioms()`
fn bench_cosmos_axioms(c: &mut Criterion) {
    let cosmos = Cosmos::new();
    c.bench_function("cosmos_axioms", |b| b.iter(|| black_box(cosmos.axioms())));
}

/// Benchmark `Cosmos::constants()`
fn bench_cosmos_constants(c: &mut Criterion) {
    let cosmos = Cosmos::new();
    c.bench_function("cosmos_constants", |b| {
        b.iter(|| black_box(cosmos.constants()))
    });
}

/// Benchmark `Cosmos::matmul_large()` at various matrix sizes
#[cfg(target_arch = "x86_64")]
fn bench_matmul_large(c: &mut Criterion) {
    let cosmos = Cosmos::new();
    let sizes: &[(usize, usize)] = &[(8, 8), (64, 64), (256, 256), (512, 512)];

    let mut group = c.benchmark_group("matmul_large");

    for &(m, n) in sizes {
        let elements = m * n;
        group.throughput(Throughput::Elements(elements as u64));
        group.bench_with_input(
            BenchmarkId::new("size", format!("{m}x{n}")),
            &(m, n),
            |b, &(m, n)| b.iter(|| black_box(cosmos.matmul_large(m, n))),
        );
    }

    group.finish();
}

#[cfg(not(target_arch = "x86_64"))]
fn bench_matmul_large(_c: &mut Criterion) {
    // matmul_large only available on x86_64
}

/// Benchmark to measure tracing overhead
///
/// This benchmark measures operations that have tracing instrumentation.
/// Compare results with/without tracing feature to measure overhead.
fn bench_tracing_overhead(c: &mut Criterion) {
    let mut group = c.benchmark_group("tracing_overhead");

    // Cosmos initialization (INFO level tracing)
    group.bench_function("new_with_tracing", |b| b.iter(|| black_box(Cosmos::new())));

    // Axioms retrieval (DEBUG level tracing)
    let cosmos = Cosmos::new();
    group.bench_function("axioms_with_tracing", |b| {
        b.iter(|| black_box(cosmos.axioms()))
    });

    // Constants retrieval (DEBUG level tracing)
    group.bench_function("constants_with_tracing", |b| {
        b.iter(|| black_box(cosmos.constants()))
    });

    // Matrix multiplication (INFO level tracing)
    #[cfg(target_arch = "x86_64")]
    group.bench_function("matmul_64x64_with_tracing", |b| {
        b.iter(|| black_box(cosmos.matmul_large(64, 64)))
    });

    group.finish();
}

criterion_group!(
    benches,
    bench_cosmos_new,
    bench_cosmos_axioms,
    bench_cosmos_constants,
    bench_matmul_large,
    bench_tracing_overhead,
);

criterion_main!(benches);
