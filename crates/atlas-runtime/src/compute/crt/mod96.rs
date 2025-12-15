//! Magic Division for Base-96 (Resonance Count)
//!
//! Provides fast division and modulo by 96 using magic multiplication.
//!
//! # Categorical Arithmetic Foundation
//!
//! From the two axioms (T = 3, O = 8):
//! - R (resonance) = B × T = 32 × 3 = 96
//! - B (binary) = 2^(O-T) = 2^5 = 32
//! - T (triality) = 3
//!
//! The resonance count 96 is mathematically necessary, deriving from
//! the triality of Spin(8) and the octonion dimension.
//!
//! # Performance
//!
//! Magic division replaces expensive CPU division (~20-40 cycles) with
//! multiplication and shift (~3-4 cycles), yielding 5-10× speedup.
//!
//! # Magic Constant Derivation
//!
//! For division by 96:
//! - MAGIC = ceil(2^64 / 96) = 0x2AAA_AAAA_AAAA_AAAB
//! - floor(x / 96) = (x * MAGIC) >> 64 for x in [0, 2^64)
//!
//! This follows from the identity:
//! floor(x / d) = floor(x * ceil(2^k / d) / 2^k) for suitable k

use crate::hierarchy::level1_constants::RESONANCE_COUNT;

/// Magic constant for division by 96 (for u64 values)
///
/// MAGIC = ceil(2^64 / 96) = 192153584101141163 = 0x02AA_AAAA_AAAA_AAAB
///
/// Derivation: 2^64 / 96 = 192153584101141162.666...
/// ceil() = 192153584101141163
pub const MAGIC_DIV96_64: u64 = 0x02AA_AAAA_AAAA_AAAB;

/// Magic constant for division by 96 as u128 (for wider multiplication)
pub const MAGIC_DIV96_128: u128 = MAGIC_DIV96_64 as u128;

/// Magic constant for division by 3 (for u64 values)
///
/// MAGIC_DIV3 = ceil(2^64 / 3) = 0x5555_5555_5555_5556
///
/// Note: 2^64 / 3 = 6148914691236517205.333...
/// ceil() = 6148914691236517206 = 0x5555_5555_5555_5556
pub const MAGIC_DIV3_64: u64 = 0x5555_5555_5555_5556;

/// Binary factor B = 32 = 2^5 (from categorical arithmetic)
pub const BINARY_FACTOR: u64 = 32;

/// Triality factor T = 3 (from categorical arithmetic)
pub const TRIALITY_FACTOR: u64 = 3;

/// Compute floor(x / 96) using magic multiplication
///
/// Uses the formula: floor(x / 96) = (x * MAGIC) >> 64
///
/// # Arguments
/// * `x` - Value in [0, 2^64)
///
/// # Returns
/// floor(x / 96)
///
/// # Example
/// ```no_run
/// use atlas_runtime::compute::crt::mod96::div96;
/// assert_eq!(div96(96), 1);
/// assert_eq!(div96(192), 2);
/// assert_eq!(div96(95), 0);
/// ```
#[inline(always)]
pub const fn div96(x: u64) -> u64 {
    // (x * MAGIC) >> 64
    // We use u128 multiplication to get the high 64 bits
    ((x as u128 * MAGIC_DIV96_128) >> 64) as u64
}

/// Compute x mod 96 using magic multiplication
///
/// Uses the identity: x mod 96 = x - 96 * floor(x / 96)
/// with fixup for off-by-one errors from magic division.
///
/// # Arguments
/// * `x` - Value in [0, 2^64)
///
/// # Returns
/// x mod 96
///
/// # Example
/// ```no_run
/// use atlas_runtime::compute::crt::mod96::mod96;
/// assert_eq!(mod96(100), 4);
/// assert_eq!(mod96(96), 0);
/// assert_eq!(mod96(95), 95);
/// ```
#[inline(always)]
pub const fn mod96(x: u64) -> u64 {
    let quotient = div96(x);
    // Use wrapping arithmetic to handle potential off-by-one in quotient
    let remainder = x.wrapping_sub(quotient.wrapping_mul(RESONANCE_COUNT as u64));
    // Fix off-by-one: if quotient was too large, remainder wrapped to a huge value
    // In this case, add 96 to get the correct remainder
    if remainder >= (RESONANCE_COUNT as u64) {
        remainder.wrapping_add(RESONANCE_COUNT as u64)
    } else {
        remainder
    }
}

/// Compute (quotient, remainder) = (x / 96, x mod 96) in one operation
///
/// This is more efficient than calling div96 and mod96 separately
/// because it shares the multiplication result.
///
/// # Arguments
/// * `x` - Value in [0, 2^64)
///
/// # Returns
/// (floor(x / 96), x mod 96)
///
/// # Example
/// ```no_run
/// use atlas_runtime::compute::crt::mod96::divmod96;
/// assert_eq!(divmod96(100), (1, 4));
/// assert_eq!(divmod96(288), (3, 0));
/// ```
#[inline(always)]
pub const fn divmod96(x: u64) -> (u64, u64) {
    let mut quotient = div96(x);
    // Use wrapping arithmetic to handle potential off-by-one in quotient
    let mut remainder = x.wrapping_sub(quotient.wrapping_mul(RESONANCE_COUNT as u64));
    // Fix off-by-one: if quotient was too large, remainder wrapped to a huge value
    if remainder >= (RESONANCE_COUNT as u64) {
        quotient = quotient.wrapping_sub(1);
        remainder = remainder.wrapping_add(RESONANCE_COUNT as u64);
    }
    (quotient, remainder)
}

/// Compute floor(x / 3) using magic multiplication (for u64)
///
/// Uses: floor(x / 3) = (x * MAGIC_DIV3) >> 64
#[inline(always)]
pub const fn div3(x: u64) -> u64 {
    ((x as u128 * MAGIC_DIV3_64 as u128) >> 64) as u64
}

/// Compute x mod 3 using magic multiplication (for u64)
#[inline(always)]
pub const fn mod3_u64(x: u64) -> u64 {
    let q = div3(x);
    let r = x.wrapping_sub(q.wrapping_mul(TRIALITY_FACTOR));
    // Fixup for potential off-by-one
    if r >= TRIALITY_FACTOR {
        r.wrapping_add(TRIALITY_FACTOR)
    } else {
        r
    }
}

/// Compute (quotient, remainder) = (x / 3, x mod 3) for u64
#[inline(always)]
pub const fn divmod3(x: u64) -> (u64, u64) {
    let mut q = div3(x);
    let mut r = x.wrapping_sub(q.wrapping_mul(TRIALITY_FACTOR));
    // Fixup for potential off-by-one
    if r >= TRIALITY_FACTOR {
        q = q.wrapping_sub(1);
        r = r.wrapping_add(TRIALITY_FACTOR);
    }
    (q, r)
}

/// 2^64 / 3 (exact integer division)
///
/// 2^64 = 18446744073709551616
/// 2^64 / 3 = 6148914691236517205 remainder 1
pub const POW64_DIV3: u64 = 6148914691236517205;

/// Compute u128 / 3 using only u64 magic division
///
/// For x = high * 2^64 + low:
/// - x / 3 = high * (2^64 / 3) + (high * (2^64 mod 3) + low) / 3
/// - Since 2^64 mod 3 = 1: x / 3 = high * POW64_DIV3 + (high + low) / 3
///
/// This completely avoids u128 native division by using:
/// - u64 magic division for (high + low) / 3
/// - Careful handling of potential overflow in high + low
#[inline(always)]
pub fn divmod3_u128(value: u128) -> (u128, u8) {
    // Split into high and low 64-bit parts
    let low = value as u64;
    let high = (value >> 64) as u64;

    // Compute remainder: (high + low) mod 3
    // Since 2^64 ≡ 1 (mod 3), we have value mod 3 = (high + low) mod 3
    let high_mod3 = mod3_u64(high);
    let low_mod3 = mod3_u64(low);
    let remainder = ((high_mod3 + low_mod3) % 3) as u8;

    // Compute quotient using the formula:
    // x / 3 = high * (2^64 / 3) + (high * (2^64 mod 3) + low) / 3
    //       = high * POW64_DIV3 + (high + low) / 3
    //
    // Since 2^64 mod 3 = 1, we need to add high to low before dividing by 3.
    // We must handle potential overflow when high + low > u64::MAX.

    // high * POW64_DIV3 as u128 (this fits in u128 since high < 2^64 and POW64_DIV3 < 2^64)
    let base_quotient = (high as u128) * (POW64_DIV3 as u128);

    // (high + low) / 3, handling potential overflow
    // If high + low overflows, we have: (high + low) = 2^64 + ((high + low) mod 2^64)
    // So (high + low) / 3 = 2^64 / 3 + ((high + low) mod 2^64) / 3 + adjustment
    let (sum, overflow) = high.overflowing_add(low);
    let additional_quotient = if overflow {
        // (high + low) = 2^64 + sum
        // (2^64 + sum) / 3 = POW64_DIV3 + (1 + sum) / 3
        // (since 2^64 = 3 * POW64_DIV3 + 1)
        let (sum_plus_1, overflow2) = sum.overflowing_add(1);
        let (q, _) = divmod3(sum_plus_1);
        // Handle the extremely rare case of double overflow
        if overflow2 {
            // sum_plus_1 = 2^64 + (sum + 1 - 2^64) = 2^64 + (sum + 1) mod 2^64
            // But sum + 1 ≤ 2^64 (since sum = high + low - 2^64, max is 2^64 - 2)
            // So overflow2 means sum = u64::MAX, sum + 1 = 2^64, so sum_plus_1 = 0
            POW64_DIV3 as u128 + POW64_DIV3 as u128 + 1 // (2^64 + 2^64) / 3
        } else {
            POW64_DIV3 as u128 + q as u128
        }
    } else {
        let (q, _) = divmod3(sum);
        q as u128
    };

    let quotient = base_quotient + additional_quotient;

    (quotient, remainder)
}

/// Compute u128 divmod by 96 using categorical arithmetic: 96 = 32 × 3
///
/// Uses the CRT decomposition:
/// - x / 96 = (x / 32) / 3 = (x >> 5) / 3
/// - x mod 96 = x - 96 * (x / 96)
///
/// This avoids expensive u128 division by combining:
/// - Free shift (divide by 32)
/// - Magic multiplication (divide by 3)
#[inline(always)]
pub fn divmod96_u128(value: u128) -> (u128, u8) {
    // Step 1: Divide by 32 (binary factor B = 2^5) - FREE shift operation
    let div32 = value >> 5;
    let mod32 = (value & 0x1F) as u8; // value mod 32

    // Step 2: Divide div32 by 3 (triality factor T)
    let (quotient, mod3_of_div32) = divmod3_u128(div32);

    // Step 3: Compute remainder
    // value mod 96 = (mod3_of_div32 * 32 + mod32)
    // This follows from: value = 96*q + r where r = (div32 mod 3)*32 + (value mod 32)
    let remainder = mod3_of_div32 * 32 + mod32;

    (quotient, remainder)
}

/// Extract base-96 digit from u128 value and update the value
///
/// This is the core operation for base-96 encoding. It extracts
/// the least significant base-96 digit and shifts the value.
///
/// # Arguments
/// * `value` - Mutable reference to the u128 value
///
/// # Returns
/// The least significant base-96 digit (0-95)
///
/// # Performance
/// For values < 2^64: Uses magic division (~3-4 cycles)
/// For values >= 2^64: Uses native division (~40 cycles)
///
/// For a 96-bit input (12 bytes), approximately:
/// - First 5-6 iterations: native u128 division (value >= 2^64)
/// - Last 9-10 iterations: magic u64 division (value < 2^64)
///
/// This provides ~60% of iterations using the fast path.
#[inline(always)]
pub fn extract_digit96(value: &mut u128) -> u8 {
    // For values that fit in u64, use the direct magic division path
    if *value < (1u128 << 64) {
        let v = *value as u64;
        let (q, r) = divmod96(v);
        *value = q as u128;
        r as u8
    } else {
        // For larger values, use native division
        // The CRT-based approach has too much overhead from overflow handling
        let r = (*value % 96) as u8;
        *value /= 96;
        r
    }
}

/// Alias for extract_digit96 (backward compatibility)
///
/// This function is identical to `extract_digit96` and exists for
/// backward compatibility. Prefer using `extract_digit96` directly.
#[inline(always)]
pub fn extract_digit96_fast(value: &mut u128) -> u8 {
    extract_digit96(value)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_div96() {
        // Basic cases
        assert_eq!(div96(0), 0);
        assert_eq!(div96(95), 0);
        assert_eq!(div96(96), 1);
        assert_eq!(div96(97), 1);
        assert_eq!(div96(191), 1);
        assert_eq!(div96(192), 2);

        // Larger values
        assert_eq!(div96(1000), 10);
        assert_eq!(div96(9600), 100);

        // Edge cases
        assert_eq!(div96(u64::MAX), u64::MAX / 96);
    }

    #[test]
    fn test_mod96() {
        // Basic cases
        assert_eq!(mod96(0), 0);
        assert_eq!(mod96(95), 95);
        assert_eq!(mod96(96), 0);
        assert_eq!(mod96(97), 1);
        assert_eq!(mod96(100), 4);

        // Test full range
        for i in 0..1000u64 {
            assert_eq!(mod96(i), i % 96, "mod96({}) failed", i);
        }

        // Large values
        assert_eq!(mod96(u64::MAX), u64::MAX % 96);
    }

    #[test]
    fn test_divmod96() {
        for i in 0..1000u64 {
            let (q, r) = divmod96(i);
            assert_eq!(q, i / 96, "divmod96({}).0 failed", i);
            assert_eq!(r, i % 96, "divmod96({}).1 failed", i);
        }

        // Verify reconstruction
        for i in 0..1000u64 {
            let (q, r) = divmod96(i);
            assert_eq!(q * 96 + r, i, "reconstruction failed for {}", i);
        }
    }

    #[test]
    fn test_extract_digit96() {
        // Test with small value
        let mut value = 1000u128;
        let d0 = extract_digit96(&mut value); // 1000 % 96 = 40
        assert_eq!(d0, 40);
        assert_eq!(value, 10); // 1000 / 96 = 10

        let d1 = extract_digit96(&mut value); // 10 % 96 = 10
        assert_eq!(d1, 10);
        assert_eq!(value, 0);

        // Test with 12-byte value (96 bits)
        let mut value: u128 = 0xDEAD_BEEF_CAFE_BABE_1234_5678_u128;
        let mut digits = Vec::new();
        while value > 0 {
            digits.push(extract_digit96(&mut value));
        }

        // Reconstruct and verify
        let mut reconstructed: u128 = 0;
        for &d in digits.iter().rev() {
            reconstructed = reconstructed * 96 + d as u128;
        }
        assert_eq!(reconstructed, 0xDEAD_BEEF_CAFE_BABE_1234_5678_u128);
    }

    #[test]
    fn test_extract_digit96_fast() {
        // Test that fast version matches standard version
        for &val in &[0u128, 1, 95, 96, 97, 1000, 10000, 0xFFFF_FFFF_FFFF_FFFFu128] {
            let mut v1 = val;
            let mut v2 = val;
            let d1 = extract_digit96(&mut v1);
            let d2 = extract_digit96_fast(&mut v2);
            assert_eq!(d1, d2, "digits differ for {}", val);
            assert_eq!(v1, v2, "quotients differ for {}", val);
        }
    }

    #[test]
    fn test_magic_constant() {
        // Verify magic constant is correct
        // MAGIC = ceil(2^64 / 96)
        let expected = (1u128 << 64) / 96 + 1; // ceil division
        assert_eq!(MAGIC_DIV96_64, expected as u64);
    }

    #[test]
    fn test_extract_12_bytes() {
        // Test encoding a full 12-byte quantum
        let input: [u8; 12] = [
            0xDE, 0xAD, 0xBE, 0xEF, 0xCA, 0xFE, 0xBA, 0xBE, 0x12, 0x34, 0x56, 0x78,
        ];

        let mut value = u128::from_le_bytes([
            input[0], input[1], input[2], input[3], input[4], input[5], input[6], input[7],
            input[8], input[9], input[10], input[11], 0, 0, 0, 0,
        ]);

        let mut digits = [0u8; 15];
        for digit in digits.iter_mut() {
            *digit = extract_digit96_fast(&mut value);
        }

        // Reconstruct
        let mut reconstructed: u128 = 0;
        for &d in digits.iter().rev() {
            reconstructed = reconstructed * 96 + d as u128;
        }

        let output = reconstructed.to_le_bytes();
        assert_eq!(&output[..12], &input);
    }
}
