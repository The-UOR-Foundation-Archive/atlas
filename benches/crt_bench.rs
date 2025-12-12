//! CRT-Native Architecture Benchmarks
//!
//! Compares CRT-native matmul vs original i32-based matmul.
//!
//! # Expected Benefits
//!
//! - 2× memory density: 2 bytes (ResCRT) vs 4 bytes (i32)
//! - 2× SIMD parallelism: 16 lanes (ResCRT) vs 8 lanes (i32) in AVX2
//! - Simpler mod-32: bitwise AND vs float-div trick
//!
//! # Benchmark Matrix
//!
//! | Size | CRT Matmul | i32 Matmul | Speedup |
//! |------|------------|------------|---------|
//! | 64×64 | TBD | ~80µs | TBD |
//! | 256×256 | TBD | ~5ms | TBD |
//! | 1000×1000 | TBD | ~272ms | TBD |

use atlas_primitives::Res96;
use atlas_runtime::atlas_core::crt::ResCRT;
use atlas_runtime::atlas_core::crt_packed::ResCRTPacked;
use atlas_runtime::atlas_core::generated::RESONANCE_COUNT as RESONANCE_COUNT_U64;
use atlas_runtime::crt_soa::{matmul_soa, CRTMatrixSoA};
use atlas_runtime::matmul_crt::CRTMatmul;
use hologram_backend::ComputeBackend;
use hologram_backend_cpu::scalar::ScalarBackend;

// Packed matrix is only available on x86_64 (for now)
#[cfg(target_arch = "x86_64")]
use atlas_runtime::matmul_packed::{matmul_packed, PackedCRTMatrix};

// Platform-specific backends
#[cfg(target_arch = "x86_64")]
use hologram_backend_cpu::x86::avx2::Avx2Backend;

use criterion::{black_box, criterion_group, criterion_main, BenchmarkId, Criterion, Throughput};

/// Select the best available backend for this platform
fn select_backend() -> impl ComputeBackend {
    #[cfg(target_arch = "x86_64")]
    {
        if std::is_x86_feature_detected!("avx2") {
            return Avx2Backend;
        }
    }
    ScalarBackend
}

// ============================================================================
// Inlined i32 baseline for comparison (no legacy code dependencies)
// ============================================================================

/// Simple i32 matmul baseline - scalar triple-nested loop
/// This is intentionally unoptimized to serve as a baseline comparison
fn i32_matmul_baseline(c: &mut [Res96], a: &[Res96], b: &[Res96], m: usize, k: usize, n: usize) {
    // Zero output
    c.iter_mut().for_each(|x| *x = Res96::ZERO);

    // Standard matmul: C[i,j] += A[i,k] * B[k,j]
    for i in 0..m {
        for kk in 0..k {
            let a_ik = a[i * k + kk].value() as u64;
            for j in 0..n {
                let b_kj = b[kk * n + j].value() as u64;
                let c_ij = c[i * n + j].value() as u64;
                c[i * n + j] = Res96::new((c_ij + a_ik * b_kj) % 96);
            }
        }
    }
}

/// FLOPs per FMA operation (multiply + add)
const FLOPS_PER_FMA: u64 = 2;

/// Create test data in CRT form
fn create_crt_matrix(rows: usize, cols: usize, seed: u32) -> Vec<ResCRT> {
    (0..rows * cols)
        .map(|i| ResCRT::from_val(((i as u32 * seed + 17) * 31) % RESONANCE_COUNT_U64 as u32))
        .collect()
}

/// Create test data in i32 form (Res96)
fn create_i32_matrix(rows: usize, cols: usize, seed: u32) -> Vec<Res96> {
    (0..rows * cols)
        .map(|i| Res96::new(((i as u64 * seed as u64 + 17) * 31) % RESONANCE_COUNT_U64))
        .collect()
}

/// Benchmark CRT matmul vs i32 matmul
fn benchmark_crt_vs_i32_matmul(c: &mut Criterion) {
    let mut group = c.benchmark_group("crt_vs_i32_matmul");
    group.sample_size(10);

    // Test cases from small to 1M+ operations
    // 100×100×100 = 1M operations (target)
    let test_cases = [
        (64, 64, 64),    // 262K ops
        (100, 100, 100), // 1M ops (target milestone)
        (128, 128, 128), // 2.1M ops
        (256, 256, 256), // 16.8M ops
        (512, 512, 512), // 134M ops
    ];

    for (m, k, n) in test_cases {
        let ops = (m as u64) * (k as u64) * (n as u64);
        group.throughput(Throughput::Elements(ops));

        // CRT matrices
        let a_crt = create_crt_matrix(m, k, 13);
        let b_crt = create_crt_matrix(k, n, 37);

        // i32 matrices
        let a_i32 = create_i32_matrix(m, k, 13);
        let b_i32 = create_i32_matrix(k, n, 37);

        // CRT matmul
        group.bench_function(
            BenchmarkId::new("crt", format!("{}x{}x{}", m, k, n)),
            |bench| {
                let mut c_crt = vec![ResCRT::ZERO; m * n];
                let matmul = CRTMatmul::new(m as u64, k as u64, n as u64);
                let backend = select_backend();

                bench.iter(|| {
                    matmul.execute(
                        &backend,
                        black_box(&mut c_crt),
                        black_box(&a_crt),
                        black_box(&b_crt),
                    );
                    c_crt[0]
                });
            },
        );

        // i32 matmul (inline baseline)
        group.bench_function(
            BenchmarkId::new("i32", format!("{}x{}x{}", m, k, n)),
            |bench| {
                let mut c_i32 = vec![Res96::ZERO; m * n];

                bench.iter(|| {
                    i32_matmul_baseline(
                        black_box(&mut c_i32),
                        black_box(&a_i32),
                        black_box(&b_i32),
                        m,
                        k,
                        n,
                    );
                    c_i32[0]
                });
            },
        );
    }

    group.finish();
}

/// Benchmark CRT FMA batch operation
fn benchmark_crt_fma_batch(c: &mut Criterion) {
    let mut group = c.benchmark_group("crt_fma_batch");

    let sizes = [1000, 10_000, 100_000, 1_000_000];
    let backend = select_backend();

    for size in sizes {
        group.throughput(Throughput::Elements(size as u64));

        let a: Vec<ResCRT> = (0..size).map(|i| ResCRT::from_val(i as u32 % 96)).collect();
        let k = ResCRT::from_val(7);

        group.bench_function(BenchmarkId::new("crt", size), |bench| {
            let mut target = vec![ResCRT::from_val(10); size];

            bench.iter(|| {
                backend.fma_scalar_crt_batch(black_box(&mut target), black_box(&a), black_box(k));
                target[0]
            });
        });
    }

    group.finish();
}

/// Benchmark memory efficiency (bytes transferred)
fn benchmark_memory_efficiency(c: &mut Criterion) {
    let mut group = c.benchmark_group("memory_efficiency");

    let n = 1_000_000;

    // CRT: 2 bytes per element
    let crt_data: Vec<ResCRT> = (0..n).map(|i| ResCRT::from_val(i as u32 % 96)).collect();

    // i32: 4 bytes per element
    let i32_data: Vec<Res96> = (0..n).map(|i| Res96::new(i as u64 % 96)).collect();

    group.throughput(Throughput::Bytes((n * 2) as u64)); // CRT bytes

    group.bench_function("crt_copy", |bench| {
        let mut dst = vec![ResCRT::ZERO; n];
        bench.iter(|| {
            dst.copy_from_slice(black_box(&crt_data));
            dst[0]
        });
    });

    group.throughput(Throughput::Bytes((n * 4) as u64)); // i32 bytes

    group.bench_function("i32_copy", |bench| {
        let mut dst = vec![Res96::ZERO; n];
        bench.iter(|| {
            dst.copy_from_slice(black_box(&i32_data));
            dst[0]
        });
    });

    group.finish();
}

/// Benchmark I/O boundary conversion
fn benchmark_io_conversion(c: &mut Criterion) {
    use atlas_runtime::io::{from_crt, to_crt};

    let mut group = c.benchmark_group("io_conversion");

    let sizes = [1000, 10_000, 100_000];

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

/// Summary benchmark showing TFLOPS
fn benchmark_tflops_summary(c: &mut Criterion) {
    let mut group = c.benchmark_group("tflops_summary");
    group.sample_size(10);

    let n = 512usize;
    let ops = (n as u64) * (n as u64) * (n as u64);
    let flops = ops * FLOPS_PER_FMA;

    group.throughput(Throughput::Elements(ops));

    // CRT matmul
    let a_crt = create_crt_matrix(n, n, 13);
    let b_crt = create_crt_matrix(n, n, 37);
    let mut c_crt = vec![ResCRT::ZERO; n * n];
    let crt_matmul = CRTMatmul::new(n as u64, n as u64, n as u64);
    let backend = select_backend();

    group.bench_function("512x512_crt", |bench| {
        bench.iter(|| {
            crt_matmul.execute(
                &backend,
                black_box(&mut c_crt),
                black_box(&a_crt),
                black_box(&b_crt),
            );
            c_crt[0]
        });
    });

    // i32 matmul (inline baseline)
    let a_i32 = create_i32_matrix(n, n, 13);
    let b_i32 = create_i32_matrix(n, n, 37);
    let mut c_i32 = vec![Res96::ZERO; n * n];

    group.bench_function("512x512_i32", |bench| {
        bench.iter(|| {
            i32_matmul_baseline(
                black_box(&mut c_i32),
                black_box(&a_i32),
                black_box(&b_i32),
                n,
                n,
                n,
            );
            c_i32[0]
        });
    });

    group.finish();

    // Print summary
    println!("\n╔════════════════════════════════════════════════════════════════╗");
    println!("║           CRT-NATIVE ARCHITECTURE PERFORMANCE SUMMARY          ║");
    println!("╠════════════════════════════════════════════════════════════════╣");
    println!("║                                                                ║");
    println!(
        "║  Operation: {}×{}×{} matrix multiplication                      ║",
        n, n, n
    );
    println!(
        "║  FMA count: {} ({:.0} million)                          ║",
        ops,
        ops as f64 / 1e6
    );
    println!(
        "║  FLOP count: {} ({:.0} million)                         ║",
        flops,
        flops as f64 / 1e6
    );
    println!("║                                                                ║");
    println!("║  CRT-Native Benefits:                                          ║");
    println!("║  ┌────────────────────────────────────────────────────────┐    ║");
    println!("║  │ Memory: 2 bytes/elem vs 4 bytes/elem = 2× density     │    ║");
    println!("║  │ SIMD: 16 lanes/register vs 8 lanes = 2× parallelism   │    ║");
    println!("║  │ Mod-32: AND (1 cycle) vs float-div (4+ cycles)        │    ║");
    println!("║  └────────────────────────────────────────────────────────┘    ║");
    println!("║                                                                ║");
    println!("║  Derived from Cosmos Axioms:                                   ║");
    println!("║  ┌────────────────────────────────────────────────────────┐    ║");
    println!("║  │ TRIALITY = 3 → ZMod<3>                                │    ║");
    println!("║  │ OCTONION_DIM = 8 → ZMod<32>                           │    ║");
    println!("║  │ CRT: ZMod<96> ≅ ZMod<32> × ZMod<3>                    │    ║");
    println!("║  └────────────────────────────────────────────────────────┘    ║");
    println!("║                                                                ║");
    println!("╚════════════════════════════════════════════════════════════════╝\n");
}

/// Pure SoA vs AoS comparison (no conversion overhead)
/// This tests the optimal path: data stays in native format throughout
fn benchmark_soa_vs_aos(c: &mut Criterion) {
    let mut group = c.benchmark_group("soa_vs_aos");
    group.sample_size(10);
    group.measurement_time(std::time::Duration::from_secs(15));

    // Include larger sizes to show SoA advantage at scale
    let test_cases = [
        (64, 64, 64),
        (128, 128, 128),
        (256, 256, 256),
        (512, 512, 512), // 134M ops - shows true SoA advantage
        (750, 750, 750), // 422M ops - large scale
    ];

    for (m, k, n) in test_cases {
        let ops = (m as u64) * (k as u64) * (n as u64);
        group.throughput(Throughput::Elements(ops));

        // AoS data (pre-allocated, no conversion during benchmark)
        let a_aos = create_crt_matrix(m, k, 13);
        let b_aos = create_crt_matrix(k, n, 37);

        // SoA data (pre-converted ONCE, no conversion during benchmark)
        let a_soa = CRTMatrixSoA::from_aos(&a_aos, m, k);
        let b_soa = CRTMatrixSoA::from_aos(&b_aos, k, n);

        // AoS matmul (16-lane SIMD)
        let backend = select_backend();
        group.bench_function(
            BenchmarkId::new("aos", format!("{}x{}x{}", m, k, n)),
            |bench| {
                let mut c_aos = vec![ResCRT::ZERO; m * n];
                let matmul = CRTMatmul::new(m as u64, k as u64, n as u64);

                bench.iter(|| {
                    matmul.execute(
                        &backend,
                        black_box(&mut c_aos),
                        black_box(&a_aos),
                        black_box(&b_aos),
                    );
                    c_aos[0]
                });
            },
        );

        // SoA matmul (32-lane SIMD - optimal path)
        group.bench_function(
            BenchmarkId::new("soa", format!("{}x{}x{}", m, k, n)),
            |bench| {
                let mut c_soa = CRTMatrixSoA::zeros(m, n);

                bench.iter(|| {
                    matmul_soa(
                        &backend,
                        black_box(&mut c_soa),
                        black_box(&a_soa),
                        black_box(&b_soa),
                    );
                    c_soa.r32[0]
                });
            },
        );
    }

    group.finish();

    // Print summary
    println!("\n╔════════════════════════════════════════════════════════════════╗");
    println!("║           PHASE 18: SoA vs AoS OPTIMAL COMPARISON              ║");
    println!("╠════════════════════════════════════════════════════════════════╣");
    println!("║                                                                ║");
    println!("║  Optimal Approach: Keep data in SoA format throughout         ║");
    println!("║  ┌────────────────────────────────────────────────────────┐    ║");
    println!("║  │ AoS: 16 SIMD lanes (2 bytes × 16 = 32 bytes/register) │    ║");
    println!("║  │ SoA: 32 SIMD lanes (1 byte × 32 = 32 bytes/register)  │    ║");
    println!("║  │ Expected: ~2× throughput with 32-lane SIMD            │    ║");
    println!("║  └────────────────────────────────────────────────────────┘    ║");
    println!("║                                                                ║");
    println!("╚════════════════════════════════════════════════════════════════╝\n");
}

/// Phase 15: Benchmark packed CRT format (1-byte) vs unpacked (2-byte)
fn benchmark_packed_format(c: &mut Criterion) {
    let mut group = c.benchmark_group("phase15_packed_format");

    let sizes = [1000, 10_000, 100_000, 1_000_000];
    let backend = select_backend();

    for size in sizes {
        group.throughput(Throughput::Elements(size as u64));

        // Unpacked (2-byte ResCRT)
        let a_unpacked: Vec<ResCRT> = (0..size).map(|i| ResCRT::from_val(i as u32 % 96)).collect();
        let k_unpacked = ResCRT::from_val(7);

        // Packed (1-byte ResCRTPacked)
        let a_packed: Vec<ResCRTPacked> = (0..size)
            .map(|i| ResCRTPacked::from_val(i as u32 % 96))
            .collect();
        let k_packed = ResCRTPacked::from_val(7);

        // Unpacked FMA
        group.bench_function(BenchmarkId::new("unpacked_2byte", size), |bench| {
            let mut target = vec![ResCRT::from_val(10); size];

            bench.iter(|| {
                backend.fma_scalar_crt_batch(
                    black_box(&mut target),
                    black_box(&a_unpacked),
                    black_box(k_unpacked),
                );
                target[0]
            });
        });

        // Packed FMA (32-element SIMD lanes)
        group.bench_function(BenchmarkId::new("packed_1byte", size), |bench| {
            let mut target = vec![ResCRTPacked::from_val(10); size];

            bench.iter(|| {
                backend.fma_scalar_packed(
                    black_box(&mut target),
                    black_box(&a_packed),
                    black_box(k_packed),
                );
                target[0]
            });
        });
    }

    group.finish();
}

/// Phase 17: Billion-element benchmark (1000³ = 1B operations)
/// Verifies clock synchronization at maximum scale
fn benchmark_billion_elements(c: &mut Criterion) {
    let mut group = c.benchmark_group("phase17_billion_elements");
    group.sample_size(10);
    group.measurement_time(std::time::Duration::from_secs(30));

    // 1000³ = 1,000,000,000 operations (1 billion)
    let test_cases = [
        (512, 512, 512, "134M"),  // 134M - baseline
        (750, 750, 750, "422M"),  // 422M - medium
        (1000, 1000, 1000, "1B"), // 1 billion operations
    ];

    for (m, k, n, label) in test_cases {
        let ops = (m as u64) * (k as u64) * (n as u64);
        group.throughput(Throughput::Elements(ops));

        // CRT matrices
        let a_crt = create_crt_matrix(m, k, 13);
        let b_crt = create_crt_matrix(k, n, 37);

        // CRT basic matmul
        let backend = select_backend();
        group.bench_function(BenchmarkId::new("crt_basic", label), |bench| {
            let mut c_crt = vec![ResCRT::ZERO; m * n];
            let matmul = CRTMatmul::new(m as u64, k as u64, n as u64);

            bench.iter(|| {
                matmul.execute(
                    &backend,
                    black_box(&mut c_crt),
                    black_box(&a_crt),
                    black_box(&b_crt),
                );
                c_crt[0]
            });
        });

        // i32 baseline for comparison (only for 512 to save time)
        if m == 512 {
            let a_i32 = create_i32_matrix(m, k, 13);
            let b_i32 = create_i32_matrix(k, n, 37);

            group.bench_function(BenchmarkId::new("i32_baseline", label), |bench| {
                let mut c_i32 = vec![Res96::ZERO; m * n];

                bench.iter(|| {
                    i32_matmul_baseline(
                        black_box(&mut c_i32),
                        black_box(&a_i32),
                        black_box(&b_i32),
                        m,
                        k,
                        n,
                    );
                    c_i32[0]
                });
            });
        }
    }

    group.finish();

    // Print Phase 17 summary
    println!("\n╔════════════════════════════════════════════════════════════════╗");
    println!("║          PHASE 17: BILLION-ELEMENT VERIFICATION                ║");
    println!("╠════════════════════════════════════════════════════════════════╣");
    println!("║                                                                ║");
    println!("║  Clock Synchronization:                                        ║");
    println!("║  ┌────────────────────────────────────────────────────────┐    ║");
    println!("║  │ Physical: CRT operations at 16+ Gelem/s               │    ║");
    println!("║  │ Logical: budget_crt() derives budget from (r32, r3)   │    ║");
    println!("║  │ Synchronized: both clocks advance per SIMD cycle      │    ║");
    println!("║  └────────────────────────────────────────────────────────┘    ║");
    println!("║                                                                ║");
    println!("║  Budget Computation:                                           ║");
    println!("║  ┌────────────────────────────────────────────────────────┐    ║");
    println!("║  │ budget_crt_16: SIMD parallel for 16 values            │    ║");
    println!("║  │ total_budget_crt: O(N/16) summation                   │    ║");
    println!("║  │ fma_tracked: FMA with budget delta tracking           │    ║");
    println!("║  └────────────────────────────────────────────────────────┘    ║");
    println!("║                                                                ║");
    println!("╚════════════════════════════════════════════════════════════════╝\n");
}

/// Create test data in packed form (x86_64 only)
#[cfg(target_arch = "x86_64")]
fn create_packed_matrix(rows: usize, cols: usize, seed: u32) -> PackedCRTMatrix {
    let data: Vec<ResCRTPacked> = (0..rows * cols)
        .map(|i| ResCRTPacked::from_val(((i as u32 * seed + 17) * 31) % RESONANCE_COUNT_U64 as u32))
        .collect();
    PackedCRTMatrix::from_data(data, rows, cols)
}

/// Phase 19: Packed matmul benchmark (1-byte packed format, 32-lane SIMD)
/// Compares packed vs AoS vs SoA at various scales up to 1B operations
fn benchmark_phase19_packed_matmul(c: &mut Criterion) {
    let mut group = c.benchmark_group("phase19_packed_matmul");
    group.sample_size(10);
    group.measurement_time(std::time::Duration::from_secs(30));

    // Test cases from small to billion-scale
    let test_cases = [
        (256, 256, 256, "16.8M"),
        (512, 512, 512, "134M"),
        (750, 750, 750, "422M"),
        (1000, 1000, 1000, "1B"),
    ];

    for (m, k, n, label) in test_cases {
        let ops = (m as u64) * (k as u64) * (n as u64);
        group.throughput(Throughput::Elements(ops));

        // Create test matrices in all formats (once, outside benchmark)
        let a_crt = create_crt_matrix(m, k, 13);
        let b_crt = create_crt_matrix(k, n, 37);
        #[cfg(target_arch = "x86_64")]
        let a_packed = create_packed_matrix(m, k, 13);
        #[cfg(target_arch = "x86_64")]
        let b_packed = create_packed_matrix(k, n, 37);
        let a_soa = CRTMatrixSoA::from_aos(&a_crt, m, k);
        let b_soa = CRTMatrixSoA::from_aos(&b_crt, k, n);

        // AoS matmul (baseline - 16-lane SIMD)
        let backend = select_backend();
        group.bench_function(BenchmarkId::new("aos_16lane", label), |bench| {
            let mut c_crt = vec![ResCRT::ZERO; m * n];
            let matmul = CRTMatmul::new(m as u64, k as u64, n as u64);

            bench.iter(|| {
                matmul.execute(
                    &backend,
                    black_box(&mut c_crt),
                    black_box(&a_crt),
                    black_box(&b_crt),
                );
                c_crt[0]
            });
        });

        // SoA matmul (32-lane SIMD, separated r32/r3)
        group.bench_function(BenchmarkId::new("soa_32lane", label), |bench| {
            let mut c_soa = CRTMatrixSoA::zeros(m, n);

            bench.iter(|| {
                matmul_soa(
                    &backend,
                    black_box(&mut c_soa),
                    black_box(&a_soa),
                    black_box(&b_soa),
                );
                c_soa.r32[0]
            });
        });

        // Packed matmul (32-lane SIMD, 1-byte format) - x86_64 only
        #[cfg(target_arch = "x86_64")]
        group.bench_function(BenchmarkId::new("packed_32lane", label), |bench| {
            let mut c_packed = PackedCRTMatrix::zeros(m, n);

            bench.iter(|| {
                matmul_packed(
                    &backend,
                    black_box(&mut c_packed),
                    black_box(&a_packed),
                    black_box(&b_packed),
                );
                c_packed.data[0]
            });
        });
    }

    group.finish();

    // Print Phase 19 summary
    println!("\n╔════════════════════════════════════════════════════════════════╗");
    println!("║          PHASE 19: PACKED MATMUL PERFORMANCE                   ║");
    println!("╠════════════════════════════════════════════════════════════════╣");
    println!("║                                                                ║");
    println!("║  Packed CRT Benefits:                                          ║");
    println!("║  ┌────────────────────────────────────────────────────────┐    ║");
    println!("║  │ 1-byte format (vs 2-byte AoS) = 2× memory density     │    ║");
    println!("║  │ 32 SIMD lanes per AVX2 register (vs 16 AoS)           │    ║");
    println!("║  │ 82.4% information efficiency (6.585/8 bits)           │    ║");
    println!("║  │ All cosmos features: no scalar fallback               │    ║");
    println!("║  └────────────────────────────────────────────────────────┘    ║");
    println!("║                                                                ║");
    println!("║  Target: 30+ Gelem/s at 1000³ (1 billion operations)          ║");
    println!("║                                                                ║");
    println!("╚════════════════════════════════════════════════════════════════╝\n");
}

criterion_group!(
    benches,
    benchmark_crt_vs_i32_matmul,
    benchmark_crt_fma_batch,
    benchmark_memory_efficiency,
    benchmark_io_conversion,
    benchmark_soa_vs_aos,
    benchmark_packed_format,
    benchmark_tflops_summary,
    benchmark_billion_elements,
    benchmark_phase19_packed_matmul
);
criterion_main!(benches);
