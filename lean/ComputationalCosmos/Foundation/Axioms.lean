/-!
# Foundation.Axioms

The TWO irreducible axioms of the Computational Cosmos.
Everything else in the entire formalization derives from these.

## The Two Axioms

1. **Triality** = 3
   The S₃ outer automorphism of Spin(8), arising from the unique
   symmetric Y-shaped Dynkin diagram D₄.

2. **Octonion Dimension** = 8
   The dimension of the octonions 𝕆, the largest non-associative
   normed division algebra.

## References
- Document 1: The Primitives, Part III
- Document 4: The Triality Envelope, Part I
-/

namespace ComputationalCosmos.Foundation

/-!
## Axiom 1: Triality
-/

/-- The triality number: order of the outer automorphism group of Spin(8) -/
def triality : Nat := 3

/-- FFI export: triality as UInt64 for Rust interop -/
@[export lean_triality]
def trialityFFI (_ : Unit) : UInt64 := 3

/-- Triality equals 3 by definition -/
theorem triality_eq : triality = 3 := rfl

/-- Triality is positive -/
theorem triality_pos : triality > 0 := by decide

/-!
## Axiom 2: Octonion Dimension
-/

/-- The octonion dimension: the dimension of the largest normed division algebra -/
def octonionDim : Nat := 8

/-- FFI export: octonionDim as UInt64 for Rust interop -/
@[export lean_octonionDim]
def octonionDimFFI (_ : Unit) : UInt64 := 8

/-- Octonion dimension equals 8 by definition -/
theorem octonionDim_eq : octonionDim = 8 := rfl

/-- Octonion dimension is positive -/
theorem octonionDim_pos : octonionDim > 0 := by decide

/-!
## The Two Axioms Together
-/

/-- The axiom pair (triality, octonionDim) -/
def axiomPair : Nat × Nat := (triality, octonionDim)

/-- The axiom pair is exactly (3, 8) -/
theorem axiomPair_eq : axiomPair = (3, 8) := rfl

/-- Product of the axioms gives central charge -/
theorem axiom_product : triality * octonionDim = 24 := by decide

end ComputationalCosmos.Foundation
