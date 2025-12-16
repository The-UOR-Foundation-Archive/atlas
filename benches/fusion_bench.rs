//! Benchmarks for activation fusion operations
//!
//! Measures performance of:
//! - `extract_class_from_f32()` - f32 to resonance class
//! - `class_representative()` - class to canonical f32
//! - `apply_class_map()` - single O(1) lookup
//! - `compose_class_maps()` - map composition
//! - LazyLock initialization overhead
//! - Fusion chain composition at various depths

use criterion::{criterion_group, criterion_main, Criterion, Throughput};
use std::hint::black_box;

use atlas::{
    apply_class_map, class_representative, compose_class_maps, extract_class_from_f32,
    identity_map, CLASS_REPRESENTATIVES, GELU_MAP, RELU_MAP, SIGMOID_MAP, TANH_MAP,
};

/// Benchmark `extract_class_from_f32`
fn bench_extract_class(c: &mut Criterion) {
    let mut group = c.benchmark_group("extract_class");

    // Single extraction
    group.bench_function("single", |b| {
        b.iter(|| black_box(extract_class_from_f32(black_box(1.5f32))))
    });

    // Batch extraction (96 values covering the range)
    let values: Vec<f32> = (0..96).map(|i| -4.0 + (i as f32) * (8.0 / 95.0)).collect();

    group.throughput(Throughput::Elements(96));
    group.bench_function("batch_96", |b| {
        b.iter(|| {
            let mut classes = [0u8; 96];
            for (i, &v) in values.iter().enumerate() {
                classes[i] = extract_class_from_f32(v);
            }
            black_box(classes)
        })
    });

    // Large batch (1024 random values)
    let large_values: Vec<f32> = (0..1024)
        .map(|i| -4.0 + ((i * 7919) % 1000) as f32 * 0.008)
        .collect();

    group.throughput(Throughput::Elements(1024));
    group.bench_function("batch_1024", |b| {
        b.iter(|| {
            let classes: Vec<u8> = large_values
                .iter()
                .map(|&v| extract_class_from_f32(v))
                .collect();
            black_box(classes)
        })
    });

    group.finish();
}

/// Benchmark `class_representative`
fn bench_class_representative(c: &mut Criterion) {
    let mut group = c.benchmark_group("class_representative");

    group.bench_function("single", |b| {
        b.iter(|| black_box(class_representative(black_box(42))))
    });

    // Access all 96 classes
    group.throughput(Throughput::Elements(96));
    group.bench_function("all_classes", |b| {
        b.iter(|| {
            let mut reps = [0.0f32; 96];
            for (i, rep) in reps.iter_mut().enumerate() {
                *rep = class_representative(i as u8);
            }
            black_box(reps)
        })
    });

    group.finish();
}

/// Benchmark `apply_class_map` (single O(1) lookup)
fn bench_apply_class_map(c: &mut Criterion) {
    let mut group = c.benchmark_group("apply_class_map");

    // Force LazyLock initialization before benchmark
    let _ = &*SIGMOID_MAP;
    let _ = &*TANH_MAP;
    let _ = &*RELU_MAP;
    let _ = &*GELU_MAP;

    // Single lookups for each activation
    group.bench_function("sigmoid_single", |b| {
        b.iter(|| black_box(apply_class_map(black_box(42), &SIGMOID_MAP)))
    });

    group.bench_function("tanh_single", |b| {
        b.iter(|| black_box(apply_class_map(black_box(42), &TANH_MAP)))
    });

    group.bench_function("relu_single", |b| {
        b.iter(|| black_box(apply_class_map(black_box(42), &RELU_MAP)))
    });

    group.bench_function("gelu_single", |b| {
        b.iter(|| black_box(apply_class_map(black_box(42), &GELU_MAP)))
    });

    // Batch lookups (96 classes through sigmoid)
    group.throughput(Throughput::Elements(96));
    group.bench_function("sigmoid_batch_96", |b| {
        b.iter(|| {
            let mut results = [0u8; 96];
            for (i, result) in results.iter_mut().enumerate() {
                *result = apply_class_map(i as u8, &SIGMOID_MAP);
            }
            black_box(results)
        })
    });

    group.finish();
}

/// Benchmark `compose_class_maps` at various chain lengths
fn bench_compose_class_maps(c: &mut Criterion) {
    let mut group = c.benchmark_group("compose_class_maps");

    // Force LazyLock initialization
    let _ = &*SIGMOID_MAP;
    let _ = &*TANH_MAP;
    let _ = &*RELU_MAP;
    let _ = &*GELU_MAP;

    // Single composition: sigmoid -> tanh
    group.bench_function("single_composition", |b| {
        b.iter(|| black_box(compose_class_maps(&SIGMOID_MAP, &TANH_MAP)))
    });

    // 2-way chain: relu -> sigmoid -> tanh
    group.bench_function("2_way_chain", |b| {
        b.iter(|| {
            let step1 = compose_class_maps(&RELU_MAP, &SIGMOID_MAP);
            black_box(compose_class_maps(&step1, &TANH_MAP))
        })
    });

    // 5-way chain
    group.bench_function("5_way_chain", |b| {
        b.iter(|| {
            let mut map = identity_map();
            map = compose_class_maps(&map, &RELU_MAP);
            map = compose_class_maps(&map, &SIGMOID_MAP);
            map = compose_class_maps(&map, &TANH_MAP);
            map = compose_class_maps(&map, &GELU_MAP);
            map = compose_class_maps(&map, &SIGMOID_MAP);
            black_box(map)
        })
    });

    // 10-way chain
    group.bench_function("10_way_chain", |b| {
        b.iter(|| {
            let mut map = identity_map();
            for _ in 0..10 {
                map = compose_class_maps(&map, &SIGMOID_MAP);
            }
            black_box(map)
        })
    });

    group.finish();
}

/// Benchmark `identity_map` creation
fn bench_identity_map(c: &mut Criterion) {
    c.bench_function("identity_map", |b| b.iter(|| black_box(identity_map())));
}

/// Benchmark LazyLock initialization overhead
///
/// This measures the first-access cost of LazyLock static maps.
/// Note: These benchmarks measure accessing already-initialized LazyLocks.
fn bench_lazylock_overhead(c: &mut Criterion) {
    let mut group = c.benchmark_group("lazylock_overhead");

    // Measure CLASS_REPRESENTATIVES access
    group.bench_function("class_representatives_access", |b| {
        b.iter(|| black_box(&*CLASS_REPRESENTATIVES))
    });

    // Measure SIGMOID_MAP access
    group.bench_function("sigmoid_map_access", |b| {
        b.iter(|| black_box(&*SIGMOID_MAP))
    });

    // Measure TANH_MAP access
    group.bench_function("tanh_map_access", |b| b.iter(|| black_box(&*TANH_MAP)));

    // Measure RELU_MAP access
    group.bench_function("relu_map_access", |b| b.iter(|| black_box(&*RELU_MAP)));

    // Measure GELU_MAP access
    group.bench_function("gelu_map_access", |b| b.iter(|| black_box(&*GELU_MAP)));

    group.finish();
}

/// Benchmark end-to-end fusion workflow
///
/// This measures a realistic workflow: extract class, apply fused activation, get representative
fn bench_fusion_workflow(c: &mut Criterion) {
    let mut group = c.benchmark_group("fusion_workflow");

    // Pre-compose the fused map
    let fused_sigmoid_tanh = compose_class_maps(&SIGMOID_MAP, &TANH_MAP);

    // Single value workflow
    group.bench_function("single_value", |b| {
        let value = 1.5f32;
        b.iter(|| {
            let class = extract_class_from_f32(value);
            let output_class = apply_class_map(class, &fused_sigmoid_tanh);
            let output = class_representative(output_class);
            black_box(output)
        })
    });

    // Batch workflow (1024 values)
    let values: Vec<f32> = (0..1024)
        .map(|i| -4.0 + (i as f32 / 1024.0) * 8.0)
        .collect();

    group.throughput(Throughput::Elements(1024));
    group.bench_function("batch_1024", |b| {
        b.iter(|| {
            let outputs: Vec<f32> = values
                .iter()
                .map(|&v| {
                    let class = extract_class_from_f32(v);
                    let output_class = apply_class_map(class, &fused_sigmoid_tanh);
                    class_representative(output_class)
                })
                .collect();
            black_box(outputs)
        })
    });

    group.finish();
}

criterion_group!(
    benches,
    bench_extract_class,
    bench_class_representative,
    bench_apply_class_map,
    bench_compose_class_maps,
    bench_identity_map,
    bench_lazylock_overhead,
    bench_fusion_workflow,
);

criterion_main!(benches);
