# Categorical Computer Architecture

This document describes the mathematical foundations of Atlas as a **Categorical Computer** - a computational model based on the normed division algebras and their symmetries.

## Table of Contents

1. [The Two Axioms](#the-two-axioms)
2. [Derived Constants](#derived-constants)
3. [Category Structure](#category-structure)
4. [The Computation Functor](#the-computation-functor)
5. [L/R/κ Pipeline](#lrκ-pipeline)
6. [Conservation Laws](#conservation-laws)
7. [QuTypes (Algebraic Types)](#qutypes-algebraic-types)
8. [Relationship to Backends](#relationship-to-backends)

---

## The Two Axioms

The entire Atlas system derives from exactly **two irreducible axioms**:

### Axiom 1: Triality (T = 3)

```
T = 3 = |Out(Spin(8))|
```

**Mathematical Source:** The outer automorphism group of Spin(8) has order 3, arising from the unique Y-shaped Dynkin diagram D₄.

**Physical Interpretation:** The three generations of matter (electron, muon, tau) in the Standard Model.

**Computational Role:** Enables triality-based parallelism with three independent sectors (V, S, C).

### Axiom 2: Octonion Dimension (O = 8)

```
O = 8 = dim(𝕆)
```

**Mathematical Source:** The octonions are the largest normed division algebra (Hurwitz's theorem: dimensions 1, 2, 4, 8 only).

**Physical Interpretation:** The 8 transverse dimensions of superstring theory (10 - 2 = 8).

**Computational Role:** Defines the "bus width" of the categorical computer.

### Axiom Pair

```lean
def axiomPair : Nat × Nat := (3, 8)
theorem axiomPair_eq : axiomPair = (3, 8) := rfl
```

---

## Derived Constants

All constants are mathematically derived from T and O with no arbitrary choices.

### Level 1: Central Charge

```
c = T × O = 3 × 8 = 24
```

**Significance:** The central charge of the Monster moonshine module. Appears in the bosonic string critical dimension (26 = 24 + 2).

### Level 2: Structural Constants

| Constant | Formula | Value | Meaning |
|----------|---------|-------|---------|
| **Pages** | 2 × c | 48 | Toroidal boundary page count |
| **Bytes** | 2^O | 256 | Cells per page |
| **Resonance** | 4 × c | 96 | State count (ℤ/96ℤ) |

**Key Identity:** Resonance = 96 = 32 × 3 = 2^5 × T

This factorization enables the CRT decomposition: ℤ/96ℤ ≅ ℤ/32ℤ × ℤ/3ℤ

### Level 3: Boundary Structure

| Constant | Formula | Value | Meaning |
|----------|---------|-------|---------|
| **Boundary Size** | Pages × Bytes | 12,288 | Total cells |
| **Sector Size** | Boundary / T | 4,096 | Cells per triality sector |
| **Conservation Period** | LCM(48, 256) | 768 | C768 cycle length |

### Level 4: Atlas Structure

| Constant | Formula | Value | Meaning |
|----------|---------|-------|---------|
| **Orbit Count** | 27 × 19 | 513 | Distinct orbits under automorphisms |
| **Jordan Dimension** | T^T | 27 | J₃(𝕆) Jordan algebra |
| **Griess Dimension** | 16 × 12,288 + 276 | 196,884 | Monster representation |

### Derivation Tree

```
TRIALITY=3, OCTONION_DIM=8
    │
    ├── CENTRAL_CHARGE = 3 × 8 = 24
    │       │
    │       ├── RESONANCE_COUNT = 4 × 24 = 96
    │       │       │
    │       │       └── CRT: 96 = 32 × 3
    │       │
    │       └── PAGE_COUNT = 2 × 24 = 48
    │
    ├── BYTES_PER_PAGE = 2^8 = 256
    │
    └── BOUNDARY_SIZE = 48 × 256 = 12,288
            │
            └── CELLS_PER_SECTOR = 12,288 / 3 = 4,096
```

---

## Category Structure

Atlas implements a categorical model of computation with the following structure:

### The Program Category (Prog)

**Objects:** Program states (configurations of the 12,288-cell boundary)

```rust
pub struct ProgState {
    boundary: ToroidalBoundary,  // 12,288 cells, each in ℤ/96ℤ
    cached_budget: Option<i64>,
}
```

**Morphisms:** Elementary operations (budget-preserving mutations)

```rust
pub enum ProgMor {
    Id,                          // Identity morphism
    CellMutation(CellMutation),  // Single cell change
    Composite(Vec<CellMutation>), // Sequence of changes
    Conserved(ConservedOp),      // Guaranteed budget-neutral
}
```

**Identity:** The no-op morphism

**Composition:** Sequential application of morphisms

```rust
impl ProgMor {
    fn compose(&self, other: &ProgMor) -> ProgMor;
}
```

### The Atlas Category (Atlas)

**Objects:** 513 orbits (equivalence classes of boundary states under automorphisms)

```rust
pub struct AtlasObj(u32);  // index in 0..513
```

**Morphisms:** Orbit transitions

```rust
pub struct AtlasMor {
    source: AtlasObj,
    target: AtlasObj,
    idx: usize,
}
```

### Category Laws (Verified in Lean4)

```lean
-- Identity
theorem id_comp : comp (ProgMor.id X) f = f := rfl
theorem comp_id : comp f (ProgMor.id Y) = f := rfl

-- Associativity
theorem assoc : comp h (comp g f) = comp (comp h g) f := rfl
```

---

## The Computation Functor

The **Computation Functor** F: Prog → Atlas maps program execution to orbit traversal.

### Object Mapping

```rust
// F(state) = orbit
fn map_obj(state: &ProgState) -> AtlasObj {
    state.orbit()  // Computes orbit from boundary configuration
}
```

The orbit is computed from a **configuration signature**:
```
signature = Σ (resonance[i] × position_weight[i]) mod 513
```

### Morphism Mapping

```rust
// F(morphism) = atlas_morphism
fn map_mor(mor: &ProgMor, source: &ProgState, target: &ProgState) -> AtlasMor {
    AtlasMor {
        source: map_obj(source),
        target: map_obj(target),
        idx: mor.step_index(),
    }
}
```

### Functor Laws (Verified in Lean4)

```lean
-- Preserves identity
theorem preserves_id (X : ProgState) :
    F.map_mor (ProgMor.id X) = AtlasMor.id (F.map_obj X)

-- Preserves composition
theorem preserves_comp (f g : ProgMor) :
    F.map_mor (comp g f) = AtlasMor.comp (F.map_mor g) (F.map_mor f)
```

---

## L/R/κ Pipeline

Three operators connect the boundary to the higher-dimensional Griess algebra.

### L: Lift Operator (Boundary → Griess)

Embeds boundary cells into 196,884-dimensional space.

```rust
pub struct LiftOp;

impl LiftOp {
    /// Holographic lift: Cell → Fin(196884)
    pub fn lift(cell: Cell) -> usize {
        // Boundary sector [0, 12288)
        cell.page.value() as usize * 256 + cell.byte.value() as usize
    }
}
```

**Mathematical Meaning:** The boundary is the "holographic screen" encoding bulk information.

### R: Restrict Operator (Griess → Boundary)

Projects bulk states back to the boundary.

```rust
pub struct RestrictOp;

impl RestrictOp {
    /// Holographic restriction: Fin(196884) → Cell
    pub fn restrict(idx: usize) -> Cell {
        if idx < 12_288 {
            // Direct boundary sector
            Cell::from_index(idx)
        } else if idx < 49_152 {
            // Triality extension layers
            Cell::from_index((idx - 12_288) % 12_288)
        } else if idx < 196_608 {
            // Octonion extension layers
            Cell::from_index((idx - 49_152) % 12_288)
        } else {
            // Correction sector (C(24,2) = 276 elements)
            Cell::from_coords(0, 0)
        }
    }
}
```

### κ: Crush Operator (Res96 → Bool)

Collapses superposition to boolean.

```rust
/// The crush operator κ: Res96 → Bool
/// Uniquely determined by budget preservation
pub fn kappa(r: Res96) -> bool {
    r.value() < 48  // r.crush()
}
```

**Properties:**
- Preserves budget sign: positive budget → true, negative budget → false
- Fixed points: κ(0) = true, κ(48) = false (both have zero budget)

### Adjunction

L and R form an adjunction: L ⊣ R

```lean
-- L ∘ R = id on boundary (for indices < 12288)
theorem L_R_identity (cell : Cell) :
    RestrictOp.restrict (LiftOp.lift cell) = cell
```

---

## Conservation Laws

### Total Budget Invariant

The **total budget** is conserved under all valid program execution:

```
Total Budget = Σ budgetInt(cell[i]) = constant
```

Where:
```rust
fn budgetInt(r: Res96) -> i64 {
    if r.value() < 48 { r.value() as i64 }
    else { r.value() as i64 - 96 }
}
```

**Range:** -47 ≤ budgetInt(r) ≤ 47

### Mirror Symmetry

```
mirror(r) = 96 - r
budgetInt(mirror(r)) = -budgetInt(r)
```

The 96 resonance values decompose into:
- 2 fixed points: r=0 (budget 0), r=48 (budget 0)
- 47 mirror pairs: (r, 96-r) with opposite budgets

### C768 Periodicity

For valid computation paths of 768+ steps:

```
C768 = Σ flux(t) for t ∈ [0, 767] = 0
```

Where `flux(t) = budget(state[t+1]) - budget(state[t])`

**Significance:** 768 = LCM(48, 256) is the period of the boundary torus.

### Compensator Region

Cells [12000, 12287] are reserved for budget compensation.

```rust
pub struct CompensatedOp<O> {
    op: O,
    compensator1: Cell,  // Must be in [12000, 12287]
    compensator2: Cell,
}
```

---

## QuTypes (Algebraic Types)

The categorical computer supports four algebraic types derived from division algebras.

### The Four Types

| Type | Symbol | Weight | Properties | Division Algebra |
|------|--------|--------|------------|------------------|
| Complex | ℂ | 2 | Commutative, Associative | ℂ |
| Quaternion | ℍ | 4 | Non-commutative, Associative | ℍ |
| Pariah | P | 6 | Sporadic (Bridge state) | - |
| Octonion | 𝕆 | 8 | Non-commutative, Non-associative | 𝕆 |

### Transition Algebra

Programs are elements of the **Transition Algebra**:

```
𝒜 = ℤ[ℂ, ℍ, P, 𝕆]
```

A "program" is a polynomial: `f = αℂ + βℍ + γP + δ𝕆`

### Weight Homomorphism

The **weight homomorphism** compiles types to integers:

```
w: 𝒜 → 2ℤ≥0
w(αℂ + βℍ + γP + δ𝕆) = 2α + 4β + 6γ + 8δ
```

### Integration with Res96

QuType weights map to even resonance values:
- Weight 2 (ℂ): states 0-23
- Weight 4 (ℍ): states 24-47
- Weight 6 (P): states 48-71 (crosses mirror boundary)
- Weight 8 (𝕆): states 72-95

### CRT Representation

```rust
const QUTYPE_CRT: [QuTypeCRT; 4] = [
    QuTypeCRT { r32: 2, r3: 2 },  // Complex: 2 mod 32, 2 mod 3
    QuTypeCRT { r32: 4, r3: 1 },  // Quaternion: 4 mod 32, 1 mod 3
    QuTypeCRT { r32: 6, r3: 0 },  // Pariah: 6 mod 32, 0 mod 3
    QuTypeCRT { r32: 8, r3: 2 },  // Octonion: 8 mod 32, 2 mod 3
];
```

---

## Relationship to Backends

The categorical model is **abstract** and **pure**. Hardware-specific optimization is delegated to backends.

### Separation of Concerns

| Layer | Responsibility | Hardware-Specific? |
|-------|----------------|-------------------|
| **Categorical Model** | Mathematical semantics | ❌ Never |
| **Program Representation** | Instruction encoding | ❌ Never |
| **CategoricalExecutor** | Execution interface | ❌ Trait only |
| **AtlasBackend** | SIMD/GPU primitives | ✅ Backend implements |

### Key Principle: No Fallbacks

**All computation is categorical.** There are no non-categorical fallbacks:
- No IEEE floating-point in execution paths
- No approximations or shortcuts
- All values live in ℤ/96ℤ (Res96)
- FusedOps must produce identical results to sequential execution

### See Also

- [BACKEND_ARCHITECTURE.md](BACKEND_ARCHITECTURE.md) - Hardware backend details
- [BACKEND_GUIDE.md](BACKEND_GUIDE.md) - Implementing custom backends
- [CONSERVATION_LAWS.md](CONSERVATION_LAWS.md) - Detailed conservation proofs
- [QUTYPES.md](QUTYPES.md) - QuType specification

---

## References

### Lean4 Formalization

- `lean/ComputationalCosmos/Foundation/Axioms.lean` - The two axioms
- `lean/ComputationalCosmos/Tier2/Morphism.lean` - Category definitions
- `lean/ComputationalCosmos/Tier2/Operators.lean` - L/R/κ pipeline
- `lean/ComputationalCosmos/Tier2/Conservation.lean` - Conservation proofs

### External Documentation

- `external/categorical-computation.md` - Theoretical specification
- `external/categorical-computer.md` - Computational model
- `external/categorical-physics.md` - Physical interpretation
- `external/categorical-substrate.md` - Ontological foundations

---

**Last Updated:** Phase 0 (Documentation)
**Status:** Specification document
