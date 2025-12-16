# Atlas Public API Reference

Atlas is a Lean4-verified computational framework where all primitives derive from exactly two irreducible axioms.

## The Two Axioms

| Axiom | Value | Mathematical Foundation |
|-------|-------|------------------------|
| **Triality** | 3 | S₃ outer automorphism of Spin(8) |
| **Octonion Dimension** | 8 | Non-associative division algebra |

Everything else—513 orbits, 12,288 boundary cells, 196,884-dimensional Griess algebra—is mathematically **necessary**, not arbitrary.

## Quick Start

```rust
use atlas::prelude::*;

let cosmos = Cosmos::new();

// The two axioms
let (triality, octonion_dim) = cosmos.axioms();
assert_eq!(triality, 3);
assert_eq!(octonion_dim, 8);

// All derived constants
let constants = cosmos.constants();
assert_eq!(constants.boundary_size, 12_288);
```

---

## Core Types

### `Page`

Page coordinate in ℤ/48.

```rust
use atlas::primitives::{Page, PAGES};

let page = Page::new(24);
assert_eq!(page.value(), 24);
assert!(page.value() < PAGES); // Always < 48
```

### `Byte`

Byte coordinate in ℤ/256.

```rust
use atlas::primitives::{Byte, BYTES};

let byte = Byte::new(128);
assert_eq!(byte.value(), 128);
assert!(byte.value() < BYTES); // Always < 256
```

### `Res96`

Resonance value in ℤ/96 (the fundamental computational unit).

```rust
use atlas::primitives::Res96;

let r = Res96::new(42);
assert_eq!(r.value(), 42);

// Budget conversion (signed representation)
let budget = r.signed_budget(); // Maps [0,95] to [-47,48]
let back = Res96::from_signed_budget(budget);

// Mirror and crush operations
let mirrored = r.mirror(); // 96 - value (mod 96)
let crushed = r.crush();   // Reduce to [0,47] range
```

### `Cell`

Boundary cell coordinate (page, byte pair).

```rust
use atlas::primitives::{Cell, Page, Byte, BOUNDARY_SIZE};

// Create from components
let cell = Cell::new(Page::new(10), Byte::new(200));
assert_eq!(cell.page.value(), 10);
assert_eq!(cell.byte.value(), 200);

// Create from raw coordinates
let cell = Cell::from_coords(10, 200);

// Convert to/from linear index [0, 12287]
let idx = cell.to_index();
let back = Cell::from_index(idx);
assert!(idx < BOUNDARY_SIZE);
```

---

## Constants

All constants are derived from the two axioms via Lean4 proofs.

### Axioms (Level 0)

| Constant | Value | Description |
|----------|-------|-------------|
| `TRIALITY` | 3 | S₃ outer automorphism |
| `OCTONION_DIM` | 8 | Octonion dimension |

### Level 1 (Direct Derivations)

| Constant | Value | Formula |
|----------|-------|---------|
| `CENTRAL_CHARGE` | 24 | triality × octonion_dim = 3 × 8 |

### Level 2 (Structure Constants)

| Constant | Value | Description |
|----------|-------|-------------|
| `PAGES` | 48 | Page count (2 × central_charge) |
| `BYTES` | 256 | Byte count (2⁸) |
| `RESONANCE` | 96 | Resonance modulus (4 × central_charge) |

### Level 3 (Derived Constants)

| Constant | Value | Formula |
|----------|-------|---------|
| `BOUNDARY_SIZE` | 12,288 | pages × bytes = 48 × 256 |
| `CONSERVATION_PERIOD` | 768 | 32 × central_charge |
| `BOUNDARY_AUT_ORDER` | 2,048 | Automorphism group order |
| `ORBIT_COUNT` | 513 | Number of distinct orbits |
| `GRIESS_DIM` | 196,884 | Griess algebra dimension |

### Usage

```rust
use atlas::constants::*;

// Or import specific constants
use atlas::primitives::{BOUNDARY_SIZE, PAGES, BYTES, RESONANCE};

assert_eq!(BOUNDARY_SIZE, PAGES * BYTES);
assert_eq!(BOUNDARY_SIZE, 12_288);
```

---

## Cosmos API

The `Cosmos` struct is the primary high-level entry point.

### `Cosmos::new()`

Create a new Cosmos instance.

```rust
use atlas::Cosmos;

let cosmos = Cosmos::new();
// Or use Default
let cosmos = Cosmos::default();
```

### `cosmos.axioms()`

Get the two irreducible axioms.

```rust
let (triality, octonion_dim) = cosmos.axioms();
// Returns (3, 8)
```

### `cosmos.constants()`

Get all derived constants bundled in a struct.

```rust
let c = cosmos.constants();
assert_eq!(c.triality, 3);
assert_eq!(c.octonion_dim, 8);
assert_eq!(c.central_charge, 24);
assert_eq!(c.pages, 48);
assert_eq!(c.bytes, 256);
assert_eq!(c.boundary_size, 12_288);
assert_eq!(c.orbit_count, 513);
```

### `cosmos.matmul_large(m, n)`

Large-scale matrix multiplication using SIMD-optimized CRT primitives.

```rust
let result = cosmos.matmul_large(64, 64);
assert_eq!(result.len(), 64 * 64);
```

---

## Boundary Operations

Functions for reading and writing to the 12,288-cell toroidal boundary.

### Low-Level Access

```rust
use atlas::{boundary_get, boundary_set, Page, Byte, Res96};

// Write a value
boundary_set(Page::new(10), Byte::new(200), Res96::new(42));

// Read a value
let value = boundary_get(Page::new(10), Byte::new(200));
```

### Cell-Based Access

```rust
use atlas::{get_cell, set_cell, Cell};

let cell = Cell::from_coords(10, 200);
set_cell(cell, Res96::new(42));
let value = get_cell(cell);
```

### `ToroidalBoundary`

In-memory boundary state for batch operations.

```rust
use atlas::boundary::ToroidalBoundary;

let mut boundary = ToroidalBoundary::new();

// Access by cell
let cell = Cell::from_coords(0, 0);
boundary.set(cell, Res96::new(10));
let value = boundary.get(cell);
```

---

## Fusion Maps

O(1) activation function computation via precomputed lookup tables for all 96 resonance classes.

### Precomputed Maps

| Map | Function | Description |
|-----|----------|-------------|
| `SIGMOID_MAP` | σ(x) = 1/(1+e⁻ˣ) | Logistic sigmoid |
| `TANH_MAP` | tanh(x) | Hyperbolic tangent |
| `RELU_MAP` | max(0, x) | Rectified linear unit |
| `GELU_MAP` | x·Φ(x) | Gaussian error linear unit |

### Functions

```rust
use atlas::fusion::*;

// Apply a precomputed activation map
let input_class: u8 = 42;
let output_class = apply_class_map(input_class, &SIGMOID_MAP);

// Compose two maps (e.g., sigmoid then tanh)
let composed = compose_class_maps(&SIGMOID_MAP, &TANH_MAP);

// Convert f32 to resonance class
let class = extract_class_from_f32(0.5);

// Get representative f32 for a class
let repr = class_representative(class);

// Identity map (no-op)
let id = identity_map();
```

### Class Representatives

```rust
use atlas::fusion::CLASS_REPRESENTATIVES;

// Array of 96 f32 values representing each resonance class
let repr_42 = CLASS_REPRESENTATIVES[42];
```

---

## Categorical Execution

Backend-agnostic program execution system.

### `CategoricalExecutor` Trait

Core trait for executing programs on boundaries.

```rust
use atlas::categorical::{CategoricalExecutor, Program, ProgramResult};
use atlas::boundary::ToroidalBoundary;

pub trait CategoricalExecutor {
    fn name(&self) -> &'static str;
    fn execute_mutation(&self, boundary: &mut ToroidalBoundary, mutation: &BoundaryMutation) -> ExecutionResult<()>;
    fn execute_batch(&self, boundary: &mut ToroidalBoundary, mutations: &[BoundaryMutation]) -> ExecutionResult<()>;
    fn execute_program(&self, boundary: &mut ToroidalBoundary, program: &Program) -> ProgramResult;
}
```

### `AtlasBackend` Trait

Extended trait for backends with fused operation support.

```rust
use atlas::categorical::AtlasBackend;

pub trait AtlasBackend: CategoricalExecutor {
    fn supports_fused(&self, op: &FusedOp) -> bool;
    fn execute_fused(&self, boundary: &mut ToroidalBoundary, op: &FusedOp) -> ExecutionResult<()>;
    fn optimal_batch_size() -> usize;
    fn optimal_tile_size() -> usize;
}
```

### `ScalarBackend`

Reference scalar implementation of `AtlasBackend`.

```rust
use atlas::categorical::ScalarBackend;

let backend = ScalarBackend;
let mut boundary = ToroidalBoundary::new();
// Use backend.execute_* methods
```

### Program Types

```rust
use atlas::categorical::{Program, ProgramBuilder, Instruction};

// Build a program
let program = ProgramBuilder::new("my_program")
    // ... add instructions
    .build();

// Instruction types
pub enum Instruction {
    Elementwise(ElementwiseOp),
    Fused(FusedOp),
    Reduction(ReductionOp),
}
```

### Mutations

```rust
use atlas::categorical::{BoundaryMutation, ExecutionResult, ExecutionError};

pub enum BoundaryMutation {
    Set { cell: Cell, value: Res96 },
    Add { cell: Cell, delta: Res96 },
    // ... other variants
}

pub type ExecutionResult<T> = Result<T, ExecutionError>;
```

---

## Program Category

Types for the categorical structure of Atlas programs.

### Program State & Morphisms

```rust
use atlas::categorical::{ProgState, ProgMor, CellMutation};

// Program state
let state = ProgState::new();

// Program morphism (transformation)
let morphism = ProgMor::new(/* ... */);
```

### Atlas Category

```rust
use atlas::categorical::{AtlasObj, AtlasMor};

// Atlas category object
let obj = AtlasObj(42);

// Atlas category morphism
let mor = AtlasMor::new(/* ... */);
```

### Computation Functor

Maps from the program category to the Atlas category.

```rust
use atlas::categorical::{ComputationFunctor, ComputationPath};

let functor = ComputationFunctor::new();
// Map objects and morphisms through the functor
```

### Conservation System

Ensures budget conservation across operations.

```rust
use atlas::categorical::{
    ConservationValidator, DefaultValidator,
    ConservedOp, ConservedPath, ConservationError,
    CONSERVATION_PERIOD,
};

// Default validator
let validator = DefaultValidator;

// Check if an operation conserves budget
// Conservation period is 768 cells
```

### L/R/κ Operators

Griess algebra operators.

```rust
use atlas::categorical::{LiftOp, RestrictOp, CrushOp};

// L (Lift), R (Restrict), κ (Crush) operators
// Used for categorical morphism construction
```

---

## Virtual Addressing

Types for large-scale boundary operations beyond physical memory.

### `VirtualAddress`

```rust
use atlas::virt::VirtualAddress;

let addr = VirtualAddress::new(/* ... */);
```

### `VirtualRange`

```rust
use atlas::virt::VirtualRange;

let range = VirtualRange::new(start, end);
```

### Cell Ranges

```rust
use atlas::boundary::{CellCoord, CellRange};

let coord = CellCoord::new(/* ... */);
let range = CellRange::new(start, end);
```

---

## Feature Flags

| Feature | Default | Description |
|---------|---------|-------------|
| `parallel` | ✓ | Rayon-based parallelism |
| `mmap` | ✓ | Memory-mapped page storage |
| `simd` | ✓ | SIMD optimizations (AVX2/AVX-512) |
| `openapi` | | OpenAPI documentation generation |
| `tracing` | ✓ | Structured logging via `tracing` |
| `ffi` | | Lean4 FFI verification |

### Enabling Features

```toml
[dependencies]
atlas = { version = "0.1", features = ["openapi"] }

# Disable defaults
atlas = { version = "0.1", default-features = false, features = ["simd"] }
```

---

## Module Organization

| Module | Purpose |
|--------|---------|
| `atlas::prelude` | Essential imports for common use |
| `atlas::constants` | All derived constants |
| `atlas::fusion` | O(1) activation function maps |
| `atlas::boundary` | Boundary cell types and `ToroidalBoundary` |
| `atlas::virt` | Virtual addressing types |
| `atlas::categorical` | Categorical execution system |
| `atlas::primitives` | Low-level types (re-export of `atlas_primitives`) |
| `atlas::runtime` | Runtime execution (re-export of `atlas_runtime`) |

### Import Patterns

```rust
// Most users: prelude gives you everything common
use atlas::prelude::*;

// Specific modules
use atlas::fusion::{SIGMOID_MAP, apply_class_map};
use atlas::boundary::ToroidalBoundary;
use atlas::constants::BOUNDARY_SIZE;

// Advanced: direct crate access
use atlas::primitives::{Page, Byte, Cell, Res96};
use atlas::runtime::{ScalarBackend, ResCRT};
```

---

## See Also

- [PRIMITIVES_API.md](PRIMITIVES_API.md) - Low-level SIMD primitives for custom kernels
- [CATEGORICAL_ARCHITECTURE.md](CATEGORICAL_ARCHITECTURE.md) - Categorical execution design
- [CONSERVATION_LAWS.md](CONSERVATION_LAWS.md) - Budget conservation system
- [QUTYPES.md](QUTYPES.md) - QuTypes algebraic system
- [BACKEND_GUIDE.md](BACKEND_GUIDE.md) - Implementing custom backends
- [TRACING.md](TRACING.md) - Structured logging configuration
