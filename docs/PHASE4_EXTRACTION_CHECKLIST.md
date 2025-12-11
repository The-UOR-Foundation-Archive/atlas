# Phase 4 Extraction Checklist

**Quick Reference**: Actionable steps for extracting code from `atlas-runtime` to `hologram-backend-cpu`

---

## Key Decision: Move vs Reimplement

The original plan suggested **reimplementing from scratch** (clean room).
The Phase 4 plan suggests **moving existing code** (extraction).

**Recommendation**: **MOVE the code** because:
- ✅ Same project, same authors, same license (no legal issues)
- ✅ Code already tested and benchmarked
- ✅ Significantly faster (days vs weeks)
- ✅ Lower risk of introducing bugs
- ✅ Goal is architectural separation, not legal separation

---

## Files to Extract from atlas-runtime

### Source → Destination Mapping

```bash
# Platform-specific code (MOVE to hologram-backend-cpu)
atlas-runtime/src/backend/inline_avx2.rs (206 lines)
  → hologram-backend-cpu/src/avx2.rs

atlas-runtime/src/compute/crt_simd.rs (1,245 lines)
  → hologram-backend-cpu/src/avx2_crt.rs

atlas-runtime/src/compute/packed_simd.rs (1,488 lines)
  → hologram-backend-cpu/src/avx2_packed.rs

atlas-runtime/src/compute/simd/avx2.rs (361 lines)
  → hologram-backend-cpu/src/avx2_scalar.rs

atlas-runtime/src/backend/scalar.rs (~250 lines)
  → hologram-backend-cpu/src/scalar.rs
```

**Total code to move**: ~3,550 lines

---

## Critical Changes After Moving Files

### 1. Import Path Updates

**In all moved files**, change internal atlas-runtime imports:

```rust
// OLD (internal to atlas-runtime):
use crate::atlas_core::crt::ResCRT;
use crate::atlas_core::crt_packed::ResCRTPacked;
use crate::compute::crt::{mod32, mod3_table};
use super::ComputeBackend;

// NEW (external dependency on atlas-runtime):
use atlas_runtime::ResCRT;
use atlas_runtime::ResCRTPacked;
use atlas_runtime::compute::crt::{mod32, mod3_table};
use atlas_runtime::backend::ComputeBackend;
```

### 2. Visibility Changes

**Make all functions public** in moved files:

```rust
// OLD (internal):
pub(crate) unsafe fn fma_scalar_crt_batch(...)

// NEW (public API):
pub unsafe fn fma_scalar_crt_batch(...)
```

### 3. Re-export Structure

The original prompt shows building from scratch, but since we're **moving** code, the structure is:

**hologram-backend-cpu/src/lib.rs**:
```rust
//! CPU Backends for Atlas Runtime

// Re-export trait from atlas-runtime
pub use atlas_runtime::backend::ComputeBackend;

// Internal modules (moved from atlas-runtime)
#[cfg(target_arch = "x86_64")]
pub mod avx2_crt;        // Moved code
#[cfg(target_arch = "x86_64")]
pub mod avx2_packed;     // Moved code
#[cfg(target_arch = "x86_64")]
pub mod avx2_scalar;     // Moved code

pub mod scalar;          // Moved code

// Backend struct wrappers
#[cfg(target_arch = "x86_64")]
pub mod avx2;            // Modified from inline_avx2.rs
pub use scalar::ScalarBackend;
#[cfg(target_arch = "x86_64")]
pub use avx2::Avx2Backend;

// Runtime detection
pub mod detect;
pub use detect::detect_best_backend;
```

---

## Step-by-Step Extraction Process

### Step 1: Create Crate Structure (15 minutes)

```bash
cd /workspace/crates

# Create new crate
cargo new hologram-backend-cpu --lib

# Create directory structure
cd hologram-backend-cpu
mkdir -p src/backend_impls
mkdir -p benches
mkdir -p tests
```

### Step 2: Configure Cargo.toml (10 minutes)

**crates/hologram-backend-cpu/Cargo.toml**:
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

**Root Cargo.toml** - add to workspace:
```toml
[workspace]
members = [
    # ... existing members ...
    "crates/hologram-backend-cpu",  # ADD THIS
]
```

### Step 3: Move ScalarBackend First (1 hour)

**Why first**: No platform dependencies, easiest to test.

```bash
# Copy file
cp crates/atlas-runtime/src/backend/scalar.rs \
   crates/hologram-backend-cpu/src/scalar.rs

# Then edit hologram-backend-cpu/src/scalar.rs:
# - Change: use crate::atlas_core::crt::ResCRT;
# - To:     use atlas_runtime::ResCRT;
# - Change: use super::ComputeBackend;
# - To:     use atlas_runtime::backend::ComputeBackend;
```

**Add to hologram-backend-cpu/src/lib.rs**:
```rust
pub mod scalar;
pub use scalar::ScalarBackend;
pub use atlas_runtime::backend::ComputeBackend;
```

**Test immediately**:
```bash
cargo build -p hologram-backend-cpu
cargo test -p hologram-backend-cpu
```

### Step 4: Move AVX2 Code (3-4 hours)

**Copy files**:
```bash
# CRT SIMD
cp crates/atlas-runtime/src/compute/crt_simd.rs \
   crates/hologram-backend-cpu/src/avx2_crt.rs

# Packed SIMD
cp crates/atlas-runtime/src/compute/packed_simd.rs \
   crates/hologram-backend-cpu/src/avx2_packed.rs

# Scalar AVX2
cp crates/atlas-runtime/src/compute/simd/avx2.rs \
   crates/hologram-backend-cpu/src/avx2_scalar.rs

# Backend wrapper
cp crates/atlas-runtime/src/backend/inline_avx2.rs \
   crates/hologram-backend-cpu/src/avx2.rs
```

**For EACH file above**:
1. Update imports (internal → external)
2. Change `pub(crate)` → `pub`
3. Update module paths

**Edit avx2.rs wrapper**:
```rust
// Change delegations from:
unsafe { crate::compute::crt_simd::fma_scalar_crt_batch(target, a, k) }

// To:
unsafe { crate::avx2_crt::fma_scalar_crt_batch(target, a, k) }
```

**Test**:
```bash
cargo build -p hologram-backend-cpu
```

### Step 5: Add Runtime Detection (30 minutes)

Create **hologram-backend-cpu/src/detect.rs**:

```rust
//! Runtime CPU feature detection

use crate::ComputeBackend;

pub fn detect_best_backend() -> Box<dyn ComputeBackend> {
    #[cfg(target_arch = "x86_64")]
    {
        if is_x86_feature_detected!("avx2") {
            return Box::new(crate::Avx2Backend);
        }
    }

    Box::new(crate::ScalarBackend)
}
```

### Step 6: Update atlas-runtime (2 hours)

**Remove moved files**:
```bash
rm crates/atlas-runtime/src/backend/inline_avx2.rs
rm crates/atlas-runtime/src/backend/scalar.rs
rm crates/atlas-runtime/src/compute/crt_simd.rs
rm crates/atlas-runtime/src/compute/packed_simd.rs
rm -rf crates/atlas-runtime/src/compute/simd/
```

**Update atlas-runtime/src/backend/mod.rs**:
```rust
//! Backend abstraction layer

pub mod compute_backend;
pub use compute_backend::ComputeBackend;

// Note: Implementations moved to hologram-backend-cpu
```

**Update atlas-runtime/src/lib.rs**:
```rust
// Remove these exports:
// pub use backend::ScalarBackend;
// #[cfg(target_arch = "x86_64")]
// pub use backend::InlineAvx2Backend;

// Keep only trait:
pub use backend::ComputeBackend;
```

### Step 7: Update Dependents (2 hours)

**Update benches/crt_bench.rs**:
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

**Update examples** (3 files):
- `examples/benchmark_backends.rs`
- `examples/custom_backend.rs`
- `examples/matmul_1b.rs`

Same pattern: Change imports from `atlas_runtime::{ScalarBackend, InlineAvx2Backend}` to `hologram_backend_cpu::{ScalarBackend, Avx2Backend}`.

**Update root Cargo.toml dependencies**:
```toml
[dependencies]
hologram-backend-cpu = { path = "crates/hologram-backend-cpu" }
```

### Step 8: Final Verification (1 hour)

```bash
# Full build
cargo build --workspace

# All tests
cargo test --workspace

# Benchmarks compile
cargo bench --no-run

# Examples work
cargo run --example benchmark_backends

# Clippy clean
cargo clippy --all-targets

# Format
cargo fmt --all
```

---

## Testing Strategy

### Unit Tests

Create **hologram-backend-cpu/tests/backend_equivalence.rs**:

```rust
use hologram_backend_cpu::{ScalarBackend, Avx2Backend, ComputeBackend};
use atlas_runtime::ResCRT;

#[test]
#[cfg(target_arch = "x86_64")]
fn test_avx2_matches_scalar_fma() {
    let mut target_scalar = vec![ResCRT::from_val(10); 1000];
    let mut target_avx2 = target_scalar.clone();
    let a = vec![ResCRT::from_val(5); 1000];
    let k = ResCRT::from_val(3);

    ScalarBackend.fma_scalar_crt_batch(&mut target_scalar, &a, k);
    Avx2Backend.fma_scalar_crt_batch(&mut target_avx2, &a, k);

    assert_eq!(target_scalar, target_avx2, "AVX2 must match Scalar results exactly");
}
```

### Performance Validation

```bash
# Before extraction (baseline)
git stash
git checkout main
cargo bench --bench crt_bench > before_phase4.txt

# After extraction
git stash pop
cargo bench --bench crt_bench > after_phase4.txt

# Compare (must be < 1% difference)
# Manual comparison or use critcmp tool
```

---

## What's NOT Needed from Original Prompt

Since we're **moving** code, not reimplementing:

❌ **Skip**: "Implement AVX2 Backend from Scratch" section
❌ **Skip**: Writing new SIMD intrinsics code
❌ **Skip**: Understanding AVX2 algorithms in detail
❌ **Skip**: Debugging new SIMD code

✅ **Keep**:
- Architecture overview
- Trait definition understanding
- Import path patterns
- Testing strategy
- Future backends vision (NEON, CUDA, WASM)

---

## Timeline (Moving Code)

**Total**: 1-2 days (vs 2 weeks for reimplementation)

| Step | Duration | Key Deliverable |
|------|----------|-----------------|
| 1. Create crate | 15 min | Empty crate structure |
| 2. Configure Cargo | 10 min | Dependencies set up |
| 3. Move ScalarBackend | 1 hour | Portable backend working |
| 4. Move AVX2 code | 4 hours | AVX2 backend working |
| 5. Runtime detection | 30 min | Auto-detection working |
| 6. Update atlas-runtime | 2 hours | Platform code removed |
| 7. Update dependents | 2 hours | Examples/benchmarks updated |
| 8. Testing | 1 hour | Full validation |

**Total**: ~11 hours of focused work

---

## Success Criteria (Same as Phase 4 Plan)

- ✅ hologram-backend-cpu compiles on all platforms
- ✅ atlas-runtime has ZERO `#[cfg(target_arch)]` in backend/compute
- ✅ All tests pass
- ✅ Benchmarks show < 1% difference
- ✅ Examples compile and run
- ✅ Clippy clean

---

## Key Differences from Original Prompt

| Original Prompt | This Checklist |
|----------------|----------------|
| Reimplement AVX2 from scratch | **Move existing code** |
| Study algorithms, write new intrinsics | **Copy files, update imports** |
| 2+ weeks timeline | **1-2 days timeline** |
| Higher risk (new bugs possible) | **Lower risk (proven code)** |
| Clean room approach | **Code extraction approach** |

---

## When to Use Original Prompt (Reimplementation)

Use the original "reimplement from scratch" approach if:
- Adding a **new backend** (NEON, AVX-512, CUDA)
- Improving/optimizing existing algorithms
- Legal clean-room required (NOT the case here)

For **Phase 4 extraction** (moving AVX2 from atlas-runtime), use **this checklist** (move code).

---

**Summary**: This checklist extracts the practical, actionable steps from the Phase 4 plan for moving code from `atlas-runtime` to `hologram-backend-cpu`. It's a ~11 hour task vs the original prompt's 2+ week reimplementation timeline.
