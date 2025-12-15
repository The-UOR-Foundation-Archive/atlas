# Zero-Copy Contract

This document specifies the **zero-copy contract** for Atlas execution. All backend implementations must adhere to this contract to ensure maximum performance and deterministic latency.

## Table of Contents

1. [Overview](#overview)
2. [The Contract](#the-contract)
3. [Prohibited Patterns](#prohibited-patterns)
4. [Required Patterns](#required-patterns)
5. [Memory Layout](#memory-layout)
6. [Cache Optimization](#cache-optimization)
7. [Branch-Free Operations](#branch-free-operations)
8. [Verification](#verification)
9. [Performance Targets](#performance-targets)

---

## Overview

The Atlas categorical computer is designed for **zero-copy, zero-allocation execution**. This is not merely a performance optimization but a fundamental architectural requirement.

### Why Zero-Copy?

1. **Deterministic Latency:** Allocations introduce unpredictable pauses
2. **Cache Efficiency:** In-place mutations maximize cache utilization
3. **SIMD Compatibility:** Contiguous memory enables vectorization
4. **Parallel Safety:** No allocation contention across triality sectors
5. **Backend Portability:** GPU backends cannot allocate during kernels

### The Principle

**All execution methods take `&mut` references. Never allocate during execution.**

---

## The Contract

### Formal Statement

Every method in the execution hot path MUST:

1. **Take mutable references** (`&mut`) - no ownership transfer
2. **Mutate in-place** - no intermediate allocations
3. **Return unit or small results** - no allocated return values
4. **Use stack allocation only** - for temporary variables

### Contract Signatures

```rust
/// Core execution trait - all methods zero-copy
pub trait CategoricalExecutor: Send + Sync {
    /// Execute single mutation IN-PLACE
    /// Returns: () (unit) - no allocation
    fn execute_mutation(
        &self,
        boundary: &mut ToroidalBoundary,  // IN-PLACE mutation
        mutation: &BoundaryMutation,       // Borrowed, not owned
    ) -> ExecutionResult<()>;

    /// Execute batch IN-PLACE
    /// Returns: () (unit) - no allocation
    fn execute_batch(
        &self,
        boundary: &mut ToroidalBoundary,  // IN-PLACE mutation
        mutations: &[BoundaryMutation],    // Slice, not Vec
    ) -> ExecutionResult<()>;

    /// Execute program IN-PLACE
    /// Returns: ProgramResult (small struct, stack-allocated)
    fn execute_program(
        &self,
        boundary: &mut ToroidalBoundary,  // IN-PLACE mutation
        program: &Program,                 // Borrowed, not owned
    ) -> ExecutionResult<ProgramResult>;

    /// Total budget (pure calculation, no allocation)
    fn total_budget(&self, boundary: &ToroidalBoundary) -> i64;
}
```

### Binding Requirements

| Parameter Type | Requirement |
|----------------|-------------|
| `&mut Boundary` | In-place mutation target |
| `&Mutation` | Borrowed mutation descriptor |
| `&[Mutation]` | Slice of mutations (no Vec) |
| `&Program` | Borrowed compiled program |
| `-> ()` | No return allocation |
| `-> i64` | Stack-allocated primitive |
| `-> ExecutionResult<()>` | Small Result enum |

---

## Prohibited Patterns

### Never Allocate in Hot Paths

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

// ❌ WRONG - Collects into Vec
fn execute_batch(&self, boundary: &mut ToroidalBoundary, mutations: &[BoundaryMutation]) {
    let results: Vec<_> = mutations.iter().map(|m| self.apply(m)).collect();  // ALLOCATION!
    // ...
}

// ❌ WRONG - Creates HashMap
fn lookup_cells(&self, indices: &[usize]) -> HashMap<usize, Res96> {  // ALLOCATION!
    // ...
}
```

### Never Clone Boundary

```rust
// ❌ WRONG - Clones entire boundary
fn execute_program(&self, boundary: &mut ToroidalBoundary, program: &Program) {
    let backup = boundary.clone();  // ALLOCATION! (12,288 cells)
    // ...
}
```

### Never Use Dynamic Dispatch

```rust
// ❌ WRONG - Trait object requires allocation
fn execute_mutation(&self, mutation: &dyn Mutation) {  // ALLOCATION!
    // ...
}

// ❌ WRONG - Box in signature
fn get_executor(&self) -> Box<dyn CategoricalExecutor> {  // ALLOCATION!
    // ...
}
```

---

## Required Patterns

### In-Place Mutation

```rust
// ✅ CORRECT - Direct in-place mutation
fn execute_mutation(&self, boundary: &mut ToroidalBoundary, mutation: &BoundaryMutation) {
    match mutation {
        BoundaryMutation::Set { cell, value } => {
            boundary.set(*cell, *value);  // Direct write, no allocation
        }
        BoundaryMutation::Add { cell, delta } => {
            let old = boundary.get(*cell);
            let new = old.add_signed(*delta);  // Stack-allocated result
            boundary.set(*cell, new);
        }
        // ...
    }
    Ok(())
}
```

### Iterate Over Slice

```rust
// ✅ CORRECT - Iterate slice without allocation
fn execute_batch(&self, boundary: &mut ToroidalBoundary, mutations: &[BoundaryMutation]) {
    for mutation in mutations {  // Iterating slice - no allocation
        self.execute_mutation(boundary, mutation)?;
    }
    Ok(())
}
```

### Stack-Allocated Temporaries

```rust
// ✅ CORRECT - Stack allocation for small buffers
fn execute_sector_batch(&self, sector: &mut TrialitySector, ops: &[CellOp]) {
    let mut local_sum: i64 = 0;  // Stack allocation - OK
    let mut temp_buffer: [Res96; 8] = [Res96::ZERO; 8];  // Stack array - OK

    for op in ops {
        local_sum += op.delta as i64;
        temp_buffer[op.lane] = op.value;
    }
}
```

### Fixed-Size Arrays

```rust
// ✅ CORRECT - Fixed-size array on stack
fn process_simd_lane(&self, values: &mut [Res96; 16]) {
    for v in values.iter_mut() {
        *v = v.add(Res96::new(1));
    }
}
```

### Return Small Structs

```rust
// ✅ CORRECT - Small return struct (stack-allocated)
#[derive(Clone, Copy)]
pub struct ProgramResult {
    pub mutations_applied: u32,
    pub final_budget: i64,
}

fn execute_program(&self, ...) -> ExecutionResult<ProgramResult> {
    Ok(ProgramResult {
        mutations_applied: count,
        final_budget: budget,
    })
}
```

---

## Memory Layout

### Boundary Layout

```rust
/// ToroidalBoundary: 12,288 cells × 1 byte = 12,288 bytes
/// Aligned to 64 bytes (cache line) for optimal SIMD access
#[repr(C, align(64))]
pub struct ToroidalBoundary {
    cells: [Res96; 12_288],  // Contiguous array
}
```

### Sector Layout

```rust
/// Each triality sector: 4,096 cells × 1 byte = 4,096 bytes
/// Sectors are contiguous within the boundary
#[repr(C, align(64))]
pub struct TrialitySector {
    cells: [Res96; 4_096],
}

impl ToroidalBoundary {
    /// Get sectors by triality index
    fn sector_v(&self) -> &TrialitySector;  // Cells [0, 4095]
    fn sector_s(&self) -> &TrialitySector;  // Cells [4096, 8191]
    fn sector_c(&self) -> &TrialitySector;  // Cells [8192, 12287]
}
```

### CRT Layout

```rust
/// CRT representation: mod-32 and mod-3 components
/// Packed for SIMD: 16 mod-32 values + 16 mod-3 values
#[repr(C, align(32))]
pub struct ResCRTBlock {
    r32: [u8; 16],  // mod-32 components (5 bits each)
    r3: [u8; 16],   // mod-3 components (2 bits each)
}
```

---

## Cache Optimization

### Cache Line Alignment

```rust
// 64-byte alignment for x86 cache lines
#[repr(C, align(64))]
pub struct CacheAlignedBuffer<const N: usize> {
    data: [u8; N],
}

// Ensure boundary is cache-aligned
const _: () = assert!(std::mem::align_of::<ToroidalBoundary>() >= 64);
```

### Access Patterns

```rust
// ✅ CORRECT - Sequential access (cache-friendly)
fn sum_sector(sector: &TrialitySector) -> i64 {
    sector.cells.iter()
        .map(|c| c.signed_budget() as i64)
        .sum()
}

// ❌ WRONG - Random access (cache-hostile)
fn sum_random(boundary: &ToroidalBoundary, indices: &[usize]) -> i64 {
    indices.iter()
        .map(|&i| boundary.cells[i].signed_budget() as i64)
        .sum()
}
```

### Sector Parallelism

Triality sectors are independent memory regions, enabling parallel execution:

```rust
// ✅ CORRECT - Parallel execution across sectors (no data races)
fn execute_parallel(&self, boundary: &mut ToroidalBoundary, ops: &[SectorOp]) {
    let (v_ops, s_ops, c_ops) = partition_by_sector(ops);

    rayon::join(
        || self.execute_sector(boundary.sector_v_mut(), &v_ops),
        rayon::join(
            || self.execute_sector(boundary.sector_s_mut(), &s_ops),
            || self.execute_sector(boundary.sector_c_mut(), &c_ops),
        ),
    );
}
```

---

## Branch-Free Operations

### Prefer Conditional Moves

```rust
// ✅ CORRECT - Branch-free using conditional move
#[inline(always)]
pub const fn signed_budget(r: u8) -> i8 {
    // Instead of: if r < 48 { r } else { r - 96 }
    // Use: r - 96 * (r >= 48) as u8
    let is_negative = (r >= 48) as u8;
    (r as i8).wrapping_sub((96 * is_negative) as i8)
}
```

### Avoid Branching in Loops

```rust
// ✅ CORRECT - Branch-free loop body
fn add_all(target: &mut [Res96], delta: Res96) {
    for t in target.iter_mut() {
        *t = t.add(delta);  // add() is branch-free internally
    }
}

// ❌ WRONG - Branch inside loop
fn add_conditionally(target: &mut [Res96], delta: Res96, threshold: Res96) {
    for t in target.iter_mut() {
        if *t < threshold {  // BRANCH! - causes pipeline stalls
            *t = t.add(delta);
        }
    }
}
```

### Lookup Tables

```rust
// ✅ CORRECT - Precomputed lookup table (no branches)
const MOD3_TABLE: [u8; 256] = {
    let mut table = [0u8; 256];
    let mut i = 0;
    while i < 256 {
        table[i] = (i % 3) as u8;
        i += 1;
    }
    table
};

#[inline(always)]
pub fn mod3(x: u8) -> u8 {
    MOD3_TABLE[x as usize]  // Single load, no branches
}
```

---

## Verification

### Allocation Counting Test

```rust
#[cfg(test)]
mod tests {
    use std::alloc::{GlobalAlloc, Layout, System};
    use std::sync::atomic::{AtomicUsize, Ordering};

    static ALLOC_COUNT: AtomicUsize = AtomicUsize::new(0);

    struct CountingAlloc;

    unsafe impl GlobalAlloc for CountingAlloc {
        unsafe fn alloc(&self, layout: Layout) -> *mut u8 {
            ALLOC_COUNT.fetch_add(1, Ordering::SeqCst);
            System.alloc(layout)
        }

        unsafe fn dealloc(&self, ptr: *mut u8, layout: Layout) {
            System.dealloc(ptr, layout)
        }
    }

    #[global_allocator]
    static ALLOC: CountingAlloc = CountingAlloc;

    #[test]
    fn test_no_allocations_in_execute_mutation() {
        let backend = ScalarBackend;
        let mut boundary = ToroidalBoundary::new_zero();
        let mutation = BoundaryMutation::Set {
            cell: Cell::from_index(0),
            value: Res96::new(42),
        };

        let before = ALLOC_COUNT.load(Ordering::SeqCst);
        backend.execute_mutation(&mut boundary, &mutation).unwrap();
        let after = ALLOC_COUNT.load(Ordering::SeqCst);

        assert_eq!(
            before, after,
            "execute_mutation allocated {} times!",
            after - before
        );
    }

    #[test]
    fn test_no_allocations_in_execute_batch() {
        let backend = ScalarBackend;
        let mut boundary = ToroidalBoundary::new_zero();
        let mutations = vec![  // Pre-allocated
            BoundaryMutation::Set { cell: Cell::from_index(0), value: Res96::new(1) },
            BoundaryMutation::Set { cell: Cell::from_index(1), value: Res96::new(2) },
        ];

        let before = ALLOC_COUNT.load(Ordering::SeqCst);
        backend.execute_batch(&mut boundary, &mutations).unwrap();
        let after = ALLOC_COUNT.load(Ordering::SeqCst);

        assert_eq!(before, after);
    }
}
```

### Benchmark Verification

```rust
// benches/zero_copy_bench.rs
use criterion::{black_box, criterion_group, criterion_main, Criterion};

fn benchmark_zero_copy(c: &mut Criterion) {
    let backend = ScalarBackend;
    let mut boundary = ToroidalBoundary::new_atlas();
    let mutation = BoundaryMutation::Set {
        cell: Cell::from_index(0),
        value: Res96::new(42),
    };

    c.bench_function("execute_mutation", |b| {
        b.iter(|| {
            backend.execute_mutation(
                black_box(&mut boundary),
                black_box(&mutation),
            )
        })
    });
}
```

---

## Performance Targets

### Scalar Backend (Reference)

| Operation | Target | Rationale |
|-----------|--------|-----------|
| Single mutation | < 10 ns | Single memory write |
| Batch (1000) | < 5 μs | Sequential access |
| Program (10000 ops) | < 100 μs | Loop overhead |
| Total budget | < 20 μs | Sum over 12,288 cells |

### SIMD Backend (External)

| Operation | Target | Rationale |
|-----------|--------|-----------|
| Single mutation | < 10 ns | Same as scalar |
| Batch (1000) | < 500 ns | SIMD parallelism |
| Program (10000 ops) | < 10 μs | Vectorized loops |
| Total budget | < 2 μs | SIMD reduction |

### Throughput Targets

| Metric | Scalar Target | SIMD Target |
|--------|---------------|-------------|
| Mutations/sec | > 100M | > 2B |
| Programs/sec | > 10K | > 100K |
| Budget calculations/sec | > 50K | > 500K |

---

## Checklist

Before submitting a backend implementation:

- [ ] All `execute_*` methods take `&mut` references
- [ ] No heap allocations in hot paths
- [ ] No `Vec::push`, `Vec::collect`, or `vec![]` in execution
- [ ] No `String::new`, `format!`, or string operations
- [ ] No `Box::new` or `Rc::new` in execution
- [ ] No trait objects (`dyn Trait`) in hot paths
- [ ] All structures cache-aligned (64 bytes)
- [ ] Allocation counting tests pass
- [ ] Benchmarks meet performance targets
- [ ] No branches in innermost loops

---

## See Also

- [BACKEND_GUIDE.md](BACKEND_GUIDE.md) - Backend implementation
- [CATEGORICAL_ARCHITECTURE.md](CATEGORICAL_ARCHITECTURE.md) - Mathematical model
- [CONSERVATION_LAWS.md](CONSERVATION_LAWS.md) - Conservation requirements
- [CUSTOM_BACKEND.md](CUSTOM_BACKEND.md) - CRT arithmetic details

---

**Last Updated:** Phase 0 (Documentation)
