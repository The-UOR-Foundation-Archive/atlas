## Prompt for hologram-backend Implementation

You are tasked with creating the `hologram-backend` crate ecosystem that provides platform-specific compute backends for the `atlas` runtime library.

### Context

The `atlas` library (Lean4-verified mathematical primitives) is being refactored to be 100% platform-agnostic. It now exposes a `ComputeBackend` trait that defines the interface for all compute operations. Your job is to implement this trait for multiple platforms.

### Architecture

```
hologram-backend (root crate)
├── Cargo.toml (workspace root)
├── src/lib.rs (re-exports, backend selection)
├── crates/
│   ├── hologram-backend-cpu/
│   │   ├── src/
│   │   │   ├── lib.rs
│   │   │   ├── avx2_crt.rs      # x86_64 AVX2 CRT operations
│   │   │   ├── avx2_packed.rs   # x86_64 AVX2 packed operations
│   │   │   ├── neon.rs          # ARM64 NEON operations (future)
│   │   │   ├── scalar.rs        # Portable fallback
│   │   │   └── detect.rs        # Runtime CPU feature detection
│   │   └── benches/
│   ├── hologram-backend-cuda/
│   │   ├── src/
│   │   │   ├── lib.rs
│   │   │   └── kernels.cu       # CUDA kernels
│   └── hologram-backend-wasm/
│       └── src/
│           ├── lib.rs
│           └── simd128.rs       # WebAssembly SIMD128
```

### The ComputeBackend Trait (from atlas-runtime)

Atlas provides this trait that you must implement:

```rust
// From atlas_runtime::backend::ComputeBackend
pub trait ComputeBackend: Send + Sync + Clone {
    /// Number of CRT elements processed per SIMD operation
    /// AVX2: 16, AVX-512: 32, NEON: 8, Scalar: 1, CUDA: 32 (warp size)
    const CRT_LANES: usize;

    /// Number of packed CRT elements per SIMD operation
    /// AVX2: 32, AVX-512: 64, NEON: 16, Scalar: 1, CUDA: 64
    const PACKED_LANES: usize;

    /// Backend name for diagnostics (e.g., "avx2", "cuda", "neon")
    fn name(&self) -> &'static str;

    // === Synchronous CPU operations ===

    /// Fused multiply-add: target[i] += a[i] * k (scalar broadcast)
    /// CRITICAL: Must be #[inline(always)] for zero-cost abstraction
    #[inline(always)]
    fn fma_scalar_crt_batch(&self, target: &mut [ResCRT], a: &[ResCRT], k: ResCRT);

    /// Addition: target[i] += a[i]
    #[inline(always)]
    fn add_crt_batch(&self, target: &mut [ResCRT], a: &[ResCRT]);

    /// Budget computation for conservation tracking (sum of all CRT values)
    #[inline(always)]
    fn total_budget_crt(&self, data: &[ResCRT]) -> i64;

    /// Tracked FMA returning budget delta (difference before/after)
    #[inline(always)]
    fn fma_scalar_crt_batch_tracked(
        &self,
        target: &mut [ResCRT],
        a: &[ResCRT],
        k: ResCRT
    ) -> i64;

    /// Packed FMA: target[i] += a[i] * k (2× throughput via 1-byte encoding)
    #[inline(always)]
    fn fma_scalar_packed(
        &self,
        target: &mut [ResCRTPacked],
        a: &[ResCRTPacked],
        k: ResCRTPacked
    );

    /// Packed batch addition: target[i] += a[i]
    #[inline(always)]
    fn add_packed_batch(
        &self,
        target: &mut [ResCRTPacked],
        a: &[ResCRTPacked]
    );

    // === Async GPU operations (optional, for CUDA/Vulkan backends) ===

    /// Async FMA for GPU backends (default: call sync version)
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

**Note**: Atlas defines the trait with default async methods that call sync versions. GPU backends override the async methods for maximum performance.

### Phase 1: hologram-backend-cpu (Priority 1)

#### Task 1.1: Implement AVX2 Backend from Scratch

**IMPORTANT**: You must **reimplement from scratch**, not copy code from atlas. Use the atlas source as a **reference only** to understand the algorithms.

**Reference files in atlas-runtime** (for algorithm understanding):
1. `atlas-runtime/src/compute/crt_simd.rs` (1246 lines)
   - `fma_scalar_crt_batch()` at lines 376-542 - Shows AVX2 CRT FMA algorithm
   - `add_crt_batch()` at lines 557-582 - Shows CRT addition
   - `total_budget_crt()` at lines 835-869 - Shows budget computation

2. `atlas-runtime/src/compute/packed_simd.rs` (1489 lines)
   - `fma_scalar_packed()` at lines 412-611 - Shows packed FMA algorithm
   - `add_packed_32()` at lines 168-187 - Shows packed addition

**Your implementation** (hologram-backend-cpu - NEW CODE):

```rust
// crates/hologram-backend-cpu/src/avx2.rs

use atlas_runtime::{ResCRT, ResCRTPacked};
use atlas_runtime::backend::ComputeBackend;

#[derive(Clone, Copy, Debug)]
pub struct Avx2Backend;

impl ComputeBackend for Avx2Backend {
    const CRT_LANES: usize = 16;    // 256 bits / 16 bits per ResCRT
    const PACKED_LANES: usize = 32;  // 256 bits / 8 bits per ResCRTPacked

    fn name(&self) -> &'static str {
        "avx2"
    }

    #[inline(always)]
    fn fma_scalar_crt_batch(&self, target: &mut [ResCRT], a: &[ResCRT], k: ResCRT) {
        unsafe { avx2_fma_crt_impl(target, a, k) }
    }

    #[inline(always)]
    fn add_crt_batch(&self, target: &mut [ResCRT], a: &[ResCRT]) {
        unsafe { avx2_add_crt_impl(target, a) }
    }

    #[inline(always)]
    fn total_budget_crt(&self, data: &[ResCRT]) -> i64 {
        unsafe { avx2_budget_crt_impl(data) }
    }

    #[inline(always)]
    fn fma_scalar_crt_batch_tracked(
        &self,
        target: &mut [ResCRT],
        a: &[ResCRT],
        k: ResCRT
    ) -> i64 {
        let budget_before = self.total_budget_crt(target);
        self.fma_scalar_crt_batch(target, a, k);
        let budget_after = self.total_budget_crt(target);
        budget_after - budget_before
    }

    #[inline(always)]
    fn fma_scalar_packed(
        &self,
        target: &mut [ResCRTPacked],
        a: &[ResCRTPacked],
        k: ResCRTPacked
    ) {
        unsafe { avx2_fma_packed_impl(target, a, k) }
    }

    #[inline(always)]
    fn add_packed_batch(
        &self,
        target: &mut [ResCRTPacked],
        a: &[ResCRTPacked]
    ) {
        unsafe { avx2_add_packed_impl(target, a) }
    }
}

// Private implementations with target_feature

#[target_feature(enable = "avx2")]
unsafe fn avx2_fma_crt_impl(target: &mut [ResCRT], a: &[ResCRT], k: ResCRT) {
    // REIMPLEMENT from scratch using AVX2 intrinsics
    // Reference: atlas-runtime/src/compute/crt_simd.rs lines 376-542
    //
    // Algorithm:
    // 1. Process 16 ResCRT values per iteration (CRT_LANES)
    // 2. Load r32 and r3 components separately
    // 3. Perform mod-32 and mod-3 arithmetic
    // 4. Handle remainders with masked operations

    use std::arch::x86_64::*;

    // TODO: Implement AVX2 FMA for CRT representation
    // - Use _mm256_mullo_epi16 for r32 multiplication
    // - Use pshufb LUT for mod-3 operations
    // - Chunk processing + remainder handling
}

#[target_feature(enable = "avx2")]
unsafe fn avx2_add_crt_impl(target: &mut [ResCRT], a: &[ResCRT]) {
    // TODO: Implement AVX2 addition for CRT
}

#[target_feature(enable = "avx2")]
unsafe fn avx2_budget_crt_impl(data: &[ResCRT]) -> i64 {
    // TODO: Implement AVX2 horizontal sum
}

#[target_feature(enable = "avx2")]
unsafe fn avx2_fma_packed_impl(
    target: &mut [ResCRTPacked],
    a: &[ResCRTPacked],
    k: ResCRTPacked
) {
    // TODO: Implement AVX2 FMA for packed format (32 lanes)
}

#[target_feature(enable = "avx2")]
unsafe fn avx2_add_packed_impl(target: &mut [ResCRTPacked], a: &[ResCRTPacked]) {
    // TODO: Implement AVX2 addition for packed format
}
```

**Key Implementation Notes**:
1. **Study the reference**: Read atlas CRT algorithms to understand mod-32/mod-3 arithmetic
2. **Reimplement independently**: Write fresh AVX2 code, don't copy/paste
3. **Test against Scalar**: Your AVX2 must produce identical results to ScalarBackend
4. **Optimize later**: Get correctness first, then optimize

#### Task 1.2: Implement Scalar Fallback

Create a portable reference implementation:

```rust
// crates/hologram-backend-cpu/src/scalar.rs

#[derive(Clone, Copy, Debug)]
pub struct ScalarBackend;

impl ComputeBackend for ScalarBackend {
    const CRT_LANES: usize = 1;
    const PACKED_LANES: usize = 1;

    fn name(&self) -> &'static str {
        "scalar-portable"
    }

    #[inline]
    fn fma_scalar_crt_batch(&self, target: &mut [ResCRT], a: &[ResCRT], k: ResCRT) {
        for (t, &a_val) in target.iter_mut().zip(a.iter()) {
            *t = t.add(a_val.mul(k));  // Use ResCRT arithmetic
        }
    }

    // ... implement all 6 methods as scalar loops
}
```

#### Task 1.3: Runtime Detection

```rust
// crates/hologram-backend-cpu/src/detect.rs

pub fn detect_best_backend() -> Box<dyn ComputeBackend> {
    #[cfg(target_arch = "x86_64")]
    {
        if is_x86_feature_detected!("avx512f") {
            return Box::new(crate::avx512::Avx512Backend);  // Future
        }
        if is_x86_feature_detected!("avx2") {
            return Box::new(crate::avx2::Avx2Backend);
        }
    }

    #[cfg(target_arch = "aarch64")]
    {
        // NEON is always available on aarch64
        return Box::new(crate::neon::NeonBackend);  // Future
    }

    Box::new(crate::scalar::ScalarBackend)
}
```

#### Task 1.4: Public API

```rust
// crates/hologram-backend-cpu/src/lib.rs

mod avx2;
mod scalar;
mod detect;

pub use avx2::Avx2Backend;
pub use scalar::ScalarBackend;
pub use detect::detect_best_backend;

// Re-export trait for convenience
pub use atlas_runtime::backend::ComputeBackend;
```

### Phase 2: hologram-backend-cuda (Priority 2 - Future)

Implement GPU acceleration with **async methods**:

```rust
// crates/hologram-backend-cuda/src/lib.rs

use atlas_runtime::backend::ComputeBackend;
use thiserror::Error;

/// Error type for backend operations
#[derive(Error, Debug)]
pub enum BackendError {
    #[error("CUDA device error: {0}")]
    CudaDevice(String),

    #[error("Memory allocation failed: {0}")]
    AllocationFailed(String),

    #[error("Kernel launch failed: {0}")]
    KernelLaunch(String),

    #[error("Invalid data: {0}")]
    InvalidData(String),
}

pub type BackendResult<T> = Result<T, BackendError>;

pub struct CudaBackend {
    device: CudaDevice,
    stream: CudaStream,
    // Pinned memory pools for zero-copy transfers
    host_pool: HostMemoryPool,
}

impl CudaBackend {
    pub fn new() -> BackendResult<Self> {
        let device = CudaDevice::new(0)
            .map_err(|e| BackendError::CudaDevice(e.to_string()))?;
        let stream = device.create_stream()
            .map_err(|e| BackendError::CudaDevice(e.to_string()))?;
        let host_pool = HostMemoryPool::new(1 << 30)?; // 1 GB pool

        Ok(Self { device, stream, host_pool })
    }
}

impl ComputeBackend for CudaBackend {
    const CRT_LANES: usize = 32;  // Warp size
    const PACKED_LANES: usize = 64;

    fn name(&self) -> &'static str {
        "cuda"
    }

    // Sync version for compatibility (blocks on GPU)
    #[inline(always)]
    fn fma_scalar_crt_batch(&self, target: &mut [ResCRT], a: &[ResCRT], k: ResCRT) {
        // Blocking version - use async for better performance
        futures::executor::block_on(self.fma_scalar_crt_batch_async(target, a, k))
    }

    // ASYNC version for maximum GPU performance
    #[inline(always)]
    async fn fma_scalar_crt_batch_async(
        &self,
        target: &mut [ResCRT],
        a: &[ResCRT],
        k: ResCRT
    ) {
        // 1. Copy data to GPU asynchronously (use pinned memory)
        let d_target = self.device.alloc_and_copy_async(target, &self.stream).await;
        let d_a = self.device.alloc_and_copy_async(a, &self.stream).await;

        // 2. Launch CUDA kernel (non-blocking)
        let blocks = (target.len() + 255) / 256;
        unsafe {
            cuda_fma_crt_kernel<<<blocks, 256, 0, self.stream>>>(
                d_target.as_ptr(),
                d_a.as_ptr(),
                k,
                target.len() as u32
            );
        }

        // 3. Copy result back asynchronously
        d_target.copy_to_host_async(target, &self.stream).await;

        // 4. Synchronize stream
        self.stream.synchronize().await;
    }

    // ... other sync methods (call async versions)

    #[inline(always)]
    fn add_crt_batch(&self, target: &mut [ResCRT], a: &[ResCRT]) {
        futures::executor::block_on(self.add_crt_batch_async(target, a))
    }

    #[inline(always)]
    async fn add_crt_batch_async(&self, target: &mut [ResCRT], a: &[ResCRT]) {
        // TODO: Implement async GPU addition
    }

    // ... implement all 6 sync methods + async versions
}
```

**CUDA Kernel** (kernels.cu):
```cuda
__global__ void cuda_fma_crt_kernel(
    ResCRT* target,
    const ResCRT* a,
    ResCRT k,
    uint32_t n
) {
    uint32_t idx = blockIdx.x * blockDim.x + threadIdx.x;
    if (idx < n) {
        // CRT arithmetic: mod 32 and mod 3
        // target[idx] += a[idx] * k
        target[idx] = crt_add(target[idx], crt_mul(a[idx], k));
    }
}
```

### Phase 3: hologram-backend-wasm (Priority 3 - Future)

Implement WebAssembly SIMD128:

```rust
// crates/hologram-backend-wasm/src/lib.rs

#[cfg(target_arch = "wasm32")]
pub struct WasmSimd128Backend;

#[cfg(target_arch = "wasm32")]
impl ComputeBackend for WasmSimd128Backend {
    const CRT_LANES: usize = 8;   // 128 bits / 16 bits per ResCRT
    const PACKED_LANES: usize = 16; // 128 bits / 8 bits per ResCRTPacked

    fn name(&self) -> &'static str {
        "wasm32-simd128"
    }

    #[inline(always)]
    fn fma_scalar_crt_batch(&self, target: &mut [ResCRT], a: &[ResCRT], k: ResCRT) {
        use std::arch::wasm32::*;

        unsafe {
            let n = target.len();
            let chunks = n / 8;

            for i in 0..chunks {
                let offset = i * 8;

                // Load 8 × ResCRT (16-bit values)
                let t = v128_load(target.as_ptr().add(offset) as *const v128);
                let a_vec = v128_load(a.as_ptr().add(offset) as *const v128);

                // SIMD operations (i16x8)
                // ... implement using WASM SIMD intrinsics
            }
        }
    }

    // ... other methods
}
```

### Root Crate: hologram-backend

```rust
// src/lib.rs

pub use hologram_backend_cpu as cpu;

#[cfg(feature = "cuda")]
pub use hologram_backend_cuda as cuda;

#[cfg(target_arch = "wasm32")]
pub use hologram_backend_wasm as wasm;

/// Auto-detect and return the best available backend
pub fn detect_best_backend() -> Box<dyn cpu::ComputeBackend> {
    #[cfg(feature = "cuda")]
    if cuda::is_available() {
        return Box::new(cuda::CudaBackend::new());
    }

    cpu::detect_best_backend()
}
```

### Cargo.toml Structure

```toml
# Root workspace: crates/hologram-backend/Cargo.toml
[workspace]
members = [
    "crates/hologram-backend-cpu",
    "crates/hologram-backend-cuda",
    "crates/hologram-backend-wasm",
]

[package]
name = "hologram-backend"
version = "0.1.0"
edition = "2021"

[dependencies]
atlas-runtime = { version = "1.0" }  # Depends on refactored atlas (provides traits)
hologram-backend-cpu = { path = "crates/hologram-backend-cpu" }
hologram-backend-cuda = { path = "crates/hologram-backend-cuda", optional = true }
hologram-backend-wasm = { path = "crates/hologram-backend-wasm", optional = true }

[features]
default = ["cpu", "auto-detect"]
cpu = []                             # Always include CPU backends
cuda = ["hologram-backend-cuda"]     # Enable CUDA GPU backend
wasm = ["hologram-backend-wasm"]     # Enable WebAssembly SIMD backend
auto-detect = []                     # Enable runtime CPU feature detection

# Child crate: crates/hologram-backend-cpu/Cargo.toml
[package]
name = "hologram-backend-cpu"
version = "0.1.0"
edition = "2021"

[dependencies]
atlas-runtime = { version = "1.0" }  # For ComputeBackend trait

[dev-dependencies]
criterion = "0.5"                    # For benchmarks
proptest = "1.0"                     # For property-based testing

# Child crate: crates/hologram-backend-cuda/Cargo.toml
[package]
name = "hologram-backend-cuda"
version = "0.1.0"
edition = "2021"

[dependencies]
atlas-runtime = { version = "1.0" }
cudarc = "0.9"                       # CUDA bindings
thiserror = "2.0"                    # Error handling
futures = "0.3"                      # Async runtime

# Child crate: crates/hologram-backend-wasm/Cargo.toml
[package]
name = "hologram-backend-wasm"
version = "0.1.0"
edition = "2021"

[dependencies]
atlas-runtime = { version = "1.0" }

[target.'cfg(target_arch = "wasm32")'.dependencies]
wasm-bindgen = "0.2"
```

**Important**: All feature flags are managed in `hologram-backend`, NOT in `atlas-runtime`. Atlas remains feature-free and only exports traits.

### Success Criteria

1. **hologram-backend-cpu**:
   - ✅ Avx2Backend passes all atlas-runtime tests
   - ✅ ScalarBackend matches AVX2 results exactly
   - ✅ Benchmarks show < 1% overhead vs old hardcoded AVX2
   - ✅ Runtime detection works on different CPUs

2. **hologram-backend-cuda** (future):
   - ✅ CUDA backend works on NVIDIA GPUs
   - ✅ Memory transfer overhead minimized
   - ✅ Performance > 10× CPU for large matrices

3. **hologram-backend-wasm** (future):
   - ✅ Compiles to WebAssembly
   - ✅ SIMD128 operations working
   - ✅ Portable across browsers

### Reference Files in atlas-runtime (DO NOT COPY)

Use these as **reference only** to understand algorithms - **reimplement from scratch**:

1. **AVX2 CRT Operations** (reference):
   - File: `atlas-runtime/src/compute/crt_simd.rs`
   - Study: `fma_scalar_crt_batch` (lines 376-542), `add_crt_batch` (557-582)
   - Learn: How CRT mod-32/mod-3 arithmetic works with AVX2

2. **AVX2 Packed Operations** (reference):
   - File: `atlas-runtime/src/compute/packed_simd.rs`
   - Study: `fma_scalar_packed` (lines 412-611)
   - Learn: Packed 1-byte encoding strategy

3. **Low-level SIMD Helpers** (reference):
   - File: `atlas-runtime/src/compute/simd/avx2.rs`
   - Study: Helper functions and patterns
   - Learn: AVX2 intrinsics usage patterns

### Testing Strategy

Create comprehensive tests to ensure backend equivalence:

```rust
// crates/hologram-backend-cpu/tests/backend_equivalence.rs

#[test]
fn test_avx2_matches_scalar() {
    let input = create_test_crt_data(1000);
    let a = create_test_crt_data(1000);
    let k = ResCRT::from_u32(42);

    // Reference: Scalar
    let mut result_scalar = input.clone();
    ScalarBackend.fma_scalar_crt_batch(&mut result_scalar, &a, k);

    // Test: AVX2
    let mut result_avx2 = input.clone();
    Avx2Backend.fma_scalar_crt_batch(&mut result_avx2, &a, k);

    assert_eq!(result_scalar, result_avx2);
}
```

### Benchmarking

```rust
// crates/hologram-backend-cpu/benches/backend_perf.rs

use criterion::{black_box, criterion_group, criterion_main, Criterion};

fn benchmark_backends(c: &mut Criterion) {
    let mut group = c.benchmark_group("fma_backends");

    group.bench_function("scalar", |b| {
        b.iter(|| {
            ScalarBackend.fma_scalar_crt_batch(
                black_box(&mut target),
                &a,
                k
            )
        })
    });

    group.bench_function("avx2", |b| {
        b.iter(|| {
            Avx2Backend.fma_scalar_crt_batch(
                black_box(&mut target),
                &a,
                k
            )
        })
    });

    group.finish();
}

criterion_group!(benches, benchmark_backends);
criterion_main!(benches);
```

### Implementation Requirements (MUST FOLLOW)

1. **Reimplement from scratch**: Do NOT copy code from atlas-runtime
   - Use atlas source as **reference only**
   - Write fresh implementations
   - Ensures clean licensing and understanding

2. **Error handling**: Use `BackendError` type
   - Define in your crate, not in atlas
   - Use `thiserror` for error types
   - Return `Result<T, BackendError>` for fallible operations

3. **Async support**: Use `async fn` for GPU backends
   - Sync methods call async versions with `block_on`
   - GPU methods use async for overlapping transfers
   - CPU backends use sync only

4. **Feature flags**: Managed in hologram-backend
   - `cuda` - Enable CUDA backend
   - `wasm` - Enable WebAssembly SIMD backend
   - `auto-detect` - Runtime CPU feature detection
   - Atlas has NO feature flags

### Priority Order

1. **Week 1-2**: hologram-backend-cpu
   - Avx2Backend (reimplement from scratch)
   - ScalarBackend (reference implementation)
   - Runtime detection + benchmarking

2. **Week 3-4**: Testing and optimization
   - Backend equivalence tests
   - Performance benchmarks (< 1% overhead target)
   - NEON backend for ARM (optional)

3. **Future**: GPU and WASM backends
   - CUDA backend (async, pinned memory)
   - WASM SIMD128 backend

### Key Performance Tips

1. **Inline everything**: Use `#[inline(always)]` on trait methods
2. **Zero-copy where possible**: Use slice references, not Vec
3. **Batch operations**: Minimize function call overhead
4. **CPU caching**: Keep hot data in L1/L2 cache
5. **GPU transfers**: Use pinned memory, async copies, batching

---

End of prompt for hologram-backend developer.

