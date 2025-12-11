# Backend Architecture - Multi-Platform Support

This document describes the architecture of the backend abstraction layer in atlas-runtime, which enables platform-agnostic execution across CPU (scalar, AVX2, NEON), GPU (CUDA), and WebAssembly.

## Table of Contents

1. [Architecture Overview](#architecture-overview)
2. [Design Principles](#design-principles)
3. [Core Trait: ComputeBackend](#core-trait-computebackend)
4. [Available Backends](#available-backends)
5. [Zero-Cost Abstraction](#zero-cost-abstraction)
6. [Generic Executor](#generic-executor)
7. [Type Aliases](#type-aliases)
8. [Backend Selection](#backend-selection)
9. [Performance Characteristics](#performance-characteristics)
10. [Future Backends](#future-backends)

---

## Architecture Overview

### Vision

Atlas-runtime is **100% platform-agnostic**. All platform-specific code is abstracted behind the `ComputeBackend` trait, enabling:

1. **Portability** - Same code runs on x86_64, ARM, WASM, GPU
2. **Zero-cost** - Trait abstraction compiles to identical assembly as direct calls
3. **Extensibility** - New backends can be added without modifying core library
4. **Testing** - ScalarBackend provides reference implementation for validation

### Architecture Diagram

```
┌─────────────────────────────────────────────────────────────┐
│                     User Application                         │
└─────────────────────────────────────────────────────────────┘
                             │
                             │ Uses
                             ▼
┌─────────────────────────────────────────────────────────────┐
│                   atlas-runtime (Core)                       │
│  ┌──────────────────────────────────────────────────────┐  │
│  │   ComputeBackend Trait (Platform-Agnostic)           │  │
│  │   - fma_scalar_crt_batch()                           │  │
│  │   - add_crt_batch()                                  │  │
│  │   - total_budget_crt()                               │  │
│  │   - fma_scalar_packed()                              │  │
│  │   - add_packed_batch()                               │  │
│  └──────────────────────────────────────────────────────┘  │
│                                                              │
│  ┌──────────────────────────────────────────────────────┐  │
│  │   Generic Executor<B: ComputeBackend>                │  │
│  │   - Boundary mutations                               │  │
│  │   - Conservation verification                        │  │
│  │   - Matrix operations                                │  │
│  └──────────────────────────────────────────────────────┘  │
└─────────────────────────────────────────────────────────────┘
                             │
                ┌────────────┼────────────┐
                │            │            │
                ▼            ▼            ▼
     ┌─────────────┐ ┌─────────────┐ ┌─────────────┐
     │   Scalar    │ │  AVX2/NEON  │ │  CUDA/WASM  │
     │  Backend    │ │   Backend   │ │   Backend   │
     │             │ │             │ │             │
     │  Portable   │ │  CPU SIMD   │ │    GPU/     │
     │  Reference  │ │ Optimized   │ │  Browser    │
     └─────────────┘ └─────────────┘ └─────────────┘
        atlas-          atlas-          hologram-
        runtime         runtime         backend-*
      (always         (x86_64/         (external
      available)       aarch64)          crates)
```

### Separation of Concerns

| Component | Responsibility | Platform-Specific? |
|-----------|----------------|-------------------|
| **atlas-primitives** | Lean4 proofs, constants | ❌ No |
| **atlas-runtime** | Execution engine, trait definitions | ❌ No |
| **atlas-api** | High-level operations | ❌ No |
| **hologram-backend-cpu** | AVX2, NEON, scalar implementations | ✅ Yes |
| **hologram-backend-cuda** | GPU acceleration | ✅ Yes |
| **hologram-backend-wasm** | WebAssembly SIMD | ✅ Yes |

---

## Design Principles

### 1. Zero-Cost Abstraction

**Goal:** Generic `Executor<B: ComputeBackend>` compiles to identical assembly as hardcoded platform code.

**Mechanism:**
- All trait methods marked `#[inline(always)]`
- Monomorphization creates specialized versions per backend
- No dynamic dispatch (`dyn Trait`) on hot paths
- Const generics for compile-time optimization

**Verification:**
```bash
# Compare assembly before and after refactoring
cargo asm --lib "matmul_crt::CRTMatmul::execute" > after.asm
# Should be identical to pre-refactoring assembly (except symbol names)
```

### 2. Send + Sync + Clone

All backends must implement these traits:
- `Send` - Safe to transfer between threads
- `Sync` - Safe to share references across threads
- `Clone` - Cheap to copy (usually zero-sized types)

This enables parallel execution and multi-threaded workloads.

### 3. Platform Detection at Compile Time

Platform-specific backends are gated by `#[cfg]` attributes:

```rust
#[cfg(target_arch = "x86_64")]
pub use InlineAvx2Backend;  // Only available on x86_64

#[cfg(target_arch = "aarch64")]
pub use NeonBackend;  // Only available on ARM

// ScalarBackend always available (no cfg guard)
```

### 4. Explicit Over Implicit

Users explicitly choose their backend:

```rust
// Explicit ScalarBackend (portable)
let executor = Executor::with_backend(ScalarBackend);

// Explicit AVX2 (x86_64 only)
#[cfg(target_arch = "x86_64")]
let executor = Executor::with_backend(InlineAvx2Backend);

// Default constructor uses ScalarBackend
let executor = Executor::new();  // Same as with_backend(ScalarBackend)
```

No magic auto-detection in core library (though external crates may provide it).

---

## Core Trait: ComputeBackend

### Definition

```rust
pub trait ComputeBackend: Send + Sync + Clone {
    /// Number of CRT elements processed per SIMD operation
    /// AVX2: 16, AVX-512: 32, NEON: 8, Scalar: 1
    const CRT_LANES: usize;

    /// Number of packed CRT elements per SIMD operation
    /// AVX2: 32, AVX-512: 64, NEON: 16, Scalar: 1
    const PACKED_LANES: usize;

    /// Backend name for diagnostics
    fn name(&self) -> &'static str;

    // === Core Operations ===

    /// Fused multiply-add: target[i] += a[i] * k
    #[inline(always)]
    fn fma_scalar_crt_batch(&self, target: &mut [ResCRT], a: &[ResCRT], k: ResCRT);

    /// Addition: target[i] += a[i]
    #[inline(always)]
    fn add_crt_batch(&self, target: &mut [ResCRT], a: &[ResCRT]);

    /// Budget computation (sum of all values)
    #[inline(always)]
    fn total_budget_crt(&self, data: &[ResCRT]) -> i64;

    /// Tracked FMA (returns budget delta)
    #[inline(always)]
    fn fma_scalar_crt_batch_tracked(
        &self,
        target: &mut [ResCRT],
        a: &[ResCRT],
        k: ResCRT
    ) -> i64 {
        // Default implementation (can be overridden for optimization)
        let budget_before = self.total_budget_crt(target);
        self.fma_scalar_crt_batch(target, a, k);
        let budget_after = self.total_budget_crt(target);
        budget_after - budget_before
    }

    /// Packed FMA: target[i] += a[i] * k (1-byte encoding)
    #[inline(always)]
    fn fma_scalar_packed(
        &self,
        target: &mut [ResCRTPacked],
        a: &[ResCRTPacked],
        k: ResCRTPacked
    );

    /// Packed addition: target[i] += a[i]
    #[inline(always)]
    fn add_packed_batch(
        &self,
        target: &mut [ResCRTPacked],
        a: &[ResCRTPacked]
    );

    // === Async GPU Operations (Optional) ===

    /// Async FMA for GPU backends (default: calls sync version)
    #[inline(always)]
    async fn fma_scalar_crt_batch_async(
        &self,
        target: &mut [ResCRT],
        a: &[ResCRT],
        k: ResCRT
    ) {
        self.fma_scalar_crt_batch(target, a, k)
    }

    /// Async packed FMA for GPU backends
    #[inline(always)]
    async fn fma_scalar_packed_async(
        &self,
        target: &mut [ResCRTPacked],
        a: &[ResCRTPacked],
        k: ResCRTPacked
    ) {
        self.fma_scalar_packed(target, a, k)
    }
}
```

### Method Categories

#### 1. CRT Operations (2-byte ResCRT)

**Chinese Remainder Theorem Representation:**
- `r32: u8` - Residue modulo 32 (5 bits used)
- `r3: u8` - Residue modulo 3 (2 bits used)
- Represents values 0-95 (RESONANCE_COUNT)

**Methods:**
- `fma_scalar_crt_batch` - Hot path for matrix multiplication
- `add_crt_batch` - Batch addition
- `total_budget_crt` - Conservation law verification

#### 2. Packed Operations (1-byte ResCRTPacked)

**Compact Encoding:**
- Combines `r32` and `r3` into single byte
- 2× SIMD throughput (32 lanes vs 16 lanes on AVX2)
- 82.3% information efficiency (6.585 bits / 8 bits)

**Methods:**
- `fma_scalar_packed` - 2× faster FMA
- `add_packed_batch` - Batch addition

#### 3. Async Operations (GPU/Future)

**Optional Overrides:**
- CPU backends use default sync implementations
- GPU backends override with async for overlapped transfers
- Enables zero-copy pinned memory operations

---

## Available Backends

### ScalarBackend (Always Available)

**Location:** `crates/atlas-runtime/src/backend/scalar.rs`

**Characteristics:**
- ✅ 100% portable (no SIMD, no platform dependencies)
- ✅ Reference implementation (all others must match its results)
- ✅ Simple scalar loops
- ❌ Significantly slower (8-32× slower than SIMD)

**Use Cases:**
- Testing and validation
- Platforms without SIMD support
- Reference for correctness
- Default fallback

**Example:**
```rust
use atlas_runtime::{ComputeBackend, ScalarBackend};

let backend = ScalarBackend;
assert_eq!(backend.name(), "scalar");
assert_eq!(ScalarBackend::CRT_LANES, 1);
assert_eq!(ScalarBackend::PACKED_LANES, 1);

// Use in operations
backend.fma_scalar_crt_batch(&mut target, &a, k);
```

**Implementation Pattern:**
```rust
#[inline]
fn fma_scalar_crt_batch(&self, target: &mut [ResCRT], a: &[ResCRT], k: ResCRT) {
    for (t, &a_val) in target.iter_mut().zip(a.iter()) {
        *t = t.add(a_val.mul(k));  // ResCRT arithmetic
    }
}
```

### InlineAvx2Backend (x86_64 Only)

**Location:** `crates/atlas-runtime/src/backend/inline_avx2.rs`

**Characteristics:**
- ✅ High performance (16× CRT lanes, 32× packed lanes)
- ✅ AVX2 SIMD instructions
- ✅ Temporary implementation (will move to hologram-backend-cpu in Phase 4)
- ❌ x86_64 only (not available on ARM, WASM)

**Use Cases:**
- x86_64 production deployments
- Performance-critical workloads
- Zero-cost validation (Phase 2 proof)

**Example:**
```rust
#[cfg(target_arch = "x86_64")]
{
    use atlas_runtime::InlineAvx2Backend;

    let backend = InlineAvx2Backend;
    assert_eq!(backend.name(), "inline-avx2");
    assert_eq!(InlineAvx2Backend::CRT_LANES, 16);   // 256 bits / 16 bits
    assert_eq!(InlineAvx2Backend::PACKED_LANES, 32); // 256 bits / 8 bits

    backend.fma_scalar_crt_batch(&mut target, &a, k);
}
```

**Implementation Pattern:**
```rust
#[inline(always)]
fn fma_scalar_crt_batch(&self, target: &mut [ResCRT], a: &[ResCRT], k: ResCRT) {
    unsafe {
        // Delegate to existing AVX2 SIMD code
        crate::compute::crt_simd::fma_scalar_crt_batch(target, a, k);
    }
}
```

---

## Zero-Cost Abstraction

### How It Works

#### 1. Monomorphization

The Rust compiler creates a specialized version of generic code for each concrete type:

```rust
// Generic code (written once)
pub fn matmul_packed<B: ComputeBackend>(
    backend: &B,
    c: &mut PackedCRTMatrix,
    a: &PackedCRTMatrix,
    b: &PackedCRTMatrix,
) {
    // ... loop ...
    backend.fma_scalar_packed(c_row, b_row, a_ik);  // Generic call
}

// Compiler generates two specialized versions:

// Version 1: ScalarBackend
fn matmul_packed__ScalarBackend(
    backend: &ScalarBackend,
    c: &mut PackedCRTMatrix,
    a: &PackedCRTMatrix,
    b: &PackedCRTMatrix,
) {
    // ... loop ...
    ScalarBackend::fma_scalar_packed(backend, c_row, b_row, a_ik);  // Direct call
}

// Version 2: InlineAvx2Backend (x86_64)
fn matmul_packed__InlineAvx2Backend(
    backend: &InlineAvx2Backend,
    c: &mut PackedCRTMatrix,
    a: &PackedCRTMatrix,
    b: &PackedCRTMatrix,
) {
    // ... loop ...
    InlineAvx2Backend::fma_scalar_packed(backend, c_row, b_row, a_ik);  // Direct call
}
```

#### 2. Inline Optimization

With `#[inline(always)]`, the compiler inlines trait method calls:

```rust
// Before inlining (generic call)
backend.fma_scalar_packed(c_row, b_row, a_ik);

// After inlining + monomorphization (ScalarBackend)
for (t, &a_val) in c_row.iter_mut().zip(b_row.iter()) {
    let t_crt = t.to_crt();
    let a_crt = a_val.to_crt();
    let k_crt = a_ik.to_crt();
    let result = t_crt.add(a_crt.mul(k_crt));
    *t = ResCRTPacked::from_crt(result);
}

// After inlining + monomorphization (InlineAvx2Backend - x86_64)
unsafe {
    use std::arch::x86_64::*;
    let vec_k = _mm256_broadcastb_epi8(a_ik);
    let c_vec = _mm256_loadu_si256(c_row.as_ptr() as *const __m256i);
    let b_vec = _mm256_loadu_si256(b_row.as_ptr() as *const __m256i);
    // ... AVX2 SIMD operations ...
}
```

### Performance Verification

**Target:** < 1% overhead vs direct function calls

**Measurement:**
```bash
# Benchmark old direct AVX2 calls
git checkout pre-refactor
cargo bench --bench crt_bench > before.txt

# Benchmark new trait-based calls
git checkout backend-refactor
cargo bench --bench crt_bench > after.txt

# Compare results
critcmp before.txt after.txt

# Should show < 1% difference:
# fma_scalar_crt_batch
#   before: 156.23 ms ± 2.1 ms
#   after:  156.45 ms ± 2.0 ms  (0.14% slower) ✅
```

**Assembly Verification:**
```bash
cargo asm --lib "InlineAvx2Backend::fma_scalar_crt_batch" > trait.asm
cargo asm --lib "crt_simd::fma_scalar_crt_batch" > direct.asm
diff trait.asm direct.asm  # Should be identical (except symbol names)
```

---

## Generic Executor

### Definition

```rust
pub struct Executor<B: ComputeBackend = ScalarBackend> {
    pub boundary: ToroidalBoundary,
    pub backend: B,
    pub verify_conservation: bool,
    pub auto_compensate: bool,
    compensator_index: u32,
}
```

### Key Features

#### 1. Generic Type Parameter with Default

```rust
// Full generic form
let executor: Executor<ScalarBackend> = Executor::with_backend(ScalarBackend);

// Uses default (ScalarBackend)
let executor = Executor::new();
```

#### 2. Constructors

```rust
impl Executor<ScalarBackend> {
    /// Create executor with default ScalarBackend
    pub fn new() -> Self {
        Self::with_backend(ScalarBackend)
    }
}

impl<B: ComputeBackend> Executor<B> {
    /// Create executor with explicit backend
    pub fn with_backend(backend: B) -> Self {
        let mut boundary = ToroidalBoundary::new_atlas();
        boundary.reset_compensators();

        Self {
            boundary,
            backend,
            verify_conservation: true,
            auto_compensate: true,
            compensator_index: 0,
        }
    }
}
```

#### 3. Backend-Agnostic Operations

All executor methods are generic over the backend:

```rust
impl<B: ComputeBackend> Executor<B> {
    pub fn apply_mutation(&mut self, mutation: &BoundaryMutation) -> Result<(), String> {
        // Uses self.backend for all operations
        match mutation {
            BoundaryMutation::Add { cell, value } => {
                // Backend handles the actual computation
                self.backend.add_crt_batch(&mut target, &source);
            }
            // ... other mutations ...
        }
    }

    pub fn verify_conservation(&self) -> Result<i64, String> {
        // Backend computes total budget
        let budget = self.backend.total_budget_crt(&self.boundary.cells);
        // ...
    }
}
```

---

## Type Aliases

For convenience, common backend configurations have type aliases:

### DefaultExecutor

```rust
pub type DefaultExecutor = Executor<ScalarBackend>;

// Usage
let executor = DefaultExecutor::new();
// Equivalent to: Executor::with_backend(ScalarBackend)
```

### Avx2Executor (x86_64 only)

```rust
#[cfg(target_arch = "x86_64")]
pub type Avx2Executor = Executor<InlineAvx2Backend>;

// Usage (x86_64 only)
let executor = Avx2Executor::with_backend(InlineAvx2Backend);
```

### Usage Comparison

```rust
// Verbose (explicit types)
let executor: Executor<ScalarBackend> = Executor::with_backend(ScalarBackend);

// Concise (type alias)
let executor = DefaultExecutor::new();

// Platform-specific (x86_64)
#[cfg(target_arch = "x86_64")]
let executor = Avx2Executor::with_backend(InlineAvx2Backend);
```

---

## Backend Selection

### Compile-Time Selection

```rust
use atlas_runtime::{Executor, ScalarBackend};

#[cfg(target_arch = "x86_64")]
use atlas_runtime::InlineAvx2Backend;

// Portable code
let executor = Executor::new();  // Uses ScalarBackend

// Platform-optimized code
#[cfg(target_arch = "x86_64")]
let executor = {
    if is_x86_feature_detected!("avx2") {
        Executor::with_backend(InlineAvx2Backend)
    } else {
        Executor::with_backend(ScalarBackend)
    }
};

#[cfg(not(target_arch = "x86_64"))]
let executor = Executor::with_backend(ScalarBackend);
```

### Runtime Selection (External Crates)

Future external crates (hologram-backend-cpu) will provide runtime detection:

```rust
// External crate: hologram-backend-cpu
pub fn detect_best_backend() -> Box<dyn ComputeBackend> {
    #[cfg(target_arch = "x86_64")]
    {
        if is_x86_feature_detected!("avx512f") {
            return Box::new(Avx512Backend);
        }
        if is_x86_feature_detected!("avx2") {
            return Box::new(Avx2Backend);
        }
    }

    #[cfg(target_arch = "aarch64")]
    {
        return Box::new(NeonBackend);
    }

    Box::new(ScalarBackend)
}

// User code
let backend = detect_best_backend();
// Note: Uses dynamic dispatch (Box<dyn>), slightly slower than static dispatch
```

### Feature Flags (External Crates Only)

atlas-runtime has **NO feature flags**. Feature flags are managed by external backend crates:

```toml
# hologram-backend/Cargo.toml
[features]
default = ["cpu", "auto-detect"]
cpu = []
cuda = ["hologram-backend-cuda"]
wasm = ["hologram-backend-wasm"]
auto-detect = []
```

```rust
// User's Cargo.toml
[dependencies]
hologram-backend = { version = "0.1", features = ["cuda"] }
```

---

## Performance Characteristics

### ScalarBackend

| Operation | Throughput | Latency | Notes |
|-----------|-----------|---------|-------|
| fma_scalar_crt_batch | 1 element/cycle | Sequential | Simple loop, no SIMD |
| fma_scalar_packed | 1 element/cycle | Sequential | Same as CRT (no SIMD benefit) |
| total_budget_crt | 1 element/cycle | Sequential | Sum reduction |

**Use When:**
- Portability is critical
- Testing and validation
- Small data sizes (< 1000 elements)
- Non-SIMD platforms

### InlineAvx2Backend (x86_64)

| Operation | Throughput | Latency | Notes |
|-----------|-----------|---------|-------|
| fma_scalar_crt_batch | 16 elements/cycle | Vectorized | AVX2 256-bit registers |
| fma_scalar_packed | 32 elements/cycle | Vectorized | 2× throughput (1-byte encoding) |
| total_budget_crt | 16 elements/cycle | Horizontal reduction | AVX2 sum |

**Use When:**
- x86_64 platform with AVX2 support
- Large data sizes (> 10,000 elements)
- Performance-critical workloads

**Speedup vs Scalar:**
- CRT operations: ~10-14× faster
- Packed operations: ~20-28× faster
- Depends on data size, cache effects, memory bandwidth

---

## Future Backends

### Phase 4: hologram-backend-cpu

**External crate** containing:
- `Avx2Backend` - Reimplemented from scratch
- `Avx512Backend` - 512-bit SIMD (32× CRT lanes, 64× packed lanes)
- `NeonBackend` - ARM NEON SIMD (8× CRT lanes, 16× packed lanes)
- `ScalarBackend` - Portable fallback
- `detect_best_backend()` - Runtime CPU feature detection

**Performance Targets:**
- AVX-512: 2× faster than AVX2
- NEON: ~half AVX2 performance (narrower registers)

### Phase 7: hologram-backend-cuda

**GPU acceleration:**
- Warp size: 32 (CRT_LANES = 32)
- Async operations for overlapped transfers
- Pinned memory for zero-copy
- Target: 10-100× faster than CPU (depends on data size)

**Example:**
```rust
use hologram_backend_cuda::CudaBackend;

let backend = CudaBackend::new()?;
assert_eq!(backend.name(), "cuda");

// Async for maximum performance
backend.fma_scalar_crt_batch_async(&mut target, &a, k).await;
```

### Phase 7: hologram-backend-wasm

**WebAssembly SIMD128:**
- 128-bit SIMD (8× CRT lanes, 16× packed lanes)
- Browser-compatible
- Target: 4-8× faster than scalar in browser

**Example:**
```rust
#[cfg(target_arch = "wasm32")]
use hologram_backend_wasm::WasmSimd128Backend;

let backend = WasmSimd128Backend;
backend.fma_scalar_crt_batch(&mut target, &a, k);
```

---

## Migration Guide (v0.x → v1.0)

### Old API (Deprecated)

```rust
use atlas_runtime::fma_scalar_crt_batch;  // Deprecated

#[cfg(target_arch = "x86_64")]
unsafe {
    fma_scalar_crt_batch(&mut target, &a, k);
}
```

### New API (v1.0)

```rust
use atlas_runtime::{ComputeBackend, ScalarBackend, Executor};

// Option 1: Use Executor (recommended)
let executor = Executor::new();  // Uses ScalarBackend

// Option 2: Direct backend usage
let backend = ScalarBackend;
backend.fma_scalar_crt_batch(&mut target, &a, k);

// Option 3: Platform-specific (x86_64)
#[cfg(target_arch = "x86_64")]
{
    use atlas_runtime::InlineAvx2Backend;
    let backend = InlineAvx2Backend;
    backend.fma_scalar_crt_batch(&mut target, &a, k);
}
```

### Migration Checklist

- [ ] Replace direct SIMD function calls with backend trait
- [ ] Update `Executor::new()` usage (already uses ScalarBackend)
- [ ] Remove `unsafe` blocks (backend handles safety)
- [ ] Add backend parameter to matrix operations
- [ ] Update imports

---

## References

- **Implementation:** [crates/atlas-runtime/src/backend/](../crates/atlas-runtime/src/backend/)
- **Tests:** [crates/atlas-runtime/src/backend/scalar.rs](../crates/atlas-runtime/src/backend/scalar.rs#L102-L262) (9/9 passing)
- **Examples:** [examples/](../examples/)
- **Custom Backend Guide:** [CUSTOM_BACKEND.md](CUSTOM_BACKEND.md)
- **Known Issues:** [KNOWN_ISSUES.md](KNOWN_ISSUES.md)

---

**Last Updated:** Phase 5 completion
**Status:** Production-ready (atlas-runtime v1.0)
