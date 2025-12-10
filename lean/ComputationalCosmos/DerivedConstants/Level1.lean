import ComputationalCosmos.DerivedConstants.Level0
import ComputationalCosmos.Foundation.Basic

/-!
# DerivedConstants.Level1

Level 1 constants: First derivatives from the two axioms.

## Constants
- `L1.centralCharge` = 24 = 3 × 8

## References
- Document 1: The Primitives, Part III
-/

namespace ComputationalCosmos.DerivedConstants

namespace L1

open L0

/-- Central charge: product of the two axioms -/
def centralCharge : Nat := L0.triality * L0.octonionDim

/-- FFI export: centralCharge as UInt64 for Rust interop -/
@[export lean_centralCharge]
def centralChargeFFI (_ : Unit) : UInt64 := 24

theorem centralCharge_val : centralCharge = 24 := by decide

def centralCharge_necessity : NecessityLevel := .derived

theorem centralCharge_pos : centralCharge > 0 := by decide
theorem centralCharge_factorial : centralCharge = Foundation.factorial 4 := by native_decide

def constants : List Nat := [centralCharge]
theorem constants_vals : constants = [24] := rfl

end L1

end ComputationalCosmos.DerivedConstants
