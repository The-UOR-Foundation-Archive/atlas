import ComputationalCosmos.CategoryTheory.Category

/-!
# CategoryTheory.Functor

Functors and natural transformations built from scratch.

## Main Definitions
- `Functor`: Structure-preserving map between categories
- `NatTrans`: Natural transformation between functors

## References
- Document 5: Computation as Morphism
- Document 7: The Operators L, R, κ
-/

namespace ComputationalCosmos.CategoryTheory

universe u₁ v₁ u₂ v₂

/-!
## Functor Definition
-/

/--
A functor F : C → D consists of:
- Object map: C.Obj → D.Obj
- Morphism map: C.Hom X Y → D.Hom (F X) (F Y)
- Preservation of identity and composition
-/
structure Functor (C : Category.{u₁, v₁}) (D : Category.{u₂, v₂}) where
  /-- Object mapping -/
  obj : C.Obj → D.Obj
  /-- Morphism mapping -/
  map : {X Y : C.Obj} → C.Hom X Y → D.Hom (obj X) (obj Y)
  /-- Preserves identity morphisms -/
  map_id : ∀ X : C.Obj, map (C.id X) = D.id (obj X)
  /-- Preserves composition -/
  map_comp : ∀ {X Y Z : C.Obj} (f : C.Hom X Y) (g : C.Hom Y Z),
    map (C.comp g f) = D.comp (map g) (map f)

namespace Functor

/-- The identity functor -/
def idFunctor (C : Category) : Functor C C where
  obj := fun x => x
  map := fun f => f
  map_id := fun _ => rfl
  map_comp := fun _ _ => rfl

/-- Composition of functors -/
def comp {C D E : Category} (G : Functor D E) (F : Functor C D) : Functor C E where
  obj := fun x => G.obj (F.obj x)
  map := fun f => G.map (F.map f)
  map_id := fun X => by
    show G.map (F.map (C.id X)) = E.id (G.obj (F.obj X))
    rw [F.map_id, G.map_id]
  map_comp := fun f g => by
    show G.map (F.map (C.comp g f)) = E.comp (G.map (F.map g)) (G.map (F.map f))
    rw [F.map_comp, G.map_comp]

end Functor

/-!
## Natural Transformation
-/

/--
A natural transformation η : F ⟹ G consists of:
- Component morphisms η_X : F(X) → G(X) for each object X
- Naturality condition: G(f) ∘ η_X = η_Y ∘ F(f)
-/
structure NatTrans {C D : Category} (F G : Functor C D) where
  /-- Component at object X -/
  app : (X : C.Obj) → D.Hom (F.obj X) (G.obj X)
  /-- Naturality square commutes -/
  naturality : ∀ {X Y : C.Obj} (f : C.Hom X Y),
    D.comp (G.map f) (app X) = D.comp (app Y) (F.map f)

namespace NatTrans

/-- Identity natural transformation -/
def idNat {C D : Category} (F : Functor C D) : NatTrans F F where
  app := fun X => D.id (F.obj X)
  naturality := fun f => by
    rw [D.id_comp, D.comp_id]

/-- Vertical composition of natural transformations -/
def vcomp {C D : Category} {F G H : Functor C D}
    (η : NatTrans F G) (θ : NatTrans G H) : NatTrans F H where
  app := fun X => D.comp (θ.app X) (η.app X)
  naturality := fun {X Y} f => by
    calc D.comp (H.map f) (D.comp (θ.app X) (η.app X))
        = D.comp (D.comp (H.map f) (θ.app X)) (η.app X) := by rw [D.assoc]
      _ = D.comp (D.comp (θ.app Y) (G.map f)) (η.app X) := by rw [θ.naturality]
      _ = D.comp (θ.app Y) (D.comp (G.map f) (η.app X)) := by rw [← D.assoc]
      _ = D.comp (θ.app Y) (D.comp (η.app Y) (F.map f)) := by rw [η.naturality]
      _ = D.comp (D.comp (θ.app Y) (η.app Y)) (F.map f) := by rw [D.assoc]

end NatTrans

/-!
## Natural Isomorphism
-/

/-- A natural isomorphism is a natural transformation with an inverse -/
structure NatIso {C D : Category} (F G : Functor C D) where
  /-- Forward transformation -/
  hom : NatTrans F G
  /-- Inverse transformation -/
  inv : NatTrans G F
  /-- Left inverse -/
  hom_inv : ∀ X, D.comp (inv.app X) (hom.app X) = D.id (F.obj X)
  /-- Right inverse -/
  inv_hom : ∀ X, D.comp (hom.app X) (inv.app X) = D.id (G.obj X)

end ComputationalCosmos.CategoryTheory
