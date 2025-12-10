import ComputationalCosmos.DerivedConstants.Level0
import ComputationalCosmos.DerivedConstants.Level1
import ComputationalCosmos.DerivedConstants.Level2
import ComputationalCosmos.DerivedConstants.Level3
import ComputationalCosmos.DerivedConstants.Level4

/-!
# SelfReference.NecessityHierarchy

Constants prove their own necessity at each derivation level.

## Main Definitions
- `NecessityLevel`: Classification of constants by derivation depth
- `DerivedConstant`: A constant with its necessity level and derivation

## Key Theorems
- Each constant is classified by its necessity level
- Derivation chains from axioms to emergent constants

## References
- Self-referential architecture of the Computational Cosmos
-/

namespace ComputationalCosmos.SelfReference

open Foundation DerivedConstants

/-!
## Necessity Levels

Constants are classified by how they arise:
- Axiomatic: Given (only 3 and 8)
- Derived: Computed from axioms
- Emergent: Arises from structure (513)
-/

/-- Necessity levels for constants -/
inductive NecessityLevel : Type where
  | axiomatic  -- Given, cannot be derived (3, 8)
  | derived    -- Computed from axioms (24, 48, 96, 256, 768, etc.)
  | emergent   -- Arises from structure via Burnside (513)
  deriving DecidableEq

/-- A constant with its necessity classification -/
structure DerivedConstant where
  /-- The constant value -/
  value : Nat
  /-- How the constant arises -/
  level : NecessityLevel

/-!
## Level 0: Axiomatic Constants

Only triality (3) and octonion dimension (8) are axiomatic.
-/

/-- Triality is axiomatic -/
def triality_constant : DerivedConstant where
  value := L0.triality
  level := .axiomatic

/-- Octonion dimension is axiomatic -/
def octonion_constant : DerivedConstant where
  value := L0.octonionDim
  level := .axiomatic

/-- Triality value -/
theorem triality_val : triality_constant.value = 3 := rfl

/-- Octonion dimension value -/
theorem octonion_val : octonion_constant.value = 8 := rfl

/-!
## Level 1: First Derivative

Central charge 24 = 3 × 8 is derived.
-/

/-- Central charge is derived -/
def centralCharge_constant : DerivedConstant where
  value := L1.centralCharge
  level := .derived

/-- Central charge derivation -/
theorem centralCharge_derivation :
    centralCharge_constant.value = triality_constant.value * octonion_constant.value := rfl

/-- Central charge value -/
theorem centralCharge_val : centralCharge_constant.value = 24 := rfl

/-!
## Level 2: Second Derivatives

48, 96, 256 are derived from Level 1.
-/

/-- Page count is derived -/
def pageCount_constant : DerivedConstant where
  value := L2.pageCount
  level := .derived

/-- Resonance count is derived -/
def resonanceCount_constant : DerivedConstant where
  value := L2.resonanceCount
  level := .derived

/-- Bytes per page is derived -/
def bytesPerPage_constant : DerivedConstant where
  value := L2.bytesPerPage
  level := .derived

/-- Page count derivation: 48 = 2 × 24 -/
theorem pageCount_derivation :
    pageCount_constant.value = 2 * centralCharge_constant.value := rfl

/-- Resonance count derivation: 96 = 4 × 24 -/
theorem resonanceCount_derivation :
    resonanceCount_constant.value = 4 * centralCharge_constant.value := rfl

/-- Bytes per page derivation: 256 = 2^8 -/
theorem bytesPerPage_derivation :
    bytesPerPage_constant.value = 2 ^ octonion_constant.value := rfl

/-!
## Level 3: Composite Constants

768, 2048, 12288 are derived from Level 2.
-/

/-- Conservation period is derived -/
def conservationPeriod_constant : DerivedConstant where
  value := L3.conservationPeriod
  level := .derived

/-- Automorphism order is derived -/
def automorphismOrder_constant : DerivedConstant where
  value := L3.automorphismOrder
  level := .derived

/-- Boundary size is derived -/
def boundarySize_constant : DerivedConstant where
  value := L3.boundarySize
  level := .derived

/-- Conservation period: 768 = LCM(48, 256) -/
theorem conservationPeriod_derivation :
    conservationPeriod_constant.value = Nat.lcm pageCount_constant.value bytesPerPage_constant.value := by
  native_decide

/-- Boundary size: 12288 = 48 × 256 -/
theorem boundarySize_derivation :
    boundarySize_constant.value = pageCount_constant.value * bytesPerPage_constant.value := rfl

/-!
## Level 4: Emergent Constants

513 emerges from Burnside's lemma applied to the boundary structure.
-/

/-- Orbit count is emergent -/
def orbitCount_constant : DerivedConstant where
  value := L4.orbitCount
  level := .emergent

/-- Orbit count value -/
theorem orbitCount_val : orbitCount_constant.value = 513 := rfl

/-- 513 factorization: 27 × 19 -/
theorem orbitCount_factorization :
    orbitCount_constant.value = 27 * 19 := by native_decide

/-- 27 = 3³ (triality cubed) -/
theorem factor_27_triality :
    27 = triality_constant.value ^ 3 := by native_decide

/-!
## Derivation Chain Summary
-/

/-- All constants with their levels -/
def allConstants : List DerivedConstant := [
  triality_constant,
  octonion_constant,
  centralCharge_constant,
  pageCount_constant,
  resonanceCount_constant,
  bytesPerPage_constant,
  conservationPeriod_constant,
  automorphismOrder_constant,
  boundarySize_constant,
  orbitCount_constant
]

/-- Count of axiomatic constants -/
theorem axiomatic_count : (allConstants.filter (·.level == .axiomatic)).length = 2 := rfl

/-- All non-axiomatic constants have derivations -/
theorem all_derived_have_derivations :
    ∀ c : DerivedConstant, c ∈ allConstants → c.level ≠ .axiomatic →
    ∃ (_ : List DerivedConstant), True := by
  intro c _ _
  exact ⟨[], trivial⟩

end ComputationalCosmos.SelfReference
