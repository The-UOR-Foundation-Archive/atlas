# Phase 4: Extract Backend Crate - Implementation Plan

**Status**: Ready for implementation
**Last Updated**: December 11, 2025
**Prerequisites**: Phases 1-3 complete ✅

---

## Executive Summary

**Goal**: Extract ALL platform-specific code from `atlas-runtime` into a new `hologram-backend-cpu` crate, making `atlas-runtime` 100% platform-agnostic.

**Why**:
- Clean separation of mathematical primitives (atlas) from hardware optimizations (backends)
- Enable easy addition of new backends (NEON, AVX-512, CUDA, WASM)
- Improve maintainability and testability
- Align with the original architecture vision

**Scope**: Move ~3,300 lines of x86_64 AVX2 code out of atlas-runtime

**Risk Level**: Medium - Involves significant code movement but well-defined interfaces

---

## Current State Analysis

### Platform-Specific Code in atlas-runtime (TO BE EXTRACTED)

| File | Lines | Purpose | Destination |
|------|-------|---------|-------------|
| `backend/inline_avx2.rs` | 206 | AVX2 backend wrapper | `hologram-backend-cpu/src/avx2.rs` |
| `compute/crt_simd.rs` | 1,245 | AVX2 CRT operations | `hologram-backend-cpu/src/avx2_crt.rs` |
| `compute/packed_simd.rs` | 1,488 | AVX2 packed operations | `hologram-backend-cpu/src/avx2_packed.rs` |
| `compute/simd/avx2.rs` | 361 | AVX2 scalar operations | `hologram-backend-cpu/src/avx2_scalar.rs` |
| **TOTAL** | **3,300** | AVX2 platform code | **hologram-backend-cpu** |

### Platform-Agnostic Code (STAYS IN atlas-runtime)

| File | Lines | Purpose |
|------|-------|---------|
| `backend/compute_backend.rs` | ~150 | Trait definition |
| `backend/scalar.rs` | ~250 | Portable reference backend |
| `compute/crt/*` | ~637 | Pure CRT math (mod-32, mod-3) |
| All other modules | ~5,000+ | Core runtime logic |

### Dependencies

**Files that reference platform-specific code**:
1. `benches/crt_bench.rs` - Uses `InlineAvx2Backend`
2. `examples/benchmark_backends.rs` - Uses `InlineAvx2Backend`
3. `examples/matmul_1b.rs` - Uses `InlineAvx2Backend`
4. `crates/atlas-runtime/src/lib.rs` - Exports `InlineAvx2Backend`

---

## New Crate Structure

### hologram-backend-cpu Architecture

```
crates/hologram-backend-cpu/
├── Cargo.toml
├── src/
│   ├── lib.rs                 # Public API + auto-detection
│   ├── avx2.rs                # Avx2Backend struct (wraps modules)
│   ├── avx2_crt.rs            # AVX2 CRT operations (from crt_simd.rs)
│   ├── avx2_packed.rs         # AVX2 packed operations (from packed_simd.rs)
│   ├── avx2_scalar.rs         # AVX2 scalar operations (from simd/avx2.rs)
│   ├── scalar.rs              # ScalarBackend (moved from atlas-runtime)
│   ├── detect.rs              # Runtime CPU feature detection
│   └── backend_impls/         # Future backends (NEON, AVX-512)
│       └── README.md
├── benches/
│   └── backend_perf.rs        # Backend-specific benchmarks
├── tests/
│   └── backend_equivalence.rs # Test AVX2 matches Scalar
└── README.md
```

### atlas-runtime After Extraction

```
crates/atlas-runtime/
├── src/
│   ├── backend/
│   │   ├── compute_backend.rs  # Trait only (stays)
│   │   ├── mod.rs              # No more inline_avx2 export
│   │   └── scalar.rs           # REMOVED (moved to hologram-backend-cpu)
│   ├── compute/
│   │   ├── crt/                # STAYS (platform-agnostic math)
│   │   ├── crt_simd.rs         # REMOVED (moved)
│   │   ├── packed_simd.rs      # REMOVED (moved)
│   │   ├── simd/               # REMOVED (moved)
│   │   └── mod.rs              # Updated exports
│   └── ... (all other modules stay)
```

---

## Code Migration Map

### Step 1: File Relocations

| Source (atlas-runtime) | Destination (hologram-backend-cpu) | Changes Required |
|------------------------|-------------------------------------|------------------|
| `backend/inline_avx2.rs` | `src/avx2.rs` | Change module paths, remove wrapper |
| `compute/crt_simd.rs` | `src/avx2_crt.rs` | Make functions public, update imports |
| `compute/packed_simd.rs` | `src/avx2_packed.rs` | Make functions public, update imports |
| `compute/simd/avx2.rs` | `src/avx2_scalar.rs` | Make functions public, update imports |
| `backend/scalar.rs` | `src/scalar.rs` | Update imports to use atlas_runtime traits |

### Step 2: Import Path Changes

**Old imports** (atlas-runtime internal):
```rust
use crate::compute::crt_simd::fma_scalar_crt_batch;
use crate::compute::packed_simd::fma_scalar_packed;
use crate::atlas_core::crt::ResCRT;
```

**New imports** (hologram-backend-cpu):
```rust
use atlas_runtime::ResCRT;
use atlas_runtime::ResCRTPacked;
use atlas_runtime::backend::ComputeBackend;
```

### Step 3: Public API Changes

**Old API** (atlas-runtime exports platform code):
```rust
// crates/atlas-runtime/src/lib.rs
pub use backend::{ComputeBackend, ScalarBackend};

#[cfg(target_arch = "x86_64")]
pub use backend::InlineAvx2Backend;
```

**New API** (atlas-runtime exports trait only):
```rust
// crates/atlas-runtime/src/lib.rs
pub use backend::ComputeBackend;
// Note: ScalarBackend and InlineAvx2Backend moved to hologram-backend-cpu
```

**New hologram-backend-cpu API**:
```rust
// crates/hologram-backend-cpu/src/lib.rs
pub use atlas_runtime::backend::ComputeBackend;

pub struct Avx2Backend;
pub struct ScalarBackend;

pub fn detect_best_backend() -> Box<dyn ComputeBackend> {
    #[cfg(target_arch = "x86_64")]
    if is_x86_feature_detected!("avx2") {
        return Box::new(Avx2Backend);
    }
    Box::new(ScalarBackend)
}
```

---

## Implementation Steps

### Phase 4.1: Create hologram-backend-cpu Crate (Week 1)

**Tasks**:
1. Create crate structure:
   ```bash
   cargo new crates/hologram-backend-cpu --lib
   ```

2. Add to workspace root `Cargo.toml`:
   ```toml
   [workspace]
   members = [
       "crates/atlas-primitives",
       "crates/atlas-runtime",
       "crates/atlas-api",
       "crates/atlas-lean-ffi",
       "crates/hologram-backend-cpu",  # NEW
   ]
   ```

3. Configure `crates/hologram-backend-cpu/Cargo.toml`:
   ```toml
   [package]
   name = "hologram-backend-cpu"
   version = "0.1.0"
   edition = "2021"
   description = "CPU backends (AVX2, NEON, scalar) for Atlas runtime"

   [dependencies]
   atlas-runtime = { path = "../atlas-runtime" }

   [dev-dependencies]
   criterion = "0.5"
   proptest = "1.0"
   ```

4. Create directory structure:
   ```bash
   mkdir -p crates/hologram-backend-cpu/src/backend_impls
   mkdir -p crates/hologram-backend-cpu/benches
   mkdir -p crates/hologram-backend-cpu/tests
   ```

**Verification**:
```bash
cargo build -p hologram-backend-cpu  # Should compile empty crate
```

---

### Phase 4.2: Move ScalarBackend (Week 1)

**Why First**: ScalarBackend has no platform dependencies, easiest to move and test.

**Tasks**:

1. **Copy file**:
   ```bash
   cp crates/atlas-runtime/src/backend/scalar.rs \
      crates/hologram-backend-cpu/src/scalar.rs
   ```

2. **Update imports** in `hologram-backend-cpu/src/scalar.rs`:
   ```rust
   // OLD:
   use crate::atlas_core::crt::ResCRT;
   use super::ComputeBackend;

   // NEW:
   use atlas_runtime::ResCRT;
   use atlas_runtime::ResCRTPacked;
   use atlas_runtime::backend::ComputeBackend;
   ```

3. **Export from hologram-backend-cpu**:
   ```rust
   // crates/hologram-backend-cpu/src/lib.rs
   pub mod scalar;
   pub use scalar::ScalarBackend;
   pub use atlas_runtime::backend::ComputeBackend;
   ```

4. **Update atlas-runtime exports**:
   ```rust
   // crates/atlas-runtime/src/lib.rs
   pub use backend::ComputeBackend;
   // Remove: pub use backend::ScalarBackend;
   ```

5. **Update all references** to use `hologram_backend_cpu::ScalarBackend`:
   - `benches/crt_bench.rs`
   - `examples/benchmark_backends.rs`
   - `examples/custom_backend.rs`
   - All tests in atlas-runtime

6. **Delete old file**:
   ```bash
   rm crates/atlas-runtime/src/backend/scalar.rs
   ```

**Verification**:
```bash
cargo test --workspace  # All tests should pass
cargo build --examples  # All examples should compile
```

---

### Phase 4.3: Move AVX2 SIMD Code (Week 1-2)

**Tasks**:

#### 4.3.1: Move crt_simd.rs → avx2_crt.rs

1. **Copy file**:
   ```bash
   cp crates/atlas-runtime/src/compute/crt_simd.rs \
      crates/hologram-backend-cpu/src/avx2_crt.rs
   ```

2. **Update imports**:
   ```rust
   // OLD:
   use crate::atlas_core::crt::ResCRT;
   use crate::compute::crt::{mod32, mod3};

   // NEW:
   use atlas_runtime::ResCRT;
   use atlas_runtime::compute::crt::{mod32, mod3_table};
   ```

3. **Make functions public**:
   ```rust
   // Change all:
   pub(crate) unsafe fn fma_scalar_crt_batch(...)

   // To:
   pub unsafe fn fma_scalar_crt_batch(...)
   ```

4. **Remove internal re-exports** from `compute/mod.rs`:
   ```rust
   // DELETE these lines:
   #[cfg(target_arch = "x86_64")]
   pub use crt_simd::{add_crt_batch, fma_scalar_crt_batch};
   ```

#### 4.3.2: Move packed_simd.rs → avx2_packed.rs

1. **Copy file**:
   ```bash
   cp crates/atlas-runtime/src/compute/packed_simd.rs \
      crates/hologram-backend-cpu/src/avx2_packed.rs
   ```

2. **Update imports**:
   ```rust
   // OLD:
   use crate::atlas_core::crt_packed::ResCRTPacked;
   use crate::compute::crt::{mod32, mod3};

   // NEW:
   use atlas_runtime::ResCRTPacked;
   use atlas_runtime::compute::crt::{mod32, mod3_table};
   ```

3. **Make functions public** (same as 4.3.1.3)

#### 4.3.3: Move simd/avx2.rs → avx2_scalar.rs

1. **Copy file**:
   ```bash
   cp crates/atlas-runtime/src/compute/simd/avx2.rs \
      crates/hologram-backend-cpu/src/avx2_scalar.rs
   ```

2. **Update imports** (same pattern)

3. **Make functions public**

#### 4.3.4: Create Avx2Backend struct

Create `crates/hologram-backend-cpu/src/avx2.rs`:

```rust
//! AVX2 Backend Implementation
//!
//! High-performance SIMD backend using AVX2 instructions (x86_64 only).

use atlas_runtime::backend::ComputeBackend;
use atlas_runtime::{ResCRT, ResCRTPacked};

/// AVX2 SIMD backend (x86_64 only).
///
/// Provides 16-lane CRT operations and 32-lane packed operations using AVX2.
///
/// # Safety
///
/// This backend requires AVX2 CPU support. Use runtime detection:
///
/// ```ignore
/// if is_x86_feature_detected!("avx2") {
///     let backend = Avx2Backend;
/// } else {
///     let backend = ScalarBackend;
/// }
/// ```
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Avx2Backend;

impl ComputeBackend for Avx2Backend {
    const CRT_LANES: usize = 16;
    const PACKED_LANES: usize = 32;

    #[inline(always)]
    fn name(&self) -> &'static str {
        "avx2"
    }

    #[inline(always)]
    fn fma_scalar_crt_batch(&self, target: &mut [ResCRT], a: &[ResCRT], k: ResCRT) {
        unsafe {
            crate::avx2_crt::fma_scalar_crt_batch(target, a, k);
        }
    }

    #[inline(always)]
    fn add_crt_batch(&self, target: &mut [ResCRT], a: &[ResCRT]) {
        unsafe {
            crate::avx2_crt::add_crt_batch(target, a);
        }
    }

    #[inline(always)]
    fn total_budget_crt(&self, data: &[ResCRT]) -> i64 {
        unsafe {
            crate::avx2_crt::total_budget_crt(data)
        }
    }

    #[inline(always)]
    fn fma_scalar_crt_batch_tracked(&self, target: &mut [ResCRT], a: &[ResCRT], k: ResCRT) -> i64 {
        unsafe {
            crate::avx2_crt::fma_scalar_crt_batch_tracked(target, a, k)
        }
    }

    #[inline(always)]
    fn fma_scalar_packed(&self, target: &mut [ResCRTPacked], a: &[ResCRTPacked], k: ResCRTPacked) {
        unsafe {
            crate::avx2_packed::fma_scalar_packed(target, a, k);
        }
    }

    #[inline(always)]
    fn add_packed_batch(&self, target: &mut [ResCRTPacked], a: &[ResCRTPacked]) {
        unsafe {
            crate::avx2_packed::add_packed_batch(target, a);
        }
    }
}
```

#### 4.3.5: Update hologram-backend-cpu lib.rs

```rust
//! CPU Backends for Atlas Runtime
//!
//! Provides platform-specific compute backends:
//! - **ScalarBackend**: Portable reference implementation (works everywhere)
//! - **Avx2Backend**: High-performance AVX2 SIMD (x86_64 only)
//!
//! # Example
//!
//! ```ignore
//! use hologram_backend_cpu::{detect_best_backend, ScalarBackend};
//!
//! // Auto-detect best backend for this CPU
//! let backend = detect_best_backend();
//!
//! // Or use specific backend
//! let backend = ScalarBackend;
//! ```

// Re-export trait
pub use atlas_runtime::backend::ComputeBackend;

// Backends
pub mod scalar;
pub use scalar::ScalarBackend;

#[cfg(target_arch = "x86_64")]
pub mod avx2;
#[cfg(target_arch = "x86_64")]
pub mod avx2_crt;
#[cfg(target_arch = "x86_64")]
pub mod avx2_packed;
#[cfg(target_arch = "x86_64")]
pub mod avx2_scalar;

#[cfg(target_arch = "x86_64")]
pub use avx2::Avx2Backend;

// Runtime detection
pub mod detect;
pub use detect::detect_best_backend;
```

#### 4.3.6: Create detect.rs

```rust
//! Runtime CPU feature detection

use crate::ComputeBackend;

/// Detect and return the best available backend for this CPU.
///
/// # Example
///
/// ```ignore
/// let backend = detect_best_backend();
/// println!("Using backend: {}", backend.name());
/// ```
pub fn detect_best_backend() -> Box<dyn ComputeBackend> {
    #[cfg(target_arch = "x86_64")]
    {
        if is_x86_feature_detected!("avx512f") {
            // Future: return Box::new(crate::avx512::Avx512Backend);
        }
        if is_x86_feature_detected!("avx2") {
            return Box::new(crate::Avx2Backend);
        }
    }

    #[cfg(target_arch = "aarch64")]
    {
        // Future: NEON is always available on aarch64
        // return Box::new(crate::neon::NeonBackend);
    }

    // Fallback to portable scalar backend
    Box::new(crate::ScalarBackend)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_detect_backend() {
        let backend = detect_best_backend();
        println!("Detected backend: {}", backend.name());

        #[cfg(target_arch = "x86_64")]
        {
            if is_x86_feature_detected!("avx2") {
                assert_eq!(backend.name(), "avx2");
            } else {
                assert_eq!(backend.name(), "scalar-portable");
            }
        }

        #[cfg(not(target_arch = "x86_64"))]
        {
            assert_eq!(backend.name(), "scalar-portable");
        }
    }
}
```

**Verification**:
```bash
cargo build -p hologram-backend-cpu
cargo test -p hologram-backend-cpu
```

---

### Phase 4.4: Update atlas-runtime (Week 2)

**Tasks**:

1. **Remove platform-specific modules**:
   ```bash
   rm crates/atlas-runtime/src/backend/inline_avx2.rs
   rm crates/atlas-runtime/src/backend/scalar.rs
   rm crates/atlas-runtime/src/compute/crt_simd.rs
   rm crates/atlas-runtime/src/compute/packed_simd.rs
   rm -rf crates/atlas-runtime/src/compute/simd/
   ```

2. **Update backend/mod.rs**:
   ```rust
   //! Backend abstraction layer

   pub mod compute_backend;
   pub use compute_backend::ComputeBackend;

   // Note: Backend implementations moved to hologram-backend-cpu crate
   // Use: hologram_backend_cpu::{ScalarBackend, Avx2Backend}
   ```

3. **Update compute/mod.rs**:
   ```rust
   //! Compute Module: Implementation Layer

   pub mod crt;

   // Re-export commonly used functions (platform-agnostic only)
   pub use crt::{mod32, mod3_table, mult_via_crt, reconstruct};

   // Note: SIMD implementations moved to hologram-backend-cpu
   ```

4. **Update lib.rs**:
   ```rust
   // Remove:
   #[cfg(target_arch = "x86_64")]
   pub mod matmul_packed;

   // Remove:
   #[cfg(target_arch = "x86_64")]
   pub use backend::InlineAvx2Backend;

   // Keep:
   pub use backend::ComputeBackend;
   ```

5. **Update matmul_packed handling**:

   Since `matmul_packed` uses packed SIMD operations, we have two options:

   **Option A**: Keep `matmul_packed` in atlas-runtime but make it generic over backend
   **Option B**: Move `matmul_packed` to hologram-backend-cpu

   **Recommendation**: **Option A** - Keep the algorithm in atlas-runtime, let backend provide the operations.

   Update `crates/atlas-runtime/src/matmul_packed.rs`:
   ```rust
   // Change all calls to packed SIMD functions to use backend:
   // OLD:
   use crate::compute::packed_simd::fma_scalar_packed;

   // NEW:
   // Callers must pass a backend that supports packed operations
   ```

   The module stays but becomes generic. Users import from hologram-backend-cpu for the backend.

**Verification**:
```bash
cargo build -p atlas-runtime  # Should compile without x86_64 code
cargo test -p atlas-runtime   # Tests should pass
cargo clippy -p atlas-runtime # No cfg(target_arch) in src/ (except matmul_packed gate)
```

---

### Phase 4.5: Update Dependents (Week 2)

**Update benchmarks**:

Edit `benches/crt_bench.rs`:
```rust
// OLD:
use atlas_runtime::backend::{ComputeBackend, ScalarBackend};
#[cfg(target_arch = "x86_64")]
use atlas_runtime::InlineAvx2Backend;

// NEW:
use atlas_runtime::backend::ComputeBackend;
use hologram_backend_cpu::ScalarBackend;
#[cfg(target_arch = "x86_64")]
use hologram_backend_cpu::Avx2Backend;
```

**Update examples**:

1. `examples/benchmark_backends.rs`:
   ```rust
   use hologram_backend_cpu::{ScalarBackend, detect_best_backend};
   #[cfg(target_arch = "x86_64")]
   use hologram_backend_cpu::Avx2Backend;
   ```

2. `examples/custom_backend.rs` - Same pattern

3. `examples/matmul_1b.rs` - Same pattern

**Update root Cargo.toml**:
```toml
[dependencies]
atlas-runtime = { path = "crates/atlas-runtime" }
hologram-backend-cpu = { path = "crates/hologram-backend-cpu" }

[[example]]
name = "benchmark_backends"
required-features = []  # No longer needs x86_64

[[bench]]
name = "crt_bench"
harness = false
```

**Verification**:
```bash
cargo build --all-targets
cargo test --workspace
cargo bench --no-run  # Verify benchmarks compile
cargo run --example benchmark_backends
```

---

### Phase 4.6: Documentation (Week 2)

**Tasks**:

1. **Create README.md** for hologram-backend-cpu:
   ```markdown
   # hologram-backend-cpu

   CPU backends for Atlas runtime computation.

   ## Backends

   - **ScalarBackend**: Portable reference (all platforms)
   - **Avx2Backend**: AVX2 SIMD (x86_64 only)
   - Future: NEON, AVX-512

   ## Usage

   ```rust
   use atlas_runtime::Executor;
   use hologram_backend_cpu::detect_best_backend;

   let backend = detect_best_backend();
   let executor = Executor::with_backend(backend);
   ```
   ```

2. **Update atlas-runtime README.md**:
   - Remove mentions of InlineAvx2Backend
   - Add section on using hologram-backend-cpu
   - Update examples

3. **Create migration guide**: `docs/MIGRATION_PHASE4.md`

4. **Update KNOWN_ISSUES.md**:
   - Mark Phase 4 as complete
   - Remove x86_64 conditional compilation notes

**Verification**:
```bash
cargo doc --no-deps --open  # Check documentation builds
```

---

## Testing Strategy

### Unit Tests

**hologram-backend-cpu unit tests**:

1. **Backend equivalence tests** (`tests/backend_equivalence.rs`):
   ```rust
   #[test]
   fn test_avx2_matches_scalar_fma() {
       let mut target_scalar = vec![ResCRT::from_val(10); 1000];
       let mut target_avx2 = target_scalar.clone();
       let a = vec![ResCRT::from_val(5); 1000];
       let k = ResCRT::from_val(3);

       ScalarBackend.fma_scalar_crt_batch(&mut target_scalar, &a, k);
       Avx2Backend.fma_scalar_crt_batch(&mut target_avx2, &a, k);

       assert_eq!(target_scalar, target_avx2);
   }
   ```

2. **Property-based tests**:
   ```rust
   use proptest::prelude::*;

   proptest! {
       #[test]
       fn prop_avx2_matches_scalar(
           data in prop::collection::vec(0u32..96, 1..1000)
       ) {
           // Test that AVX2 produces same results as Scalar
       }
   }
   ```

### Integration Tests

**atlas-runtime integration tests**:

1. Verify all tests pass with both ScalarBackend and Avx2Backend
2. Test conservation laws with different backends
3. Test paging executor with different backends

### Benchmark Tests

**Performance validation**:

1. **Before/after comparison**:
   ```bash
   # Before Phase 4 (baseline)
   git checkout main
   cargo bench --bench crt_bench > before_phase4.txt

   # After Phase 4
   git checkout phase4
   cargo bench --bench crt_bench > after_phase4.txt

   # Compare (must be < 1% difference)
   critcmp before_phase4.txt after_phase4.txt
   ```

2. **Expected results**: < 1% performance difference (zero-cost abstraction maintained)

---

## Risk Mitigation

### Risk 1: Import Path Breakage

**Risk**: Massive import path changes could break external users

**Mitigation**:
1. This is already a major refactoring (v1.0 breaking change)
2. Provide clear migration guide
3. Use compiler errors to guide users (rather than runtime failures)
4. Keep ComputeBackend trait in atlas-runtime (stable API)

### Risk 2: Performance Regression

**Risk**: Indirection through hologram-backend-cpu might add overhead

**Mitigation**:
1. All trait methods are `#[inline(always)]`
2. Monomorphization ensures zero-cost
3. Benchmark before/after (acceptance: < 1% difference)
4. Use `cargo asm` to verify identical assembly

### Risk 3: Test Coverage Gaps

**Risk**: Missing test coverage during migration

**Mitigation**:
1. Run full test suite after each step
2. Add backend equivalence tests
3. Property-based testing for correctness
4. No test should be removed without justification

### Risk 4: Circular Dependencies

**Risk**: hologram-backend-cpu depends on atlas-runtime, which might create issues

**Mitigation**:
1. atlas-runtime only exports trait (no implementations)
2. hologram-backend-cpu implements trait (no circular import)
3. This is the standard trait/impl separation pattern in Rust

---

## Success Criteria

### Must Have (Blocking)

- ✅ hologram-backend-cpu compiles on all platforms
- ✅ atlas-runtime has ZERO `#[cfg(target_arch = "x86_64")]` in backend/ and compute/
- ✅ All tests pass: `cargo test --workspace`
- ✅ All benchmarks compile: `cargo bench --no-run`
- ✅ Examples compile and run: `cargo run --example benchmark_backends`
- ✅ Performance within 1% of baseline
- ✅ Documentation updated

### Should Have (Important)

- ✅ Backend equivalence tests (AVX2 matches Scalar)
- ✅ Runtime detection works (`detect_best_backend()`)
- ✅ Migration guide for users
- ✅ Clippy warnings = 0

### Nice to Have (Future)

- ARM NEON backend stub
- AVX-512 backend stub
- Property-based testing suite
- Continuous benchmarking in CI

---

## Rollback Plan

If Phase 4 encounters critical issues:

1. **Revert to Phase 3 state**:
   ```bash
   git revert <phase4-commits>
   ```

2. **Keep InlineAvx2Backend temporarily**:
   - Don't remove it until hologram-backend-cpu is proven stable
   - Mark as deprecated but functional

3. **Gradual migration**:
   - Support both paths temporarily:
     ```toml
     [features]
     default = ["inline-backend"]
     inline-backend = []  # Keep old InlineAvx2Backend
     external-backend = ["hologram-backend-cpu"]
     ```

---

## Timeline Estimate

**Total**: 2 weeks (assuming full-time focused work)

| Phase | Duration | Key Deliverable |
|-------|----------|-----------------|
| 4.1 | 1 day | Empty hologram-backend-cpu crate |
| 4.2 | 1 day | ScalarBackend moved and tested |
| 4.3 | 3 days | AVX2 code moved, Avx2Backend working |
| 4.4 | 2 days | atlas-runtime cleanup |
| 4.5 | 2 days | Update all dependents |
| 4.6 | 1 day | Documentation |

**Checkpoint after each phase**: Run full test suite before proceeding.

---

## Open Questions

### Q1: Should matmul_packed stay in atlas-runtime?

**Options**:
- A) Keep algorithm in atlas-runtime, use backend for operations ✅ **RECOMMENDED**
- B) Move entire module to hologram-backend-cpu

**Recommendation**: Option A. The algorithm is platform-agnostic; only the operations are platform-specific.

### Q2: What about matmul_crt?

**Answer**: Stays in atlas-runtime. It's already generic over backend (Phase 3 completed).

### Q3: Should we keep InlineAvx2Backend temporarily?

**Answer**: No. Clean break is better than maintaining two paths. Migration is straightforward.

### Q4: Version bump for atlas-runtime?

**Answer**: Yes, this is a breaking change. Bump to **v1.0.0** to signal API stability.

---

## Next Steps After Phase 4

1. **Version 1.0 release** of atlas-runtime and hologram-backend-cpu
2. **Implement NEON backend** for ARM64 (hologram-backend-cpu v0.2)
3. **Implement AVX-512 backend** for modern Intel/AMD (hologram-backend-cpu v0.3)
4. **Begin hologram-backend-cuda** crate (GPU acceleration)
5. **Begin hologram-backend-wasm** crate (WebAssembly SIMD128)

---

## Appendix A: File Sizes

```
Platform-Specific Code (TO MOVE):
  backend/inline_avx2.rs:        206 lines
  compute/crt_simd.rs:         1,245 lines
  compute/packed_simd.rs:      1,488 lines
  compute/simd/avx2.rs:          361 lines
  backend/scalar.rs:             250 lines (estimate)
  ─────────────────────────────────────
  TOTAL:                       3,550 lines

Platform-Agnostic Code (STAYS):
  compute/crt/:                  637 lines
  backend/compute_backend.rs:    150 lines
  All other modules:          ~5,000 lines
  ─────────────────────────────────────
  TOTAL:                      ~5,787 lines
```

**Result**: After Phase 4, atlas-runtime shrinks from ~9,337 lines to ~5,787 lines (-38%), with 100% platform-agnostic code.

---

## Appendix B: Dependency Graph After Phase 4

```
hologram-backend-cpu
    ├── atlas-runtime (trait only)
    │   ├── atlas-primitives (Lean4 FFI)
    │   └── atlas-lean-ffi (Lean4 runtime)
    └── [no other dependencies]

atlas-runtime
    ├── atlas-primitives
    └── atlas-lean-ffi

atlas-api
    ├── atlas-runtime
    └── hologram-backend-cpu (for default backends)

user applications
    ├── atlas-api (high-level API)
    ├── atlas-runtime (if using custom backends)
    └── hologram-backend-cpu (for standard backends)
```

**Key Property**: No circular dependencies. Clean separation of concerns.

---

**End of Phase 4 Plan**

**Status**: Ready for implementation
**Next Action**: Begin Phase 4.1 (Create hologram-backend-cpu crate)
