//! Generic modular integer type
//!
//! ZMod<N> represents integers modulo N with compile-time modulus.

use std::fmt;
use std::ops::{Add, Mul, Neg, Sub};

/// Generic modular integer with compile-time modulus
#[derive(Clone, Copy, PartialEq, Eq, Hash)]
#[repr(transparent)]
pub struct ZMod<const N: u32>(u32);

impl<const N: u32> ZMod<N> {
    /// Zero value
    pub const ZERO: Self = Self(0);

    /// Create a new ZMod value (reduces modulo N)
    #[inline]
    pub const fn new(value: u32) -> Self {
        Self(value % N)
    }

    /// Get the underlying value
    #[inline]
    pub const fn val(self) -> u32 {
        self.0
    }

    /// Get the modulus
    #[inline]
    pub const fn modulus() -> u32 {
        N
    }

    /// Additive inverse
    #[inline]
    pub const fn neg(self) -> Self {
        if self.0 == 0 {
            Self(0)
        } else {
            Self(N - self.0)
        }
    }
}

impl<const N: u32> Add for ZMod<N> {
    type Output = Self;

    #[inline]
    fn add(self, rhs: Self) -> Self {
        Self((self.0 + rhs.0) % N)
    }
}

impl<const N: u32> Sub for ZMod<N> {
    type Output = Self;

    #[inline]
    fn sub(self, rhs: Self) -> Self {
        Self((self.0 + N - rhs.0) % N)
    }
}

impl<const N: u32> Mul for ZMod<N> {
    type Output = Self;

    #[inline]
    fn mul(self, rhs: Self) -> Self {
        Self(((self.0 as u64 * rhs.0 as u64) % N as u64) as u32)
    }
}

impl<const N: u32> Neg for ZMod<N> {
    type Output = Self;

    #[inline]
    fn neg(self) -> Self {
        self.neg()
    }
}

impl<const N: u32> Default for ZMod<N> {
    fn default() -> Self {
        Self::ZERO
    }
}

impl<const N: u32> fmt::Debug for ZMod<N> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{}(mod {})", self.0, N)
    }
}

impl<const N: u32> fmt::Display for ZMod<N> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{}", self.0)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_zmod_basic() {
        type Z96 = ZMod<96>;

        assert_eq!(Z96::new(0).val(), 0);
        assert_eq!(Z96::new(48).val(), 48);
        assert_eq!(Z96::new(96).val(), 0);
        assert_eq!(Z96::new(100).val(), 4);
    }

    #[test]
    fn test_zmod_add() {
        type Z96 = ZMod<96>;

        assert_eq!((Z96::new(40) + Z96::new(30)).val(), 70);
        assert_eq!((Z96::new(50) + Z96::new(50)).val(), 4);
    }

    #[test]
    fn test_zmod_sub() {
        type Z96 = ZMod<96>;

        assert_eq!((Z96::new(50) - Z96::new(30)).val(), 20);
        assert_eq!((Z96::new(10) - Z96::new(30)).val(), 76);
    }

    #[test]
    fn test_zmod_neg() {
        type Z96 = ZMod<96>;

        assert_eq!(Z96::new(0).neg().val(), 0);
        assert_eq!(Z96::new(1).neg().val(), 95);
        assert_eq!(Z96::new(48).neg().val(), 48);
    }
}
