//! QuTypes: Algebraic Type System
//!
//! The four fundamental types that span the transition algebra:
//! - **Complex (ℂ):** weight 2, commutative, associative
//! - **Quaternion (ℍ):** weight 4, non-commutative, associative
//! - **Pariah (P):** weight 6, sporadic bridge to Monster group
//! - **Octonion (𝕆):** weight 8, non-commutative, non-associative
//!
//! ## Mathematical Background
//!
//! The QuTypes form a graded algebra over ℤ with weight homomorphism:
//! ```text
//! w: 𝒜 → 2ℤ
//! w(αℂ + βℍ + γP + δ𝕆) = 2α + 4β + 6γ + 8δ
//! ```
//!
//! The weight mod 96 gives canonical Res96 representation.

use serde::{Deserialize, Serialize};
use std::fmt;

/// The four fundamental QuTypes.
///
/// Each type represents a distinct algebraic structure with specific
/// weight and algebraic properties. Together they form the basis
/// of the transition algebra 𝒜 = ℤ[ℂ, ℍ, P, 𝕆].
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default, Serialize, Deserialize)]
#[repr(u8)]
pub enum QuType {
    /// Complex numbers (ℂ)
    ///
    /// Weight: 2
    /// Properties: Commutative, Associative
    /// Dimension: 2 over ℝ
    #[default]
    Complex = 0,

    /// Quaternions (ℍ)
    ///
    /// Weight: 4
    /// Properties: Non-commutative, Associative
    /// Dimension: 4 over ℝ
    Quaternion = 1,

    /// Pariah (P)
    ///
    /// Weight: 6
    /// Properties: Sporadic bridge (connects to Monster group)
    /// Role: Mediates between quaternionic and octonionic sectors
    Pariah = 2,

    /// Octonions (𝕆)
    ///
    /// Weight: 8
    /// Properties: Non-commutative, Non-associative
    /// Dimension: 8 over ℝ (largest normed division algebra)
    Octonion = 3,
}

impl QuType {
    /// Number of distinct QuTypes
    pub const COUNT: usize = 4;

    /// All QuTypes in order of increasing weight
    pub const ALL: [QuType; 4] = [
        QuType::Complex,
        QuType::Quaternion,
        QuType::Pariah,
        QuType::Octonion,
    ];

    /// Get the weight of this QuType.
    ///
    /// Weights are always even: 2, 4, 6, 8.
    /// The weight represents the real dimension of the algebraic structure
    /// (except for Pariah which has a special role).
    ///
    /// # Examples
    ///
    /// ```no_run
    /// use atlas_primitives::QuType;
    ///
    /// assert_eq!(QuType::Complex.weight(), 2);
    /// assert_eq!(QuType::Quaternion.weight(), 4);
    /// assert_eq!(QuType::Pariah.weight(), 6);
    /// assert_eq!(QuType::Octonion.weight(), 8);
    /// ```
    #[must_use]
    #[inline(always)]
    pub const fn weight(self) -> u8 {
        match self {
            QuType::Complex => 2,
            QuType::Quaternion => 4,
            QuType::Pariah => 6,
            QuType::Octonion => 8,
        }
    }

    /// Check if this QuType is commutative.
    ///
    /// Only Complex is commutative (ab = ba for all a, b).
    ///
    /// # Examples
    ///
    /// ```no_run
    /// use atlas_primitives::QuType;
    ///
    /// assert!(QuType::Complex.is_commutative());
    /// assert!(!QuType::Quaternion.is_commutative());
    /// ```
    #[must_use]
    #[inline(always)]
    pub const fn is_commutative(self) -> bool {
        matches!(self, QuType::Complex)
    }

    /// Check if this QuType is associative.
    ///
    /// Complex and Quaternion are associative: (ab)c = a(bc).
    /// Pariah and Octonion are non-associative.
    ///
    /// # Examples
    ///
    /// ```no_run
    /// use atlas_primitives::QuType;
    ///
    /// assert!(QuType::Complex.is_associative());
    /// assert!(QuType::Quaternion.is_associative());
    /// assert!(!QuType::Octonion.is_associative());
    /// ```
    #[must_use]
    #[inline(always)]
    pub const fn is_associative(self) -> bool {
        matches!(self, QuType::Complex | QuType::Quaternion)
    }

    /// Check if this QuType is a division algebra.
    ///
    /// Complex, Quaternion, and Octonion are division algebras.
    /// Pariah is the sporadic bridge (not a division algebra).
    ///
    /// # Examples
    ///
    /// ```no_run
    /// use atlas_primitives::QuType;
    ///
    /// assert!(QuType::Complex.is_division_algebra());
    /// assert!(QuType::Octonion.is_division_algebra());
    /// assert!(!QuType::Pariah.is_division_algebra());
    /// ```
    #[must_use]
    #[inline(always)]
    pub const fn is_division_algebra(self) -> bool {
        matches!(
            self,
            QuType::Complex | QuType::Quaternion | QuType::Octonion
        )
    }

    /// Get the symbol for this QuType.
    ///
    /// Returns the standard mathematical notation.
    #[must_use]
    #[inline(always)]
    pub const fn symbol(self) -> &'static str {
        match self {
            QuType::Complex => "ℂ",
            QuType::Quaternion => "ℍ",
            QuType::Pariah => "P",
            QuType::Octonion => "𝕆",
        }
    }

    /// Get the ASCII symbol for this QuType.
    ///
    /// Returns ASCII-compatible notation.
    #[must_use]
    #[inline(always)]
    pub const fn ascii_symbol(self) -> &'static str {
        match self {
            QuType::Complex => "C",
            QuType::Quaternion => "H",
            QuType::Pariah => "P",
            QuType::Octonion => "O",
        }
    }

    /// Get the real dimension of this QuType.
    ///
    /// This is the dimension as a real vector space.
    #[must_use]
    #[inline(always)]
    pub const fn real_dimension(self) -> u8 {
        self.weight()
    }

    /// Create a QuType from its weight.
    ///
    /// Returns None if the weight doesn't correspond to a valid QuType.
    ///
    /// # Examples
    ///
    /// ```no_run
    /// use atlas_primitives::QuType;
    ///
    /// assert_eq!(QuType::from_weight(2), Some(QuType::Complex));
    /// assert_eq!(QuType::from_weight(8), Some(QuType::Octonion));
    /// assert_eq!(QuType::from_weight(3), None);
    /// ```
    #[must_use]
    #[inline(always)]
    pub const fn from_weight(weight: u8) -> Option<Self> {
        match weight {
            2 => Some(QuType::Complex),
            4 => Some(QuType::Quaternion),
            6 => Some(QuType::Pariah),
            8 => Some(QuType::Octonion),
            _ => None,
        }
    }

    /// Create a QuType from its index (0-3).
    ///
    /// Returns None if the index is out of range.
    ///
    /// # Examples
    ///
    /// ```no_run
    /// use atlas_primitives::QuType;
    ///
    /// assert_eq!(QuType::from_index(0), Some(QuType::Complex));
    /// assert_eq!(QuType::from_index(3), Some(QuType::Octonion));
    /// assert_eq!(QuType::from_index(4), None);
    /// ```
    #[must_use]
    #[inline(always)]
    pub const fn from_index(index: u8) -> Option<Self> {
        match index {
            0 => Some(QuType::Complex),
            1 => Some(QuType::Quaternion),
            2 => Some(QuType::Pariah),
            3 => Some(QuType::Octonion),
            _ => None,
        }
    }

    /// Get the index of this QuType (0-3).
    #[must_use]
    #[inline(always)]
    pub const fn index(self) -> u8 {
        self as u8
    }

    /// Get the next QuType in the sequence, wrapping around.
    #[must_use]
    #[inline(always)]
    pub const fn next(self) -> Self {
        match self {
            QuType::Complex => QuType::Quaternion,
            QuType::Quaternion => QuType::Pariah,
            QuType::Pariah => QuType::Octonion,
            QuType::Octonion => QuType::Complex,
        }
    }

    /// Get the previous QuType in the sequence, wrapping around.
    #[must_use]
    #[inline(always)]
    pub const fn prev(self) -> Self {
        match self {
            QuType::Complex => QuType::Octonion,
            QuType::Quaternion => QuType::Complex,
            QuType::Pariah => QuType::Quaternion,
            QuType::Octonion => QuType::Pariah,
        }
    }
}

impl fmt::Display for QuType {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{}", self.symbol())
    }
}

impl From<QuType> for u8 {
    fn from(qt: QuType) -> Self {
        qt as u8
    }
}

impl TryFrom<u8> for QuType {
    type Error = &'static str;

    fn try_from(value: u8) -> Result<Self, Self::Error> {
        QuType::from_index(value).ok_or("invalid QuType index")
    }
}

/// Precomputed weight table for fast lookup.
pub const WEIGHT_TABLE: [u8; 4] = [2, 4, 6, 8];

/// Weight of each QuType indexed by QuType::index().
pub const fn weight_of(qt: QuType) -> u8 {
    WEIGHT_TABLE[qt as usize]
}

/// Sum of all weights: 2 + 4 + 6 + 8 = 20
pub const TOTAL_WEIGHT: u8 = 20;

/// LCM of all weights: LCM(2, 4, 6, 8) = 24
pub const WEIGHT_LCM: u8 = 24;

/// GCD of all weights: GCD(2, 4, 6, 8) = 2
pub const WEIGHT_GCD: u8 = 2;

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_weights() {
        assert_eq!(QuType::Complex.weight(), 2);
        assert_eq!(QuType::Quaternion.weight(), 4);
        assert_eq!(QuType::Pariah.weight(), 6);
        assert_eq!(QuType::Octonion.weight(), 8);
    }

    #[test]
    fn test_commutativity() {
        assert!(QuType::Complex.is_commutative());
        assert!(!QuType::Quaternion.is_commutative());
        assert!(!QuType::Pariah.is_commutative());
        assert!(!QuType::Octonion.is_commutative());
    }

    #[test]
    fn test_associativity() {
        assert!(QuType::Complex.is_associative());
        assert!(QuType::Quaternion.is_associative());
        assert!(!QuType::Pariah.is_associative());
        assert!(!QuType::Octonion.is_associative());
    }

    #[test]
    fn test_division_algebra() {
        assert!(QuType::Complex.is_division_algebra());
        assert!(QuType::Quaternion.is_division_algebra());
        assert!(!QuType::Pariah.is_division_algebra());
        assert!(QuType::Octonion.is_division_algebra());
    }

    #[test]
    fn test_from_weight() {
        assert_eq!(QuType::from_weight(2), Some(QuType::Complex));
        assert_eq!(QuType::from_weight(4), Some(QuType::Quaternion));
        assert_eq!(QuType::from_weight(6), Some(QuType::Pariah));
        assert_eq!(QuType::from_weight(8), Some(QuType::Octonion));
        assert_eq!(QuType::from_weight(0), None);
        assert_eq!(QuType::from_weight(3), None);
        assert_eq!(QuType::from_weight(10), None);
    }

    #[test]
    fn test_from_index() {
        assert_eq!(QuType::from_index(0), Some(QuType::Complex));
        assert_eq!(QuType::from_index(1), Some(QuType::Quaternion));
        assert_eq!(QuType::from_index(2), Some(QuType::Pariah));
        assert_eq!(QuType::from_index(3), Some(QuType::Octonion));
        assert_eq!(QuType::from_index(4), None);
    }

    #[test]
    fn test_index_roundtrip() {
        for qt in QuType::ALL {
            assert_eq!(QuType::from_index(qt.index()), Some(qt));
        }
    }

    #[test]
    fn test_next_prev_cycle() {
        let mut qt = QuType::Complex;
        for _ in 0..4 {
            qt = qt.next();
        }
        assert_eq!(qt, QuType::Complex);

        for _ in 0..4 {
            qt = qt.prev();
        }
        assert_eq!(qt, QuType::Complex);
    }

    #[test]
    fn test_symbols() {
        assert_eq!(QuType::Complex.symbol(), "ℂ");
        assert_eq!(QuType::Quaternion.symbol(), "ℍ");
        assert_eq!(QuType::Pariah.symbol(), "P");
        assert_eq!(QuType::Octonion.symbol(), "𝕆");

        assert_eq!(QuType::Complex.ascii_symbol(), "C");
        assert_eq!(QuType::Quaternion.ascii_symbol(), "H");
        assert_eq!(QuType::Pariah.ascii_symbol(), "P");
        assert_eq!(QuType::Octonion.ascii_symbol(), "O");
    }

    #[test]
    fn test_weight_constants() {
        let sum: u8 = QuType::ALL.iter().map(|qt| qt.weight()).sum();
        assert_eq!(sum, TOTAL_WEIGHT);
        assert_eq!(TOTAL_WEIGHT, 20);
        assert_eq!(WEIGHT_LCM, 24);
        assert_eq!(WEIGHT_GCD, 2);
    }

    #[test]
    fn test_try_from() {
        assert_eq!(QuType::try_from(0u8), Ok(QuType::Complex));
        assert_eq!(QuType::try_from(3u8), Ok(QuType::Octonion));
        assert!(QuType::try_from(4u8).is_err());
    }
}
