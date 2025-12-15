//! Benchmarks for the Computation Functor

use atlas_primitives::Cell;
use atlas_program::{ComputationFunctor, ProgMor, ProgState};
use criterion::{black_box, criterion_group, criterion_main, Criterion};

fn bench_map_obj(c: &mut Criterion) {
    let state = ProgState::new_atlas();

    c.bench_function("map_obj", |b| {
        b.iter(|| ComputationFunctor::map_obj(black_box(&state)))
    });
}

fn bench_map_mor(c: &mut Criterion) {
    let state = ProgState::new_atlas();
    let morphism = ProgMor::swap(Cell::from_index(0), Cell::from_index(1));

    c.bench_function("map_mor", |b| {
        b.iter(|| {
            ComputationFunctor::map_mor(black_box(&morphism), black_box(&state), black_box(&state))
        })
    });
}

fn bench_apply_morphism(c: &mut Criterion) {
    let morphism = ProgMor::swap(Cell::from_index(0), Cell::from_index(1));

    c.bench_function("apply_morphism", |b| {
        b.iter_batched(
            || ProgState::new_atlas(),
            |state| morphism.apply(black_box(state)),
            criterion::BatchSize::SmallInput,
        )
    });
}

fn bench_trace(c: &mut Criterion) {
    let morphisms: Vec<_> = (0..100)
        .map(|i| ProgMor::swap(Cell::from_index(i * 2), Cell::from_index(i * 2 + 1)))
        .collect();

    c.bench_function("trace_100", |b| {
        b.iter_batched(
            || ProgState::new_atlas(),
            |state| ComputationFunctor::trace(state, black_box(&morphisms)),
            criterion::BatchSize::SmallInput,
        )
    });
}

criterion_group!(
    benches,
    bench_map_obj,
    bench_map_mor,
    bench_apply_morphism,
    bench_trace
);
criterion_main!(benches);
