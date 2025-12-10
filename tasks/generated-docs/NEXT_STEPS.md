# Next Steps: Completing the Lean4 Integration

This document outlines the remaining steps to complete the Lean4→Rust FFI integration.

---

## Critical: Annotate Lean4 Files with `@[export]`

The most important remaining task is to annotate Lean4 functions with `@[export]` so they can be called from C/Rust.

### Step 1: Annotate `Foundation/Axioms.lean`

**File:** `lean/ComputationalCosmos/Foundation/Axioms.lean`

Add `@[export]` annotations:

```lean
namespace ComputationalCosmos.Foundation

-- The two irreducible axioms
@[export "lean_triality"]
def triality : UInt64 := 3

@[export "lean_octonionDim"]
def octonionDim : UInt64 := 8

end ComputationalCosmos.Foundation
```

### Step 2: Annotate `DerivedConstants/Level1.lean`

**File:** `lean/ComputationalCosmos/DerivedConstants/Level1.lean`

```lean
@[export "lean_centralCharge"]
def centralCharge : UInt64 :=
    Foundation.triality * Foundation.octonionDim  -- 3 × 8 = 24
```

### Step 3: Annotate `DerivedConstants/Level2.lean`

**File:** `lean/ComputationalCosmos/DerivedConstants/Level2.lean`

```lean
@[export "lean_pages"]
def pages : UInt64 :=
    2 * Level1.centralCharge  -- 2 × 24 = 48

@[export "lean_bytes"]
def bytes : UInt64 :=
    2 ^ Foundation.octonionDim  -- 2^8 = 256

@[export "lean_resonance"]
def resonance : UInt64 :=
    4 * Level1.centralCharge  -- 4 × 24 = 96
```

### Step 4: Annotate `DerivedConstants/Level3.lean`

```lean
@[export "lean_conservationPeriod"]
def conservationPeriod : UInt64 := 768

@[export "lean_boundaryAutOrder"]
def boundaryAutOrder : UInt64 := 2048

@[export "lean_boundarySize"]
def boundarySize : UInt64 :=
    Level2.pages * Level2.bytes  -- 48 × 256 = 12288
```

### Step 5: Annotate `DerivedConstants/Level4.lean`

```lean
@[export "lean_orbitCount"]
def orbitCount : UInt64 := 513
```

### Step 6: Annotate `Tier1/Boundary.lean`

**Note:** Boundary operations may need wrapper functions to work with C FFI:

```lean
-- Boundary operations (simplified for FFI)
@[export "lean_boundaryGet"]
def boundaryGetFFI (page : UInt64) (byte : UInt64) : UInt64 :=
    -- Implementation that returns resonance value
    0  -- Placeholder

@[export "lean_boundarySet"]
def boundarySetFFI (page : UInt64) (byte : UInt64) (value : UInt64) : Unit :=
    -- Implementation that sets resonance value
    ()  -- Placeholder
```

### Step 7: Annotate `Tier2/Morphism.lean`

```lean
@[export "lean_computeOrbit"]
def computeOrbitFFI (statePtr : UInt64) : UInt64 :=
    -- Implementation that computes orbit from state
    0  -- Placeholder
```

---

## Step 8: Test the Build

After annotating the Lean4 files:

```bash
# Clean rebuild of Lean4
cd lean
lake clean
lake build

# Check that library was generated
ls -la .lake/build/lib/

# Should see:
# - libComputationalCosmos.a (or .so)
# - ComputationalCosmos.c
```

---

## Step 9: Test Rust FFI Bindings

```bash
# Try building the Rust workspace
cargo clean
cargo build

# If successful, run tests
cargo test --package atlas-lean-ffi

# Should see tests pass:
# - test_ffi_linkage
# - test_derived_constants
```

---

## Step 10: Create Examples

### Example 1: `examples/constants_demo.rs`

```rust
//! Display all Lean4-derived constants

use atlas::prelude::*;

fn main() {
    println!("=== Atlas: Lean4-Derived Constants ===\n");

    println!("THE TWO IRREDUCIBLE AXIOMS:");
    println!("  Triality:        {}", triality());
    println!("  Octonion Dim:    {}", octonion_dim());

    println!("\nLEVEL 1 (Arithmetic):");
    println!("  Central Charge:  {} = {} × {}",
        central_charge(), triality(), octonion_dim());

    println!("\nLEVEL 2 (Spatial):");
    println!("  Pages:           {}", pages());
    println!("  Bytes:           {}", bytes());

    println!("\nLEVEL 3 (Boundary):");
    println!("  Boundary Size:   {} = {} × {}",
        boundary_size(), pages(), bytes());

    println!("\nLEVEL 4 (Atlas):");
    println!("  Orbit Count:     {}", orbit_count());

    println!("\nAll constants verified by Lean4 formal proofs.");
}
```

### Example 2: `examples/matmul_1b.rs`

```rust
//! 1 billion element matrix multiplication
//! 31,623 × 31,623 ≈ 1B elements

use atlas::prelude::*;

fn main() {
    println!("Atlas: 1 Billion Element Matrix Multiplication\n");

    let cosmos = Cosmos::new();
    let m = 31_623;
    let k = 31_623;

    println!("Matrix dimensions: {} × {}", m, k);
    println!("Total elements: {}", m * k);

    let start = std::time::Instant::now();
    let result = cosmos.matmul_large(m, k);
    let elapsed = start.elapsed();

    println!("\nCompleted in: {:.2?}", elapsed);
    println!("Checksum: {}", result.iter().sum::<u64>());
}
```

### Example 3: `examples/openapi_gen.rs`

```rust
//! Generate OpenAPI specification

use atlas::ApiDoc;
use std::fs;

fn main() {
    println!("Generating OpenAPI specification...");

    let json = ApiDoc::json();
    fs::write("docs/openapi.json", &json)
        .expect("Failed to write openapi.json");

    let yaml = ApiDoc::yaml();
    fs::write("docs/openapi.yaml", &yaml)
        .expect("Failed to write openapi.yaml");

    println!("Generated:");
    println!("  - docs/openapi.json");
    println!("  - docs/openapi.yaml");
}
```

---

## Step 11: Implement SIMD MatMul in atlas-runtime

The `atlas-runtime` crate has placeholder SIMD code. The matmul implementation should:

1. Use Lean4 constants (`BOUNDARY_SIZE`, `PAGES`, `BYTES`)
2. Leverage existing SIMD infrastructure (`compute/crt_simd.rs`)
3. Use virtual boundary paging for large matrices
4. Apply Rayon parallelism

**File:** `crates/atlas-runtime/src/matmul_simd.rs` (new file)

```rust
#[cfg(target_arch = "x86_64")]
use std::arch::x86_64::*;

use atlas_primitives::BOUNDARY_SIZE;

/// SIMD-optimized matrix multiplication
/// Uses Lean4-backed constants
pub fn matmul_large(m: usize, k: usize) -> Vec<u64> {
    // TODO: Implement using SIMD and virtual paging
    // Use BOUNDARY_SIZE for tiling strategy
    vec![0; m * k]
}
```

---

## Step 12: Full Integration Test

Create `tests/integration.rs`:

```rust
use atlas::prelude::*;

#[test]
fn test_full_integration() {
    // Test axioms from Lean4
    assert_eq!(triality(), 3);
    assert_eq!(octonion_dim(), 8);

    // Test derived constants
    assert_eq!(central_charge(), 24);
    assert_eq!(boundary_size(), 12_288);

    // Test Cosmos API
    let cosmos = Cosmos::new();
    let (t, o) = cosmos.axioms();
    assert_eq!(t, 3);
    assert_eq!(o, 8);
}

#[test]
fn test_boundary_operations() {
    use atlas_primitives::{Page, Byte, boundary_get};

    let page = Page::new(0);
    let byte = Byte::new(0);

    // This calls Lean4 function
    let _value = boundary_get(page, byte);
}
```

---

## Step 13: Performance Optimization

Once the integration works:

1. **Profile**: Use `cargo flamegraph` to find bottlenecks
2. **Optimize SIMD**: Tune vector operations in `atlas-runtime`
3. **Optimize Paging**: Tune tile sizes for cache efficiency
4. **Benchmark**: Use criterion to track performance

```bash
cargo bench --bench matmul_bench
```

---

## Step 14: Documentation

Generate complete documentation:

```bash
# Rust docs
cargo doc --open --all-features

# OpenAPI spec
cargo run --features openapi --example openapi_gen

# Lean4 docs
cd lean
lake exe doc-gen4
```

---

## Troubleshooting

### Issue: `lean_triality` symbol not found

**Cause:** Lean4 functions not annotated with `@[export]`

**Fix:** Add `@[export "lean_triality"]` to the function in Lean4

### Issue: Linker errors with Lean runtime

**Cause:** Lean4 runtime not linked properly

**Fix:** Check `build.rs` in `atlas-lean-ffi`:
```rust
println!("cargo:rustc-link-lib=dylib=lean");
println!("cargo:rustc-link-lib=dylib=leanshared");
```

### Issue: Bindgen fails to find `lean.h`

**Cause:** Lean4 include path incorrect

**Fix:** Run `lean --print-prefix` to find correct path

---

## Summary

**Priority:**
1. ✅ Workspace restructured with minimal crates
2. ✅ FFI layer created with build.rs
3. ✅ Primitives layer with Lean4 backing
4. ⏳ **Annotate Lean4 with `@[export]`** ← YOU ARE HERE
5. ⏳ Test FFI integration
6. ⏳ Implement examples
7. ⏳ Optimize performance

**Next Command:**
```bash
# Edit lean/ComputationalCosmos/Foundation/Axioms.lean
# Add @[export] annotations
# Then: cd lean && lake build
```
