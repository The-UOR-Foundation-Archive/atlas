# Changelog

All notable changes to this project will be documented in this file.

The format is based on [Keep a Changelog](https://keepachangelog.com/en/1.0.0/),
and this project adheres to [Semantic Versioning](https://semver.org/spec/v2.0.0.html).

## [Unreleased]

### Added
- Integrated Computational Cosmos LaTeX specifications (12 documents, ~22,700 lines)
  - doc01-primitives: The atomic computational units
  - doc02-boundary: 12,288-cell toroidal lattice structure
  - doc03-resonance: 96-valued resonance logic system
  - doc04-triality: 2-categorical triality envelope
  - doc05-computation: Categorical semantics of computation
  - doc06-conservation: 768-cycle conservation theorem
  - doc07-operators: Adjoint lifting and restriction operators
  - doc08-substrates: Category of substrates and Atlas initiality
  - doc09-holographic: Bulk-boundary holographic structure
  - doc10-ptchiral: PT-chiral duality and enantiomorphic structure
  - doc11-modalities: Seven fundamental computational modalities
  - doc12-constants: Physical constants derivation

- Integrated Computational Cosmos Lean4 formalization (28 modules, ~5,361 lines)
  - Foundation: Axiomatic basis (TRIALITY=3, OCTONION_DIM=8)
  - DerivedConstants: All constants derived from two axioms
  - CategoryTheory: Category structures built from scratch
  - GroupTheory: Burnside's lemma application yielding 513 orbits
  - Tier1: Primitives, boundary, resonance, triality envelope
  - Tier2: Morphisms, conservation, operators, substrates
  - Tier3: Holographic structures, PT-chiral duality, modalities
  - SelfReference: Necessity hierarchy, uniqueness, completeness proofs

- Atlas Rust implementation (7 crates, ~10,350 lines)
  - atlas-core: Core types and 12,288-cell toroidal boundary (~1,500 lines)
  - atlas-runtime: Zero-copy execution engine with SIMD support (~5,300 lines)
  - atlas-graph: Operation graph construction and tiling (~800 lines)
  - atlas-compile: Graph-to-mutation compiler with optimizations (~400 lines)
  - atlas-macros: Procedural macros for operation builders (~400 lines)
  - atlas-codegen: Lean4→Rust code generator (~1,000 lines)
  - atlas-api: High-level unified API (~950 lines)

- GitHub Actions CI for polyglot builds
  - Rust: check, format, clippy, test (3 platforms), docs, deny
  - Lean4: verification and testing
  - LaTeX: build all 12 documents, upload PDFs as artifacts

- Release workflow for publishing
  - LaTeX PDFs attached to GitHub releases
  - Rust crates published to crates.io

- DevContainer configuration
  - Rust toolchain (nightly)
  - Lean4 via elan
  - LaTeX distribution (TeX Live)
  - GitHub CLI (gh)
  - Pre-configured VS Code extensions

- Comprehensive benchmarks
  - CRT operations performance
  - Paging executor I/O benchmarks
  - Parallel sector execution benchmarks

### Changed
- Repository structure: flat organization with `lean/`, `latex/`, `crates/`
- Package naming: cosmos-* → atlas-* for all Rust crates
- Workspace dependencies: consolidated and optimized
- Git hooks: extended with Lean verification option
- Documentation: updated for polyglot repository

### Technical Details

**From Two Axioms to 513 Orbits:**

The Computational Cosmos derives all structure from:
```lean
axiom TRIALITY : Nat := 3
axiom OCTONION_DIM : Nat := 8
```

Derivation chain:
- Level 0 (Axiomatic): 3, 8
- Level 1 (Arithmetic): 24 = 3 × 8 = 4!
- Level 2 (Geometric): 48 = 2 × 24, 96 = 4 × 24, 256 = 2^8
- Level 3 (Composite): 768 = LCM(48, 256), 2048 = 2^11, 12288 = 48 × 256
- Level 4 (Emergent): 513 = 3^3 × 19 (via Burnside's lemma)

**Atlas Architecture:**

- Zero-copy execution: All operations mutate boundary in-place
- Conservation preservation: Automatic budget tracking with compensator cells
- CRT optimization: Resonance values decomposed as ℤ/96 ≅ ℤ/32 × ℤ/3
- SIMD vectorization: mod-32 and mod-3 operations parallelized
- Virtual addressing: Paged execution for operations exceeding boundary size
- Parallel execution: Sector-based partitioning along triality (V, S, C)

## [0.1.0] - 2025-12-10

### Added
- Initial repository setup from template
- Rust workspace configuration
- GitHub Actions CI/CD
- Git hooks for code quality
- DevContainer support
- Documentation structure
