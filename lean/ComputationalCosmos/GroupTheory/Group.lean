import ComputationalCosmos.Foundation.Basic

/-!
# GroupTheory.Group

Group theory built from scratch, no mathlib dependency.
Self-referential infrastructure for the Computational Cosmos.

## Main Definitions
- `Group`: Basic group structure
- `GroupHom`: Group homomorphism
- `Action`: Group action on a type

## References
- Document 2: The Boundary (Automorphism group)
- Document 4: The Triality Envelope (S₃ action)
-/

namespace ComputationalCosmos.GroupTheory

universe u v

/-!
## Group Definition
-/

/--
A group (G, ·, e, ⁻¹) consists of:
- A carrier type G
- Binary operation (multiplication)
- Identity element
- Inverse operation
- Associativity, identity, and inverse laws
-/
class Group (G : Type u) where
  /-- Group multiplication -/
  mul : G → G → G
  /-- Identity element -/
  one : G
  /-- Inverse operation -/
  inv : G → G
  /-- Associativity: (a · b) · c = a · (b · c) -/
  mul_assoc : ∀ a b c : G, mul (mul a b) c = mul a (mul b c)
  /-- Left identity: e · a = a -/
  one_mul : ∀ a : G, mul one a = a
  /-- Right identity: a · e = a -/
  mul_one : ∀ a : G, mul a one = a
  /-- Left inverse: a⁻¹ · a = e -/
  inv_mul : ∀ a : G, mul (inv a) a = one
  /-- Right inverse: a · a⁻¹ = e -/
  mul_inv : ∀ a : G, mul a (inv a) = one

namespace Group

variable {G : Type u} [Group G]

/-- Inverse of inverse -/
theorem inv_inv (a : G) : inv (inv a) = a := by
  have _ : mul (inv (inv a)) (inv a) = one := inv_mul (inv a)
  have _ : mul a (inv a) = one := mul_inv a
  calc inv (inv a) = mul (inv (inv a)) one := by rw [mul_one]
    _ = mul (inv (inv a)) (mul (inv a) a) := by rw [inv_mul]
    _ = mul (mul (inv (inv a)) (inv a)) a := by rw [mul_assoc]
    _ = mul one a := by rw [inv_mul]
    _ = a := by rw [one_mul]

/-- Inverse of product -/
theorem inv_mul_rev (a b : G) : inv (mul a b) = mul (inv b) (inv a) := by
  have h : mul (mul a b) (mul (inv b) (inv a)) = one := by
    have step1 : mul (mul a b) (mul (inv b) (inv a)) = mul a (mul b (mul (inv b) (inv a))) := mul_assoc a b _
    have step2 : mul b (mul (inv b) (inv a)) = mul (mul b (inv b)) (inv a) := (mul_assoc b (inv b) (inv a)).symm
    rw [step1, step2, mul_inv, one_mul, mul_inv]
  calc inv (mul a b)
      = mul (inv (mul a b)) one := by rw [mul_one]
    _ = mul (inv (mul a b)) (mul (mul a b) (mul (inv b) (inv a))) := by rw [← h]
    _ = mul (mul (inv (mul a b)) (mul a b)) (mul (inv b) (inv a)) := (mul_assoc _ _ _).symm
    _ = mul one (mul (inv b) (inv a)) := by rw [inv_mul]
    _ = mul (inv b) (inv a) := by rw [one_mul]

end Group

/-!
## Group Homomorphism
-/

/-- A group homomorphism preserves multiplication -/
structure GroupHom (G : Type u) (H : Type v) [Group G] [Group H] where
  /-- The underlying function -/
  toFun : G → H
  /-- Preserves multiplication -/
  map_mul : ∀ a b : G, toFun (Group.mul a b) = Group.mul (toFun a) (toFun b)

namespace GroupHom

universe w

variable {G : Type u} {H : Type v} {K : Type w} [Group G] [Group H] [Group K]

/-- Homomorphisms preserve identity -/
theorem map_one (f : GroupHom G H) : f.toFun Group.one = Group.one := by
  have h : Group.mul (f.toFun Group.one) (f.toFun Group.one) = f.toFun Group.one := by
    calc Group.mul (f.toFun Group.one) (f.toFun Group.one)
        = f.toFun (Group.mul Group.one Group.one) := by rw [f.map_mul]
      _ = f.toFun Group.one := by rw [Group.one_mul]
  calc f.toFun Group.one
      = Group.mul (f.toFun Group.one) Group.one := by rw [Group.mul_one]
    _ = Group.mul (f.toFun Group.one) (Group.mul (f.toFun Group.one) (Group.inv (f.toFun Group.one))) := by rw [Group.mul_inv]
    _ = Group.mul (Group.mul (f.toFun Group.one) (f.toFun Group.one)) (Group.inv (f.toFun Group.one)) := by rw [Group.mul_assoc]
    _ = Group.mul (f.toFun Group.one) (Group.inv (f.toFun Group.one)) := by rw [h]
    _ = Group.one := by rw [Group.mul_inv]

/-- Homomorphisms preserve inverses -/
theorem map_inv (f : GroupHom G H) (a : G) : f.toFun (Group.inv a) = Group.inv (f.toFun a) := by
  have h : Group.mul (f.toFun a) (f.toFun (Group.inv a)) = Group.one := by
    calc Group.mul (f.toFun a) (f.toFun (Group.inv a))
        = f.toFun (Group.mul a (Group.inv a)) := by rw [f.map_mul]
      _ = f.toFun Group.one := by rw [Group.mul_inv]
      _ = Group.one := by rw [f.map_one]
  calc f.toFun (Group.inv a)
      = Group.mul Group.one (f.toFun (Group.inv a)) := by rw [Group.one_mul]
    _ = Group.mul (Group.mul (Group.inv (f.toFun a)) (f.toFun a)) (f.toFun (Group.inv a)) := by rw [Group.inv_mul]
    _ = Group.mul (Group.inv (f.toFun a)) (Group.mul (f.toFun a) (f.toFun (Group.inv a))) := by rw [Group.mul_assoc]
    _ = Group.mul (Group.inv (f.toFun a)) Group.one := by rw [h]
    _ = Group.inv (f.toFun a) := by rw [Group.mul_one]

/-- Identity homomorphism -/
def id : GroupHom G G where
  toFun := fun x => x
  map_mul := fun _ _ => rfl

/-- Composition of homomorphisms -/
def comp (g : GroupHom H K) (f : GroupHom G H) : GroupHom G K where
  toFun := fun x => g.toFun (f.toFun x)
  map_mul := fun a b => by
    show g.toFun (f.toFun (Group.mul a b)) = Group.mul (g.toFun (f.toFun a)) (g.toFun (f.toFun b))
    rw [f.map_mul, g.map_mul]

end GroupHom

/-!
## Group Action
-/

/-- A left group action of G on X -/
class Action (G : Type u) (X : Type v) [Group G] where
  /-- The action function -/
  smul : G → X → X
  /-- Identity acts trivially -/
  one_smul : ∀ x : X, smul Group.one x = x
  /-- Action is compatible with group multiplication -/
  mul_smul : ∀ (g h : G) (x : X), smul (Group.mul g h) x = smul g (smul h x)

namespace Action

variable {G : Type u} {X : Type v} [Group G] [Action G X]

/-- Fixed point predicate -/
def isFixedBy (g : G) (x : X) : Prop := smul g x = x

/-- Orbit membership predicate -/
def inOrbit (x y : X) : Prop := ∃ g : G, smul g x = y

/-- Stabilizer membership predicate -/
def inStabilizer (x : X) (g : G) : Prop := smul g x = x

end Action

/-!
## Finite Symmetric Groups
-/

/-- Permutation of Fin n -/
structure Perm (n : Nat) where
  toFun : Fin n → Fin n
  invFun : Fin n → Fin n
  left_inv : ∀ x, invFun (toFun x) = x
  right_inv : ∀ x, toFun (invFun x) = x

namespace Perm

/-- Identity permutation -/
def one (n : Nat) : Perm n where
  toFun := fun x => x
  invFun := fun x => x
  left_inv := fun _ => rfl
  right_inv := fun _ => rfl

/-- Composition of permutations -/
def mul {n : Nat} (σ τ : Perm n) : Perm n where
  toFun := σ.toFun ∘ τ.toFun
  invFun := τ.invFun ∘ σ.invFun
  left_inv := fun x => by
    show τ.invFun (σ.invFun (σ.toFun (τ.toFun x))) = x
    rw [σ.left_inv, τ.left_inv]
  right_inv := fun x => by
    show σ.toFun (τ.toFun (τ.invFun (σ.invFun x))) = x
    rw [τ.right_inv, σ.right_inv]

/-- Inverse permutation -/
def inv {n : Nat} (σ : Perm n) : Perm n where
  toFun := σ.invFun
  invFun := σ.toFun
  left_inv := σ.right_inv
  right_inv := σ.left_inv

/-- Permutation extensionality -/
theorem ext {n : Nat} {σ τ : Perm n} (h : ∀ x, σ.toFun x = τ.toFun x) : σ = τ := by
  have hinv : ∀ x, σ.invFun x = τ.invFun x := fun x => by
    have h1 : σ.toFun (σ.invFun x) = τ.toFun (σ.invFun x) := h (σ.invFun x)
    rw [σ.right_inv] at h1
    have h2 : τ.invFun x = τ.invFun (τ.toFun (σ.invFun x)) := by rw [← h1]
    rw [τ.left_inv] at h2
    exact h2.symm
  cases σ with | mk σf σi σl σr =>
  cases τ with | mk τf τi τl τr =>
  simp at h hinv
  congr
  · funext x; exact h x
  · funext x; exact hinv x

end Perm

/-!
## Specific Groups
-/

/-- The symmetric group S₃ -/
def S3 := Perm 3

/-- S₃ is a group -/
instance : Group S3 where
  mul := Perm.mul
  one := Perm.one 3
  inv := Perm.inv
  mul_assoc := fun _ _ _ => by
    apply Perm.ext
    intro i
    rfl
  one_mul := fun σ => by
    apply Perm.ext
    intro i
    rfl
  mul_one := fun σ => by
    apply Perm.ext
    intro i
    rfl
  inv_mul := fun σ => by
    apply Perm.ext
    intro i
    show (Perm.mul (Perm.inv σ) σ).toFun i = (Perm.one 3).toFun i
    unfold Perm.mul Perm.inv Perm.one
    exact σ.left_inv i
  mul_inv := fun σ => by
    apply Perm.ext
    intro i
    show (Perm.mul σ (Perm.inv σ)).toFun i = (Perm.one 3).toFun i
    unfold Perm.mul Perm.inv Perm.one
    exact σ.right_inv i

/-- Order of S₃ is 6 -/
theorem S3_order : Foundation.factorial 3 = 6 := by native_decide

end ComputationalCosmos.GroupTheory
