//! Benchmarks for the project.
//!
//! Run with: cargo bench
//!
//! Note: Requires the `criterion` dependency. Add to Cargo.toml:
//! ```toml
//! [dev-dependencies]
//! criterion = "0.5"
//!
//! [[bench]]
//! name = "benchmark"
//! harness = false
//! ```

use criterion::{black_box, criterion_group, criterion_main, Criterion};
use my_project::{add, subtract};

fn benchmark_add(c: &mut Criterion) {
    c.bench_function("add", |b| b.iter(|| add(black_box(100), black_box(200))));
}

fn benchmark_subtract(c: &mut Criterion) {
    c.bench_function("subtract", |b| {
        b.iter(|| subtract(black_box(200), black_box(100)))
    });
}

criterion_group!(benches, benchmark_add, benchmark_subtract);
criterion_main!(benches);
