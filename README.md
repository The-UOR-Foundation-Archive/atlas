# Atlas: Computational Cosmos Implementation

A polyglot repository containing the Computational Cosmos framework:
- **LaTeX**: Formal mathematical specifications (12 documents)
- **Lean4**: Verified proofs and formalization
- **Rust**: Atlas computational substrate implementation

## Overview

The Computational Cosmos is a mathematical framework built from two irreducible axioms:
- **Triality = 3** (Spin(8) outer automorphism order)
- **Octonion dimension = 8**

From these axioms, all other constants are uniquely derived, culminating in **513 orbits** under group action via Burnside's lemma.

Atlas is the Rust implementation providing a zero-copy, conservation-preserving computational substrate operating on a **12,288-cell toroidal boundary**.

## Repository Structure

```
├── lean/              # Lean4 formalization (~5,400 lines)
│   ├── ComputationalCosmos/
│   │   ├── Foundation/        # Axioms and basic types
│   │   ├── DerivedConstants/  # Constants derived from axioms
│   │   ├── CategoryTheory/    # Category structures
│   │   ├── GroupTheory/       # Burnside's lemma, 513 orbits
│   │   ├── Tier1/             # Primitives and boundary
│   │   ├── Tier2/             # Morphisms and operators
│   │   └── Tier3/             # Holographic structures
│   ├── lakefile.lean
│   └── lean-toolchain         # Lean 4.13.0
│
├── latex/             # LaTeX specifications (~22,700 lines)
│   ├── doc01-primitives/      # The atomic units
│   ├── doc02-boundary/        # 12,288-cell lattice
│   ├── doc03-resonance/       # 96-valued logic
│   ├── doc04-triality/        # 2-categorical source
│   ├── doc05-computation/     # Categorical semantics
│   ├── doc06-conservation/    # 768-cycle theorem
│   ├── doc07-operators/       # Adjoint structure
│   ├── doc08-substrates/      # Atlas initiality
│   ├── doc09-holographic/     # Bulk-boundary duality
│   ├── doc10-ptchiral/        # Enantiomorphic structure
│   ├── doc11-modalities/      # Seven fundamental aspects
│   └── doc12-constants/       # Physical constants
│
├── crates/            # Rust implementation (~10,400 lines)
│   ├── atlas-core/            # Types, constants, boundary (1,500 lines)
│   ├── atlas-runtime/         # Execution engine, SIMD (5,300 lines)
│   ├── atlas-graph/           # Operation graphs (800 lines)
│   ├── atlas-compile/         # Graph compiler (400 lines)
│   ├── atlas-macros/          # Procedural macros (400 lines)
│   ├── atlas-codegen/         # Lean→Rust generator (1,000 lines)
│   └── atlas-api/             # High-level API (950 lines)
│
├── benches/           # Criterion benchmarks
├── tests/             # Integration tests
└── docs/              # Project documentation
```

## Quick Start

### Prerequisites

**For Building and Running:**
- **Rust**: See `rust-toolchain.toml` (nightly)
- **No Lean4 required**: Atlas uses pure Rust at runtime (no FFI overhead)

**For Lean Development (optional):**
- **Lean4 Toolchain**: Only needed if modifying `.lean` sources or running CI verification
  ```bash
  curl https://raw.githubusercontent.com/leanprover/elan/master/elan-init.sh -sSf | sh
  ```

**For LaTeX (optional):**
- **LaTeX**: TeX Live or equivalent distribution

### Building

#### Quick Build (No Lean4 Required)

Atlas uses pure Rust for execution - no Lean4 FFI at runtime:

```bash
# Using Makefile (recommended)
make build          # Build all workspace crates
make test           # Run all tests
make help           # Show all available targets

# Or using cargo directly
cargo build --workspace
cargo test --workspace --lib
```

**Lean4 Integration:** Rust constants are formally verified in CI to match Lean4 proofs, but FFI is not used at runtime. This provides formal correctness guarantees while maintaining zero FFI overhead and supporting all platforms (CPU, CUDA, WASM, WebGPU).

#### Development Workflow

**Rust:**
```bash
make build          # Build all crates
make test           # Run tests
make fmt            # Format code
make clippy         # Run linter
make clean          # Clean artifacts
```

**Lean4 Development** (only if modifying `.lean` sources):
```bash
# Edit Lean sources in lean/
vim lean/ComputationalCosmos/Foundation/Axioms.lean

# Rebuild C files (if you changed Lean code structure)
make lean-rebuild

# Regenerate Rust constants from Lean4
make codegen

# Test that everything works
cargo test --workspace

# Optional: Verify constants match Lean4 locally
make codegen-check

# Review and commit changes
git diff lean/ crates/atlas-primitives/
git add lean/ crates/atlas-primitives/ crates/atlas-lean-ffi/lean_generated/
git commit -m "feat: update Lean formalization and regenerate constants"
```

CI automatically verifies that Rust constants match Lean4 proofs using `make codegen-check`.

**Lean4 Formalization** (verification only):
```bash
cd lean
lake build          # Build Lean proofs
lake test           # Run Lean tests
```

**LaTeX Documentation:**
```bash
cd latex
make all            # Builds all 12 documents
make tier1          # Builds foundation docs (1-4)
make tier2          # Builds foundation + semantics (1-8)
make tier3          # Builds all documents (1-12)
```

### Makefile Targets

| Target | Description |
|--------|-------------|
| `make build` | Build all workspace crates (uses pre-generated C files) |
| `make test` | Run all tests |
| `make fmt` | Format all code |
| `make clippy` | Run clippy linter |
| `make clean` | Clean build artifacts |
| **Lean4 FFI Targets** | |
| `make lean-rebuild` | Rebuild C files from Lean sources (requires Lean4) |
| `make lean-check` | Verify pre-generated files are current (CI use) |
| `make lean-clean` | Clean Lean build artifacts |
| **Codegen Targets** | |
| `make codegen` | Regenerate Rust constants from Lean4 (requires Lean4) |
| `make codegen-check` | Verify Rust constants match Lean4 (CI use) |
| `make help` | Show all available targets |

### Development with just

Using [just](https://github.com/casey/just) (optional):
```bash
just build-all    # Build all components (Rust + Lean + LaTeX)
just test-all     # Test all components
just clean-all    # Clean all build artifacts
just verify       # Format, lint, and test everything
```

## Architecture

### The Two Axioms

```lean
axiom TRIALITY : Nat := 3
axiom OCTONION_DIM : Nat := 8
```

### Derived Constants

From these two axioms, all other constants are **uniquely derived**:

| Constant | Value | Derivation |
|----------|-------|------------|
| Central Charge | 24 | 3 × 8 = 4! |
| Page Count | 48 | 2 × 24 |
| Resonance Count | 96 | 4 × 24 = 32 × 3 |
| Bytes per Page | 256 | 2^8 |
| Conservation Period | 768 | LCM(48, 256) = 3 × 256 |
| Automorphism Order | 2048 | 2^11 |
| Boundary Size | 12,288 | 48 × 256 = 3 × 2^12 |
| Orbit Count | 513 | 3^3 × 19 (via Burnside's lemma) |

### Atlas Implementation

Atlas provides:
- **Zero-copy execution**: In-place boundary mutations
- **Conservation verification**: Automatic budget tracking
- **SIMD optimization**: CRT-based vectorization (mod 32 × mod 3)
- **Virtual addressing**: Paged execution for large tensors
- **Parallel execution**: Sector-based (triality) partitioning

### Multi-Platform Backend Support

**Atlas v1.0 introduces platform-agnostic execution** through the `ComputeBackend` trait, enabling zero-cost abstraction across CPU, GPU, and WebAssembly.

#### Available Backends

1. **ScalarBackend** (always available)
   - 100% portable reference implementation
   - Works on all platforms (no SIMD required)
   - Ideal for testing, validation, and non-SIMD platforms
   ```rust
   use atlas_runtime::{Executor, ScalarBackend};
   let executor = Executor::new();  // Uses ScalarBackend by default
   ```

2. **InlineAvx2Backend** (x86_64 only, requires AVX2)
   - High-performance SIMD backend (16× CRT lanes, 32× packed lanes)
   - Provides 10-20× speedup vs ScalarBackend for large arrays
   - Requires AVX2 CPU feature (Intel Haswell+ / AMD Excavator+)
   ```rust
   #[cfg(target_arch = "x86_64")]
   use atlas_runtime::InlineAvx2Backend;

   let executor = Executor::with_backend(InlineAvx2Backend);
   ```

3. **Future Backends** (Phase 4+)
   - `hologram-backend-cpu`: AVX-512, NEON (ARM), runtime detection
   - `hologram-backend-cuda`: NVIDIA GPU acceleration
   - `hologram-backend-wasm`: WebAssembly SIMD128

#### Choosing a Backend

**For most users:**
```rust
// Default (portable, works everywhere)
use atlas_runtime::Executor;
let executor = Executor::new();
```

**For x86_64 production (maximum performance):**
```rust
#[cfg(target_arch = "x86_64")]
use atlas_runtime::{Executor, InlineAvx2Backend};

#[cfg(target_arch = "x86_64")]
let executor = Executor::with_backend(InlineAvx2Backend);

#[cfg(not(target_arch = "x86_64"))]
let executor = Executor::new();  // Fallback to ScalarBackend
```

**Performance comparison:**
```bash
# Run the backend benchmark
cargo run --release --example benchmark_backends

# Expected results (x86_64 with AVX2):
# - ScalarBackend: baseline
# - InlineAvx2Backend: 10-20× faster for large arrays
```

### Tracing & Observability

Atlas emits structured tracing events for monitoring and debugging:

```rust
use tracing_subscriber::{fmt, EnvFilter};

fn main() {
    // Initialize tracing subscriber
    tracing_subscriber::fmt()
        .with_env_filter(EnvFilter::from_default_env())
        .init();

    // Your Atlas code...
    let cosmos = atlas::Cosmos::new();
}
```

Control verbosity with the `RUST_LOG` environment variable:
```bash
RUST_LOG=info cargo run              # High-level events
RUST_LOG=atlas_runtime=debug         # Debug runtime only
RUST_LOG=trace                       # Full detail (verbose)
```

For detailed configuration options, integration examples, and performance considerations, see [docs/TRACING.md](docs/TRACING.md).

#### Learn More

- **Architecture Overview**: [docs/BACKEND_ARCHITECTURE.md](docs/BACKEND_ARCHITECTURE.md)
- **Custom Backends**: [docs/CUSTOM_BACKEND.md](docs/CUSTOM_BACKEND.md)
- **Examples**:
  - [examples/custom_backend.rs](examples/custom_backend.rs) - Implement your own backend
  - [examples/benchmark_backends.rs](examples/benchmark_backends.rs) - Compare performance
- **Migration Guide**: See [docs/KNOWN_ISSUES.md](docs/KNOWN_ISSUES.md) for v0.x → v1.0 migration

### Code Generation

The `atlas-codegen` tool extracts verified constants and types from Lean4:

```bash
cd crates/atlas-codegen
cargo run -- --lean-path ../../lean --output ../atlas-core/src/generated
```

Generated code is checked into git and updated manually after Lean changes.

## Documentation

### LaTeX Specifications

12 documents organized in 3 tiers:

**Tier I: Foundations (docs 1-4)**
- Primitives, Boundary, Resonance, Triality

**Tier II: Semantics (docs 5-8)**
- Computation, Conservation, Operators, Substrates

**Tier III: Architecture (docs 9-12)**
- Holographic, PT-Chiral, Modalities, Physical Constants

PDFs are built via GitHub Actions and published as release artifacts.

### Lean4 Proofs

All mathematical structures are formally verified:
- Axiomatic foundations
- Constant derivations
- Category theory laws
- Burnside's lemma application
- Uniqueness and completeness proofs

### Rust API Documentation

```bash
cargo doc --open
```

## Testing

### Rust Tests
```bash
cargo test --workspace           # All tests
cargo test --workspace --doc     # Doc tests
cargo bench                       # Benchmarks
```

### Lean4 Verification
```bash
cd lean
lake build    # Verify all proofs
lake test     # Run test suite
```

### LaTeX Build
```bash
cd latex
make all      # Compile all 12 documents
```

## Contributing

See [CONTRIBUTING.md](docs/CONTRIBUTING.md) for:
- Setup instructions
- Code generation workflow
- Testing requirements
- Pull request checklist
- Coding guidelines ([CLAUDE.md](CLAUDE.md))

## License

Licensed under either of:

- Apache License, Version 2.0 ([LICENSE-APACHE](LICENSE-APACHE))
- MIT license ([LICENSE-MIT](LICENSE-MIT))

at your option.

## Citation

If you use this work in your research, please cite:

```bibtex
@software{atlas2025,
  title = {Atlas: Computational Cosmos Implementation},
  author = {UOR Foundation},
  year = {2025},
  url = {https://github.com/UOR-Foundation/atlas},
  note = {LaTeX specifications, Lean4 proofs, and Rust implementation}
}
```

## Acknowledgments

The Computational Cosmos framework demonstrates that complex mathematical structures can emerge from minimal axioms through rigorous derivation.
