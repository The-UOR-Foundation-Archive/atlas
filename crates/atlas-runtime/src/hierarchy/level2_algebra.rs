//! Level 2: Algebraic Structure of ZMod<RESONANCE_COUNT>
//!
//! The ring Z/96Z has rich algebraic structure that enables parallelism:
//!
//! # Chinese Remainder Theorem Decomposition
//!
//! 96 = 32 × 3 = 2^5 × 3, and gcd(32, 3) = 1, so:
//!
//! ```text
//! ZMod<96> ≅ ZMod<32> × ZMod<3>
//! ```
//!
//! This isomorphism lets us compute (a × b) mod 96 as:
//! 1. (a × b) mod 32 = (a × b) & 31  (single bitwise AND!)
//! 2. (a × b) mod 3 using tiny 3×3 table
//! 3. CRT reconstruction to recover mod-96 result
//!
//! # Mirror Involution
//!
//! The map r ↦ (96 - r) mod 96 is an involution with:
//! - Fixed points: 0 and 48
//! - 47 complementary pairs: (r, 96-r) for r ∈ [1, 47]
//! - Property: budgetInt(mirror(r)) = -budgetInt(r)

use super::level1_constants::RESONANCE_COUNT;

/// CRT factor: power of 2 component
/// 96 = 32 × 3, so the power-of-2 factor is 32 = 2^5
pub const CRT_FACTOR_POWER2: u32 = 32;

/// CRT factor: odd component
/// 96 = 32 × 3, so the odd factor is 3
pub const CRT_FACTOR_ODD: u32 = 3;

/// Bit mask for mod-32 operation
/// (x mod 32) = x & 31
pub const MOD32_MASK: u32 = CRT_FACTOR_POWER2 - 1;

/// Mirror point: RESONANCE_COUNT / 2 = 48
/// The non-zero fixed point of the mirror involution
pub const MIRROR_POINT: u32 = RESONANCE_COUNT / 2;

/// CRT reconstruction coefficient: 32^(-1) mod 3
/// Since 32 ≡ 2 (mod 3) and 2 × 2 = 4 ≡ 1 (mod 3), we have 32^(-1) ≡ 2 (mod 3)
pub const CRT_COEFF_32_INV_MOD_3: u32 = 2;

/// CRT reconstruction coefficient: 3^(-1) mod 32
/// Since 3 × 11 = 33 ≡ 1 (mod 32), we have 3^(-1) ≡ 11 (mod 32)
pub const CRT_COEFF_3_INV_MOD_32: u32 = 11;

// Compile-time verification
const _: () = assert!(CRT_FACTOR_POWER2 * CRT_FACTOR_ODD == RESONANCE_COUNT);
const _: () = assert!(CRT_FACTOR_POWER2 == 32);
const _: () = assert!(CRT_FACTOR_ODD == 3);
const _: () = assert!(CRT_FACTOR_POWER2 & (CRT_FACTOR_POWER2 - 1) == 0); // power of 2
const _: () = assert!(MOD32_MASK == 31);
const _: () = assert!(MIRROR_POINT == 48);

// Verify CRT coefficients
const _: () = assert!((CRT_COEFF_32_INV_MOD_3 * 32) % 3 == 1);
const _: () = assert!((CRT_COEFF_3_INV_MOD_32 * 3) % 32 == 1);

/// Precomputed mod-3 table: `MOD3_TABLE\[x\] = x mod 3` for x ∈ \[0, 95\]
/// Size: 96 bytes (fits in single cache line pair)
pub const MOD3_TABLE: [u8; RESONANCE_COUNT as usize] = const_mod3_table();

/// Precomputed 3×3 multiplication table for Z/3Z
/// `MULT3\[a\]\[b\] = (a × b) mod 3` for a,b ∈ {0,1,2}
pub const MULT3_TABLE: [[u8; 3]; 3] = [
    [0, 0, 0], // 0 × {0,1,2}
    [0, 1, 2], // 1 × {0,1,2}
    [0, 2, 1], // 2 × {0,1,2}  (note: 2×2=4≡1)
];

/// Generate mod-3 table at compile time
const fn const_mod3_table() -> [u8; RESONANCE_COUNT as usize] {
    let mut table = [0u8; RESONANCE_COUNT as usize];
    let mut i = 0usize;
    while i < RESONANCE_COUNT as usize {
        table[i] = (i % 3) as u8;
        i += 1;
    }
    table
}

/// Compute x mod 3 via table lookup (for values in [0, 95])
#[inline(always)]
pub const fn mod3(x: u32) -> u32 {
    MOD3_TABLE[x as usize] as u32
}

/// Compute x mod 32 via bitwise AND
#[inline(always)]
pub const fn mod32(x: u32) -> u32 {
    x & MOD32_MASK
}

/// Mirror involution: r ↦ (RESONANCE_COUNT - r) mod RESONANCE_COUNT
#[inline(always)]
pub const fn mirror(r: u32) -> u32 {
    if r == 0 {
        0
    } else {
        RESONANCE_COUNT - r
    }
}

/// CRT reconstruction: given r32 = x mod 32 and r3 = x mod 3, recover x mod 96
///
/// Formula: x = r32 + 32 × k where k = ((r3 - r32 mod 3) × 2) mod 3
#[inline(always)]
pub const fn crt_reconstruct(r32: u32, r3: u32) -> u32 {
    let r32_mod3 = mod3(r32);
    // diff = (r3 - r32_mod3 + 3) mod 3  (add 3 to ensure positive before mod)
    let diff = (r3 + 3 - r32_mod3) % 3;
    // k = (diff × 2) mod 3
    let k = (diff * CRT_COEFF_32_INV_MOD_3) % 3;
    // result = r32 + 32 × k
    r32 + 32 * k
}

/// Multiply two values mod RESONANCE_COUNT using CRT decomposition
#[inline(always)]
pub const fn mult_crt(a: u32, b: u32) -> u32 {
    // Compute full product (max 95 × 95 = 9025)
    let product = a * b;

    // Mod-32 component (pure bitwise)
    let r32 = mod32(product);

    // Mod-3 component
    let a3 = mod3(a);
    let b3 = mod3(b);
    let r3 = MULT3_TABLE[a3 as usize][b3 as usize] as u32;

    // CRT reconstruction
    crt_reconstruct(r32, r3)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_crt_factorization() {
        assert_eq!(CRT_FACTOR_POWER2 * CRT_FACTOR_ODD, RESONANCE_COUNT);
    }

    #[test]
    fn test_mod3_table() {
        for i in 0..RESONANCE_COUNT {
            assert_eq!(MOD3_TABLE[i as usize], (i % 3) as u8);
        }
    }

    #[test]
    fn test_mult3_table() {
        for a in 0..3u32 {
            for b in 0..3u32 {
                assert_eq!(MULT3_TABLE[a as usize][b as usize], ((a * b) % 3) as u8);
            }
        }
    }

    #[test]
    fn test_mirror_involution() {
        // Fixed points
        assert_eq!(mirror(0), 0);
        assert_eq!(mirror(MIRROR_POINT), MIRROR_POINT);

        // Involution property: mirror(mirror(x)) = x
        for x in 0..RESONANCE_COUNT {
            assert_eq!(mirror(mirror(x)), x);
        }

        // Complementary pairs
        for x in 1..MIRROR_POINT {
            assert_eq!(mirror(x) + x, RESONANCE_COUNT);
        }
    }

    #[test]
    fn test_crt_reconstruct() {
        // Verify CRT reconstruction for all values
        for x in 0..RESONANCE_COUNT {
            let r32 = x % 32;
            let r3 = x % 3;
            assert_eq!(
                crt_reconstruct(r32, r3),
                x,
                "CRT reconstruction failed for x={}",
                x
            );
        }
    }

    #[test]
    fn test_mult_crt() {
        // Verify CRT multiplication matches direct computation
        for a in 0..RESONANCE_COUNT {
            for b in 0..RESONANCE_COUNT {
                let expected = (a * b) % RESONANCE_COUNT;
                let result = mult_crt(a, b);
                assert_eq!(
                    result, expected,
                    "CRT mult failed for {}×{}: got {}, expected {}",
                    a, b, result, expected
                );
            }
        }
    }
}
