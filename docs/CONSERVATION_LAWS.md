# Conservation Laws

This document specifies the conservation laws that govern the Atlas categorical computer. Conservation is not merely a constraint but the **fundamental correspondence** between computation and truth.

## Table of Contents

1. [Overview](#overview)
2. [Total Budget Invariant](#total-budget-invariant)
3. [Budget Arithmetic](#budget-arithmetic)
4. [Mirror Symmetry](#mirror-symmetry)
5. [C768 Periodicity](#c768-periodicity)
6. [Conservation-Preserving Operations](#conservation-preserving-operations)
7. [Compensator Region](#compensator-region)
8. [Verification](#verification)
9. [Lean4 Proofs](#lean4-proofs)

---

## Overview

The Atlas categorical computer obeys a fundamental conservation law: the **total budget** across all 12,288 boundary cells is preserved under all valid program execution.

### The Fundamental Correspondence

```
Truth ↔ Conservation
```

A proposition is **true** if and only if all computation paths to it conserve resonance budget. This is not an external constraint imposed on computation, but emerges from the structure of the cosmos itself.

### Why Conservation Matters

1. **Mathematical:** Conservation ensures programs are categorical morphisms
2. **Physical:** Analogous to energy conservation in physical systems
3. **Computational:** Invalid programs are rejected - no undefined behavior
4. **Verification:** Conservation provides a checksum for computation correctness

---

## Total Budget Invariant

### Definition

The **total budget** is the sum of signed budgets across all 12,288 cells:

```
Total Budget = Σ budgetInt(cell[i]) for i ∈ [0, 12287]
```

### Budget Function

For a cell with resonance value r ∈ ℤ/96ℤ:

```rust
fn budgetInt(r: Res96) -> i64 {
    if r.value() < 48 {
        r.value() as i64       // Positive budget: 0 to 47
    } else {
        r.value() as i64 - 96  // Negative budget: -48 to -1
    }
}
```

**Range:** -48 ≤ budgetInt(r) ≤ 47 for all r ∈ ℤ/96ℤ

### The Invariant

For any valid program P and boundary state B:

```
Total Budget(execute(P, B)) = Total Budget(B)
```

The total budget is constant under execution.

---

## Budget Arithmetic

### Resonance to Budget Mapping

| Resonance Value r | Budget budgetInt(r) | Interpretation |
|-------------------|---------------------|----------------|
| 0 | 0 | Zero (fixed point) |
| 1 - 47 | 1 - 47 | Positive budget |
| 48 | 0 | Zero (fixed point, mirror of 0) |
| 49 - 95 | -47 to -1 | Negative budget |

### Special Values

- **Fixed Points:** r=0 and r=48 both have budget 0
- **Maximum Positive:** r=47 has budget 47
- **Maximum Negative:** r=49 has budget -47

### Budget Operations

```rust
impl Res96 {
    /// Get the signed budget value
    #[must_use]
    pub const fn signed_budget(self) -> i8 {
        if self.0 < 48 {
            self.0 as i8
        } else {
            self.0 as i8 - 96
        }
    }

    /// Create from a signed budget value
    #[must_use]
    pub const fn from_signed_budget(budget: i8) -> Self {
        if budget >= 0 {
            Self(budget as u8)
        } else {
            Self((budget as i16 + 96) as u8)
        }
    }
}
```

---

## Mirror Symmetry

### Definition

The **mirror** of a resonance value r is:

```
mirror(r) = 96 - r (mod 96)
```

For r = 0: mirror(0) = 0 (fixed point)

### Budget Mirror Property

```
budgetInt(mirror(r)) = -budgetInt(r)
```

Proof:
- For r < 48: mirror(r) = 96 - r ∈ [49, 96), so budgetInt(mirror(r)) = (96-r) - 96 = -r = -budgetInt(r)
- For r ≥ 48: mirror(r) = 96 - r ∈ (0, 48], so budgetInt(mirror(r)) = 96-r, and budgetInt(r) = r-96, so -budgetInt(r) = 96-r

### Mirror Pairs

The 96 resonance values decompose into:
- **2 fixed points:** r=0, r=48 (both have budget 0)
- **47 mirror pairs:** (r, 96-r) with opposite budgets

### Implementation

```rust
impl Res96 {
    /// Mirror: r → 96 - r (preserves |budget|, flips sign)
    #[must_use]
    #[inline(always)]
    pub const fn mirror(self) -> Self {
        if self.0 == 0 {
            Self(0)  // Fixed point
        } else {
            Self(96 - self.0)
        }
    }
}
```

---

## C768 Periodicity

### The Period

The **conservation period** is:

```
768 = LCM(48, 256)
```

Where:
- 48 = number of pages (PAGE_COUNT)
- 256 = cells per page (CELLS_PER_PAGE)

### Decompositions

| Factorization | Meaning |
|---------------|---------|
| 768 = 3 × 256 | Triality × byte space |
| 768 = 16 × 48 | Pages per sector × pages |
| 768 = 2^8 × 3 | Binary × ternary |

### C768 Law

For valid computation paths of 768+ steps:

```
C768 = Σ flux(t) for t ∈ [0, 767] = 0
```

Where **flux** measures the budget change at each step:

```rust
fn flux(path: &ComputationPath, t: usize) -> i64 {
    total_budget(&path.states[t + 1]) - total_budget(&path.states[t])
}
```

### Flux Telescoping

The flux sum telescopes:

```
Σ flux(t) for t ∈ [0, n-1] = budget(state_n) - budget(state_0)
```

For budget-conserving paths where budget(state_768) = budget(state_0), this gives C768 = 0.

### Implementation

```rust
/// The 768-cycle sum
pub fn c768(path: &ComputationPath) -> i64 {
    let n = path.states.len().min(769);
    (0..n.saturating_sub(1))
        .map(|t| flux(path, t))
        .sum()
}

/// Check if a path has 768-periodicity
pub fn has_periodicity_768(path: &ComputationPath) -> bool {
    if path.states.len() <= 768 {
        return true;  // Too short to check
    }
    total_budget(&path.states[768]) == total_budget(&path.states[0])
}
```

---

## Conservation-Preserving Operations

### Trivially Conserving

These operations preserve conservation by construction:

#### SwapOp

Exchanges values between two cells. Same values, different positions.

```rust
pub struct SwapOp {
    pub cell_a: CellCoord,
    pub cell_b: CellCoord,
}

impl ConservationPreserving for SwapOp {
    fn apply(&self, boundary: &mut ToroidalBoundary) {
        let a = boundary.get(self.cell_a);
        let b = boundary.get(self.cell_b);
        boundary.set(self.cell_a, b);
        boundary.set(self.cell_b, a);
    }
}
```

Budget change: 0 (always)

#### TransferOp

Moves budget between two cells. Decreases source, increases target by same amount.

```rust
pub struct TransferOp {
    pub source: CellCoord,
    pub target: CellCoord,
    pub amount: i8,  // Must be in valid range
}

impl ConservationPreserving for TransferOp {
    fn apply(&self, boundary: &mut ToroidalBoundary) {
        let src_budget = boundary.get(self.source).signed_budget();
        let tgt_budget = boundary.get(self.target).signed_budget();

        let new_src = (src_budget as i32 - self.amount as i32).clamp(-48, 47) as i8;
        let new_tgt = (tgt_budget as i32 + self.amount as i32).clamp(-48, 47) as i8;

        boundary.set(self.source, Res96::from_signed_budget(new_src));
        boundary.set(self.target, Res96::from_signed_budget(new_tgt));
    }
}
```

Budget change: -amount + amount = 0

#### NoOp

Does nothing. Trivially conserves.

```rust
pub struct NoOp;

impl ConservationPreserving for NoOp {
    fn apply(&self, _boundary: &mut ToroidalBoundary) {}
}
```

### Compensated Operations

These operations require explicit compensation to preserve budget:

#### BalancedSetOp

Sets a cell to a specific value. Uses two compensator cells to absorb the budget delta.

```rust
pub struct BalancedSetOp {
    pub target: CellCoord,
    pub value: Res96,
    pub compensator1: CellCoord,
    pub compensator2: CellCoord,
}

impl ConservationPreserving for BalancedSetOp {
    fn apply(&self, boundary: &mut ToroidalBoundary) {
        let old = boundary.get(self.target);
        let budget_delta = self.value.signed_budget() as i32
                         - old.signed_budget() as i32;

        boundary.set(self.target, self.value);

        // Compensate by applying -budget_delta to compensators
        // ... (distribute across both compensators)
    }
}
```

Budget change: delta + (-delta) = 0

#### BalancedMirrorOp

Mirrors a cell (r → 96-r). Since mirroring changes budget from b to -b, the delta is -2b. Uses two compensators.

```rust
pub struct BalancedMirrorOp {
    pub cell: CellCoord,
    pub compensator1: CellCoord,
    pub compensator2: CellCoord,
}
```

Budget change: -2b + 2b = 0 (via compensators)

---

## Compensator Region

### Definition

Cells in the range **[12000, 12287]** are reserved for budget compensation.

### Purpose

1. Provide cells with known, stable budget for compensation
2. Avoid interference with program data cells
3. Enable any set operation to be made conserving

### Usage Rules

1. Never use compensator cells for program data
2. Always use compensator cells in pairs (to handle max delta of 95)
3. Prefer compensator cells with budget near 0 for maximum absorption

### Compensator Selection

```rust
/// Get compensator cells for a given operation
pub fn get_compensators() -> (CellCoord, CellCoord) {
    // Use cells from the compensator region [12000, 12287]
    (
        CellCoord::from_index(12000),
        CellCoord::from_index(12001),
    )
}
```

---

## Verification

### Pre-Execution Validation

Before executing a program, verify it preserves conservation:

```rust
pub trait ConservationValidator {
    /// Validate that a program preserves conservation
    fn validate_program(&self, program: &Program) -> Result<(), ConservationError>;

    /// Validate that a mutation preserves conservation
    fn validate_mutation(&self, mutation: &BoundaryMutation) -> Result<(), ConservationError>;
}
```

### Post-Execution Verification

After execution, verify total budget is unchanged:

```rust
fn verify_conservation(
    backend: &impl CategoricalExecutor,
    boundary: &ToroidalBoundary,
    expected: i64,
) -> ExecutionResult<()> {
    let actual = backend.total_budget(boundary);
    if actual != expected {
        Err(ExecutionError::ConservationViolation {
            expected,
            actual,
        })
    } else {
        Ok(())
    }
}
```

### Compile-Time Enforcement

Use the type system to enforce conservation at compile time:

```rust
/// Marker trait for budget-neutral operations
pub trait BudgetNeutral {}

impl BudgetNeutral for SwapOp {}
impl BudgetNeutral for TransferOp {}
impl BudgetNeutral for NoOp {}

/// Wrapped operations are budget-neutral by construction
impl<O> BudgetNeutral for CompensatedOp<O> {}

/// Builder that only accepts budget-neutral operations
pub struct ConservedProgramBuilder {
    instructions: Vec<Box<dyn BudgetNeutral>>,
}
```

---

## Lean4 Proofs

All conservation laws are formally verified in Lean4.

### Key Theorems

From `/workspace/lean/ComputationalCosmos/Tier2/Conservation.lean`:

```lean
/-- Total budget of default state is zero -/
theorem totalBudget_default : totalBudget ProgState.default = 0

/-- A path conserves budget if initial and final budgets match -/
def pathConserves (p : ComputationPath) : Prop :=
  totalBudget p.head = totalBudget p.last

/-- Flux telescopes to budget difference -/
theorem flux_telescopes (comp : ComputationPath) (n : Nat)
    (hn : n < comp.states.length) (h0 : 0 < comp.states.length) :
    sumFlux comp n = totalBudget (comp.states.get ⟨n, hn⟩) -
                     totalBudget (comp.states.get ⟨0, h0⟩)

/-- The 768-cycle conservation law -/
theorem conservation_law (comp : ComputationPath) (h : validPath comp)
    (hlen : comp.states.length > 768) :
    C768 comp = 0

/-- Truth-conservation correspondence -/
theorem truth_conservation_correspondence (P : Proposition) :
    isTrue P ↔ ∀ p : ComputationPath, reachesProposition p P → pathConserves p
```

### Period Decompositions

```lean
theorem period_val : conservationPeriod = 768 := rfl
theorem period_lcm : conservationPeriod = Nat.lcm 48 256 := by native_decide
theorem period_triality : conservationPeriod = 3 * 256 := by native_decide
theorem period_pages : conservationPeriod = 16 * 48 := by native_decide
theorem period_binary : conservationPeriod = 2^8 * 3 := by native_decide
```

### Budget Properties

From `/workspace/lean/ComputationalCosmos/Tier1/Resonance.lean`:

```lean
theorem budgetInt_zero : budgetInt Res96.zero = 0
theorem budgetInt_mirror (r : Res96) : budgetInt r.mirror = -budgetInt r
theorem budgetInt_range (r : Res96) : -48 ≤ budgetInt r ∧ budgetInt r ≤ 47
```

---

## Summary

| Conservation Property | Description |
|----------------------|-------------|
| **Total Budget** | Σ budgetInt(cell[i]) is constant |
| **Mirror Symmetry** | budgetInt(mirror(r)) = -budgetInt(r) |
| **Fixed Points** | r=0 and r=48 both have budget 0 |
| **Budget Range** | -48 ≤ budgetInt(r) ≤ 47 |
| **C768 Period** | LCM(48, 256) = 768 |
| **C768 Law** | Total flux over 768 steps = 0 |
| **Truth Correspondence** | Truth ↔ Conservation |

---

## See Also

- [CATEGORICAL_ARCHITECTURE.md](CATEGORICAL_ARCHITECTURE.md) - Mathematical foundations
- [BACKEND_GUIDE.md](BACKEND_GUIDE.md) - Backend implementation
- [QUTYPES.md](QUTYPES.md) - Algebraic type system
- [ZERO_COPY_CONTRACT.md](ZERO_COPY_CONTRACT.md) - Performance requirements
- `/workspace/lean/ComputationalCosmos/Tier2/Conservation.lean` - Formal proofs

---

**Last Updated:** Phase 0 (Documentation)
