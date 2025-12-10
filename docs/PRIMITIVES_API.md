# Atlas Runtime Primitives API

## Overview

Atlas Runtime exposes low-level SIMD primitives for building high-performance computations with Resonance arithmetic (ℤ/96) using Chinese Remainder Theorem (CRT) decomposition.

## Design Philosophy

**Primitives, not implementations:** Atlas Runtime provides the building blocks - SIMD operations, CRT arithmetic, and memory management - but does not impose specific algorithms. Users implement their own matrix multiplication, convolution, or other operations using these primitives.

## Key Primitives

### CRT SIMD Operations (x86_64 with AVX2)

```rust
use atlas_runtime::{
    fma_scalar_crt_batch, // Fused multiply-add for CRT batches
    add_crt_batch,        // Batch addition
    ResCRT,               // CRT representation (mod-32, mod-3)
    RESONANCE_COUNT,      // 96
};

// Example: Vector multiply-add C += A * scalar
let mut c: Vec<ResCRT> = vec![ResCRT::ZERO; 1024];
let a: Vec<ResCRT> = create_test_data();
let scalar = ResCRT::from_val(42);

unsafe {
    fma_scalar_crt_batch(&mut c, &a, scalar);
}
```

### Packed CRT SIMD (2× throughput)

```rust
use atlas_runtime::{
    fma_scalar_packed,    // FMA with 1-byte packed CRT
    ResCRTPacked,         // 1-byte packed CRT
    PACKED_LANES,         // 32 elements per AVX2 register
};

// Packed format: r32 (5 bits) | r3 (2 bits) in 1 byte
// Provides 2× SIMD throughput: 32 elements vs 16 elements per register
```

### Low-Level SIMD Intrinsics

```rust
use atlas_runtime::{
    load_crt_16,          // Load 16 CRT elements into AVX2 registers
    store_crt_16,         // Store 16 CRT elements from AVX2 registers
    mul_scalar_crt_16,    // Multiply 16 CRT elements by scalar
    add_crt_16,           // Add 16 CRT pairs
    CRT_LANES,            // 16 (AVX2)
};

// Direct SIMD register manipulation for custom kernels
```

## Example: Matrix Multiplication

See [examples/matmul_1b.rs](../examples/matmul_1b.rs) for a complete 1 billion element matrix multiplication implementation using primitives.

### Key Pattern

```rust
use atlas_runtime::{fma_scalar_crt_batch, ResCRT, RESONANCE_COUNT};

unsafe fn matmul(
    c: &mut [ResCRT],
    a: &[ResCRT],
    b: &[ResCRT],
    m: usize, k: usize, n: usize,
) {
    // Zero output
    c.iter_mut().for_each(|x| *x = ResCRT::ZERO);

    // 4× unrolled inner loop
    let k4 = k / 4 * 4;

    for i in 0..m {
        let c_row = &mut c[i * n..(i + 1) * n];
        let a_row_start = i * k;

        // Process 4 k-values per iteration
        for kk in (0..k4).step_by(4) {
            let a_ik0 = a[a_row_start + kk];
            let a_ik1 = a[a_row_start + kk + 1];
            let a_ik2 = a[a_row_start + kk + 2];
            let a_ik3 = a[a_row_start + kk + 3];

            let b_row0 = &b[kk * n..(kk + 1) * n];
            let b_row1 = &b[(kk + 1) * n..(kk + 2) * n];
            let b_row2 = &b[(kk + 2) * n..(kk + 3) * n];
            let b_row3 = &b[(kk + 3) * n..(kk + 4) * n];

            // 4× FMA using primitives
            fma_scalar_crt_batch(c_row, b_row0, a_ik0);
            fma_scalar_crt_batch(c_row, b_row1, a_ik1);
            fma_scalar_crt_batch(c_row, b_row2, a_ik2);
            fma_scalar_crt_batch(c_row, b_row3, a_ik3);
        }

        // Handle remainder
        for kk in k4..k {
            let a_ik = a[a_row_start + kk];
            let b_row = &b[kk * n..(kk + 1) * n];
            fma_scalar_crt_batch(c_row, b_row, a_ik);
        }
    }
}
```

## Performance Characteristics

### SIMD Throughput

- **CRT (2-byte)**: 16 elements per AVX2 register
- **Packed CRT (1-byte)**: 32 elements per AVX2 register (2× throughput)
- **4× loop unrolling**: Reduces loop overhead by 75%

### Memory Efficiency

- **CRT**: 2 bytes per element (50% reduction vs scalar u32)
- **Packed CRT**: 1 byte per element (75% reduction vs scalar u32)
- **Information efficiency**: 82.3% (6.585 bits / 8 bits physical)

### Cache Optimization

- Tile size: 96×96 (RESONANCE_COUNT-aligned)
- Tile memory: 18KB fits in L1 cache (32KB)
- Row-major layout for sequential access

## CRT Arithmetic

All operations use Chinese Remainder Theorem decomposition:

```
ℤ/96 ≅ ℤ/32 × ℤ/3  (since gcd(32, 3) = 1)
```

### Multiplication

```rust
// In CRT form:
c.r32 = (a.r32 * b.r32) & 31   // mod 32 (5-bit mask)
c.r3  = MULT3[a.r3][b.r3]       // mod 3 (lookup table)
```

### Addition

```rust
c.r32 = (a.r32 + b.r32) & 31   // mod 32
c.r3  = (a.r3 + b.r3) % 3       // mod 3
```

### Reconstruction

```rust
// Convert CRT back to scalar [0, 95]
k = ((r3 - r32 % 3) * 2) % 3   // Inverse: 32⁻¹ ≡ 2 (mod 3)
value = r32 + k * 32
```

## I/O Boundaries

Convert between scalar and CRT at system boundaries only:

```rust
use atlas_runtime::{to_crt, from_crt};

// Input: scalar → CRT
let scalars: Vec<u32> = vec![0, 1, 2, 95];
let crt = to_crt(&scalars);

// Compute in CRT form
// ... operations using SIMD primitives ...

// Output: CRT → scalar
let results = from_crt(&crt);
```

**Critical:** Never reconstruct during computation - all operations stay in CRT form for maximum performance.

## Architecture

```
External Data (u32)
    │
    ├─── to_crt() ──────────► CRT Compute Domain
    │                          │
    │                          ├─ SIMD Operations
    │                          ├─ Matrix Operations
    │                          └─ Custom Kernels
    │                          │
    │◄───────────────── from_crt() ───────────┘
    │
External Data (u32)
```

## Migration from Previous API

### Before (using CRTMatmul)

```rust
use atlas_runtime::{CRTMatmul, ResCRT};

let matmul = CRTMatmul::new(m, k, n);
unsafe {
    matmul.execute(&mut c, &a, &b);
}
```

### After (using primitives)

```rust
use atlas_runtime::{fma_scalar_crt_batch, ResCRT};

// Implement matmul using primitives (see example above)
unsafe {
    matmul(&mut c, &a, &b, m, k, n);
}
```

## Benefits

1. **Flexibility**: Implement any algorithm, not just matmul
2. **Composability**: Combine primitives for custom operations
3. **Performance**: Direct control over SIMD and memory access patterns
4. **Maintainability**: Clear separation between primitives and algorithms

## See Also

- [examples/matmul_1b.rs](../examples/matmul_1b.rs) - 1B element matrix multiplication
- [crates/atlas-runtime/src/compute/crt_simd.rs](../crates/atlas-runtime/src/compute/crt_simd.rs) - CRT SIMD implementation
- [crates/atlas-runtime/src/compute/packed_simd.rs](../crates/atlas-runtime/src/compute/packed_simd.rs) - Packed CRT SIMD
