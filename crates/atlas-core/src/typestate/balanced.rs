//! Balanced<T> - Collections with verified zero budget sum
//!
//! A Balanced<T> wraps a collection of resonance values whose budgets
//! sum to exactly zero. This is the fundamental conservation invariant.

use crate::generated::Res96;
use std::marker::PhantomData;

/// Marker trait for balance verification status
pub trait BalanceStatus: private::Sealed {}

mod private {
    pub trait Sealed {}
    impl Sealed for super::Verified {}
    impl Sealed for super::Unverified {}
}

/// Balance has been verified (budget sum = 0)
pub enum Verified {}
impl BalanceStatus for Verified {}

/// Balance has not been verified
pub enum Unverified {}
impl BalanceStatus for Unverified {}

/// A collection of resonance values with tracked balance status
///
/// The typestate parameter `S` tracks whether the collection has been
/// verified to have zero total budget. Only `Balanced<T, Verified>`
/// can be used where conservation is required.
#[derive(Clone, Debug)]
pub struct Balanced<T, S: BalanceStatus = Verified> {
    values: T,
    _status: PhantomData<S>,
}

/// Error type for balance verification
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum BalanceError {
    /// Budget sum is not zero
    NonZeroSum { sum: i64 },
}

impl std::fmt::Display for BalanceError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            BalanceError::NonZeroSum { sum } => {
                write!(f, "budget sum is {}, expected 0", sum)
            }
        }
    }
}

impl std::error::Error for BalanceError {}

impl<T> Balanced<T, Unverified> {
    /// Create an unverified balanced wrapper
    pub fn new_unchecked(values: T) -> Self {
        Balanced {
            values,
            _status: PhantomData,
        }
    }
}

impl Balanced<Vec<Res96>, Unverified> {
    /// Verify the collection is balanced and transition to Verified state
    pub fn verify(self) -> Result<Balanced<Vec<Res96>, Verified>, BalanceError> {
        let sum: i64 = self.values.iter().map(|r| r.budget() as i64).sum();
        if sum == 0 {
            Ok(Balanced {
                values: self.values,
                _status: PhantomData,
            })
        } else {
            Err(BalanceError::NonZeroSum { sum })
        }
    }

    /// Force balance by adding a compensating value
    ///
    /// If the sum is not zero, appends a value with the negated budget
    /// to make the total sum zero.
    pub fn force_balance(mut self) -> Balanced<Vec<Res96>, Verified> {
        let sum: i64 = self.values.iter().map(|r| r.budget() as i64).sum();
        if sum != 0 {
            // Add compensating value
            // Clamp to valid budget range
            let comp_budget = (-sum).clamp(-47, 47) as i8;
            let compensator = Res96::from_budget(comp_budget);
            self.values.push(compensator);

            // If we couldn't fully compensate, add more values
            let remaining = -sum - comp_budget as i64;
            if remaining != 0 {
                // Add multiple compensators for large sums
                let mut rem = remaining;
                while rem != 0 {
                    let b = rem.clamp(-47, 47) as i8;
                    self.values.push(Res96::from_budget(b));
                    rem -= b as i64;
                }
            }
        }
        Balanced {
            values: self.values,
            _status: PhantomData,
        }
    }
}

impl<T> Balanced<T, Verified> {
    /// Access the verified values (only available when Verified)
    pub fn values(&self) -> &T {
        &self.values
    }

    /// Consume and return inner values
    pub fn into_inner(self) -> T {
        self.values
    }
}

/// A balanced pair: two values whose budgets sum to zero
///
/// This is the fundamental unit of conservation - every positive budget
/// must be paired with an equal negative budget.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct BalancedPair {
    /// Value with positive or zero budget
    pub positive: Res96,
    /// Value with negative or zero budget (mirror of positive)
    pub negative: Res96,
}

impl BalancedPair {
    /// Create a balanced pair from a value and its mirror
    ///
    /// For any Res96 value r, (r, mirror(r)) forms a balanced pair
    /// because budget(r) + budget(mirror(r)) = 0.
    pub const fn from_value(value: Res96) -> Self {
        BalancedPair {
            positive: value,
            negative: value.mirror(),
        }
    }

    /// Create a balanced pair with specific budgets
    ///
    /// Creates two values with budgets `b` and `-b`.
    pub fn from_budget(budget: i8) -> Self {
        let positive = Res96::from_budget(budget);
        let negative = Res96::from_budget(-budget);
        BalancedPair { positive, negative }
    }

    /// Verify the pair is balanced
    pub const fn is_balanced(&self) -> bool {
        (self.positive.budget() as i16 + self.negative.budget() as i16) == 0
    }

    /// Total budget of the pair (should be 0)
    pub const fn total_budget(&self) -> i16 {
        self.positive.budget() as i16 + self.negative.budget() as i16
    }
}

impl Default for BalancedPair {
    fn default() -> Self {
        // Zero paired with zero
        BalancedPair {
            positive: Res96::ZERO,
            negative: Res96::ZERO,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_balanced_pair_from_value() {
        for i in 0..96 {
            let pair = BalancedPair::from_value(Res96::new(i));
            assert!(pair.is_balanced(), "pair from {} should be balanced", i);
        }
    }

    #[test]
    fn test_balanced_pair_from_budget() {
        for b in -47..=47i8 {
            let pair = BalancedPair::from_budget(b);
            assert!(
                pair.is_balanced(),
                "pair from budget {} should be balanced",
                b
            );
            assert_eq!(pair.positive.budget(), b);
            assert_eq!(pair.negative.budget(), -b);
        }
    }

    #[test]
    fn test_balanced_vec_verify() {
        // Create a balanced collection
        let values = vec![
            Res96::new(10), // budget 10
            Res96::new(86), // budget -10 (86 - 96 = -10)
        ];
        let balanced = Balanced::new_unchecked(values);
        assert!(balanced.verify().is_ok());
    }

    #[test]
    fn test_balanced_vec_verify_fails() {
        // Create an unbalanced collection
        let values = vec![
            Res96::new(10), // budget 10
            Res96::new(5),  // budget 5
        ];
        let balanced = Balanced::new_unchecked(values);
        let result = balanced.verify();
        assert!(result.is_err());
        if let Err(BalanceError::NonZeroSum { sum }) = result {
            assert_eq!(sum, 15);
        }
    }

    #[test]
    fn test_force_balance() {
        // Create an unbalanced collection
        let values = vec![
            Res96::new(10), // budget 10
            Res96::new(5),  // budget 5
        ];
        let balanced = Balanced::new_unchecked(values).force_balance();

        // Check that it's now balanced
        let sum: i64 = balanced.values().iter().map(|r| r.budget() as i64).sum();
        assert_eq!(sum, 0);
    }
}
