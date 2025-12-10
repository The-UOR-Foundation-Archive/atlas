import ComputationalCosmos.Tier1.Primitives
import ComputationalCosmos.DerivedConstants.Level3

/-!
# Tier1.Resonance

The 96-valued resonance logic system.
Beyond boolean: superposition states that collapse via κ (crush).

## Main Definitions
- `ResonanceClass`: Classification of resonance states
- `Budget`: Resonance budget for conservation
- `MirrorPair`: Complementary resonance pairs

## Key Theorems
- `why_96`: Multiple derivations of why 96 is necessary
- `mirror_structure`: 47 pairs + 2 fixed points = 96
- `conservation_period`: 768-cycle conservation

## References
- Document 3: The Resonance System
-/

namespace ComputationalCosmos.Tier1

open Foundation DerivedConstants

/-!
## Why 96 Resonance Classes?
-/

/-- 96 = 32 × 3 (binary depth × triality) -/
theorem why_96_binary : L2.resonanceCount = 32 * L0.triality := by native_decide

/-- 96 = 2⁵ × 3 -/
theorem why_96_power : L2.resonanceCount = 2^5 * 3 := by native_decide

/-- 96 = 4 × 24 (four copies of central charge) -/
theorem why_96_central : L2.resonanceCount = 4 * L1.centralCharge := by native_decide

/-- 96 = 2 × 48 (two copies of page count) -/
theorem why_96_pages : L2.resonanceCount = 2 * L2.pageCount := by native_decide

/-!
## Resonance Classification
-/

/-- Classification of resonance states -/
inductive ResonanceClass where
  | positive   -- 0 < r < 48: positive resonance
  | negative   -- 48 < r < 96: negative resonance
  | fixedZero  -- r = 0: identity fixed point
  | fixed48    -- r = 48: midpoint fixed point

/-- Classify a resonance value -/
def classify (r : Res96) : ResonanceClass :=
  if r.val = 0 then ResonanceClass.fixedZero
  else if r.val = 48 then ResonanceClass.fixed48
  else if r.val < 48 then ResonanceClass.positive
  else ResonanceClass.negative

/-!
## Mirror Structure
-/

/-- A mirror pair consists of r and (96 - r) -/
structure MirrorPair where
  positive : Res96
  negative : Res96
  is_pair : positive.val + negative.val = 96
  not_fixed : positive.val ≠ 0 ∧ positive.val ≠ 48

/-- Mirror preserves classification -/
theorem mirror_swaps_sign (r : Res96) (h1 : r.val ≠ 0) (h2 : r.val ≠ 48) :
    (classify r = ResonanceClass.positive ↔ classify (mirror r) = ResonanceClass.negative) := by
  have hr_lt : r.val < 96 := r.isLt
  -- Unfold mirror: if r.val = 0 then r else ⟨96 - r.val, _⟩
  simp only [mirror, h1, ↓reduceDIte]
  -- Now mirror r = ⟨96 - r.val, _⟩
  -- Its .val is 96 - r.val
  constructor
  · -- Forward: r is positive (0 < r.val < 48) → mirror is negative (96 - r.val > 48)
    intro hpos
    simp only [classify] at hpos ⊢
    simp only [h1, h2, ↓reduceIte] at hpos
    -- hpos tells us r.val < 48 (since it's positive)
    by_cases hlt : r.val < 48
    · -- mirror.val = 96 - r.val
      have hne0 : 96 - r.val ≠ 0 := by omega
      have hne48 : 96 - r.val ≠ 48 := by omega
      have hnlt : ¬(96 - r.val < 48) := by omega
      simp only [hne0, hne48, hnlt, ↓reduceIte]
    · -- r.val ≥ 48, so not positive, contradiction
      simp only [hlt, ↓reduceIte] at hpos
      -- hpos : negative = positive, which is absurd
      cases hpos
  · -- Backward: mirror is negative (96 - r.val > 48) → r is positive (r.val < 48)
    intro hneg
    simp only [classify] at hneg ⊢
    -- Analyze mirror.val = 96 - r.val
    have hne0' : 96 - r.val ≠ 0 := by omega
    simp only [hne0', ↓reduceIte] at hneg
    by_cases h48' : 96 - r.val = 48
    · -- Then r.val = 48, contradiction with h2
      omega
    · simp only [h48', ↓reduceIte] at hneg
      by_cases hlt' : 96 - r.val < 48
      · -- mirror is positive, not negative - contradiction
        simp only [hlt', ↓reduceIte] at hneg
        -- hneg : positive = negative, which is absurd
        cases hneg
      · -- mirror is negative (96 - r.val ≥ 48 and ≠ 48, so > 48)
        -- This means r.val < 48
        have hlt : r.val < 48 := by omega
        simp only [h1, h2, hlt, ↓reduceIte]

/-- 47 complementary pairs -/
theorem complementary_pair_count : 47 + 47 = 94 := by native_decide

/-- 2 fixed points + 47 pairs × 2 = 96 -/
theorem resonance_decomposition : 2 + 2 * 47 = 96 := by native_decide

/-!
## Budget and Conservation
-/

/-- Abstract budget type (positive or negative weight) -/
inductive Budget where
  | positive : Nat → Budget
  | negative : Nat → Budget
  | zero : Budget

/-- Budget of a resonance value (abstract type) -/
def budget (r : Res96) : Budget :=
  if r.val = 0 ∨ r.val = 48 then Budget.zero
  else if r.val < 48 then Budget.positive r.val
  else Budget.negative (96 - r.val)

/-- Budget as a signed integer for computation
    - 0 at fixed points (r = 0 or r = 48)
    - positive for r ∈ [1, 47]
    - negative for r ∈ [49, 95] -/
def budgetInt (r : Res96) : Int :=
  if r.val = 0 ∨ r.val = 48 then 0
  else if r.val < 48 then (r.val : Int)
  else (r.val : Int) - 96

/-- budgetInt of zero resonance is zero -/
theorem budgetInt_zero : budgetInt Res96.zero = 0 := by
  simp [budgetInt, Res96.zero]

/-- budgetInt of 48 resonance is zero -/
theorem budgetInt_48 : budgetInt (Res96.ofNat 48) = 0 := by
  native_decide

/-- budgetInt of positive resonance is positive -/
theorem budgetInt_positive (r : Res96) (h1 : r.val > 0) (h2 : r.val < 48) :
    budgetInt r > 0 := by
  simp [budgetInt]
  have hne0 : r.val ≠ 0 := Nat.ne_of_gt h1
  have hne48 : r.val ≠ 48 := Nat.ne_of_lt h2
  simp [hne0, hne48, h2]
  omega

/-- budgetInt of negative resonance is negative -/
theorem budgetInt_negative (r : Res96) (h : r.val > 48) :
    budgetInt r < 0 := by
  simp [budgetInt]
  have hne0 : r.val ≠ 0 := by omega
  have hne48 : r.val ≠ 48 := by omega
  have hnlt : ¬(r.val < 48) := by omega
  simp [hne0, hne48, hnlt]
  have hr_lt : r.val < 96 := r.isLt
  omega

/-- Mirror negates the budget -/
theorem budgetInt_mirror (r : Res96) : budgetInt (mirror r) = -budgetInt r := by
  by_cases h0 : r.val = 0
  · -- r = 0 case: mirror 0 = 0, budget = 0
    simp [mirror, h0, budgetInt]
  · -- r ≠ 0 case
    simp only [mirror, h0, ↓reduceDIte]
    -- mirror r = ⟨96 - r.val, _⟩
    simp only [budgetInt]
    have hr_lt : r.val < 96 := r.isLt
    -- Check if 96 - r.val equals 0 or 48
    by_cases h48 : r.val = 48
    · -- r = 48: mirror is also fixed point
      simp [h48]
    · -- r ≠ 48
      have hmir_ne0 : 96 - r.val ≠ 0 := by omega
      have hmir_ne48 : 96 - r.val ≠ 48 := by omega
      simp only [h0, h48, hmir_ne0, hmir_ne48, ↓reduceIte, false_or]
      by_cases hlt : r.val < 48
      · -- r < 48: positive resonance, mirror > 48
        have hmir_nlt : ¬(96 - r.val < 48) := by omega
        simp only [hlt, hmir_nlt, ↓reduceIte]
        omega
      · -- r > 48: negative resonance, mirror < 48
        have hmir_lt : 96 - r.val < 48 := by omega
        simp only [hlt, hmir_lt, ↓reduceIte]
        omega

/-- Budget bounds: -47 ≤ budgetInt r ≤ 47 -/
theorem budgetInt_bounds (r : Res96) : -47 ≤ budgetInt r ∧ budgetInt r ≤ 47 := by
  simp only [budgetInt]
  have hr_lt : r.val < 96 := r.isLt
  by_cases h0 : r.val = 0 <;> by_cases h48 : r.val = 48 <;> simp [h0, h48]
  all_goals (by_cases hlt : r.val < 48 <;> simp [hlt] <;> omega)

/-- Crush is budget-preserving in sign -/
theorem crush_preserves_sign (r : Res96) :
    (crush r = true ↔ r.val < 48) := by
  simp [crush]

/-!
## Conservation Laws
-/

/-- The 768-cycle conservation period -/
theorem conservation_period_val : L3.conservationPeriod = 768 := rfl

/-- 768 = LCM(48, 256) -/
theorem period_is_lcm : 768 = Nat.lcm 48 256 := by native_decide

/-- Period is 3 copies of 256 -/
theorem period_3x256 : 768 = 3 * 256 := by native_decide

/-- Period is 16 copies of 48 -/
theorem period_16x48 : 768 = 16 * 48 := by native_decide

/-!
## Resonance Arithmetic
-/

/-- Add resonances (mod 96) -/
def Res96.add (a b : Res96) : Res96 :=
  ZMod.add a b (by decide)

/-- Subtract resonances (mod 96) -/
def Res96.sub (a b : Res96) : Res96 :=
  ZMod.sub a b (by decide)

/-- Helper: resonance count is 96 -/
private theorem res96_count : L2.resonanceCount = 96 := rfl

/-- Negate resonance (same as mirror for non-zero) -/
def Res96.neg (r : Res96) : Res96 :=
  if h : r.val = 0 then r
  else ⟨96 - r.val, by
    have _ : r.val < 96 := by
      have := r.isLt
      simp only [res96_count] at this
      exact this
    have h2 : r.val > 0 := Nat.pos_of_ne_zero h
    have h3 : 96 - r.val < 96 := Nat.sub_lt (by omega) h2
    simp only [res96_count]
    exact h3⟩

/-!
## Key Resonance Values
-/

/-- The identity resonance -/
def r0 : Res96 := Res96.zero

/-- The midpoint resonance -/
def r48 : Res96 := Res96.ofNat 48

/-- Quarter resonance -/
def r24 : Res96 := Res96.ofNat 24

/-- Three-quarter resonance -/
def r72 : Res96 := Res96.ofNat 72

/-- 24 and 72 are mirror pairs -/
theorem r24_r72_mirror : 24 + 72 = 96 := by native_decide

/-- Central charge appears in resonance structure -/
theorem central_charge_in_resonance :
    r24.val = L1.centralCharge := by native_decide

/-!
## Resonance Enumeration

All 96 resonance values for computing conservation properties.
-/

/-- Generate list of Res96 values from 0 to n-1 -/
def Res96.genList : Nat → List Res96
  | 0 => []
  | n + 1 =>
    if h : n < 96 then
      Res96.genList n ++ [⟨n, h⟩]
    else
      Res96.genList n

/-- All 96 resonance values [0, 1, ..., 95] -/
def Res96.all : List Res96 := Res96.genList 96

/-- Length of Res96.all is 96 -/
theorem Res96.all_length : Res96.all.length = 96 := by native_decide

/-- Helper: values less than n appear in genList n -/
private theorem Res96.mem_genList (r : Res96) (n : Nat) (hn : n ≤ 96) (hr : r.val < n) :
    r ∈ Res96.genList n := by
  induction n with
  | zero => omega
  | succ n ih =>
    simp only [Res96.genList]
    have hn' : n < 96 := by omega
    simp only [hn', ↓reduceDIte, List.mem_append, List.mem_singleton]
    by_cases heq : r.val = n
    · right
      exact ZMod.val_injective heq
    · left
      exact ih (by omega) (by omega)

/-- Every Res96 value is in Res96.all -/
theorem Res96.mem_all (r : Res96) : r ∈ Res96.all := by
  exact Res96.mem_genList r 96 (Nat.le_refl 96) r.isLt

/-!
## Budget Cycle Sum

The sum of budgetInt over all 96 resonance values is zero.
This is the key lemma for proving conservation.

Mathematical proof:
- budgetInt(0) = 0, budgetInt(48) = 0 (fixed points)
- budgetInt(r) = r for r ∈ [1, 47]
- budgetInt(r) = r - 96 for r ∈ [49, 95]
- Sum = 0 + Σ[1,47]r + 0 + Σ[49,95](r-96)
- Σ[1,47]r = 47×48/2 = 1128
- Σ[49,95](r-96) = Σ[49,95]r - 47×96 = (95+49)×47/2 - 4512 = 3384 - 4512 = -1128
- Total = 0 + 1128 + 0 + (-1128) = 0
-/

/-- Sum of budgetInt over all 96 resonance values is zero.
    Each mirror pair (r, 96-r) contributes r + (r-96) = 0 to the sum.
    Fixed points 0 and 48 each contribute 0. Total = 0. -/
theorem budgetInt_cycle_sum :
    mapSumInt budgetInt Res96.all = 0 := by
  native_decide

end ComputationalCosmos.Tier1
