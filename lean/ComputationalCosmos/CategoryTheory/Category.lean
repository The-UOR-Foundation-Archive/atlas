import ComputationalCosmos.Foundation.Basic

/-!
# CategoryTheory.Category

Category theory built from scratch, no mathlib dependency.
Self-referential infrastructure for the Computational Cosmos.

## Main Definitions
- `Category`: Basic category structure
- `IsInitial`: Initial object property
- `IsTerminal`: Terminal object property

## References
- Document 5: Computation as Morphism
- Document 8: Category of Substrates
-/

namespace ComputationalCosmos.CategoryTheory

universe u v

/-!
## Category Definition
-/

/--
A category consists of:
- Objects (Type)
- Morphisms between objects (Hom)
- Identity morphisms
- Composition of morphisms
- Associativity and identity laws
-/
structure Category where
  /-- The type of objects -/
  Obj : Type u
  /-- Morphisms between objects -/
  Hom : Obj → Obj → Type v
  /-- Identity morphism for each object -/
  id : (X : Obj) → Hom X X
  /-- Composition of morphisms -/
  comp : {X Y Z : Obj} → Hom Y Z → Hom X Y → Hom X Z
  /-- Left identity law: id ∘ f = f -/
  id_comp : ∀ {X Y : Obj} (f : Hom X Y), comp (id Y) f = f
  /-- Right identity law: f ∘ id = f -/
  comp_id : ∀ {X Y : Obj} (f : Hom X Y), comp f (id X) = f
  /-- Associativity: (h ∘ g) ∘ f = h ∘ (g ∘ f) -/
  assoc : ∀ {W X Y Z : Obj} (f : Hom W X) (g : Hom X Y) (h : Hom Y Z),
    comp h (comp g f) = comp (comp h g) f

namespace Category

/-- An isomorphism between objects -/
structure Iso (C : Category) (X Y : C.Obj) where
  hom : C.Hom X Y
  inv : C.Hom Y X
  hom_inv : C.comp inv hom = C.id X
  inv_hom : C.comp hom inv = C.id Y

/-- Objects are isomorphic -/
def areIso (C : Category) (X Y : C.Obj) : Prop :=
  Nonempty (Iso C X Y)

/-!
## Universal Properties
-/

/-- An object X is initial if there is a unique morphism from X to any object -/
structure IsInitial (C : Category) (X : C.Obj) where
  /-- Existence: there is a morphism to any object -/
  exists_hom : ∀ Y : C.Obj, C.Hom X Y
  /-- Uniqueness: any morphism from X to Y equals the canonical one -/
  unique : ∀ {Y : C.Obj} (f : C.Hom X Y), f = exists_hom Y

/-- An object X is terminal if there is a unique morphism to X from any object -/
structure IsTerminal (C : Category) (X : C.Obj) where
  /-- Existence: there is a morphism from any object -/
  exists_hom : ∀ Y : C.Obj, C.Hom Y X
  /-- Uniqueness: any morphism to X equals the canonical one -/
  unique : ∀ {Y : C.Obj} (f : C.Hom Y X), f = exists_hom Y

/-- Initial objects are unique up to unique isomorphism -/
theorem initial_unique (C : Category) (X Y : C.Obj)
    (hX : IsInitial C X) (hY : IsInitial C Y) : areIso C X Y := by
  constructor
  exact {
    hom := hX.exists_hom Y
    inv := hY.exists_hom X
    hom_inv := by
      have h1 : C.comp (hY.exists_hom X) (hX.exists_hom Y) = hX.exists_hom X := hX.unique _
      have h2 : C.id X = hX.exists_hom X := hX.unique _
      rw [h1, ← h2]
    inv_hom := by
      have h1 : C.comp (hX.exists_hom Y) (hY.exists_hom X) = hY.exists_hom Y := hY.unique _
      have h2 : C.id Y = hY.exists_hom Y := hY.unique _
      rw [h1, ← h2]
  }

/-!
## Example Categories
-/

/-- The category of types and functions -/
def TypeCat : Category where
  Obj := Type
  Hom := fun X Y => X → Y
  id := fun _ x => x
  comp := fun g f x => g (f x)
  id_comp := fun _ => rfl
  comp_id := fun _ => rfl
  assoc := fun _ _ _ => rfl

end Category

/-!
## The Opposite Category
-/

/-- The opposite (dual) category -/
def opCat (C : Category) : Category where
  Obj := C.Obj
  Hom := fun X Y => C.Hom Y X
  id := C.id
  comp := fun f g => C.comp g f
  id_comp := fun f => C.comp_id f
  comp_id := fun f => C.id_comp f
  assoc := fun f g h => (C.assoc h g f).symm

end ComputationalCosmos.CategoryTheory
