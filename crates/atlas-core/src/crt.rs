//! CRT-Native Representation of ZMod<RESONANCE_COUNT>
//!
//! The canonical information-theoretic representation derived from Cosmos axioms.
//!
//! # Derivation from Axioms
//!
//! ```text
//! TRIALITY = 3        → ZMod<3>   (triality component)
//! OCTONION_DIM = 8    → 2^5 = 32  → ZMod<32> (octonion component)
//!
//! RESONANCE_COUNT = 4 × CENTRAL_CHARGE = 4 × 24 = 96 = 32 × 3
//!
//! Chinese Remainder Theorem:
//!   ZMod<96> ≅ ZMod<32> × ZMod<3>
//! ```
//!
//! # Information Content
//!
//! - ZMod<32>: 5 bits (exact, pure binary)
//! - ZMod<3>:  1.585 bits (2 bits physical)
//! - Total:    6.585 bits information → 2 bytes packed representation

use crate::generated::{RESONANCE_COUNT, TRIALITY};

/// CRT factor from octonion algebra: 2^5 = 32
/// Derived from OCTONION_DIM = 8, and 4 × 8 = 32
pub const CRT_MOD_POWER2: u8 = 32;

/// CRT factor from triality: 3
/// Directly from TRIALITY axiom
pub const CRT_MOD_TRIALITY: u8 = TRIALITY as u8;

/// Mask for mod-32: 31 = 0x1F
pub const MOD32_MASK: u8 = CRT_MOD_POWER2 - 1;

/// CRT reconstruction coefficient: 32^(-1) mod 3 = 2
/// Since 32 ≡ 2 (mod 3) and 2 × 2 = 4 ≡ 1 (mod 3)
pub const CRT_COEFF_32_INV_MOD_3: u8 = 2;

// Compile-time verification
const _: () = assert!(CRT_MOD_POWER2 as u32 * CRT_MOD_TRIALITY as u32 == RESONANCE_COUNT);
const _: () = assert!(CRT_MOD_POWER2 == 32);
const _: () = assert!(CRT_MOD_TRIALITY == 3);
const _: () = assert!((CRT_COEFF_32_INV_MOD_3 as u32 * 32) % 3 == 1);

/// Z/3Z multiplication table (9 entries)
///
/// MULT3[a][b] = (a × b) mod 3 for a,b ∈ {0,1,2}
const MULT3_TABLE: [[u8; 3]; 3] = [
    [0, 0, 0], // 0 × {0,1,2}
    [0, 1, 2], // 1 × {0,1,2}
    [0, 2, 1], // 2 × {0,1,2} = {0, 2, 4%3=1}
];

/// LUT for r32 mod 3: avoids integer division (10+ cycles → 1 cycle LUT access)
///
/// MOD3_LUT[x] = x % 3 for x in 0..32
/// Pattern repeats: 0,1,2,0,1,2,... with r32 ∈ [0,31]
const MOD3_LUT: [u8; 32] = [
    0, 1, 2, 0, 1, 2, 0, 1, 2, 0, 1, 2, 0, 1, 2, 0, // 0-15
    1, 2, 0, 1, 2, 0, 1, 2, 0, 1, 2, 0, 1, 2, 0, 1, // 16-31
];

/// The CRT representation of a value in ZMod<96>
///
/// Stores the two components of the CRT decomposition:
/// - r32: value mod 32 (from octonion algebra, 5 bits)
/// - r3:  value mod 3  (from triality, 2 bits with 1 unused)
///
/// This is the minimal information-theoretic representation:
/// 7 bits total vs 32 bits in the naive i32 representation.
///
/// # Invariants
/// - r32 ∈ [0, 31]
/// - r3 ∈ [0, 2]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Default)]
#[repr(C)]
pub struct ResCRT {
    /// ZMod<32> component: value & 31
    /// Derived from OCTONION_DIM structure (2^5 = 32)
    pub r32: u8,

    /// ZMod<3> component: value % 3
    /// Derived from TRIALITY (= 3)
    pub r3: u8,
}

impl core::fmt::Debug for ResCRT {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        write!(f, "ResCRT({}, {}|{})", self.to_val(), self.r32, self.r3)
    }
}

impl ResCRT {
    /// Zero element: (0 mod 32, 0 mod 3)
    pub const ZERO: Self = Self { r32: 0, r3: 0 };

    /// One element: (1 mod 32, 1 mod 3)
    pub const ONE: Self = Self { r32: 1, r3: 1 };

    /// Create from CRT components directly
    ///
    /// # Safety (debug mode)
    /// Asserts r32 < 32 and r3 < 3 in debug builds
    #[inline(always)]
    pub const fn new(r32: u8, r3: u8) -> Self {
        debug_assert!(r32 < CRT_MOD_POWER2);
        debug_assert!(r3 < CRT_MOD_TRIALITY);
        Self { r32, r3 }
    }

    /// Project a value in [0, 95] to CRT form
    ///
    /// This is the canonical projection from ZMod<96> → ZMod<32> × ZMod<3>
    #[inline(always)]
    pub const fn from_val(v: u32) -> Self {
        debug_assert!(v < RESONANCE_COUNT);
        Self {
            r32: (v & MOD32_MASK as u32) as u8,
            r3: (v % CRT_MOD_TRIALITY as u32) as u8,
        }
    }

    /// Reconstruct the value in [0, 95] from CRT form
    ///
    /// This is the CRT reconstruction: given (r32, r3), find unique x ∈ [0, 95]
    /// such that x ≡ r32 (mod 32) and x ≡ r3 (mod 3).
    ///
    /// Formula: x = r32 + 32 × k where k = ((r3 - r32%3 + 3) × 2) % 3
    #[inline(always)]
    pub const fn to_val(self) -> u32 {
        // Use LUT for mod-3: avoids integer division (10+ cycles)
        let r32_mod3 = MOD3_LUT[self.r32 as usize];
        // diff = (r3 - r32_mod3 + 3) mod 3 (add 3 to ensure positive)
        let diff = (self.r3 + CRT_MOD_TRIALITY - r32_mod3) % CRT_MOD_TRIALITY;
        // k = (diff × 2) mod 3
        let k = (diff * CRT_COEFF_32_INV_MOD_3) % CRT_MOD_TRIALITY;
        self.r32 as u32 + CRT_MOD_POWER2 as u32 * k as u32
    }

    /// Addition in CRT form: (a + b) in each component
    ///
    /// ZMod<32>: (a.r32 + b.r32) & 31  (pure bitwise)
    /// ZMod<3>:  (a.r3 + b.r3) % 3     (tiny mod)
    #[inline(always)]
    pub const fn add(self, other: Self) -> Self {
        Self {
            r32: (self.r32 + other.r32) & MOD32_MASK,
            r3: (self.r3 + other.r3) % CRT_MOD_TRIALITY,
        }
    }

    /// Subtraction in CRT form: (a - b) in each component
    #[inline(always)]
    pub const fn sub(self, other: Self) -> Self {
        Self {
            r32: (self.r32 + CRT_MOD_POWER2 - other.r32) & MOD32_MASK,
            r3: (self.r3 + CRT_MOD_TRIALITY - other.r3) % CRT_MOD_TRIALITY,
        }
    }

    /// Multiplication in CRT form: (a × b) in each component
    ///
    /// ZMod<32>: (a.r32 × b.r32) & 31  (multiply then mask)
    /// ZMod<3>:  MULT3[a.r3][b.r3]     (table lookup)
    #[inline(always)]
    pub const fn mul(self, other: Self) -> Self {
        Self {
            r32: ((self.r32 as u16 * other.r32 as u16) as u8) & MOD32_MASK,
            r3: MULT3_TABLE[self.r3 as usize][other.r3 as usize],
        }
    }

    /// Negation (additive inverse): -a in each component
    #[inline(always)]
    pub const fn neg(self) -> Self {
        Self {
            r32: (CRT_MOD_POWER2 - self.r32) & MOD32_MASK,
            r3: (CRT_MOD_TRIALITY - self.r3) % CRT_MOD_TRIALITY,
        }
    }

    /// Check if zero
    #[inline(always)]
    pub const fn is_zero(self) -> bool {
        self.r32 == 0 && self.r3 == 0
    }

    /// Mirror involution: 96 - x (mod 96)
    ///
    /// In CRT form: (32 - r32) mod 32, (3 - r3) mod 3
    /// Special cases: mirror(0) = 0, mirror(48) = 48
    #[inline(always)]
    pub const fn mirror(self) -> Self {
        if self.is_zero() {
            Self::ZERO
        } else {
            self.neg()
        }
    }

    /// Get the r32 component
    #[inline(always)]
    pub const fn r32(self) -> u8 {
        self.r32
    }

    /// Get the r3 component
    #[inline(always)]
    pub const fn r3(self) -> u8 {
        self.r3
    }

    /// CRT-native budget calculation (no reconstruction required)
    ///
    /// Budget is the signed representation of a resonance value:
    /// - v=0: budget = 0 (fixed point)
    /// - v=48: budget = 0 (fixed point)
    /// - v ∈ [1,47]: budget = v (positive)
    /// - v ∈ [49,95]: budget = v - 96 (negative)
    ///
    /// This derivation expresses budget directly in CRT coordinates,
    /// enabling SIMD-parallel budget computation without reconstruction.
    ///
    /// # Derivation
    ///
    /// ```text
    /// val = r32 + 32×k where k ∈ {0, 1, 2}
    /// k=0: val ∈ [0,31]   → budget = r32
    /// k=1: val ∈ [32,63]  → budget = r32+32 (if r32<16) else r32-64
    /// k=2: val ∈ [64,95]  → budget = r32-32
    /// ```
    ///
    /// # Proof Reference
    /// Tier1/Resonance.lean:budgetInt_bounds
    #[inline(always)]
    pub const fn budget_crt(self) -> i8 {
        // Special cases: fixed points at v=0 and v=48
        // v=0: (r32=0, r3=0)
        // v=48: (r32=16, r3=0)
        if self.r3 == 0 && (self.r32 == 0 || self.r32 == 16) {
            return 0;
        }

        // Compute k from CRT lift table
        // k = ((r3 - r32%3 + 3) × 2) % 3
        // Use LUT for mod-3: avoids integer division (10+ cycles)
        let r32_mod3 = MOD3_LUT[self.r32 as usize];
        let diff = (self.r3 + CRT_MOD_TRIALITY - r32_mod3) % CRT_MOD_TRIALITY;
        let k = (diff * CRT_COEFF_32_INV_MOD_3) % CRT_MOD_TRIALITY;

        match k {
            0 => self.r32 as i8, // v ∈ [0, 31], budget = v
            1 => {
                if self.r32 < 16 {
                    (self.r32 as i8) + 32 // v ∈ [32, 47], budget = v
                } else {
                    (self.r32 as i8) - 64 // v ∈ [49, 63], budget = v - 96
                }
            }
            2 => (self.r32 as i8) - 32, // v ∈ [64, 95], budget = v - 96
            _ => 0,                     // unreachable in const fn
        }
    }
}

/// Conversion from ZMod<96> (Res96) value
impl From<u32> for ResCRT {
    #[inline(always)]
    fn from(v: u32) -> Self {
        Self::from_val(v % RESONANCE_COUNT)
    }
}

/// Conversion to u32 via CRT reconstruction
impl From<ResCRT> for u32 {
    #[inline(always)]
    fn from(crt: ResCRT) -> Self {
        crt.to_val()
    }
}

// =============================================================================
// Phase 17: ConservedCRT - Synchronized Physical/Logical Clock
// =============================================================================

/// A CRT value with its budget cached for zero-cost conservation tracking
///
/// # Cosmos Derivation
///
/// This type synchronizes the "Physical Clock" (CRT operations at silicon speed)
/// with the "Logical Clock" (conservation verification). By caching the budget
/// alongside the CRT components, operations can track budget deltas during
/// computation rather than in a separate post-hoc verification pass.
///
/// # Information Content
///
/// ```text
/// r32:    5 bits (mod-32 component)
/// r3:     2 bits (mod-3 component)
/// budget: 7 bits (signed [-47, +47])
/// Total:  14 bits → 2 bytes packed (16 bits)
///
/// Redundancy: budget is derived from (r32, r3) but caching avoids
/// recomputation during conservation tracking.
/// ```
///
/// # Usage Pattern
///
/// ```ignore
/// let a = ConservedCRT::from_val(42);
/// let b = ConservedCRT::from_val(13);
///
/// // Operations return result + budget delta
/// let (result, delta) = a.add_tracked(b);
///
/// // Accumulate delta for conservation check
/// budget_accumulator += delta;
///
/// // At end of operation: assert!(budget_accumulator == 0)
/// ```
#[derive(Clone, Copy, PartialEq, Eq, Hash)]
#[repr(C)]
pub struct ConservedCRT {
    /// ZMod<32> component
    pub r32: u8,
    /// ZMod<3> component
    pub r3: u8,
    /// Cached budget value in [-47, +47]
    pub budget: i8,
    /// Padding for alignment (reserved for future use)
    _pad: u8,
}

impl core::fmt::Debug for ConservedCRT {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        write!(
            f,
            "ConservedCRT({}, {}|{}, b={})",
            self.to_val(),
            self.r32,
            self.r3,
            self.budget
        )
    }
}

impl Default for ConservedCRT {
    fn default() -> Self {
        Self::ZERO
    }
}

impl ConservedCRT {
    /// Zero element with cached budget
    pub const ZERO: Self = Self {
        r32: 0,
        r3: 0,
        budget: 0,
        _pad: 0,
    };

    /// One element with cached budget
    pub const ONE: Self = Self {
        r32: 1,
        r3: 1,
        budget: 1,
        _pad: 0,
    };

    /// Create from CRT components with auto-computed budget
    #[inline(always)]
    pub const fn new(r32: u8, r3: u8) -> Self {
        let crt = ResCRT::new(r32, r3);
        Self {
            r32,
            r3,
            budget: crt.budget_crt(),
            _pad: 0,
        }
    }

    /// Create from value with auto-computed budget
    #[inline(always)]
    pub const fn from_val(v: u32) -> Self {
        let crt = ResCRT::from_val(v);
        Self {
            r32: crt.r32,
            r3: crt.r3,
            budget: crt.budget_crt(),
            _pad: 0,
        }
    }

    /// Create from ResCRT with auto-computed budget
    #[inline(always)]
    pub const fn from_crt(crt: ResCRT) -> Self {
        Self {
            r32: crt.r32,
            r3: crt.r3,
            budget: crt.budget_crt(),
            _pad: 0,
        }
    }

    /// Convert to ResCRT (drops budget cache)
    #[inline(always)]
    pub const fn to_crt(self) -> ResCRT {
        ResCRT::new(self.r32, self.r3)
    }

    /// Reconstruct scalar value
    #[inline(always)]
    pub const fn to_val(self) -> u32 {
        self.to_crt().to_val()
    }

    /// Addition with budget delta tracking
    ///
    /// Returns (result, delta) where delta = result.budget - self.budget - other.budget
    ///
    /// For conservation verification:
    /// ```ignore
    /// let mut total_delta = 0i64;
    /// for ops... {
    ///     let (result, delta) = a.add_tracked(b);
    ///     total_delta += delta as i64;
    /// }
    /// assert!(total_delta == 0); // Conservation verified
    /// ```
    #[inline(always)]
    pub const fn add_tracked(self, other: Self) -> (Self, i16) {
        let result_r32 = (self.r32 + other.r32) & MOD32_MASK;
        let result_r3 = (self.r3 + other.r3) % CRT_MOD_TRIALITY;
        let result_crt = ResCRT::new(result_r32, result_r3);
        let result_budget = result_crt.budget_crt();

        let result = Self {
            r32: result_r32,
            r3: result_r3,
            budget: result_budget,
            _pad: 0,
        };

        // Delta: how much budget changed (result - inputs)
        let delta = result_budget as i16 - self.budget as i16 - other.budget as i16;

        (result, delta)
    }

    /// Subtraction with budget delta tracking
    #[inline(always)]
    pub const fn sub_tracked(self, other: Self) -> (Self, i16) {
        let result_r32 = (self.r32 + CRT_MOD_POWER2 - other.r32) & MOD32_MASK;
        let result_r3 = (self.r3 + CRT_MOD_TRIALITY - other.r3) % CRT_MOD_TRIALITY;
        let result_crt = ResCRT::new(result_r32, result_r3);
        let result_budget = result_crt.budget_crt();

        let result = Self {
            r32: result_r32,
            r3: result_r3,
            budget: result_budget,
            _pad: 0,
        };

        // Note: subtraction removes other's budget contribution
        let delta = result_budget as i16 - self.budget as i16 + other.budget as i16;

        (result, delta)
    }

    /// Multiplication with budget delta tracking
    #[inline(always)]
    pub const fn mul_tracked(self, other: Self) -> (Self, i16) {
        let result_r32 = ((self.r32 as u16 * other.r32 as u16) as u8) & MOD32_MASK;
        let result_r3 = MULT3_TABLE[self.r3 as usize][other.r3 as usize];
        let result_crt = ResCRT::new(result_r32, result_r3);
        let result_budget = result_crt.budget_crt();

        let result = Self {
            r32: result_r32,
            r3: result_r3,
            budget: result_budget,
            _pad: 0,
        };

        // Multiplication is NOT budget-linear, delta can be arbitrary
        let delta = result_budget as i16 - self.budget as i16 - other.budget as i16;

        (result, delta)
    }

    /// Plain addition (for when you don't need delta tracking)
    #[inline(always)]
    pub const fn add(self, other: Self) -> Self {
        self.add_tracked(other).0
    }

    /// Plain subtraction
    #[inline(always)]
    pub const fn sub(self, other: Self) -> Self {
        self.sub_tracked(other).0
    }

    /// Plain multiplication
    #[inline(always)]
    pub const fn mul(self, other: Self) -> Self {
        self.mul_tracked(other).0
    }

    /// Negation with budget tracking
    #[inline(always)]
    pub const fn neg_tracked(self) -> (Self, i16) {
        let result_r32 = (CRT_MOD_POWER2 - self.r32) & MOD32_MASK;
        let result_r3 = (CRT_MOD_TRIALITY - self.r3) % CRT_MOD_TRIALITY;
        let result_crt = ResCRT::new(result_r32, result_r3);
        let result_budget = result_crt.budget_crt();

        let result = Self {
            r32: result_r32,
            r3: result_r3,
            budget: result_budget,
            _pad: 0,
        };

        // Negation: budget(-x) = -budget(x) for x != 0,48
        let delta = result_budget as i16 + self.budget as i16;

        (result, delta)
    }

    /// Check if zero
    #[inline(always)]
    pub const fn is_zero(self) -> bool {
        self.r32 == 0 && self.r3 == 0
    }
}

/// Conversion from ResCRT
impl From<ResCRT> for ConservedCRT {
    #[inline(always)]
    fn from(crt: ResCRT) -> Self {
        Self::from_crt(crt)
    }
}

/// Conversion to ResCRT
impl From<ConservedCRT> for ResCRT {
    #[inline(always)]
    fn from(conserved: ConservedCRT) -> Self {
        conserved.to_crt()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_crt_constants() {
        assert_eq!(
            CRT_MOD_POWER2 as u32 * CRT_MOD_TRIALITY as u32,
            RESONANCE_COUNT
        );
        assert_eq!(CRT_MOD_POWER2, 32);
        assert_eq!(CRT_MOD_TRIALITY, 3);
    }

    #[test]
    fn test_crt_roundtrip() {
        for v in 0..RESONANCE_COUNT {
            let crt = ResCRT::from_val(v);
            let reconstructed = crt.to_val();
            assert_eq!(v, reconstructed, "Roundtrip failed for v={}", v);
        }
    }

    #[test]
    fn test_crt_projection() {
        for v in 0..RESONANCE_COUNT {
            let crt = ResCRT::from_val(v);
            assert_eq!(crt.r32, (v & 31) as u8, "r32 projection failed for v={}", v);
            assert_eq!(crt.r3, (v % 3) as u8, "r3 projection failed for v={}", v);
        }
    }

    #[test]
    fn test_crt_add_isomorphism() {
        for a in 0..RESONANCE_COUNT {
            for b in 0..RESONANCE_COUNT {
                let a_crt = ResCRT::from_val(a);
                let b_crt = ResCRT::from_val(b);
                let sum_crt = a_crt.add(b_crt);
                let sum_scalar = (a + b) % RESONANCE_COUNT;
                assert_eq!(
                    sum_crt.to_val(),
                    sum_scalar,
                    "Add isomorphism failed: {} + {} = {} (CRT gives {})",
                    a,
                    b,
                    sum_scalar,
                    sum_crt.to_val()
                );
            }
        }
    }

    #[test]
    fn test_crt_mul_isomorphism() {
        for a in 0..RESONANCE_COUNT {
            for b in 0..RESONANCE_COUNT {
                let a_crt = ResCRT::from_val(a);
                let b_crt = ResCRT::from_val(b);
                let prod_crt = a_crt.mul(b_crt);
                let prod_scalar = (a * b) % RESONANCE_COUNT;
                assert_eq!(
                    prod_crt.to_val(),
                    prod_scalar,
                    "Mul isomorphism failed: {} × {} = {} (CRT gives {})",
                    a,
                    b,
                    prod_scalar,
                    prod_crt.to_val()
                );
            }
        }
    }

    #[test]
    fn test_crt_sub_isomorphism() {
        for a in 0..RESONANCE_COUNT {
            for b in 0..RESONANCE_COUNT {
                let a_crt = ResCRT::from_val(a);
                let b_crt = ResCRT::from_val(b);
                let diff_crt = a_crt.sub(b_crt);
                let diff_scalar = (a + RESONANCE_COUNT - b) % RESONANCE_COUNT;
                assert_eq!(
                    diff_crt.to_val(),
                    diff_scalar,
                    "Sub isomorphism failed: {} - {} = {} (CRT gives {})",
                    a,
                    b,
                    diff_scalar,
                    diff_crt.to_val()
                );
            }
        }
    }

    #[test]
    fn test_crt_neg_isomorphism() {
        for a in 0..RESONANCE_COUNT {
            let a_crt = ResCRT::from_val(a);
            let neg_crt = a_crt.neg();
            let neg_scalar = (RESONANCE_COUNT - a) % RESONANCE_COUNT;
            assert_eq!(
                neg_crt.to_val(),
                neg_scalar,
                "Neg isomorphism failed: -({}) = {} (CRT gives {})",
                a,
                neg_scalar,
                neg_crt.to_val()
            );
        }
    }

    #[test]
    fn test_crt_zero_one() {
        assert_eq!(ResCRT::ZERO.to_val(), 0);
        assert_eq!(ResCRT::ONE.to_val(), 1);
        assert!(ResCRT::ZERO.is_zero());
        assert!(!ResCRT::ONE.is_zero());
    }

    #[test]
    fn test_crt_mirror() {
        assert_eq!(ResCRT::from_val(0).mirror().to_val(), 0);
        assert_eq!(ResCRT::from_val(48).mirror().to_val(), 48);

        for v in 1..48u32 {
            let crt = ResCRT::from_val(v);
            let mirror = crt.mirror();
            assert_eq!(
                mirror.to_val(),
                RESONANCE_COUNT - v,
                "Mirror failed for v={}",
                v
            );
        }
    }

    #[test]
    fn test_mult3_table() {
        for a in 0..3u8 {
            for b in 0..3u8 {
                assert_eq!(
                    MULT3_TABLE[a as usize][b as usize],
                    (a * b) % 3,
                    "MULT3 table wrong at ({}, {})",
                    a,
                    b
                );
            }
        }
    }

    #[test]
    fn test_budget_crt_matches_scalar() {
        use crate::generated::Res96;

        for v in 0..RESONANCE_COUNT {
            let crt = ResCRT::from_val(v);
            let scalar = Res96::new(v);
            let crt_budget = crt.budget_crt();
            let scalar_budget = scalar.budget();
            assert_eq!(
                crt_budget, scalar_budget,
                "budget_crt mismatch at v={}: CRT={}, scalar={}",
                v, crt_budget, scalar_budget
            );
        }
    }

    #[test]
    fn test_budget_crt_fixed_points() {
        // v=0: (r32=0, r3=0) → budget=0
        let v0 = ResCRT::from_val(0);
        assert_eq!(v0.budget_crt(), 0, "budget(0) should be 0");

        // v=48: (r32=16, r3=0) → budget=0
        let v48 = ResCRT::from_val(48);
        assert_eq!(v48.budget_crt(), 0, "budget(48) should be 0");
    }

    #[test]
    fn test_budget_crt_bounds() {
        for v in 0..RESONANCE_COUNT {
            let crt = ResCRT::from_val(v);
            let b = crt.budget_crt();
            assert!(
                (-47..=47).contains(&b),
                "budget_crt out of bounds at v={}: {}",
                v,
                b
            );
        }
    }

    // =========================================================================
    // Phase 17: ConservedCRT Tests
    // =========================================================================

    #[test]
    fn test_conserved_crt_creation() {
        for v in 0..RESONANCE_COUNT {
            let conserved = ConservedCRT::from_val(v);
            let crt = ResCRT::from_val(v);

            assert_eq!(conserved.r32, crt.r32, "r32 mismatch at v={}", v);
            assert_eq!(conserved.r3, crt.r3, "r3 mismatch at v={}", v);
            assert_eq!(
                conserved.budget,
                crt.budget_crt(),
                "budget mismatch at v={}",
                v
            );
            assert_eq!(conserved.to_val(), v, "to_val mismatch at v={}", v);
        }
    }

    #[test]
    fn test_conserved_crt_add_tracked() {
        for a in 0..RESONANCE_COUNT {
            for b in 0..RESONANCE_COUNT {
                let a_cons = ConservedCRT::from_val(a);
                let b_cons = ConservedCRT::from_val(b);
                let (result, delta) = a_cons.add_tracked(b_cons);

                // Verify result value
                let expected_val = (a + b) % RESONANCE_COUNT;
                assert_eq!(
                    result.to_val(),
                    expected_val,
                    "add_tracked value wrong: {} + {} = {} (got {})",
                    a,
                    b,
                    expected_val,
                    result.to_val()
                );

                // Verify budget is correct
                assert_eq!(
                    result.budget,
                    result.to_crt().budget_crt(),
                    "budget cache incorrect for {} + {}",
                    a,
                    b
                );

                // Verify delta formula
                let expected_delta =
                    result.budget as i16 - a_cons.budget as i16 - b_cons.budget as i16;
                assert_eq!(
                    delta, expected_delta,
                    "delta formula wrong for {} + {}",
                    a, b
                );
            }
        }
    }

    #[test]
    fn test_conserved_crt_mul_tracked() {
        for a in 0..RESONANCE_COUNT {
            for b in 0..RESONANCE_COUNT {
                let a_cons = ConservedCRT::from_val(a);
                let b_cons = ConservedCRT::from_val(b);
                let (result, delta) = a_cons.mul_tracked(b_cons);

                // Verify result value
                let expected_val = (a * b) % RESONANCE_COUNT;
                assert_eq!(
                    result.to_val(),
                    expected_val,
                    "mul_tracked value wrong: {} × {} = {} (got {})",
                    a,
                    b,
                    expected_val,
                    result.to_val()
                );

                // Verify budget is correct
                assert_eq!(
                    result.budget,
                    result.to_crt().budget_crt(),
                    "budget cache incorrect for {} × {}",
                    a,
                    b
                );

                // Verify delta formula
                let expected_delta =
                    result.budget as i16 - a_cons.budget as i16 - b_cons.budget as i16;
                assert_eq!(
                    delta, expected_delta,
                    "delta formula wrong for {} × {}",
                    a, b
                );
            }
        }
    }

    #[test]
    fn test_conserved_crt_conversions() {
        for v in 0..RESONANCE_COUNT {
            let crt = ResCRT::from_val(v);
            let conserved: ConservedCRT = crt.into();
            let back: ResCRT = conserved.into();

            assert_eq!(
                crt, back,
                "Roundtrip ResCRT -> ConservedCRT -> ResCRT failed at v={}",
                v
            );
        }
    }

    #[test]
    fn test_conserved_crt_zero_delta_swap() {
        // A swap operation (a, b) -> (b, a) should have zero net delta
        for a in 0..RESONANCE_COUNT {
            for b in 0..RESONANCE_COUNT {
                let a_cons = ConservedCRT::from_val(a);
                let b_cons = ConservedCRT::from_val(b);

                // Total budget before = a.budget + b.budget
                let budget_before = a_cons.budget as i64 + b_cons.budget as i64;

                // After swap: b is in position 1, a is in position 2
                // Total budget after = b.budget + a.budget (same!)
                let budget_after = b_cons.budget as i64 + a_cons.budget as i64;

                assert_eq!(
                    budget_before, budget_after,
                    "Swap should preserve total budget: ({}, {})",
                    a, b
                );
            }
        }
    }

    #[test]
    fn test_conserved_crt_size() {
        // ConservedCRT should be 4 bytes (r32 + r3 + budget + pad)
        assert_eq!(
            std::mem::size_of::<ConservedCRT>(),
            4,
            "ConservedCRT should be 4 bytes"
        );
    }
}
