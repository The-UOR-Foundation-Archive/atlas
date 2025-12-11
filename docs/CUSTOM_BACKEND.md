# Implementing Custom Backends

This guide walks you through implementing a custom `ComputeBackend` for atlas-runtime. You'll learn how to create backends for different platforms (CPU SIMD, GPU, WebAssembly) while maintaining correctness and performance.

## Table of Contents

1. [Prerequisites](#prerequisites)
2. [Minimal Backend Example](#minimal-backend-example)
3. [Understanding CRT Arithmetic](#understanding-crt-arithmetic)
4. [Implementing Each Method](#implementing-each-method)
5. [Testing Your Backend](#testing-your-backend)
6. [Performance Optimization](#performance-optimization)
7. [SIMD Backend Example](#simd-backend-example)
8. [GPU Backend Example](#gpu-backend-example)
9. [Publishing Your Backend](#publishing-your-backend)

---

## Prerequisites

### Required Knowledge

- **Rust fundamentals** - Traits, generics, inline optimization
- **CRT arithmetic** - Modular arithmetic (mod 32, mod 3, mod 96)
- **SIMD basics** (for CPU backends) - Vector operations, lane processing
- **Async Rust** (for GPU backends) - async/await, futures

### Required Dependencies

```toml
[dependencies]
atlas-runtime = "1.0"  # For ComputeBackend trait and types

[dev-dependencies]
proptest = "1.0"       # For property-based testing
criterion = "0.5"      # For benchmarking
```

### Reference Implementations

Study these before implementing your own:

1. **ScalarBackend** ([scalar.rs](../crates/atlas-runtime/src/backend/scalar.rs))
   - Simplest reference implementation
   - 100% correct, portable, but slow
   - Use this to verify your backend's correctness

2. **InlineAvx2Backend** ([inline_avx2.rs](../crates/atlas-runtime/src/backend/inline_avx2.rs))
   - SIMD optimization example
   - Shows target_feature usage
   - Performance target: < 1% overhead vs direct calls

---

## Minimal Backend Example

Let's start with the simplest possible backend:

```rust
use atlas_runtime::backend::ComputeBackend;
use atlas_runtime::atlas_core::crt::{ResCRT, ResCRTPacked};

/// Minimal backend that delegates everything to ScalarBackend
#[derive(Clone, Copy, Debug)]
pub struct MinimalBackend;

impl ComputeBackend for MinimalBackend {
    const CRT_LANES: usize = 1;
    const PACKED_LANES: usize = 1;

    fn name(&self) -> &'static str {
        "minimal"
    }

    #[inline]
    fn fma_scalar_crt_batch(&self, target: &mut [ResCRT], a: &[ResCRT], k: ResCRT) {
        for (t, &a_val) in target.iter_mut().zip(a.iter()) {
            *t = t.add(a_val.mul(k));
        }
    }

    #[inline]
    fn add_crt_batch(&self, target: &mut [ResCRT], a: &[ResCRT]) {
        for (t, &a_val) in target.iter_mut().zip(a.iter()) {
            *t = t.add(a_val);
        }
    }

    #[inline]
    fn total_budget_crt(&self, data: &[ResCRT]) -> i64 {
        data.iter().map(|&x| x.to_val() as i64).sum()
    }

    #[inline]
    fn fma_scalar_packed(
        &self,
        target: &mut [ResCRTPacked],
        a: &[ResCRTPacked],
        k: ResCRTPacked,
    ) {
        for (t, &a_val) in target.iter_mut().zip(a.iter()) {
            let t_crt = t.to_crt();
            let a_crt = a_val.to_crt();
            let k_crt = k.to_crt();
            let result = t_crt.add(a_crt.mul(k_crt));
            *t = ResCRTPacked::from_crt(result);
        }
    }

    #[inline]
    fn add_packed_batch(&self, target: &mut [ResCRTPacked], a: &[ResCRTPacked]) {
        for (t, &a_val) in target.iter_mut().zip(a.iter()) {
            let t_crt = t.to_crt();
            let a_crt = a_val.to_crt();
            let result = t_crt.add(a_crt);
            *t = ResCRTPacked::from_crt(result);
        }
    }

    // fma_scalar_crt_batch_tracked uses default trait implementation
}
```

### Usage

```rust
use atlas_runtime::Executor;

let executor = Executor::with_backend(MinimalBackend);
executor.apply_mutation(&mutation)?;
```

---

## Understanding CRT Arithmetic

### Chinese Remainder Theorem Basics

Atlas uses CRT to represent values 0-95 (RESONANCE_COUNT = 96) efficiently:

```
96 = 32 × 3  (32 and 3 are coprime)

Any value v ∈ [0, 95] can be uniquely represented as:
  r32 = v mod 32  (0-31, needs 5 bits)
  r3  = v mod 3   (0-2, needs 2 bits)
```

### ResCRT Structure

```rust
#[repr(C)]
pub struct ResCRT {
    r32: u8,  // Residue mod 32 (only 5 bits used: 0-31)
    r3: u8,   // Residue mod 3 (only 2 bits used: 0-2)
}
```

**Total: 2 bytes** (16 bits)

### ResCRTPacked Structure

```rust
#[repr(transparent)]
pub struct ResCRTPacked(u8);
```

**Encoding:**
```
  Bits 7-3: r32 (5 bits, values 0-31)
  Bits 2-1: r3  (2 bits, values 0-2)
  Bit 0:    unused
```

**Total: 1 byte** (8 bits) - **2× more compact than ResCRT**

### CRT Operations

#### Addition (mod 96)

```rust
fn add_crt(a: ResCRT, b: ResCRT) -> ResCRT {
    let r32 = (a.r32 + b.r32) & 31;  // (a.r32 + b.r32) mod 32
    let r3 = (a.r3 + b.r3) % 3;       // (a.r3 + b.r3) mod 3
    ResCRT { r32, r3 }
}
```

#### Multiplication (mod 96)

```rust
fn mul_crt(a: ResCRT, b: ResCRT) -> ResCRT {
    let r32 = (a.r32 * b.r32) & 31;   // (a * b) mod 32
    let r3 = MULT3[a.r3][b.r3];       // (a * b) mod 3 (lookup table)
    ResCRT { r32, r3 }
}

// Multiplication mod 3 lookup table
const MULT3: [[u8; 3]; 3] = [
    [0, 0, 0],  // 0 * {0,1,2} = {0,0,0}
    [0, 1, 2],  // 1 * {0,1,2} = {0,1,2}
    [0, 2, 1],  // 2 * {0,1,2} = {0,2,1}
];
```

#### Conversion to Value

```rust
fn to_val(crt: ResCRT) -> u32 {
    // Chinese Remainder Theorem reconstruction
    // Find v such that: v ≡ r32 (mod 32) AND v ≡ r3 (mod 3)

    // Use precomputed lookup table for efficiency
    CRT_TO_VAL[crt.r32 as usize][crt.r3 as usize]
}
```

### Why CRT?

1. **Efficient SIMD operations** - Mod 32 is just `& 31` (bit mask)
2. **Parallel computation** - r32 and r3 computed independently
3. **Cache-friendly** - Compact 2-byte representation
4. **Mathematically proven** - CRT guarantees unique representation

---

## Implementing Each Method

### 1. fma_scalar_crt_batch

**Purpose:** Fused multiply-add: `target[i] += a[i] * k`

**This is the hot path** - Most time spent here in matrix multiplication.

#### Scalar Implementation

```rust
#[inline]
fn fma_scalar_crt_batch(&self, target: &mut [ResCRT], a: &[ResCRT], k: ResCRT) {
    // Invariant: target.len() == a.len()
    debug_assert_eq!(target.len(), a.len());

    for (t, &a_val) in target.iter_mut().zip(a.iter()) {
        // Compute: t += a_val * k
        let product = a_val.mul(k);  // a_val * k (mod 96)
        *t = t.add(product);         // t + product (mod 96)
    }
}
```

#### SIMD Implementation Pattern

```rust
#[inline(always)]
fn fma_scalar_crt_batch(&self, target: &mut [ResCRT], a: &[ResCRT], k: ResCRT) {
    unsafe { fma_simd_impl(target, a, k) }
}

#[target_feature(enable = "avx2")]  // Or "neon" for ARM
unsafe fn fma_simd_impl(target: &mut [ResCRT], a: &[ResCRT], k: ResCRT) {
    const LANES: usize = 16;  // AVX2: 16 × 16-bit values

    let n = target.len();
    let chunks = n / LANES;
    let remainder = n % LANES;

    // Process full SIMD chunks
    for i in 0..chunks {
        let offset = i * LANES;

        // Load r32 and r3 components separately
        let t_r32 = load_u8x16(&target[offset..], 0);  // Offset 0 in struct
        let t_r3 = load_u8x16(&target[offset..], 1);   // Offset 1 in struct
        let a_r32 = load_u8x16(&a[offset..], 0);
        let a_r3 = load_u8x16(&a[offset..], 1);

        // Broadcast k to all lanes
        let k_r32_vec = broadcast_u8(k.r32);
        let k_r3_vec = broadcast_u8(k.r3);

        // Compute: product = a * k
        let prod_r32 = (a_r32 * k_r32_vec) & 31;  // Mod 32
        let prod_r3 = mult3_lookup(a_r3, k_r3_vec);  // Mod 3

        // Compute: t += product
        let result_r32 = (t_r32 + prod_r32) & 31;
        let result_r3 = add3_lookup(t_r3, prod_r3);

        // Store results
        store_u8x16(&mut target[offset..], 0, result_r32);
        store_u8x16(&mut target[offset..], 1, result_r3);
    }

    // Handle remainder with scalar operations
    for i in (chunks * LANES)..n {
        let product = a[i].mul(k);
        target[i] = target[i].add(product);
    }
}
```

### 2. add_crt_batch

**Purpose:** Element-wise addition: `target[i] += a[i]`

#### Scalar Implementation

```rust
#[inline]
fn add_crt_batch(&self, target: &mut [ResCRT], a: &[ResCRT]) {
    debug_assert_eq!(target.len(), a.len());

    for (t, &a_val) in target.iter_mut().zip(a.iter()) {
        *t = t.add(a_val);
    }
}
```

#### SIMD Implementation Pattern

```rust
#[target_feature(enable = "avx2")]
unsafe fn add_simd_impl(target: &mut [ResCRT], a: &[ResCRT]) {
    const LANES: usize = 16;

    for chunk in target.chunks_exact_mut(LANES).zip(a.chunks_exact(LANES)) {
        let (t_chunk, a_chunk) = chunk;

        // Load r32 and r3 components
        let t_r32 = load_u8x16(t_chunk, 0);
        let t_r3 = load_u8x16(t_chunk, 1);
        let a_r32 = load_u8x16(a_chunk, 0);
        let a_r3 = load_u8x16(a_chunk, 1);

        // Add mod 32 and mod 3
        let result_r32 = (t_r32 + a_r32) & 31;
        let result_r3 = add3_lookup(t_r3, a_r3);

        // Store results
        store_u8x16(t_chunk, 0, result_r32);
        store_u8x16(t_chunk, 1, result_r3);
    }

    // Remainder
    let chunks = target.len() / LANES;
    for i in (chunks * LANES)..target.len() {
        target[i] = target[i].add(a[i]);
    }
}
```

### 3. total_budget_crt

**Purpose:** Sum all values (for conservation law verification)

#### Scalar Implementation

```rust
#[inline]
fn total_budget_crt(&self, data: &[ResCRT]) -> i64 {
    data.iter()
        .map(|&crt| crt.to_val() as i64)
        .sum()
}
```

#### SIMD Implementation Pattern

```rust
#[target_feature(enable = "avx2")]
unsafe fn budget_simd_impl(data: &[ResCRT]) -> i64 {
    const LANES: usize = 16;

    // Accumulator for vectorized sum
    let mut sum_vec = zero_i32x8();  // 8 × 32-bit accumulators

    // Process full chunks
    for chunk in data.chunks_exact(LANES) {
        // Convert CRT to values (parallel)
        let values = crt_to_val_vec(chunk);  // 16 × u8 → 16 × u16 → accumulate

        // Add to accumulator (with widening to avoid overflow)
        sum_vec = add_i32x8(sum_vec, values);
    }

    // Horizontal sum of vector
    let partial_sum = horizontal_sum_i32x8(sum_vec);

    // Add remainder (scalar)
    let remainder_sum: i64 = data[data.len() / LANES * LANES..]
        .iter()
        .map(|&crt| crt.to_val() as i64)
        .sum();

    partial_sum + remainder_sum
}
```

### 4. fma_scalar_packed

**Purpose:** Packed FMA (1-byte encoding): `target[i] += a[i] * k`

#### Scalar Implementation

```rust
#[inline]
fn fma_scalar_packed(
    &self,
    target: &mut [ResCRTPacked],
    a: &[ResCRTPacked],
    k: ResCRTPacked,
) {
    debug_assert_eq!(target.len(), a.len());

    for (t, &a_val) in target.iter_mut().zip(a.iter()) {
        // Convert to CRT for arithmetic
        let t_crt = t.to_crt();
        let a_crt = a_val.to_crt();
        let k_crt = k.to_crt();

        // Compute: t += a * k
        let product = a_crt.mul(k_crt);
        let result = t_crt.add(product);

        // Convert back to packed
        *t = ResCRTPacked::from_crt(result);
    }
}
```

#### SIMD Implementation Pattern

```rust
#[target_feature(enable = "avx2")]
unsafe fn fma_packed_simd_impl(
    target: &mut [ResCRTPacked],
    a: &[ResCRTPacked],
    k: ResCRTPacked,
) {
    const LANES: usize = 32;  // AVX2: 32 × 8-bit values

    // Unpack k
    let k_r32 = (k.0 >> 3) & 31;  // Bits 7-3
    let k_r3 = (k.0 >> 1) & 3;    // Bits 2-1

    for chunk in target.chunks_exact_mut(LANES).zip(a.chunks_exact(LANES)) {
        let (t_chunk, a_chunk) = chunk;

        // Load packed data (32 bytes)
        let t_packed = load_u8x32(t_chunk);
        let a_packed = load_u8x32(a_chunk);

        // Unpack r32 and r3 (in parallel)
        let t_r32 = (t_packed >> 3) & 31;
        let t_r3 = (t_packed >> 1) & 3;
        let a_r32 = (a_packed >> 3) & 31;
        let a_r3 = (a_packed >> 1) & 3;

        // Broadcast k
        let k_r32_vec = broadcast_u8(k_r32);
        let k_r3_vec = broadcast_u8(k_r3);

        // FMA: t += a * k
        let prod_r32 = (a_r32 * k_r32_vec) & 31;
        let prod_r3 = mult3_lookup(a_r3, k_r3_vec);
        let result_r32 = (t_r32 + prod_r32) & 31;
        let result_r3 = add3_lookup(t_r3, prod_r3);

        // Pack results back
        let result_packed = (result_r32 << 3) | (result_r3 << 1);

        // Store
        store_u8x32(t_chunk, result_packed);
    }

    // Remainder (scalar)
    let chunks = target.len() / LANES;
    for i in (chunks * LANES)..target.len() {
        let t_crt = target[i].to_crt();
        let a_crt = a[i].to_crt();
        let k_crt = k.to_crt();
        let result = t_crt.add(a_crt.mul(k_crt));
        target[i] = ResCRTPacked::from_crt(result);
    }
}
```

### 5. add_packed_batch

**Purpose:** Packed addition: `target[i] += a[i]`

Similar to `fma_scalar_packed` but without multiplication. Left as exercise.

### 6. fma_scalar_crt_batch_tracked (Optional Override)

**Default implementation:** Calls `total_budget_crt` twice + `fma_scalar_crt_batch`.

**Custom optimization:** Single-pass implementation that computes delta during FMA.

```rust
#[inline]
fn fma_scalar_crt_batch_tracked(
    &self,
    target: &mut [ResCRT],
    a: &[ResCRT],
    k: ResCRT,
) -> i64 {
    let mut delta = 0i64;

    for (t, &a_val) in target.iter_mut().zip(a.iter()) {
        let old_val = t.to_val() as i64;

        let product = a_val.mul(k);
        *t = t.add(product);

        let new_val = t.to_val() as i64;
        delta += new_val - old_val;
    }

    delta
}
```

---

## Testing Your Backend

### 1. Correctness Tests

**Test against ScalarBackend** (reference implementation):

```rust
use atlas_runtime::backend::{ComputeBackend, ScalarBackend};
use atlas_runtime::atlas_core::crt::ResCRT;
use proptest::prelude::*;

#[test]
fn test_fma_matches_scalar() {
    let backend = YourBackend;
    let scalar = ScalarBackend;

    // Test with fixed data
    let mut target_yours = vec![ResCRT::from_val(10); 1000];
    let mut target_scalar = target_yours.clone();
    let a = vec![ResCRT::from_val(5); 1000];
    let k = ResCRT::from_val(3);

    backend.fma_scalar_crt_batch(&mut target_yours, &a, k);
    scalar.fma_scalar_crt_batch(&mut target_scalar, &a, k);

    assert_eq!(target_yours, target_scalar);
}

// Property-based testing
proptest! {
    #[test]
    fn test_fma_property(
        target_vals in prop::collection::vec(0u32..96, 100..1000),
        a_vals in prop::collection::vec(0u32..96, 100..1000),
        k_val in 0u32..96,
    ) {
        let backend = YourBackend;
        let scalar = ScalarBackend;

        let mut target_yours: Vec<ResCRT> = target_vals.iter()
            .map(|&v| ResCRT::from_val(v))
            .collect();
        let mut target_scalar = target_yours.clone();

        let a: Vec<ResCRT> = a_vals.iter()
            .map(|&v| ResCRT::from_val(v))
            .collect();
        let k = ResCRT::from_val(k_val);

        backend.fma_scalar_crt_batch(&mut target_yours, &a, k)?;
        scalar.fma_scalar_crt_batch(&mut target_scalar, &a, k)?;

        prop_assert_eq!(target_yours, target_scalar);
    }
}
```

### 2. Boundary Tests

```rust
#[test]
fn test_empty_slices() {
    let backend = YourBackend;
    backend.fma_scalar_crt_batch(&mut [], &[], ResCRT::from_val(0));
    // Should not panic
}

#[test]
fn test_single_element() {
    let backend = YourBackend;
    let mut target = vec![ResCRT::from_val(10)];
    let a = vec![ResCRT::from_val(5)];
    let k = ResCRT::from_val(3);

    backend.fma_scalar_crt_batch(&mut target, &a, k);
    assert_eq!(target[0].to_val(), 25);  // 10 + 5*3 = 25
}

#[test]
fn test_non_simd_aligned_size() {
    let backend = YourBackend;

    // Test sizes that don't align with SIMD lanes
    for size in [1, 7, 15, 17, 31, 33, 63, 65, 97, 1000] {
        let mut target = vec![ResCRT::from_val(1); size];
        let a = vec![ResCRT::from_val(2); size];
        let k = ResCRT::from_val(3);

        backend.fma_scalar_crt_batch(&mut target, &a, k);

        for &val in &target {
            assert_eq!(val.to_val(), 7);  // 1 + 2*3 = 7
        }
    }
}
```

### 3. Conservation Tests

```rust
#[test]
fn test_conservation_law() {
    let backend = YourBackend;

    let mut target = vec![ResCRT::from_val(10); 1000];
    let a = vec![ResCRT::from_val(5); 1000];
    let k = ResCRT::from_val(3);

    let budget_before = backend.total_budget_crt(&target);
    backend.fma_scalar_crt_batch(&mut target, &a, k);
    let budget_after = backend.total_budget_crt(&target);

    let expected_delta = (5 * 3) * 1000;  // (a * k) * count
    assert_eq!(budget_after - budget_before, expected_delta);
}
```

---

## Performance Optimization

### 1. Inline Optimization

```rust
// Hot path methods MUST be #[inline(always)]
#[inline(always)]
fn fma_scalar_crt_batch(&self, target: &mut [ResCRT], a: &[ResCRT], k: ResCRT) {
    // ...
}

// Helper functions should be #[inline]
#[inline]
fn helper_function(&self, x: u8) -> u8 {
    // ...
}
```

### 2. Loop Unrolling

```rust
// Process 4 elements per iteration (reduces loop overhead by 75%)
let chunks4 = n / 4 * 4;
for i in (0..chunks4).step_by(4) {
    // Process 4 elements
    backend.operation(&mut target[i], &a[i], k);
    backend.operation(&mut target[i+1], &a[i+1], k);
    backend.operation(&mut target[i+2], &a[i+2], k);
    backend.operation(&mut target[i+3], &a[i+3], k);
}

// Remainder
for i in chunks4..n {
    backend.operation(&mut target[i], &a[i], k);
}
```

### 3. Prefetching (Advanced)

```rust
#[cfg(target_arch = "x86_64")]
unsafe fn with_prefetch(target: &mut [ResCRT], a: &[ResCRT]) {
    use std::arch::x86_64::*;

    const PREFETCH_DISTANCE: usize = 64;  // 64 elements ahead

    for i in 0..target.len() {
        // Prefetch future data
        if i + PREFETCH_DISTANCE < target.len() {
            _mm_prefetch(
                target.as_ptr().add(i + PREFETCH_DISTANCE) as *const i8,
                _MM_HINT_T0,
            );
        }

        // Process current element
        target[i] = target[i].add(a[i]);
    }
}
```

### 4. Benchmarking

```rust
use criterion::{black_box, criterion_group, criterion_main, Criterion};

fn benchmark_fma(c: &mut Criterion) {
    let backend = YourBackend;
    let mut target = vec![ResCRT::from_val(1); 10000];
    let a = vec![ResCRT::from_val(2); 10000];
    let k = ResCRT::from_val(3);

    c.bench_function("fma_10k", |b| {
        b.iter(|| {
            backend.fma_scalar_crt_batch(
                black_box(&mut target),
                black_box(&a),
                black_box(k),
            )
        })
    });
}

criterion_group!(benches, benchmark_fma);
criterion_main!(benches);
```

**Run benchmarks:**
```bash
cargo bench
```

---

## SIMD Backend Example

See the full SIMD implementation example in [examples/custom_backend.rs](../examples/custom_backend.rs) (to be created).

---

## GPU Backend Example

```rust
use atlas_runtime::backend::ComputeBackend;
use cudarc::driver::*;  // Hypothetical CUDA bindings

pub struct CudaBackend {
    device: CudaDevice,
    stream: CudaStream,
}

impl ComputeBackend for CudaBackend {
    const CRT_LANES: usize = 32;  // Warp size
    const PACKED_LANES: usize = 64;

    fn name(&self) -> &'static str {
        "cuda"
    }

    // Sync version (blocks on GPU)
    #[inline(always)]
    fn fma_scalar_crt_batch(&self, target: &mut [ResCRT], a: &[ResCRT], k: ResCRT) {
        futures::executor::block_on(self.fma_scalar_crt_batch_async(target, a, k))
    }

    // Async version (overlapped transfers)
    #[inline(always)]
    async fn fma_scalar_crt_batch_async(
        &self,
        target: &mut [ResCRT],
        a: &[ResCRT],
        k: ResCRT,
    ) {
        // 1. Async copy to GPU
        let d_target = self.device.alloc_and_copy_async(target, &self.stream).await;
        let d_a = self.device.alloc_and_copy_async(a, &self.stream).await;

        // 2. Launch kernel
        let blocks = (target.len() + 255) / 256;
        unsafe {
            cuda_fma_kernel<<<blocks, 256, 0, self.stream>>>(
                d_target.as_ptr(),
                d_a.as_ptr(),
                k,
                target.len() as u32,
            );
        }

        // 3. Async copy back
        d_target.copy_to_host_async(target, &self.stream).await;
        self.stream.synchronize().await;
    }

    // ... other methods ...
}
```

---

## Publishing Your Backend

### 1. Create External Crate

```bash
cargo new --lib hologram-backend-yourplatform
cd hologram-backend-yourplatform
```

### 2. Cargo.toml

```toml
[package]
name = "hologram-backend-yourplatform"
version = "0.1.0"
edition = "2021"

[dependencies]
atlas-runtime = "1.0"

[dev-dependencies]
proptest = "1.0"
criterion = "0.5"
```

### 3. Public API

```rust
// src/lib.rs
mod your_backend;

pub use your_backend::YourBackend;

// Re-export trait for convenience
pub use atlas_runtime::backend::ComputeBackend;

// Optional: runtime detection
pub fn detect_best_backend() -> Box<dyn ComputeBackend> {
    if your_platform_supported() {
        Box::new(YourBackend::new())
    } else {
        Box::new(atlas_runtime::backend::ScalarBackend)
    }
}
```

### 4. Documentation

Create a README.md explaining:
- Platform requirements (CPU features, GPU drivers, etc.)
- Performance characteristics
- Usage examples
- Benchmarks vs ScalarBackend

### 5. CI/CD

Test on target platform:
```yaml
# .github/workflows/ci.yml
name: CI

on: [push, pull_request]

jobs:
  test:
    runs-on: ${{ matrix.os }}
    strategy:
      matrix:
        os: [ubuntu-latest, macos-latest, windows-latest]

    steps:
      - uses: actions/checkout@v2
      - uses: actions-rs/toolchain@v1
        with:
          toolchain: stable
      - run: cargo test --all
      - run: cargo bench --no-run
```

---

## Checklist

Before publishing your backend:

- [ ] Implements all 6 required ComputeBackend methods
- [ ] Passes all correctness tests vs ScalarBackend
- [ ] Handles edge cases (empty slices, single element, odd sizes)
- [ ] Uses `#[inline(always)]` on hot path methods
- [ ] Benchmarked against ScalarBackend (show speedup)
- [ ] Documented platform requirements
- [ ] Includes usage examples
- [ ] CI tests on target platform
- [ ] Follows Rust API guidelines
- [ ] Published on crates.io (optional)

---

## Resources

- **Reference Implementation:** [ScalarBackend](../crates/atlas-runtime/src/backend/scalar.rs)
- **SIMD Example:** [InlineAvx2Backend](../crates/atlas-runtime/src/backend/inline_avx2.rs)
- **Architecture Overview:** [BACKEND_ARCHITECTURE.md](BACKEND_ARCHITECTURE.md)
- **CRT Math:** [atlas-primitives/src/](../crates/atlas-primitives/src/)
- **Examples:** [examples/](../examples/)

---

**Happy Backend Hacking!** 🚀
