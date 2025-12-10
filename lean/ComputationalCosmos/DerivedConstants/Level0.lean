import ComputationalCosmos.Foundation.Axioms

/-!
# DerivedConstants.Level0

Level 0 constants: The two axiomatic values.
These are the ONLY assumed values in the entire system.

## Constants
- `L0.triality` = 3 (from Axioms)
- `L0.octonionDim` = 8 (from Axioms)

## References
- Document 1: The Primitives, Part III
-/

namespace ComputationalCosmos.DerivedConstants

/-- Classification of how a constant is justified -/
inductive NecessityLevel where
  | axiomatic   -- Cannot be derived (only 3 and 8)
  | derived     -- Follows directly from axioms via arithmetic
  | computed    -- Follows from derived constants
  | emergent    -- Follows from structural theorems (e.g., Burnside)
  deriving DecidableEq, Repr

namespace L0

/-- Triality = 3 -/
def triality : Nat := Foundation.triality

/-- Octonion dimension = 8 -/
def octonionDim : Nat := Foundation.octonionDim

theorem triality_val : triality = 3 := rfl
theorem octonionDim_val : octonionDim = 8 := rfl

def triality_necessity : NecessityLevel := .axiomatic
def octonionDim_necessity : NecessityLevel := .axiomatic

theorem triality_pos : triality > 0 := by decide
theorem octonionDim_pos : octonionDim > 0 := by decide
theorem product_eq_24 : triality * octonionDim = 24 := by decide

def constants : List Nat := [triality, octonionDim]
theorem constants_vals : constants = [3, 8] := rfl

end L0

end ComputationalCosmos.DerivedConstants
