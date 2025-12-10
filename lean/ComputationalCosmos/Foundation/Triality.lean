import ComputationalCosmos.Foundation.Basic
import ComputationalCosmos.Foundation.Axioms

/-!
# Foundation.Triality

The Triality Index type {V, S, C} representing the three
8-dimensional irreducible representations of Spin(8).

## References
- Document 1: The Primitives, Part I (Triality Index)
- Document 4: The Triality Envelope, Part I
-/

namespace ComputationalCosmos.Foundation

/--
The three triality indices corresponding to the three
8-dimensional irreducible representations of Spin(8).
-/
inductive TrialityIndex : Type where
  | V : TrialityIndex  -- Vector (8ᵥ)
  | S : TrialityIndex  -- Spinor (8ₛ)
  | C : TrialityIndex  -- Co-spinor (8ᶜ)
  deriving DecidableEq, Repr, Inhabited

namespace TrialityIndex

/-- All triality indices as a list -/
def all : List TrialityIndex := [V, S, C]

/-- Every triality index is in the list -/
theorem all_complete (t : TrialityIndex) : t ∈ all := by
  cases t <;> decide

/-- The list has no duplicates -/
theorem all_nodup : all.Nodup := by
  decide

/-- TrialityIndex is a finite type with exactly 3 elements -/
instance instFintype : Fintype TrialityIndex where
  elems := all
  complete := all_complete
  nodup := all_nodup

/-- The cardinality of TrialityIndex equals triality (= 3) -/
theorem card_eq_triality : Fintype.card TrialityIndex = triality := by
  native_decide

/-- The cardinality of TrialityIndex is exactly 3 -/
theorem card_eq_three : Fintype.card TrialityIndex = 3 := by
  native_decide

/-!
## S₃ Action on Triality Indices
-/

/-- Cyclic permutation: V → S → C → V -/
def cycle : TrialityIndex → TrialityIndex
  | V => S
  | S => C
  | C => V

/-- Transposition: swap S and C, fix V -/
def swap : TrialityIndex → TrialityIndex
  | V => V
  | S => C
  | C => S

/-- Cycle has order 3 -/
theorem cycle_order_three (t : TrialityIndex) :
    cycle (cycle (cycle t)) = t := by
  cases t <;> rfl

/-- Swap is an involution -/
theorem swap_involution (t : TrialityIndex) :
    swap (swap t) = t := by
  cases t <;> rfl

/-!
## Sector Decomposition
-/

/-- Convert triality index to sector number (0, 1, or 2) -/
def toSectorNum : TrialityIndex → Nat
  | V => 0
  | S => 1
  | C => 2

/-- Convert sector number to triality index -/
def ofSectorNum : Nat → Option TrialityIndex
  | 0 => some V
  | 1 => some S
  | 2 => some C
  | _ => none

/-- Round-trip property -/
theorem ofSectorNum_toSectorNum (t : TrialityIndex) :
    ofSectorNum (toSectorNum t) = some t := by
  cases t <;> rfl

/-!
## Connection to 8-Dimensional Representations
-/

/-- Each triality index corresponds to an 8-dimensional representation -/
def repDimension : TrialityIndex → Nat := fun _ => octonionDim

/-- All representation dimensions equal 8 -/
theorem repDimension_eq_eight (t : TrialityIndex) :
    repDimension t = 8 := rfl

/-- Total dimension: 3 × 8 = 24 (central charge) -/
theorem total_dimension :
    repDimension V + repDimension S + repDimension C = 24 := by
  native_decide

end TrialityIndex

end ComputationalCosmos.Foundation
