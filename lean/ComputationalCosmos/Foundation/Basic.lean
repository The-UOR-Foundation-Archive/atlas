/-!
# Foundation.Basic

The absolute primitives of the Computational Cosmos, built from scratch.
No external dependencies beyond Lean4's kernel.

## Main Definitions
- `Fintype`: Typeclass for finite types with enumeration
- `ZMod`: Integers modulo n

## References
- Document 1: The Primitives, Section I
-/

namespace ComputationalCosmos.Foundation

/-!
## Fact Typeclass
-/

/-- A proposition that is assumed to be true -/
class Fact (p : Prop) : Prop where
  out : p

instance factTrue : Fact True := ⟨trivial⟩

/-!
## Finite Type Infrastructure
-/

universe u

/-- A type with finitely many elements that can be enumerated -/
class Fintype (α : Type u) where
  /-- List of all elements -/
  elems : List α
  /-- Every element appears in the list -/
  complete : ∀ x : α, x ∈ elems
  /-- No duplicates -/
  nodup : elems.Nodup

/-- Cardinality of a finite type -/
def Fintype.card (α : Type u) [inst : Fintype α] : Nat :=
  inst.elems.length

/-!
## Modular Arithmetic (ZMod)
-/

/-- The integers modulo n, represented as {0, 1, ..., n-1} -/
structure ZMod (n : Nat) where
  val : Nat
  isLt : val < n

namespace ZMod

instance instDecidableEqZMod (n : Nat) : DecidableEq (ZMod n) :=
  fun ⟨v₁, _⟩ ⟨v₂, _⟩ =>
    if h : v₁ = v₂ then
      isTrue (by cases h; rfl)
    else
      isFalse (by intro h'; injection h'; contradiction)

/-- Convert a natural number to ZMod n by taking remainder -/
def ofNat' (n : Nat) (v : Nat) (hn : n > 0) : ZMod n :=
  ⟨v % n, Nat.mod_lt v hn⟩

/-- Addition in ZMod n -/
def add {n : Nat} (a b : ZMod n) (hn : n > 0) : ZMod n :=
  ofNat' n (a.val + b.val) hn

/-- Subtraction in ZMod n -/
def sub {n : Nat} (a b : ZMod n) (hn : n > 0) : ZMod n :=
  ofNat' n (a.val + n - b.val) hn

/-- Multiplication in ZMod n -/
def mul {n : Nat} (a b : ZMod n) (hn : n > 0) : ZMod n :=
  ofNat' n (a.val * b.val) hn

/-- ZMod values are equal iff their underlying values are equal -/
theorem val_injective {n : Nat} {a b : ZMod n} (h : a.val = b.val) : a = b := by
  cases a; cases b; congr

/-- Extensionality for ZMod -/
@[ext]
theorem ext {n : Nat} {a b : ZMod n} (h : a.val = b.val) : a = b :=
  val_injective h

/-- Zero element of ZMod n -/
def zero (n : Nat) (hn : n > 0) : ZMod n := ⟨0, hn⟩

/-- Adding zero on the right -/
theorem add_zero {n : Nat} (a : ZMod n) (hn : n > 0) :
    add a (zero n hn) hn = a := by
  simp only [add, zero, ofNat']
  ext
  simp only [Nat.add_zero]
  exact Nat.mod_eq_of_lt a.isLt

/-- Adding zero on the left -/
theorem zero_add {n : Nat} (a : ZMod n) (hn : n > 0) :
    add (zero n hn) a hn = a := by
  simp only [add, zero, ofNat']
  ext
  simp only [Nat.zero_add]
  exact Nat.mod_eq_of_lt a.isLt

/-- Subtracting zero -/
theorem sub_zero {n : Nat} (a : ZMod n) (hn : n > 0) :
    sub a (zero n hn) hn = a := by
  simp only [sub, zero, ofNat']
  ext
  -- Goal: (a.val + n - 0) % n = a.val
  -- Simplify: (a.val + n) % n = a.val
  have ha : a.val < n := a.isLt
  calc (a.val + n - 0) % n
      = (a.val + n) % n := by rfl
    _ = (a.val % n + n % n) % n := by rw [Nat.add_mod]
    _ = (a.val % n + 0) % n := by rw [Nat.mod_self]
    _ = a.val % n := by rw [Nat.add_zero, Nat.mod_mod]
    _ = a.val := Nat.mod_eq_of_lt ha

end ZMod

/-!
## Function Utilities
-/

/-- A function is injective if distinct inputs produce distinct outputs -/
def Function.Injective {α β : Type u} (f : α → β) : Prop :=
  ∀ a₁ a₂, f a₁ = f a₂ → a₁ = a₂

/-!
## Natural Number Utilities
-/

/-- Factorial function -/
def factorial : Nat → Nat
  | 0 => 1
  | n + 1 => (n + 1) * factorial n

theorem factorial_4 : factorial 4 = 24 := by native_decide

/-!
## Fact Instances for Key Moduli
-/

instance fact96 : Fact (96 > 0) := ⟨by omega⟩
instance fact48 : Fact (48 > 0) := ⟨by omega⟩
instance fact256 : Fact (256 > 0) := ⟨by omega⟩
instance fact768 : Fact (768 > 0) := ⟨by omega⟩
instance fact2048 : Fact (2048 > 0) := ⟨by omega⟩
instance fact12288 : Fact (12288 > 0) := ⟨by omega⟩
instance fact3 : Fact (3 > 0) := ⟨by omega⟩
instance fact8 : Fact (8 > 0) := ⟨by omega⟩
instance fact24 : Fact (24 > 0) := ⟨by omega⟩

/-!
## List Utilities for Computation
-/

/-- Sum a list of integers -/
def sumIntList : List Int → Int
  | [] => 0
  | x :: xs => x + sumIntList xs

/-- Sum of empty list is zero -/
theorem sumIntList_nil : sumIntList [] = 0 := rfl

/-- Sum of cons -/
theorem sumIntList_cons (x : Int) (xs : List Int) :
    sumIntList (x :: xs) = x + sumIntList xs := rfl

/-- Map and sum: compute sum of f applied to each element -/
def mapSumInt {α : Type u} (f : α → Int) : List α → Int
  | [] => 0
  | x :: xs => f x + mapSumInt f xs

/-- Map and sum of empty list is zero -/
theorem mapSumInt_nil {α : Type u} (f : α → Int) : mapSumInt f [] = 0 := rfl

/-- Map and sum of cons -/
theorem mapSumInt_cons {α : Type u} (f : α → Int) (x : α) (xs : List α) :
    mapSumInt f (x :: xs) = f x + mapSumInt f xs := rfl

/-- mapSumInt over append -/
theorem mapSumInt_append {α : Type u} (f : α → Int) (xs ys : List α) :
    mapSumInt f (xs ++ ys) = mapSumInt f xs + mapSumInt f ys := by
  induction xs with
  | nil => simp [mapSumInt]
  | cons x xs ih =>
    simp only [List.cons_append, mapSumInt]
    -- Goal: f x + mapSumInt f (xs.append ys) = f x + mapSumInt f xs + mapSumInt f ys
    -- xs.append ys = xs ++ ys definitionally
    have heq : xs.append ys = xs ++ ys := rfl
    rw [heq, ih]
    omega

/-- Sum over filtered list with constant value equals filter length times value -/
theorem mapSumInt_filter_const {α : Type u} [DecidableEq α]
    (xs : List α) (P : α → Bool) (v : Int) :
    mapSumInt (fun x => if P x then v else 0) xs = (xs.filter P).length * v := by
  induction xs with
  | nil => simp [mapSumInt, List.filter]
  | cons x xs ih =>
    simp only [mapSumInt, List.filter]
    by_cases hP : P x
    · simp only [hP, ↓reduceIte, List.length_cons]
      rw [ih]
      -- Goal: v + ↑(xs.filter P).length * v = ↑((xs.filter P).length + 1) * v
      -- Need to handle Nat coercion
      have hcast : (((xs.filter P).length + 1 : Nat) : Int) =
                   ((xs.filter P).length : Int) + 1 := by simp
      rw [hcast, Int.add_mul, Int.one_mul]
      omega
    · simp only [hP, Bool.false_eq_true, ↓reduceIte, Int.zero_add]
      exact ih

/-- mapSumInt of zero function is zero -/
theorem mapSumInt_zero {α : Type u} (xs : List α) :
    mapSumInt (fun _ => (0 : Int)) xs = 0 := by
  induction xs with
  | nil => rfl
  | cons _ xs ih => simp only [mapSumInt, ih]; omega

/-- mapSumInt distributes over function addition -/
theorem mapSumInt_add {α : Type u} (f g : α → Int) (xs : List α) :
    mapSumInt (fun x => f x + g x) xs = mapSumInt f xs + mapSumInt g xs := by
  induction xs with
  | nil => simp [mapSumInt]
  | cons x xs ih =>
    simp only [mapSumInt, ih]
    omega

end ComputationalCosmos.Foundation
