# Backend Implementation Guide for Categorical Execution

This guide explains how to implement backends for the Atlas categorical computer model. It complements [CUSTOM_BACKEND.md](CUSTOM_BACKEND.md) (CRT arithmetic details) and [BACKEND_ARCHITECTURE.md](BACKEND_ARCHITECTURE.md) (platform support).

## Table of Contents

1. [Overview](#overview)
2. [Required Traits](#required-traits)
3. [Zero-Copy Contract](#zero-copy-contract)
4. [Categorical Purity Requirements](#categorical-purity-requirements)
5. [Optimization Points](#optimization-points)
6. [Testing Requirements](#testing-requirements)

---

## Overview

Atlas backends execute **categorical programs** on the toroidal boundary. The key insight is that **Atlas defines the abstract model, backends provide the implementation**.

### Architecture

```
┌────────────────────────────────────────────────────────────────┐
│                        USER CODE                                │
│            Program::new().fma(a, b, c).build()                 │
└────────────────────────────────────────────────────────────────┘
                              │
                              ▼
┌────────────────────────────────────────────────────────────────┐
│                    ATLAS (This Crate)                          │
│  ┌────────────────────────────────────────────────────────┐   │
│  │  CategoricalExecutor Trait (Abstract Interface)        │   │
│  │  - execute_mutation(&mut boundary, mutation)           │   │
│  │  - execute_program(&mut boundary, program)             │   │
│  │  - verify_conservation(boundary, expected)             │   │
│  └────────────────────────────────────────────────────────┘   │
│  ┌────────────────────────────────────────────────────────┐   │
│  │  AtlasBackend Trait (SIMD Interface)                   │   │
│  │  - fma_scalar_crt(&mut target, a, k)                   │   │
│  │  - supports_fused(FusedOp) -> bool                     │   │
│  │  - optimal_batch_size() -> usize                       │   │
│  └────────────────────────────────────────────────────────┘   │
│                        NO SIMD INTRINSICS                      │
└────────────────────────────────────────────────────────────────┘
                              │
              ┌───────────────┼───────────────┐
              │               │               │
              ▼               ▼               ▼
┌──────────────────┐ ┌──────────────────┐ ┌──────────────────┐
│  ScalarBackend   │ │  hologram-cpu    │ │  hologram-gpu    │
│  (Reference)     │ │  (AVX2/NEON)     │ │  (CUDA/Metal)    │
│                  │ │                  │ │                  │
│  No SIMD         │ │  SIMD intrinsics │ │  GPU kernels     │
│  Atlas provides  │ │  External crate  │ │  External crate  │
└──────────────────┘ └──────────────────┘ └──────────────────┘
```

### Key Principle

**Atlas contains NO hardware-specific code** except for the reference `ScalarBackend`. All SIMD intrinsics, GPU kernels, and platform-specific optimizations live in external backend crates.

---

## Required Traits

### 1. CategoricalExecutor (Required)

The core trait for executing categorical programs:

```rust
pub trait CategoricalExecutor: Send + Sync {
    /// Backend identifier
    fn name(&self) -> &'static str;

    /// Execute single mutation IN-PLACE
    fn execute_mutation(
        &self,
        boundary: &mut ToroidalBoundary,
        mutation: &BoundaryMutation,
    ) -> ExecutionResult<()>;

    /// Execute batch IN-PLACE (may parallelize across sectors)
    fn execute_batch(
        &self,
        boundary: &mut ToroidalBoundary,
        mutations: &[BoundaryMutation],
    ) -> ExecutionResult<()>;

    /// Execute compiled program
    fn execute_program(
        &self,
        boundary: &mut ToroidalBoundary,
        program: &Program,
    ) -> ExecutionResult<ProgramResult>;

    /// Verify conservation law
    fn verify_conservation(
        &self,
        boundary: &ToroidalBoundary,
        expected: i64,
    ) -> ExecutionResult<()>;

    /// Compute total budget
    fn total_budget(&self, boundary: &ToroidalBoundary) -> i64;
}
```

### 2. AtlasBackend (Optional, for SIMD)

Extended trait for backends that provide SIMD primitives:

```rust
pub trait AtlasBackend: CategoricalExecutor + Clone {
    /// Hardware configuration
    const CRT_LANES: usize;      // Elements per SIMD register
    const PACKED_LANES: usize;   // Packed elements per register

    /// SIMD FMA - backend implements with intrinsics
    fn fma_scalar_crt(&self, target: &mut [ResCRT], a: &[ResCRT], k: ResCRT);
    fn fma_scalar_packed(&self, target: &mut [ResCRTPacked], a: &[ResCRTPacked], k: ResCRTPacked);

    /// Declare which FusedOps the backend optimizes
    fn supports_fused(&self, op: &FusedOp) -> bool;

    /// Execute fused operation (if supported)
    fn execute_fused(
        &self,
        boundary: &mut ToroidalBoundary,
        op: &FusedOp,
    ) -> ExecutionResult<()>;

    /// Tuning parameters
    fn optimal_batch_size(&self) -> usize;
    fn optimal_tile_size(&self) -> usize;
}
```

---

## Zero-Copy Contract

### The Rule

**All execution methods take `&mut` references. Never allocate during execution.**

### Prohibited in Hot Paths

```rust
// ❌ WRONG - Allocates Vec
fn execute_mutation(&self, boundary: &mut ToroidalBoundary, mutation: &BoundaryMutation) {
    let temp = boundary.cells.to_vec();  // ALLOCATION!
    // ...
}

// ❌ WRONG - Allocates String
fn execute_program(&self, boundary: &mut ToroidalBoundary, program: &Program) {
    let log = format!("Executing {}", program.name);  // ALLOCATION!
    // ...
}

// ❌ WRONG - Boxes instruction
fn execute_instruction(&self, instr: Box<Instruction>) {  // ALLOCATION!
    // ...
}
```

### Correct Patterns

```rust
// ✅ CORRECT - In-place mutation
fn execute_mutation(&self, boundary: &mut ToroidalBoundary, mutation: &BoundaryMutation) {
    match mutation {
        BoundaryMutation::Set { cell, value } => {
            boundary.set(*cell, *value);  // Direct write
        }
        BoundaryMutation::Add { cell, delta } => {
            let old = boundary.get(*cell);
            let new = old.add_signed(*delta);  // No allocation
            boundary.set(*cell, new);
        }
        // ...
    }
    Ok(())
}

// ✅ CORRECT - Iterate over pre-allocated slice
fn execute_batch(&self, boundary: &mut ToroidalBoundary, mutations: &[BoundaryMutation]) {
    for mutation in mutations {  // No allocation - iterating slice
        self.execute_mutation(boundary, mutation)?;
    }
    Ok(())
}

// ✅ CORRECT - Stack allocation for small buffers
fn execute_sector_batch(&self, sector: &mut TrialitySector, ops: &[CellOp]) {
    let mut local_sum: i64 = 0;  // Stack allocation - OK
    for op in ops {
        local_sum += op.delta as i64;
        // ...
    }
}
```

### Verification

```rust
#[cfg(test)]
mod tests {
    use std::alloc::{GlobalAlloc, Layout};
    use std::sync::atomic::{AtomicUsize, Ordering};

    static ALLOC_COUNT: AtomicUsize = AtomicUsize::new(0);

    struct CountingAlloc;

    unsafe impl GlobalAlloc for CountingAlloc {
        unsafe fn alloc(&self, layout: Layout) -> *mut u8 {
            ALLOC_COUNT.fetch_add(1, Ordering::SeqCst);
            std::alloc::System.alloc(layout)
        }
        // ...
    }

    #[global_allocator]
    static ALLOC: CountingAlloc = CountingAlloc;

    #[test]
    fn test_no_allocations_in_execute() {
        let backend = YourBackend;
        let mut boundary = ToroidalBoundary::new_zero();
        let mutation = BoundaryMutation::Set {
            cell: Cell::from_index(0),
            value: Res96::new(42)
        };

        let before = ALLOC_COUNT.load(Ordering::SeqCst);
        backend.execute_mutation(&mut boundary, &mutation).unwrap();
        let after = ALLOC_COUNT.load(Ordering::SeqCst);

        assert_eq!(before, after, "execute_mutation allocated {} times!", after - before);
    }
}
```

---

## Categorical Purity Requirements

### The Rule

**All computation is categorical. No fallbacks to non-categorical techniques.**

### Prohibited

```rust
// ❌ WRONG - Uses floating-point
fn approximate_budget(&self, boundary: &ToroidalBoundary) -> f64 {
    boundary.cells.iter().map(|c| c.value() as f64).sum()
}

// ❌ WRONG - Falls back to IEEE arithmetic
fn execute_fused(&self, boundary: &mut ToroidalBoundary, op: &FusedOp) {
    if !self.supports_fused(op) {
        // WRONG: Don't approximate, decompose categorically!
        return self.approximate_fused_ieee(boundary, op);
    }
}

// ❌ WRONG - Non-deterministic result
fn fast_matmul(&self, c: &mut [Res96], a: &[Res96], b: &[Res96]) {
    // Using BLAS/LAPACK that operates on floats
    blas::sgemm(/* ... */);  // WRONG!
}
```

### Correct Patterns

```rust
// ✅ CORRECT - All values in ℤ/96ℤ
fn execute_fused(&self, boundary: &mut ToroidalBoundary, op: &FusedOp) -> ExecutionResult<()> {
    match op {
        FusedOp::MatMul { a_start, b_start, c_start, m, k, n } => {
            // Decompose into categorical operations
            for i in 0..*m {
                for j in 0..*n {
                    for l in 0..*k {
                        // All arithmetic in ℤ/96ℤ
                        let a_val = boundary.get(a_start.offset(i * k + l));
                        let b_val = boundary.get(b_start.offset(l * n + j));
                        let c_cell = c_start.offset(i * n + j);
                        let old_c = boundary.get(c_cell);
                        let product = a_val.mul(b_val);  // mod 96
                        let new_c = old_c.add(product);  // mod 96
                        boundary.set(c_cell, new_c);
                    }
                }
            }
            Ok(())
        }
        // Unsupported fused op - return error, don't approximate
        _ => Err(ExecutionError::UnsupportedOperation {
            op: format!("{:?}", op)
        }),
    }
}

// ✅ CORRECT - Budget always integer
fn total_budget(&self, boundary: &ToroidalBoundary) -> i64 {
    boundary.cells.iter()
        .map(|c| c.signed_budget())  // i64, never float
        .sum()
}
```

### FusedOp Contract

```rust
// If supports_fused() returns true, execute_fused() MUST produce
// identical results to sequential execution:

#[test]
fn test_fused_matches_sequential() {
    let backend = YourBackend;

    // Setup
    let mut boundary_fused = ToroidalBoundary::new_atlas();
    let mut boundary_seq = boundary_fused.clone();

    let op = FusedOp::MatMul { /* ... */ };

    // Execute fused
    if backend.supports_fused(&op) {
        backend.execute_fused(&mut boundary_fused, &op).unwrap();

        // Execute sequential (reference)
        execute_matmul_sequential(&mut boundary_seq, &op);

        // MUST be identical
        assert_eq!(boundary_fused, boundary_seq);
    }
}
```

---

## Optimization Points

### 1. Sector Parallelism

The boundary divides into 3 independent triality sectors (V, S, C):

```rust
fn execute_batch(&self, boundary: &mut ToroidalBoundary, mutations: &[BoundaryMutation]) {
    // Partition mutations by sector
    let (v_ops, s_ops, c_ops) = partition_by_sector(mutations);

    // Execute in parallel (sectors are independent)
    rayon::join(
        || self.execute_sector(&mut boundary.sector_v, &v_ops),
        rayon::join(
            || self.execute_sector(&mut boundary.sector_s, &s_ops),
            || self.execute_sector(&mut boundary.sector_c, &c_ops),
        ),
    );
}
```

### 2. Batch Size Tuning

```rust
impl AtlasBackend for YourBackend {
    fn optimal_batch_size(&self) -> usize {
        // AVX2: 1024 (fits L1 cache)
        // GPU: 65536 (amortize kernel launch)
        1024
    }
}
```

### 3. FusedOp Support

Declare which operations your backend optimizes:

```rust
fn supports_fused(&self, op: &FusedOp) -> bool {
    match op {
        FusedOp::MatMul { m, k, n } if *m >= 64 && *k >= 64 && *n >= 64 => true,
        FusedOp::Elementwise { .. } => true,
        FusedOp::Reduce { op: ReductionOp::Sum, .. } => true,
        _ => false,
    }
}
```

### 4. CRT Arithmetic (See CUSTOM_BACKEND.md)

For CRT-level optimizations, see [CUSTOM_BACKEND.md](CUSTOM_BACKEND.md) which covers:
- mod-32 bitwise tricks
- mod-3 lookup tables
- SIMD lane processing

---

## Testing Requirements

### 1. Correctness vs ScalarBackend

```rust
#[test]
fn test_matches_scalar() {
    let your_backend = YourBackend;
    let scalar_backend = ScalarBackend;

    let mut boundary_yours = ToroidalBoundary::new_atlas();
    let mut boundary_scalar = boundary_yours.clone();

    let program = test_program();

    your_backend.execute_program(&mut boundary_yours, &program).unwrap();
    scalar_backend.execute_program(&mut boundary_scalar, &program).unwrap();

    assert_eq!(boundary_yours, boundary_scalar);
}
```

### 2. Conservation Law

```rust
#[test]
fn test_conservation() {
    let backend = YourBackend;
    let mut boundary = ToroidalBoundary::new_atlas();

    let initial_budget = backend.total_budget(&boundary);

    // Execute budget-neutral program
    let program = budget_neutral_program();
    backend.execute_program(&mut boundary, &program).unwrap();

    let final_budget = backend.total_budget(&boundary);
    assert_eq!(initial_budget, final_budget);
}
```

### 3. Zero Allocations

See the allocation counting test in [Zero-Copy Contract](#zero-copy-contract).

### 4. Benchmark vs Scalar

```rust
// benches/backend_bench.rs
use criterion::{black_box, criterion_group, criterion_main, Criterion};

fn benchmark_backends(c: &mut Criterion) {
    let mut group = c.benchmark_group("execute_program");

    let program = large_test_program();
    let boundary = ToroidalBoundary::new_atlas();

    group.bench_function("scalar", |b| {
        let backend = ScalarBackend;
        let mut boundary = boundary.clone();
        b.iter(|| {
            backend.execute_program(black_box(&mut boundary), black_box(&program))
        })
    });

    group.bench_function("your_backend", |b| {
        let backend = YourBackend;
        let mut boundary = boundary.clone();
        b.iter(|| {
            backend.execute_program(black_box(&mut boundary), black_box(&program))
        })
    });

    group.finish();
}

criterion_group!(benches, benchmark_backends);
criterion_main!(benches);
```

---

## Checklist

Before publishing your backend:

- [ ] Implements `CategoricalExecutor` trait
- [ ] Implements `AtlasBackend` trait (if providing SIMD)
- [ ] All tests pass vs `ScalarBackend`
- [ ] Conservation law verified
- [ ] Zero allocations in `execute_*` hot paths
- [ ] No floating-point in execution paths
- [ ] FusedOp produces identical results to sequential
- [ ] Benchmarked against ScalarBackend
- [ ] Documented platform requirements
- [ ] CI tests on target platform

---

## See Also

- [CATEGORICAL_ARCHITECTURE.md](CATEGORICAL_ARCHITECTURE.md) - Mathematical model
- [CUSTOM_BACKEND.md](CUSTOM_BACKEND.md) - CRT arithmetic and SIMD details
- [BACKEND_ARCHITECTURE.md](BACKEND_ARCHITECTURE.md) - Platform support
- [CONSERVATION_LAWS.md](CONSERVATION_LAWS.md) - Conservation proofs

---

**Last Updated:** Phase 0 (Documentation)
