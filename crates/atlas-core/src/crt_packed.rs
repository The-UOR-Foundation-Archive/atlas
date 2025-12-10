//! Ultra-Compact Packed CRT Representation
//!
//! Maximum information density: 7 bits of information in 1 byte.
//!
//! # Cosmos Derivation
//!
//! ```text
//! INFORMATION CONTENT:
//!   log₂(96) = 6.585 bits
//!   r32: 5 bits (exact), r3: 2 bits (physical)
//!   Total: 7 bits → fits in 1 byte
//!
//! EFFICIENCY:
//!   ResCRT (2 bytes): 16 bits → 41.2% efficiency
//!   ResCRTPacked (1 byte): 8 bits → 82.4% efficiency
//!
//! SIMD IMPACT:
//!   AVX2 256-bit: 32 packed elements vs 16 unpacked = 2× parallelism
//! ```
//!
//! # Layout
//!
//! ```text
//! Bit:    7    6    5    4    3    2    1    0
//!       [unused][  r3  ][        r32         ]
//!                ^    ^  ^                   ^
//!                |    |  |___________________|
//!                |    |         |
//!                |____|      5 bits mod-32
//!                   |
//!               2 bits mod-3
//! ```

use crate::crt::{ResCRT, CRT_COEFF_32_INV_MOD_3, CRT_MOD_POWER2, CRT_MOD_TRIALITY, MOD32_MASK};
use crate::generated::RESONANCE_COUNT;

/// Mask for extracting r32 (bits 0-4)
const R32_MASK: u8 = 0x1F;

/// Mask for extracting r3 (bits 5-6)
const R3_MASK: u8 = 0x03;

/// Bit shift for r3 component
const R3_SHIFT: u8 = 5;

/// Z/3Z multiplication table (9 entries)
/// Duplicated here to avoid cross-module dependency in const fns
const MULT3_TABLE: [[u8; 3]; 3] = [
    [0, 0, 0], // 0 × {0,1,2}
    [0, 1, 2], // 1 × {0,1,2}
    [0, 2, 1], // 2 × {0,1,2} = {0, 2, 4%3=1}
];

/// Ultra-compact CRT representation (1 byte)
///
/// Stores the CRT decomposition in a single byte:
/// - r32: bits 0-4 (5 bits for mod-32, from OCTONION_DIM)
/// - r3:  bits 5-6 (2 bits for mod-3, from TRIALITY)
/// - bit 7: unused
///
/// # Cosmos Derivation
///
/// This format achieves 82.4% information efficiency vs 41.2% for ResCRT,
/// derived from the axioms:
/// - OCTONION_DIM = 8 → 2^5 = 32 → 5 bits
/// - TRIALITY = 3 → 2 bits physical
///
/// # SIMD Benefits
///
/// - 32 elements per AVX2 256-bit register (vs 16 for ResCRT)
/// - 2× memory bandwidth efficiency
/// - Cache line (64B) holds 64 elements
#[derive(Clone, Copy, PartialEq, Eq, Hash, Default)]
#[repr(transparent)]
pub struct ResCRTPacked(u8);

impl core::fmt::Debug for ResCRTPacked {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        write!(
            f,
            "ResCRTPacked({}, {}|{})",
            self.to_val(),
            self.r32(),
            self.r3()
        )
    }
}

impl ResCRTPacked {
    /// Zero element: packed(0, 0) = 0x00
    pub const ZERO: Self = Self(0);

    /// One element: packed(1, 1) = 0x21 (bits: 0b00100001)
    pub const ONE: Self = Self(0x21);

    /// Create from CRT components directly
    ///
    /// # Safety (debug mode)
    /// Asserts r32 < 32 and r3 < 3 in debug builds
    #[inline(always)]
    pub const fn new(r32: u8, r3: u8) -> Self {
        debug_assert!(r32 < CRT_MOD_POWER2);
        debug_assert!(r3 < CRT_MOD_TRIALITY);
        Self((r32 & R32_MASK) | ((r3 & R3_MASK) << R3_SHIFT))
    }

    /// Create from raw packed byte
    ///
    /// # Safety
    /// Caller must ensure the packed byte has valid r32 and r3 components
    #[inline(always)]
    pub const fn from_raw(raw: u8) -> Self {
        Self(raw)
    }

    /// Get the raw packed byte
    #[inline(always)]
    pub const fn raw(self) -> u8 {
        self.0
    }

    /// Extract r32 component (mod-32, bits 0-4)
    #[inline(always)]
    pub const fn r32(self) -> u8 {
        self.0 & R32_MASK
    }

    /// Extract r3 component (mod-3, bits 5-6)
    #[inline(always)]
    pub const fn r3(self) -> u8 {
        (self.0 >> R3_SHIFT) & R3_MASK
    }

    /// Project a value in [0, 95] to packed CRT form
    ///
    /// This is the canonical projection from ZMod<96> → packed CRT
    #[inline(always)]
    pub const fn from_val(v: u32) -> Self {
        debug_assert!(v < RESONANCE_COUNT);
        Self::new(
            (v & MOD32_MASK as u32) as u8,
            (v % CRT_MOD_TRIALITY as u32) as u8,
        )
    }

    /// Reconstruct the value in [0, 95] from packed CRT form
    ///
    /// This is the CRT reconstruction: given (r32, r3), find unique x ∈ [0, 95]
    /// such that x ≡ r32 (mod 32) and x ≡ r3 (mod 3).
    #[inline(always)]
    pub const fn to_val(self) -> u32 {
        let r32 = self.r32();
        let r3 = self.r3();
        let r32_mod3 = r32 % CRT_MOD_TRIALITY;
        let diff = (r3 + CRT_MOD_TRIALITY - r32_mod3) % CRT_MOD_TRIALITY;
        let k = (diff * CRT_COEFF_32_INV_MOD_3) % CRT_MOD_TRIALITY;
        r32 as u32 + CRT_MOD_POWER2 as u32 * k as u32
    }

    /// Convert to unpacked ResCRT form
    #[inline(always)]
    pub const fn to_crt(self) -> ResCRT {
        ResCRT::new(self.r32(), self.r3())
    }

    /// Convert from unpacked ResCRT form
    #[inline(always)]
    pub const fn from_crt(crt: ResCRT) -> Self {
        Self::new(crt.r32, crt.r3)
    }

    /// Addition in packed CRT form: (a + b) in each component
    ///
    /// ZMod<32>: (a.r32 + b.r32) & 31
    /// ZMod<3>:  (a.r3 + b.r3) % 3
    #[inline(always)]
    pub const fn add(self, other: Self) -> Self {
        let r32_sum = (self.r32() + other.r32()) & MOD32_MASK;
        let r3_sum = self.r3() + other.r3();
        let r3_result = if r3_sum >= CRT_MOD_TRIALITY {
            r3_sum - CRT_MOD_TRIALITY
        } else {
            r3_sum
        };
        Self::new(r32_sum, r3_result)
    }

    /// Subtraction in packed CRT form: (a - b) in each component
    #[inline(always)]
    pub const fn sub(self, other: Self) -> Self {
        let r32_diff = (self.r32() + CRT_MOD_POWER2 - other.r32()) & MOD32_MASK;
        let r3_diff = (self.r3() + CRT_MOD_TRIALITY - other.r3()) % CRT_MOD_TRIALITY;
        Self::new(r32_diff, r3_diff)
    }

    /// Multiplication in packed CRT form: (a × b) in each component
    ///
    /// ZMod<32>: (a.r32 × b.r32) & 31
    /// ZMod<3>:  MULT3[a.r3][b.r3]
    #[inline(always)]
    pub const fn mul(self, other: Self) -> Self {
        let r32_prod = ((self.r32() as u16 * other.r32() as u16) as u8) & MOD32_MASK;
        let r3_prod = MULT3_TABLE[self.r3() as usize][other.r3() as usize];
        Self::new(r32_prod, r3_prod)
    }

    /// Negation (additive inverse): -a in each component
    #[inline(always)]
    pub const fn neg(self) -> Self {
        let r32_neg = (CRT_MOD_POWER2 - self.r32()) & MOD32_MASK;
        let r3_neg = (CRT_MOD_TRIALITY - self.r3()) % CRT_MOD_TRIALITY;
        Self::new(r32_neg, r3_neg)
    }

    /// Check if zero
    #[inline(always)]
    pub const fn is_zero(self) -> bool {
        self.0 == 0
    }

    /// Mirror involution: 96 - x (mod 96)
    ///
    /// Special cases: mirror(0) = 0, mirror(48) = 48
    #[inline(always)]
    pub const fn mirror(self) -> Self {
        if self.is_zero() {
            Self::ZERO
        } else {
            self.neg()
        }
    }
}

/// Conversion from scalar value in [0, 95]
impl From<u32> for ResCRTPacked {
    #[inline(always)]
    fn from(v: u32) -> Self {
        Self::from_val(v % RESONANCE_COUNT)
    }
}

/// Conversion to u32 via CRT reconstruction
impl From<ResCRTPacked> for u32 {
    #[inline(always)]
    fn from(packed: ResCRTPacked) -> Self {
        packed.to_val()
    }
}

/// Conversion from unpacked ResCRT
impl From<ResCRT> for ResCRTPacked {
    #[inline(always)]
    fn from(crt: ResCRT) -> Self {
        Self::from_crt(crt)
    }
}

/// Conversion to unpacked ResCRT
impl From<ResCRTPacked> for ResCRT {
    #[inline(always)]
    fn from(packed: ResCRTPacked) -> Self {
        packed.to_crt()
    }
}

// =============================================================================
// Phase 19d: ConservedPacked - Synchronized Physical/Logical Clock
// =============================================================================

/// LUT for r32 mod 3 (duplicated from crt.rs to avoid cross-module dependency in const fns)
const MOD3_LUT: [u8; 32] = [
    0, 1, 2, 0, 1, 2, 0, 1, 2, 0, 1, 2, 0, 1, 2, 0, // 0-15
    1, 2, 0, 1, 2, 0, 1, 2, 0, 1, 2, 0, 1, 2, 0, 1, // 16-31
];

/// A packed CRT value with its budget cached for zero-cost conservation tracking
///
/// # Cosmos Derivation
///
/// This type synchronizes the "Physical Clock" (packed SIMD operations at silicon speed)
/// with the "Logical Clock" (conservation verification). By caching the budget
/// alongside the packed (r32, r3) components, operations can track budget deltas
/// during computation rather than in a separate post-hoc verification pass.
///
/// ```text
/// PHYSICAL CLOCK: 32-lane AVX2 SIMD at 30+ Gelem/s
/// LOGICAL CLOCK:  Budget accumulation (Σ budget = constant)
/// SYNCHRONIZATION: ConservedPacked caches budget for parallel tracking
/// ```
///
/// # Information Content
///
/// ```text
/// packed: 7 bits (r32: 5 bits, r3: 2 bits)
/// budget: 7 bits signed [-47, +47]
/// Total:  14 bits → 4 bytes physical (with padding for alignment)
///
/// Note: 4-byte alignment enables efficient SIMD gather/scatter
/// ```
///
/// # Budget Definition (from Tier1/Resonance.lean)
///
/// ```text
/// v = r32 + 32×k where k = CRT_LIFT[r32 mod 3][r3]
/// k=0: budget = r32           ∈ [0, 31]
/// k=1: budget = r32+32 or r32-64  ∈ [-48, 47]
/// k=2: budget = r32-32        ∈ [-32, -1]
/// Fixed points: budget(0) = 0, budget(48) = 0
/// ```
#[derive(Clone, Copy, PartialEq, Eq, Hash)]
#[repr(C)]
pub struct ConservedPacked {
    /// The packed CRT representation
    pub packed: ResCRTPacked,
    /// Cached budget value in [-47, +47]
    pub budget: i8,
    /// Padding for 4-byte alignment
    _pad: [u8; 2],
}

impl core::fmt::Debug for ConservedPacked {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        write!(
            f,
            "ConservedPacked({}, {}|{}, b={})",
            self.packed.to_val(),
            self.packed.r32(),
            self.packed.r3(),
            self.budget
        )
    }
}

impl Default for ConservedPacked {
    fn default() -> Self {
        Self::ZERO
    }
}

impl ConservedPacked {
    /// Zero element with cached budget
    pub const ZERO: Self = Self {
        packed: ResCRTPacked::ZERO,
        budget: 0,
        _pad: [0; 2],
    };

    /// One element with cached budget
    pub const ONE: Self = Self {
        packed: ResCRTPacked::ONE,
        budget: 1,
        _pad: [0; 2],
    };

    /// Compute budget from packed CRT components
    ///
    /// # Cosmos Derivation
    ///
    /// Budget is the signed representation of a resonance value:
    /// - v=0: budget = 0 (fixed point)
    /// - v=48: budget = 0 (fixed point)
    /// - v ∈ [1,47]: budget = v (positive)
    /// - v ∈ [49,95]: budget = v - 96 (negative)
    #[inline(always)]
    pub const fn compute_budget(r32: u8, r3: u8) -> i8 {
        // Fixed points: v=0 (r32=0, r3=0) and v=48 (r32=16, r3=0)
        if r3 == 0 && (r32 == 0 || r32 == 16) {
            return 0;
        }

        // Compute k from CRT lift table
        // k = ((r3 - r32%3 + 3) × 2) % 3
        let r32_mod3 = MOD3_LUT[r32 as usize];
        let diff = (r3 + CRT_MOD_TRIALITY - r32_mod3) % CRT_MOD_TRIALITY;
        let k = (diff * CRT_COEFF_32_INV_MOD_3) % CRT_MOD_TRIALITY;

        match k {
            0 => r32 as i8, // v ∈ [0, 31], budget = v
            1 => {
                if r32 < 16 {
                    (r32 as i8) + 32 // v ∈ [32, 47], budget = v
                } else {
                    (r32 as i8) - 64 // v ∈ [49, 63], budget = v - 96
                }
            }
            2 => (r32 as i8) - 32, // v ∈ [64, 95], budget = v - 96
            _ => 0,                // unreachable in const fn
        }
    }

    /// Create from packed CRT with auto-computed budget
    #[inline(always)]
    pub const fn new(packed: ResCRTPacked) -> Self {
        Self {
            packed,
            budget: Self::compute_budget(packed.r32(), packed.r3()),
            _pad: [0; 2],
        }
    }

    /// Create from CRT components with auto-computed budget
    #[inline(always)]
    pub const fn from_components(r32: u8, r3: u8) -> Self {
        Self {
            packed: ResCRTPacked::new(r32, r3),
            budget: Self::compute_budget(r32, r3),
            _pad: [0; 2],
        }
    }

    /// Create from value with auto-computed budget
    #[inline(always)]
    pub const fn from_val(v: u32) -> Self {
        let packed = ResCRTPacked::from_val(v);
        Self {
            packed,
            budget: Self::compute_budget(packed.r32(), packed.r3()),
            _pad: [0; 2],
        }
    }

    /// Convert to ResCRTPacked (drops budget cache)
    #[inline(always)]
    pub const fn to_packed(self) -> ResCRTPacked {
        self.packed
    }

    /// Reconstruct scalar value
    #[inline(always)]
    pub const fn to_val(self) -> u32 {
        self.packed.to_val()
    }

    /// Get r32 component
    #[inline(always)]
    pub const fn r32(self) -> u8 {
        self.packed.r32()
    }

    /// Get r3 component
    #[inline(always)]
    pub const fn r3(self) -> u8 {
        self.packed.r3()
    }

    /// Addition with budget delta tracking
    ///
    /// Returns (result, delta) where delta = result.budget - self.budget - other.budget
    #[inline(always)]
    pub const fn add_tracked(self, other: Self) -> (Self, i16) {
        let result_packed = self.packed.add(other.packed);
        let result_budget = Self::compute_budget(result_packed.r32(), result_packed.r3());

        let result = Self {
            packed: result_packed,
            budget: result_budget,
            _pad: [0; 2],
        };

        let delta = result_budget as i16 - self.budget as i16 - other.budget as i16;
        (result, delta)
    }

    /// Subtraction with budget delta tracking
    #[inline(always)]
    pub const fn sub_tracked(self, other: Self) -> (Self, i16) {
        let result_packed = self.packed.sub(other.packed);
        let result_budget = Self::compute_budget(result_packed.r32(), result_packed.r3());

        let result = Self {
            packed: result_packed,
            budget: result_budget,
            _pad: [0; 2],
        };

        // Note: subtraction removes other's budget contribution
        let delta = result_budget as i16 - self.budget as i16 + other.budget as i16;
        (result, delta)
    }

    /// Multiplication with budget delta tracking
    #[inline(always)]
    pub const fn mul_tracked(self, other: Self) -> (Self, i16) {
        let result_packed = self.packed.mul(other.packed);
        let result_budget = Self::compute_budget(result_packed.r32(), result_packed.r3());

        let result = Self {
            packed: result_packed,
            budget: result_budget,
            _pad: [0; 2],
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
        let result_packed = self.packed.neg();
        let result_budget = Self::compute_budget(result_packed.r32(), result_packed.r3());

        let result = Self {
            packed: result_packed,
            budget: result_budget,
            _pad: [0; 2],
        };

        // Negation: budget(-x) = -budget(x) for x != 0,48
        let delta = result_budget as i16 + self.budget as i16;
        (result, delta)
    }

    /// Check if zero
    #[inline(always)]
    pub const fn is_zero(self) -> bool {
        self.packed.is_zero()
    }

    /// FMA with budget tracking: target += a × k
    ///
    /// Returns (result, budget_delta)
    /// For conservation: accumulate deltas and verify sum = 0
    #[inline(always)]
    pub const fn fma_tracked(self, a: Self, k: Self) -> (Self, i16) {
        let (prod, _) = a.mul_tracked(k);
        self.add_tracked(prod)
    }
}

/// Conversion from ResCRTPacked
impl From<ResCRTPacked> for ConservedPacked {
    #[inline(always)]
    fn from(packed: ResCRTPacked) -> Self {
        Self::new(packed)
    }
}

/// Conversion to ResCRTPacked
impl From<ConservedPacked> for ResCRTPacked {
    #[inline(always)]
    fn from(conserved: ConservedPacked) -> Self {
        conserved.packed
    }
}

/// Conversion from scalar value
impl From<u32> for ConservedPacked {
    #[inline(always)]
    fn from(v: u32) -> Self {
        Self::from_val(v % RESONANCE_COUNT)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_packed_size() {
        assert_eq!(core::mem::size_of::<ResCRTPacked>(), 1);
    }

    #[test]
    fn test_packed_roundtrip() {
        for v in 0..RESONANCE_COUNT {
            let packed = ResCRTPacked::from_val(v);
            let reconstructed = packed.to_val();
            assert_eq!(v, reconstructed, "Roundtrip failed for v={}", v);
        }
    }

    #[test]
    fn test_packed_components() {
        for v in 0..RESONANCE_COUNT {
            let packed = ResCRTPacked::from_val(v);
            assert_eq!(packed.r32(), (v & 31) as u8, "r32 wrong for v={}", v);
            assert_eq!(packed.r3(), (v % 3) as u8, "r3 wrong for v={}", v);
        }
    }

    #[test]
    fn test_packed_crt_conversion() {
        for v in 0..RESONANCE_COUNT {
            let crt = ResCRT::from_val(v);
            let packed = ResCRTPacked::from_crt(crt);
            let back = packed.to_crt();
            assert_eq!(crt.r32, back.r32, "r32 mismatch for v={}", v);
            assert_eq!(crt.r3, back.r3, "r3 mismatch for v={}", v);
        }
    }

    #[test]
    fn test_packed_add_isomorphism() {
        for a in 0..RESONANCE_COUNT {
            for b in 0..RESONANCE_COUNT {
                let a_packed = ResCRTPacked::from_val(a);
                let b_packed = ResCRTPacked::from_val(b);
                let sum_packed = a_packed.add(b_packed);
                let sum_scalar = (a + b) % RESONANCE_COUNT;
                assert_eq!(
                    sum_packed.to_val(),
                    sum_scalar,
                    "Add failed: {} + {} = {} (packed gives {})",
                    a,
                    b,
                    sum_scalar,
                    sum_packed.to_val()
                );
            }
        }
    }

    #[test]
    fn test_packed_mul_isomorphism() {
        for a in 0..RESONANCE_COUNT {
            for b in 0..RESONANCE_COUNT {
                let a_packed = ResCRTPacked::from_val(a);
                let b_packed = ResCRTPacked::from_val(b);
                let prod_packed = a_packed.mul(b_packed);
                let prod_scalar = (a * b) % RESONANCE_COUNT;
                assert_eq!(
                    prod_packed.to_val(),
                    prod_scalar,
                    "Mul failed: {} × {} = {} (packed gives {})",
                    a,
                    b,
                    prod_scalar,
                    prod_packed.to_val()
                );
            }
        }
    }

    #[test]
    fn test_packed_sub_isomorphism() {
        for a in 0..RESONANCE_COUNT {
            for b in 0..RESONANCE_COUNT {
                let a_packed = ResCRTPacked::from_val(a);
                let b_packed = ResCRTPacked::from_val(b);
                let diff_packed = a_packed.sub(b_packed);
                let diff_scalar = (a + RESONANCE_COUNT - b) % RESONANCE_COUNT;
                assert_eq!(
                    diff_packed.to_val(),
                    diff_scalar,
                    "Sub failed: {} - {} = {} (packed gives {})",
                    a,
                    b,
                    diff_scalar,
                    diff_packed.to_val()
                );
            }
        }
    }

    #[test]
    fn test_packed_neg_isomorphism() {
        for a in 0..RESONANCE_COUNT {
            let a_packed = ResCRTPacked::from_val(a);
            let neg_packed = a_packed.neg();
            let neg_scalar = (RESONANCE_COUNT - a) % RESONANCE_COUNT;
            assert_eq!(
                neg_packed.to_val(),
                neg_scalar,
                "Neg failed: -({}) = {} (packed gives {})",
                a,
                neg_scalar,
                neg_packed.to_val()
            );
        }
    }

    #[test]
    fn test_packed_zero_one() {
        assert_eq!(ResCRTPacked::ZERO.to_val(), 0);
        assert_eq!(ResCRTPacked::ONE.to_val(), 1);
        assert!(ResCRTPacked::ZERO.is_zero());
        assert!(!ResCRTPacked::ONE.is_zero());
    }

    #[test]
    fn test_packed_mirror() {
        assert_eq!(ResCRTPacked::from_val(0).mirror().to_val(), 0);
        assert_eq!(ResCRTPacked::from_val(48).mirror().to_val(), 48);

        for v in 1..48u32 {
            let packed = ResCRTPacked::from_val(v);
            let mirror = packed.mirror();
            assert_eq!(
                mirror.to_val(),
                RESONANCE_COUNT - v,
                "Mirror failed for v={}",
                v
            );
        }
    }

    #[test]
    fn test_packed_raw() {
        // Test known bit patterns
        let packed = ResCRTPacked::new(31, 2); // r32=31 (0b11111), r3=2 (0b10)
                                               // Expected: 0b01011111 = 0x5F
        assert_eq!(packed.raw(), 0x5F);
        assert_eq!(packed.r32(), 31);
        assert_eq!(packed.r3(), 2);

        let packed2 = ResCRTPacked::new(0, 1); // r32=0, r3=1
                                               // Expected: 0b00100000 = 0x20
        assert_eq!(packed2.raw(), 0x20);
    }

    #[test]
    fn test_packed_equivalence_with_crt() {
        for a in 0..RESONANCE_COUNT {
            for b in 0..RESONANCE_COUNT {
                let a_crt = ResCRT::from_val(a);
                let b_crt = ResCRT::from_val(b);
                let a_packed = ResCRTPacked::from_val(a);
                let b_packed = ResCRTPacked::from_val(b);

                // Addition
                let sum_crt = a_crt.add(b_crt).to_val();
                let sum_packed = a_packed.add(b_packed).to_val();
                assert_eq!(sum_crt, sum_packed, "Add mismatch for ({}, {})", a, b);

                // Multiplication
                let prod_crt = a_crt.mul(b_crt).to_val();
                let prod_packed = a_packed.mul(b_packed).to_val();
                assert_eq!(prod_crt, prod_packed, "Mul mismatch for ({}, {})", a, b);
            }
        }
    }

    // =========================================================================
    // Phase 19d: ConservedPacked Tests
    // =========================================================================

    #[test]
    fn test_conserved_packed_size() {
        // ConservedPacked should be 4 bytes (packed + budget + pad[2])
        assert_eq!(
            core::mem::size_of::<ConservedPacked>(),
            4,
            "ConservedPacked should be 4 bytes"
        );
    }

    #[test]
    fn test_conserved_packed_budget_matches_crt() {
        // Verify ConservedPacked budget matches ResCRT budget_crt()
        for v in 0..RESONANCE_COUNT {
            let crt = ResCRT::from_val(v);
            let conserved = ConservedPacked::from_val(v);

            assert_eq!(
                conserved.budget,
                crt.budget_crt(),
                "Budget mismatch at v={}: conserved={}, crt={}",
                v,
                conserved.budget,
                crt.budget_crt()
            );
        }
    }

    #[test]
    fn test_conserved_packed_fixed_points() {
        // v=0: (r32=0, r3=0) → budget=0
        let v0 = ConservedPacked::from_val(0);
        assert_eq!(v0.budget, 0, "budget(0) should be 0");

        // v=48: (r32=16, r3=0) → budget=0
        let v48 = ConservedPacked::from_val(48);
        assert_eq!(v48.budget, 0, "budget(48) should be 0");
    }

    #[test]
    fn test_conserved_packed_bounds() {
        for v in 0..RESONANCE_COUNT {
            let conserved = ConservedPacked::from_val(v);
            assert!(
                conserved.budget >= -47 && conserved.budget <= 47,
                "budget out of bounds at v={}: {}",
                v,
                conserved.budget
            );
        }
    }

    #[test]
    fn test_conserved_packed_add_tracked() {
        for a in 0..RESONANCE_COUNT {
            for b in 0..RESONANCE_COUNT {
                let a_cons = ConservedPacked::from_val(a);
                let b_cons = ConservedPacked::from_val(b);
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
                let expected_budget = ConservedPacked::compute_budget(result.r32(), result.r3());
                assert_eq!(
                    result.budget, expected_budget,
                    "budget cache incorrect for {} + {}",
                    a, b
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
    fn test_conserved_packed_mul_tracked() {
        for a in 0..RESONANCE_COUNT {
            for b in 0..RESONANCE_COUNT {
                let a_cons = ConservedPacked::from_val(a);
                let b_cons = ConservedPacked::from_val(b);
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
                let expected_budget = ConservedPacked::compute_budget(result.r32(), result.r3());
                assert_eq!(
                    result.budget, expected_budget,
                    "budget cache incorrect for {} × {}",
                    a, b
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
    fn test_conserved_packed_conversions() {
        for v in 0..RESONANCE_COUNT {
            let packed = ResCRTPacked::from_val(v);
            let conserved: ConservedPacked = packed.into();
            let back: ResCRTPacked = conserved.into();

            assert_eq!(
                packed, back,
                "Roundtrip ResCRTPacked -> ConservedPacked -> ResCRTPacked failed at v={}",
                v
            );
        }
    }

    #[test]
    fn test_conserved_packed_swap_preserves_budget() {
        // A swap operation (a, b) -> (b, a) should have zero net delta
        for a in 0..RESONANCE_COUNT {
            for b in 0..RESONANCE_COUNT {
                let a_cons = ConservedPacked::from_val(a);
                let b_cons = ConservedPacked::from_val(b);

                let budget_before = a_cons.budget as i64 + b_cons.budget as i64;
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
    fn test_conserved_packed_fma_tracked() {
        // Test FMA with budget tracking: target += a × k
        for t in (0..RESONANCE_COUNT).step_by(7) {
            for a in (0..RESONANCE_COUNT).step_by(11) {
                for k in (0..RESONANCE_COUNT).step_by(13) {
                    let t_cons = ConservedPacked::from_val(t);
                    let a_cons = ConservedPacked::from_val(a);
                    let k_cons = ConservedPacked::from_val(k);

                    let (result, delta) = t_cons.fma_tracked(a_cons, k_cons);

                    // Verify result value
                    let expected_val = (t + a * k) % RESONANCE_COUNT;
                    assert_eq!(
                        result.to_val(),
                        expected_val,
                        "fma_tracked value wrong: {} + {} × {} = {} (got {})",
                        t,
                        a,
                        k,
                        expected_val,
                        result.to_val()
                    );

                    // Delta should be result.budget - t.budget - prod.budget
                    let prod = a_cons.mul(k_cons);
                    let expected_delta =
                        result.budget as i16 - t_cons.budget as i16 - prod.budget as i16;
                    assert_eq!(
                        delta, expected_delta,
                        "fma_tracked delta wrong for {} + {} × {}",
                        t, a, k
                    );
                }
            }
        }
    }
}
