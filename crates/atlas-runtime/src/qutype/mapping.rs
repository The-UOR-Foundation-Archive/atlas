//! CRT Integration for QuTypes
//!
//! Maps QuTypes to the Chinese Remainder Theorem decomposition:
//! ℤ/96ℤ ≅ ℤ/32ℤ × ℤ/3ℤ
//!
//! Each QuType has a canonical CRT representation based on its weight:
//! - Complex (weight 2): (2, 2) in ℤ/32ℤ × ℤ/3ℤ
//! - Quaternion (weight 4): (4, 1) in ℤ/32ℤ × ℤ/3ℤ
//! - Pariah (weight 6): (6, 0) in ℤ/32ℤ × ℤ/3ℤ
//! - Octonion (weight 8): (8, 2) in ℤ/32ℤ × ℤ/3ℤ

use atlas_primitives::QuType;

/// CRT representation of a QuType weight.
///
/// Stores the weight decomposed into mod-32 and mod-3 components.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct QuTypeCRT {
    /// Weight mod 32 (component in ℤ/32ℤ)
    pub r32: u8,
    /// Weight mod 3 (component in ℤ/3ℤ)
    pub r3: u8,
}

impl QuTypeCRT {
    /// Create a new CRT representation.
    #[must_use]
    #[inline(always)]
    pub const fn new(r32: u8, r3: u8) -> Self {
        Self { r32, r3 }
    }

    /// Reconstruct the weight mod 96 from CRT components.
    ///
    /// Uses the Chinese Remainder Theorem:
    /// x = r32 + 32 * (r3 - r32) * 11 (mod 96)
    /// where 11 is the modular inverse of 32 mod 3.
    ///
    /// Simplified: Since 32 ≡ 2 (mod 3), and 2^(-1) ≡ 2 (mod 3),
    /// we have x = r32 + 32 * ((r3 - r32 mod 3) * 2 mod 3) (mod 96)
    #[must_use]
    #[inline(always)]
    pub const fn to_weight(&self) -> u8 {
        // CRT reconstruction for 96 = 32 × 3
        // We need to find x such that x ≡ r32 (mod 32) and x ≡ r3 (mod 3)
        //
        // Using the formula: x = r32 + 32 * k where k ≡ (r3 - r32) * 32^(-1) (mod 3)
        // Since 32 ≡ 2 (mod 3), and 2^(-1) ≡ 2 (mod 3)
        // k = ((r3 - r32 mod 3) * 2) mod 3

        let r32_mod3 = self.r32 % 3;
        // diff = (r3 - r32_mod3 + 3) mod 3
        let diff = (self.r3 as i16 - r32_mod3 as i16 + 3) as u8 % 3;
        let k = (diff * 2) % 3;
        let result = self.r32 as u16 + 32 * k as u16;
        (result % 96) as u8
    }

    /// Create from a weight value (0-95).
    #[must_use]
    #[inline(always)]
    pub const fn from_weight(weight: u8) -> Self {
        Self {
            r32: weight % 32,
            r3: weight % 3,
        }
    }

    /// Add two CRT representations.
    #[must_use]
    #[inline(always)]
    pub const fn add(self, other: Self) -> Self {
        Self {
            r32: (self.r32 + other.r32) % 32,
            r3: (self.r3 + other.r3) % 3,
        }
    }

    /// Multiply CRT representation by a scalar.
    #[must_use]
    #[inline(always)]
    pub const fn scale(self, scalar: u8) -> Self {
        Self {
            r32: ((self.r32 as u16 * scalar as u16) % 32) as u8,
            r3: ((self.r3 as u16 * scalar as u16) % 3) as u8,
        }
    }

    /// Negate in CRT representation.
    #[must_use]
    #[inline(always)]
    pub const fn neg(self) -> Self {
        Self {
            r32: if self.r32 == 0 { 0 } else { 32 - self.r32 },
            r3: if self.r3 == 0 { 0 } else { 3 - self.r3 },
        }
    }
}

impl Default for QuTypeCRT {
    fn default() -> Self {
        Self::new(0, 0)
    }
}

/// Precomputed CRT representations for each QuType.
///
/// Index by `QuType::index()` to get the CRT representation of its weight.
pub const QUTYPE_CRT_TABLE: [QuTypeCRT; 4] = [
    // Complex: weight 2 → (2 mod 32, 2 mod 3) = (2, 2)
    QuTypeCRT::new(2, 2),
    // Quaternion: weight 4 → (4 mod 32, 4 mod 3) = (4, 1)
    QuTypeCRT::new(4, 1),
    // Pariah: weight 6 → (6 mod 32, 6 mod 3) = (6, 0)
    QuTypeCRT::new(6, 0),
    // Octonion: weight 8 → (8 mod 32, 8 mod 3) = (8, 2)
    QuTypeCRT::new(8, 2),
];

/// Get the CRT representation for a QuType.
#[must_use]
#[inline(always)]
pub const fn qutype_to_crt(qt: QuType) -> QuTypeCRT {
    QUTYPE_CRT_TABLE[qt as usize]
}

/// Extension trait for QuType to get CRT representation.
pub trait QuTypeCRTExt {
    /// Get the CRT representation of this QuType's weight.
    fn to_crt(&self) -> QuTypeCRT;

    /// Get the mod-32 component of the weight.
    fn weight_mod32(&self) -> u8;

    /// Get the mod-3 component of the weight.
    fn weight_mod3(&self) -> u8;
}

impl QuTypeCRTExt for QuType {
    #[inline(always)]
    fn to_crt(&self) -> QuTypeCRT {
        qutype_to_crt(*self)
    }

    #[inline(always)]
    fn weight_mod32(&self) -> u8 {
        QUTYPE_CRT_TABLE[*self as usize].r32
    }

    #[inline(always)]
    fn weight_mod3(&self) -> u8 {
        QUTYPE_CRT_TABLE[*self as usize].r3
    }
}

/// Compute the CRT representation of a transition element's weight.
///
/// Given coefficients [α, β, γ, δ] for [ℂ, ℍ, P, 𝕆], computes:
/// weight = 2α + 4β + 6γ + 8δ (mod 96)
/// as a CRT representation (weight mod 32, weight mod 3).
#[must_use]
pub fn transition_weight_crt(coefficients: [i16; 4]) -> QuTypeCRT {
    let mut r32: i32 = 0;
    let mut r3: i32 = 0;

    for (i, &coeff) in coefficients.iter().enumerate() {
        let crt = QUTYPE_CRT_TABLE[i];
        r32 += coeff as i32 * crt.r32 as i32;
        r3 += coeff as i32 * crt.r3 as i32;
    }

    // Reduce mod 32 and mod 3
    QuTypeCRT::new(r32.rem_euclid(32) as u8, r3.rem_euclid(3) as u8)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_qutype_crt_table() {
        // Verify the precomputed table matches actual weights
        assert_eq!(QUTYPE_CRT_TABLE[0], QuTypeCRT::from_weight(2)); // Complex
        assert_eq!(QUTYPE_CRT_TABLE[1], QuTypeCRT::from_weight(4)); // Quaternion
        assert_eq!(QUTYPE_CRT_TABLE[2], QuTypeCRT::from_weight(6)); // Pariah
        assert_eq!(QUTYPE_CRT_TABLE[3], QuTypeCRT::from_weight(8)); // Octonion
    }

    #[test]
    fn test_crt_roundtrip() {
        // Test that to_weight correctly reconstructs from CRT
        for w in 0..96u8 {
            let crt = QuTypeCRT::from_weight(w);
            let reconstructed = crt.to_weight();
            assert_eq!(
                reconstructed, w,
                "Failed for weight {}: got {:?} -> {}",
                w, crt, reconstructed
            );
        }
    }

    #[test]
    fn test_qutype_weights() {
        assert_eq!(QuType::Complex.to_crt().to_weight(), 2);
        assert_eq!(QuType::Quaternion.to_crt().to_weight(), 4);
        assert_eq!(QuType::Pariah.to_crt().to_weight(), 6);
        assert_eq!(QuType::Octonion.to_crt().to_weight(), 8);
    }

    #[test]
    fn test_crt_addition() {
        // Complex + Quaternion = weight 6 = Pariah
        let c_crt = qutype_to_crt(QuType::Complex);
        let q_crt = qutype_to_crt(QuType::Quaternion);
        let sum = c_crt.add(q_crt);
        assert_eq!(sum.to_weight(), 6);

        // All four: 2 + 4 + 6 + 8 = 20
        let all_sum = QUTYPE_CRT_TABLE
            .iter()
            .fold(QuTypeCRT::default(), |acc, &crt| acc.add(crt));
        assert_eq!(all_sum.to_weight(), 20);
    }

    #[test]
    fn test_crt_scale() {
        // 3 × Complex = 3 × 2 = 6
        let c_crt = qutype_to_crt(QuType::Complex);
        let scaled = c_crt.scale(3);
        assert_eq!(scaled.to_weight(), 6);

        // 5 × Octonion = 5 × 8 = 40
        let o_crt = qutype_to_crt(QuType::Octonion);
        let scaled = o_crt.scale(5);
        assert_eq!(scaled.to_weight(), 40);

        // 12 × Octonion = 12 × 8 = 96 ≡ 0 (mod 96)
        let scaled = o_crt.scale(12);
        assert_eq!(scaled.to_weight(), 0);
    }

    #[test]
    fn test_transition_weight_crt() {
        // 1C + 2H + 3P + 4O = 2 + 8 + 18 + 32 = 60
        let crt = transition_weight_crt([1, 2, 3, 4]);
        assert_eq!(crt.to_weight(), 60);

        // Zero
        let crt = transition_weight_crt([0, 0, 0, 0]);
        assert_eq!(crt.to_weight(), 0);

        // Negative: -1O = -8 ≡ 88 (mod 96)
        let crt = transition_weight_crt([0, 0, 0, -1]);
        assert_eq!(crt.to_weight(), 88);
    }

    #[test]
    fn test_crt_negation() {
        for w in 0..96u8 {
            let crt = QuTypeCRT::from_weight(w);
            let neg = crt.neg();
            let sum = crt.add(neg);
            assert_eq!(sum.to_weight(), 0, "Negation failed for weight {}", w);
        }
    }

    #[test]
    fn test_weight_mod_components() {
        assert_eq!(QuType::Complex.weight_mod32(), 2);
        assert_eq!(QuType::Complex.weight_mod3(), 2);

        assert_eq!(QuType::Quaternion.weight_mod32(), 4);
        assert_eq!(QuType::Quaternion.weight_mod3(), 1);

        assert_eq!(QuType::Pariah.weight_mod32(), 6);
        assert_eq!(QuType::Pariah.weight_mod3(), 0);

        assert_eq!(QuType::Octonion.weight_mod32(), 8);
        assert_eq!(QuType::Octonion.weight_mod3(), 2);
    }
}
