//! Backend Benchmark Comparison
//!
//! This example benchmarks different backends (ScalarBackend vs platform-specific backends)
//! to demonstrate the performance benefits of SIMD optimization.
//!
//! Run with: `cargo run --release --example benchmark_backends`

use atlas_runtime::atlas_core::crt::ResCRT;
use atlas_runtime::atlas_core::crt_packed::ResCRTPacked;
use atlas_runtime::atlas_core::generated::RESONANCE_COUNT;
use atlas_runtime::backend::{ComputeBackend, ScalarBackend};
use std::time::{Duration, Instant};

#[cfg(target_arch = "x86_64")]
use atlas_runtime::InlineAvx2Backend;

/// Simple timing utility
fn time_operation<F: FnOnce()>(name: &str, op: F) -> Duration {
    let start = Instant::now();
    op();
    let duration = start.elapsed();
    println!("  {}: {:?}", name, duration);
    duration
}

/// Generate test data
fn generate_test_data(size: usize, seed: u32) -> Vec<ResCRT> {
    (0..size)
        .map(|i| ResCRT::from_val(((i as u32 * seed + 17) * 31) % RESONANCE_COUNT as u32))
        .collect()
}

/// Generate packed test data
fn generate_packed_data(size: usize, seed: u32) -> Vec<ResCRTPacked> {
    (0..size)
        .map(|i| ResCRTPacked::from_val(((i as u32 * seed + 17) * 31) % RESONANCE_COUNT as u32))
        .collect()
}

/// Benchmark FMA operation
fn benchmark_fma<B: ComputeBackend>(backend: &B, size: usize, iterations: usize) -> Duration {
    let mut target = generate_test_data(size, 13);
    let a = generate_test_data(size, 37);
    let k = ResCRT::from_val(42);

    let start = Instant::now();
    for _ in 0..iterations {
        backend.fma_scalar_crt_batch(&mut target, &a, k);
    }
    start.elapsed()
}

/// Benchmark packed FMA operation
fn benchmark_packed_fma<B: ComputeBackend>(
    backend: &B,
    size: usize,
    iterations: usize,
) -> Duration {
    let mut target = generate_packed_data(size, 13);
    let a = generate_packed_data(size, 37);
    let k = ResCRTPacked::from_val(42);

    let start = Instant::now();
    for _ in 0..iterations {
        backend.fma_scalar_packed(&mut target, &a, k);
    }
    start.elapsed()
}

/// Benchmark addition operation
fn benchmark_add<B: ComputeBackend>(backend: &B, size: usize, iterations: usize) -> Duration {
    let mut target = generate_test_data(size, 13);
    let a = generate_test_data(size, 37);

    let start = Instant::now();
    for _ in 0..iterations {
        backend.add_crt_batch(&mut target, &a);
    }
    start.elapsed()
}

/// Benchmark budget computation
fn benchmark_budget<B: ComputeBackend>(backend: &B, size: usize, iterations: usize) -> Duration {
    let data = generate_test_data(size, 42);

    let start = Instant::now();
    for _ in 0..iterations {
        let _budget = backend.total_budget_crt(&data);
    }
    start.elapsed()
}

fn main() {
    println!("=== Backend Performance Comparison ===\n");

    // Configuration
    let sizes = vec![100, 1_000, 10_000, 100_000];
    let iterations = 1000;

    println!("Configuration:");
    println!("  Iterations per test: {}", iterations);
    println!("  Data sizes: {:?}\n", sizes);

    // Detect available backends
    println!("Available backends:");
    println!("  ✓ ScalarBackend (portable, slow)");

    #[cfg(target_arch = "x86_64")]
    {
        if std::is_x86_feature_detected!("avx2") {
            println!("  ✓ InlineAvx2Backend (x86_64 AVX2, fast)");
        } else {
            println!("  ✗ InlineAvx2Backend (AVX2 not available on this CPU)");
        }
    }

    #[cfg(not(target_arch = "x86_64"))]
    println!("  ✗ InlineAvx2Backend (not available on this architecture)");

    println!();

    // Run benchmarks
    for &size in &sizes {
        println!("{}", "─".repeat(60));
        println!("Data size: {} elements", size);
        println!("{}", "─".repeat(60));

        // Scalar Backend
        println!("\nScalarBackend:");
        let scalar = ScalarBackend;
        let scalar_fma = benchmark_fma(&scalar, size, iterations);
        let scalar_packed = benchmark_packed_fma(&scalar, size, iterations);
        let scalar_add = benchmark_add(&scalar, size, iterations);
        let scalar_budget = benchmark_budget(&scalar, size, iterations);

        println!("  FMA (CRT):     {:?}", scalar_fma);
        println!("  FMA (Packed):  {:?}", scalar_packed);
        println!("  Add (CRT):     {:?}", scalar_add);
        println!("  Budget:        {:?}", scalar_budget);

        // Platform-specific backend
        #[cfg(target_arch = "x86_64")]
        {
            if std::is_x86_feature_detected!("avx2") {
                println!("\nInlineAvx2Backend:");
                let avx2 = InlineAvx2Backend;
                let avx2_fma = benchmark_fma(&avx2, size, iterations);
                let avx2_packed = benchmark_packed_fma(&avx2, size, iterations);
                let avx2_add = benchmark_add(&avx2, size, iterations);
                let avx2_budget = benchmark_budget(&avx2, size, iterations);

                println!("  FMA (CRT):     {:?}", avx2_fma);
                println!("  FMA (Packed):  {:?}", avx2_packed);
                println!("  Add (CRT):     {:?}", avx2_add);
                println!("  Budget:        {:?}", avx2_budget);

                // Speedup calculations
                println!("\nSpeedup (AVX2 vs Scalar):");
                println!(
                    "  FMA (CRT):     {:.2}×",
                    scalar_fma.as_secs_f64() / avx2_fma.as_secs_f64()
                );
                println!(
                    "  FMA (Packed):  {:.2}×",
                    scalar_packed.as_secs_f64() / avx2_packed.as_secs_f64()
                );
                println!(
                    "  Add (CRT):     {:.2}×",
                    scalar_add.as_secs_f64() / avx2_add.as_secs_f64()
                );
                println!(
                    "  Budget:        {:.2}×",
                    scalar_budget.as_secs_f64() / avx2_budget.as_secs_f64()
                );

                // Throughput calculations
                let total_ops = (size * iterations) as f64;
                println!("\nThroughput (operations/sec):");
                println!(
                    "  Scalar FMA:    {:.2} M ops/s",
                    total_ops / scalar_fma.as_secs_f64() / 1_000_000.0
                );
                println!(
                    "  AVX2 FMA:      {:.2} M ops/s",
                    total_ops / avx2_fma.as_secs_f64() / 1_000_000.0
                );
                println!(
                    "  Scalar Packed: {:.2} M ops/s",
                    total_ops / scalar_packed.as_secs_f64() / 1_000_000.0
                );
                println!(
                    "  AVX2 Packed:   {:.2} M ops/s",
                    total_ops / avx2_packed.as_secs_f64() / 1_000_000.0
                );
            }
        }

        println!();
    }

    // Summary
    println!("{}", "─".repeat(60));
    println!("Summary");
    println!("{}", "─".repeat(60));
    println!("\nKey Observations:");
    println!("1. Packed operations (1-byte) are ~2× faster than CRT (2-byte) for the same");
    println!("   backend due to higher SIMD lane count");
    println!("2. ScalarBackend provides correct reference but is significantly slower");

    #[cfg(target_arch = "x86_64")]
    {
        if std::is_x86_feature_detected!("avx2") {
            println!("3. AVX2 backend provides 10-20× speedup vs Scalar for large arrays");
            println!("4. Speedup increases with array size (better amortization of overhead)");
        }
    }

    println!("\nRecommendations:");
    println!("- Use ScalarBackend for:");
    println!("  • Testing and validation");
    println!("  • Platforms without SIMD support");
    println!("  • Small data sizes (< 100 elements)");

    #[cfg(target_arch = "x86_64")]
    {
        if std::is_x86_feature_detected!("avx2") {
            println!("- Use InlineAvx2Backend (or future hologram-backend-cpu) for:");
            println!("  • Production workloads on x86_64");
            println!("  • Large arrays (> 1,000 elements)");
            println!("  • Performance-critical code");
        }
    }

    println!("\n=== Benchmark Complete ===");
}
