import Lake
open Lake DSL

/-!
# Computational Cosmos - Lake Build Configuration

A completely self-referential Lean4 formalization of the Computational Cosmos.
NO external dependencies (no mathlib). Everything derives from two axioms.

## Philosophy
"Nothing is arbitrary—everything is necessary."

## The Two Irreducible Axioms
1. Triality = 3 (S₃ outer automorphism of Spin(8))
2. Octonion Dimension = 8 (non-associative division algebra)
-/

package computationalCosmos where
  -- COMPLETELY SELF-CONTAINED
  -- No mathlib, no external dependencies
  leanOptions := #[
    ⟨`pp.unicode.fun, true⟩,
    ⟨`autoImplicit, false⟩,
    ⟨`relaxedAutoImplicit, false⟩
  ]

@[default_target]
lean_lib ComputationalCosmos where
  roots := #[`ComputationalCosmos]
  globs := #[.submodules `ComputationalCosmos]

-- Test library
lean_lib Test where
  roots := #[`Test]
  globs := #[.submodules `Test]
