//! Operations - Cosmos primitive operations
//!
//! GENERATED FROM: Tier1/Resonance.lean, Tier1/Primitives.lean
//! DO NOT EDIT - Regenerate with `cosmos-codegen`
//!
//! All operations are derived from Lean4 proofs.

use super::constants::*;
use super::types::*;

impl Res96 {
    /// Mirror involution: r ↦ 96 - r
    /// Proof: Tier1/Resonance.lean:mirror_involution
    #[inline]
    pub const fn mirror(self) -> Res96 {
        if self.val() == 0 {
            self
        } else {
            Res96::new(RESONANCE_COUNT - self.val())
        }
    }

    /// Crush operator: κ : Res₉₆ → Bool
    /// Proof: Tier1/Primitives.lean:crush_positive
    #[inline]
    pub const fn crush(self) -> bool {
        self.val() < 48
    }

    /// Signed budget: -47 ≤ budget ≤ 47
    /// Proof: Tier1/Resonance.lean:budgetInt_bounds
    #[inline]
    pub const fn budget(self) -> i8 {
        match self.val() {
            0 | 48 => 0,
            v if v < 48 => v as i8,
            v => (v as i8) - 96,
        }
    }

    /// Classify resonance value
    #[inline]
    pub const fn classify(self) -> ResonanceClass {
        match self.val() {
            0 => ResonanceClass::FixedZero,
            48 => ResonanceClass::Fixed48,
            v if v < 48 => ResonanceClass::Positive,
            _ => ResonanceClass::Negative,
        }
    }

    /// Create a Res96 from a budget value
    ///
    /// This is the inverse of budget(): from_budget(r.budget()) attempts to
    /// recover a representative value with that budget.
    ///
    /// Budget mapping:
    /// - budget 0 → Res96(0)
    /// - budget 1..=47 → Res96(budget)
    /// - budget -47..=-1 → Res96(96 + budget)
    /// - out of range → Res96(0)
    #[inline]
    pub const fn from_budget(budget: i8) -> Self {
        match budget {
            0 => Res96::new(0),
            b if b > 0 && b <= 47 => Res96::new(b as u32),
            b if b < 0 && b >= -47 => Res96::new((96 + b as i32) as u32),
            _ => Res96::new(0), // Clamp out-of-range values to fixed point
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_mirror_involution() {
        for i in 0..RESONANCE_COUNT {
            let r = Res96::new(i);
            assert_eq!(r.mirror().mirror(), r, "mirror involution failed for {}", i);
        }
    }

    #[test]
    fn test_mirror_fixed_points() {
        assert_eq!(Res96::new(0).mirror(), Res96::new(0));
        assert_eq!(Res96::new(48).mirror(), Res96::new(48));
    }

    #[test]
    fn test_crush() {
        for i in 0..48 {
            assert!(Res96::new(i).crush(), "crush should be true for {}", i);
        }
        for i in 48..RESONANCE_COUNT {
            assert!(!Res96::new(i).crush(), "crush should be false for {}", i);
        }
    }

    #[test]
    fn test_budget_bounds() {
        for i in 0..RESONANCE_COUNT {
            let b = Res96::new(i).budget();
            assert!(
                (-47..=47).contains(&b),
                "budget out of bounds for {}: {}",
                i,
                b
            );
        }
    }

    #[test]
    fn test_budget_mirror_negation() {
        for i in 0..RESONANCE_COUNT {
            let r = Res96::new(i);
            if i != 0 && i != 48 {
                assert_eq!(
                    r.budget(),
                    -r.mirror().budget(),
                    "budget mirror negation failed for {}",
                    i
                );
            }
        }
    }

    #[test]
    fn test_from_budget() {
        // Test budget 0
        assert_eq!(Res96::from_budget(0).budget(), 0);

        // Test positive budgets
        for b in 1..=47i8 {
            let r = Res96::from_budget(b);
            assert_eq!(r.budget(), b, "from_budget({}) has wrong budget", b);
        }

        // Test negative budgets
        for b in -47..=-1i8 {
            let r = Res96::from_budget(b);
            assert_eq!(r.budget(), b, "from_budget({}) has wrong budget", b);
        }

        // Test out of range
        assert_eq!(Res96::from_budget(100).budget(), 0);
        assert_eq!(Res96::from_budget(-100).budget(), 0);
    }
}
