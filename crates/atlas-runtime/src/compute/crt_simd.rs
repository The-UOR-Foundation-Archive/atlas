//! CRT-Native SIMD Operations
//!
//! SIMD operations on the packed ResCRT representation.
//! Each ResCRT is 2 bytes: [r32: u8, r3: u8]
//! AVX2 256-bit registers hold 16 ResCRT values.
//!
//! # Memory Layout
//!
//! ```text
//! ResCRT[0] ResCRT[1] ... ResCRT[15]
//! [r32|r3]  [r32|r3]  ... [r32|r3]
//!   2B        2B      ...   2B
//! |------------ 32 bytes ------------|
//!              AVX2 256-bit
//! ```
//!
//! # Operations
//!
//! All operations stay in CRT form. No reconstruction during compute.
//! - Load: Split packed bytes into r32 and r3 vectors
//! - Store: Merge r32 and r3 vectors into packed bytes
//! - Arithmetic: Operate on r32 and r3 independently

#[cfg(target_arch = "x86_64")]
use std::arch::x86_64::*;

use atlas_core::crt::{ResCRT, CRT_MOD_POWER2, CRT_MOD_TRIALITY, MOD32_MASK};

/// LUT for mod-3 addition: input [0,4] → output [0,2]
/// Cosmos derivation: TRIALITY = 3 encodes exactly 5 possible sums
#[cfg(target_arch = "x86_64")]
const MOD3_ADD_LUT: [u8; 16] = [0, 1, 2, 0, 1, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0];

/// LUT for k.r3=2 multiplication: 0→0, 1→2, 2→1
#[cfg(target_arch = "x86_64")]
const MULT3_BY2_LUT: [u8; 16] = [0, 2, 1, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0];

/// LUT for CRT lift k computation: k = ((diff * 2) % 3)
/// where diff = (r3 - r32%3 + 3) % 3
/// Input: diff ∈ [0, 2], Output: k ∈ {0, 2, 1} (note: 2*0=0, 2*1=2, 2*2≡1 mod 3)
#[cfg(target_arch = "x86_64")]
const CRT_LIFT_K_LUT: [u8; 16] = [0, 2, 1, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0];

/// Number of ResCRT values per AVX2 register
/// 256 bits / 16 bits per ResCRT = 16 elements
pub const CRT_LANES: usize = 16;

// =============================================================================
// Phase 20: Pure Cosmos - Masked SIMD for CRT Remainder Handling
// =============================================================================
//
// All operations must use SIMD. No scalar fallbacks.
// Masked SIMD handles 1-15 element remainders.

/// Static mask table for CRT remainder elements (1-15)
/// Each element is a 16-bit mask (0xFFFF or 0x0000)
/// Index by (16 - count) to get mask where first `count` 16-bit lanes are 0xFFFF
#[cfg(target_arch = "x86_64")]
static CRT_MASK_TABLE: [u16; 32] = [
    // First 16 words: all 0xFFFF (for loading offset 0 = 16 elements)
    0xFFFF, 0xFFFF, 0xFFFF, 0xFFFF, 0xFFFF, 0xFFFF, 0xFFFF, 0xFFFF, 0xFFFF, 0xFFFF, 0xFFFF, 0xFFFF,
    0xFFFF, 0xFFFF, 0xFFFF, 0xFFFF,
    // Next 16 words: all 0x0000 (for loading offset 16 = 0 elements)
    0x0000, 0x0000, 0x0000, 0x0000, 0x0000, 0x0000, 0x0000, 0x0000, 0x0000, 0x0000, 0x0000, 0x0000,
    0x0000, 0x0000, 0x0000, 0x0000,
];

/// Generate mask for CRT remainder elements (1-15)
///
/// Returns a 256-bit mask where the first `count` 16-bit lanes are 0xFFFF and rest are 0x0000.
///
/// # Safety
///
/// The caller must ensure that the `avx2` CPU feature is available on the
/// target platform. This function uses AVX2 SIMD instructions which will
/// cause undefined behavior if executed on a CPU without AVX2 support.
#[cfg(target_arch = "x86_64")]
#[inline]
#[target_feature(enable = "avx2")]
pub unsafe fn generate_crt_mask(count: usize) -> __m256i {
    debug_assert!(count > 0 && count < CRT_LANES);
    // Load from offset (16 - count) to get first `count` words as 0xFFFF
    _mm256_loadu_si256(CRT_MASK_TABLE.as_ptr().add(16 - count) as *const __m256i)
}

/// Masked FMA for CRT remainder elements: target[0..count] += a[0..count] × k
///
/// Uses SIMD masked operations instead of scalar fallback.
/// Cosmos-native: no scalar code path, pure SIMD computation.
///
/// # Safety
///
/// The caller must ensure that the `avx2` CPU feature is available on the
/// target platform. This function uses AVX2 SIMD instructions which will
/// cause undefined behavior if executed on a CPU without AVX2 support.
/// Additionally, `target_ptr` and `a_ptr` must point to valid memory regions
/// of at least `count` ResCRT elements.
#[cfg(target_arch = "x86_64")]
#[inline]
#[target_feature(enable = "avx2")]
pub unsafe fn fma_crt_masked(
    target_ptr: *mut ResCRT,
    a_ptr: *const ResCRT,
    k: ResCRT,
    count: usize,
) {
    debug_assert!(count > 0 && count < CRT_LANES);

    let mask = generate_crt_mask(count);

    // Load full 32 bytes but mask invalid lanes
    let t_raw = _mm256_loadu_si256(target_ptr as *const __m256i);
    let a_raw = _mm256_loadu_si256(a_ptr as *const __m256i);

    // Mask to zero out invalid lanes (outside count)
    let t = _mm256_and_si256(t_raw, mask);
    let a = _mm256_and_si256(a_raw, mask);

    // Load into separate components
    let t_r32 = _mm256_and_si256(t, _mm256_set1_epi16(0x00FF));
    let t_r3 = _mm256_srli_epi16(t, 8);
    let a_r32 = _mm256_and_si256(a, _mm256_set1_epi16(0x00FF));
    let a_r3 = _mm256_srli_epi16(a, 8);

    // Compute product and sum (based on k.r3)
    let vk32 = _mm256_set1_epi16(k.r32 as i16);
    let mask32 = _mm256_set1_epi16(MOD32_MASK as i16);

    // r32: (a.r32 × k.r32) & 31, then add to target
    let prod32 = _mm256_mullo_epi16(a_r32, vk32);
    let prod_r32 = _mm256_and_si256(prod32, mask32);
    let sum_r32 = _mm256_and_si256(_mm256_add_epi16(t_r32, prod_r32), mask32);

    // r3: dispatch based on k.r3
    let mod3_lut =
        _mm256_broadcastsi128_si256(_mm_loadu_si128(MOD3_ADD_LUT.as_ptr() as *const __m128i));
    let mult3_lut =
        _mm256_broadcastsi128_si256(_mm_loadu_si128(MULT3_BY2_LUT.as_ptr() as *const __m128i));

    let prod_r3 = match k.r3 {
        0 => _mm256_setzero_si256(),
        1 => a_r3,
        2 => {
            let a_r3_lo = _mm256_and_si256(a_r3, _mm256_set1_epi16(0x00FF));
            let prod_r3_bytes = _mm256_shuffle_epi8(mult3_lut, a_r3_lo);
            _mm256_and_si256(prod_r3_bytes, _mm256_set1_epi16(0x00FF))
        }
        _ => core::hint::unreachable_unchecked(),
    };

    let sum3 = _mm256_add_epi16(t_r3, prod_r3);
    let sum3_lo = _mm256_and_si256(sum3, _mm256_set1_epi16(0x00FF));
    let sum_r3_bytes = _mm256_shuffle_epi8(mod3_lut, sum3_lo);
    let sum_r3 = _mm256_and_si256(sum_r3_bytes, _mm256_set1_epi16(0x00FF));

    // Combine back to packed format
    let result = _mm256_or_si256(sum_r32, _mm256_slli_epi16(sum_r3, 8));

    // Masked store: preserve original values outside count, write result inside count
    let preserved = _mm256_andnot_si256(mask, t_raw);
    let to_store = _mm256_or_si256(_mm256_and_si256(result, mask), preserved);
    _mm256_storeu_si256(target_ptr as *mut __m256i, to_store);
}

/// Load 16 ResCRT values into separate r32 and r3 vectors
///
/// Input: Packed ResCRT array [r32_0, r3_0, r32_1, r3_1, ...]
/// Output: (r32_vec, r3_vec) where each contains 16 values
///
/// # Safety
///
/// The caller must ensure that the `avx2` CPU feature is available on the
/// target platform. This function uses AVX2 SIMD instructions which will
/// cause undefined behavior if executed on a CPU without AVX2 support.
/// Additionally, `src` must point to a valid memory region containing at
/// least 16 ResCRT elements (32 bytes).
#[cfg(target_arch = "x86_64")]
#[inline]
#[target_feature(enable = "avx2")]
pub unsafe fn load_crt_16(src: *const ResCRT) -> (__m256i, __m256i) {
    // Load 32 bytes = 16 ResCRT values
    let packed = _mm256_loadu_si256(src as *const __m256i);

    // Extract r32 (even bytes) using mask 0x00FF per 16-bit word
    let r32 = _mm256_and_si256(packed, _mm256_set1_epi16(0x00FF));

    // Extract r3 (odd bytes) by shifting right 8 bits per 16-bit word
    let r3 = _mm256_srli_epi16(packed, 8);

    (r32, r3)
}

/// Store 16 CRT values back to packed ResCRT format
///
/// Input: (r32_vec, r3_vec) where each contains 16 values
/// Output: Packed ResCRT array [r32_0, r3_0, r32_1, r3_1, ...]
///
/// # Safety
///
/// The caller must ensure that the `avx2` CPU feature is available on the
/// target platform. This function uses AVX2 SIMD instructions which will
/// cause undefined behavior if executed on a CPU without AVX2 support.
/// Additionally, `dst` must point to a valid writable memory region with
/// space for at least 16 ResCRT elements (32 bytes).
#[cfg(target_arch = "x86_64")]
#[inline]
#[target_feature(enable = "avx2")]
pub unsafe fn store_crt_16(dst: *mut ResCRT, r32: __m256i, r3: __m256i) {
    // Shift r3 to high byte position
    let r3_shifted = _mm256_slli_epi16(r3, 8);

    // Combine: packed = r32 | (r3 << 8)
    let packed = _mm256_or_si256(r32, r3_shifted);

    _mm256_storeu_si256(dst as *mut __m256i, packed);
}

/// Multiply 16 CRT values by a scalar k (in CRT form)
///
/// r32: (a.r32 × k.r32) & 31  (pure bitwise)
/// r3:  MULT3[a.r3][k.r3]     (dispatch by k.r3)
///
/// # Safety
///
/// The caller must ensure that the `avx2` CPU feature is available on the
/// target platform. This function uses AVX2 SIMD instructions which will
/// cause undefined behavior if executed on a CPU without AVX2 support.
#[cfg(target_arch = "x86_64")]
#[inline]
#[target_feature(enable = "avx2")]
pub unsafe fn mul_scalar_crt_16(
    a_r32: __m256i,
    a_r3: __m256i,
    k_r32: u8,
    k_r3: u8,
) -> (__m256i, __m256i) {
    // r32: (a.r32 × k.r32) & 31
    let vk32 = _mm256_set1_epi16(k_r32 as i16);
    let prod32 = _mm256_mullo_epi16(a_r32, vk32);
    let result_r32 = _mm256_and_si256(prod32, _mm256_set1_epi16(MOD32_MASK as i16));

    // r3: MULT3[a.r3][k.r3]
    // Since k.r3 is scalar (0, 1, or 2), dispatch statically
    let result_r3 = match k_r3 {
        0 => {
            // 0 × anything = 0
            _mm256_setzero_si256()
        }
        1 => {
            // 1 × x = x
            a_r3
        }
        2 => {
            // 2 × x mod 3: 2×0=0, 2×1=2, 2×2=4≡1
            // Use: result = (x == 0) ? 0 : (3 - x)
            let is_zero = _mm256_cmpeq_epi16(a_r3, _mm256_setzero_si256());
            let three = _mm256_set1_epi16(CRT_MOD_TRIALITY as i16);
            let three_minus = _mm256_sub_epi16(three, a_r3);
            _mm256_blendv_epi8(three_minus, _mm256_setzero_si256(), is_zero)
        }
        _ => unreachable!(),
    };

    (result_r32, result_r3)
}

/// Add two CRT vectors component-wise using branchless LUT
///
/// r32: (a.r32 + b.r32) & 31
/// r3:  (a.r3 + b.r3) mod 3 via pshufb LUT
///
/// # Safety
///
/// The caller must ensure that the `avx2` CPU feature is available on the
/// target platform. This function uses AVX2 SIMD instructions which will
/// cause undefined behavior if executed on a CPU without AVX2 support.
#[cfg(target_arch = "x86_64")]
#[inline]
#[target_feature(enable = "avx2")]
pub unsafe fn add_crt_16(
    a_r32: __m256i,
    a_r3: __m256i,
    b_r32: __m256i,
    b_r3: __m256i,
) -> (__m256i, __m256i) {
    // r32: (a + b) & 31
    let sum32 = _mm256_add_epi16(a_r32, b_r32);
    let result_r32 = _mm256_and_si256(sum32, _mm256_set1_epi16(MOD32_MASK as i16));

    // r3: branchless mod-3 via pshufb LUT
    // Sum is in range [0, 4], LUT maps to [0, 2]
    let sum3 = _mm256_add_epi16(a_r3, b_r3);
    // Pack to 8-bit for pshufb (values are small, safe truncation)
    let sum3_lo = _mm256_and_si256(sum3, _mm256_set1_epi16(0x00FF));
    let lut = _mm256_broadcastsi128_si256(_mm_loadu_si128(MOD3_ADD_LUT.as_ptr() as *const __m128i));
    // For 16-bit lanes, we need to handle even bytes only (r3 values)
    // Apply LUT to low bytes
    let result_r3_bytes = _mm256_shuffle_epi8(lut, sum3_lo);
    // Keep only low bytes (r3 result)
    let result_r3 = _mm256_and_si256(result_r3_bytes, _mm256_set1_epi16(0x00FF));

    (result_r32, result_r3)
}

/// Subtract two CRT vectors component-wise: a - b
///
/// r32: (a.r32 - b.r32 + 32) & 31
/// r3:  (a.r3 - b.r3 + 3) mod 3
///
/// # Safety
///
/// The caller must ensure that the `avx2` CPU feature is available on the
/// target platform. This function uses AVX2 SIMD instructions which will
/// cause undefined behavior if executed on a CPU without AVX2 support.
#[cfg(target_arch = "x86_64")]
#[inline]
#[target_feature(enable = "avx2")]
pub unsafe fn sub_crt_16(
    a_r32: __m256i,
    a_r3: __m256i,
    b_r32: __m256i,
    b_r3: __m256i,
) -> (__m256i, __m256i) {
    // r32: (a - b + 32) & 31
    let thirty_two = _mm256_set1_epi16(CRT_MOD_POWER2 as i16);
    let diff32 = _mm256_add_epi16(_mm256_sub_epi16(a_r32, b_r32), thirty_two);
    let result_r32 = _mm256_and_si256(diff32, _mm256_set1_epi16(MOD32_MASK as i16));

    // r3: (a - b + 3) mod 3
    let three = _mm256_set1_epi16(CRT_MOD_TRIALITY as i16);
    let diff3 = _mm256_add_epi16(_mm256_sub_epi16(a_r3, b_r3), three);
    // Now diff3 is in range [0, 5], need mod 3
    // Use: result = (diff >= 3) ? diff - 3 : diff
    let ge3 = _mm256_cmpgt_epi16(diff3, _mm256_set1_epi16(2));
    let sub3 = _mm256_sub_epi16(diff3, three);
    let result_r3 = _mm256_blendv_epi8(diff3, sub3, ge3);

    (result_r32, result_r3)
}

/// Negate 16 CRT values: -a
///
/// # Safety
///
/// The caller must ensure that the `avx2` CPU feature is available on the
/// target platform. This function uses AVX2 SIMD instructions which will
/// cause undefined behavior if executed on a CPU without AVX2 support.
#[cfg(target_arch = "x86_64")]
#[inline]
#[target_feature(enable = "avx2")]
pub unsafe fn neg_crt_16(a_r32: __m256i, a_r3: __m256i) -> (__m256i, __m256i) {
    // r32: (32 - a) & 31
    let thirty_two = _mm256_set1_epi16(CRT_MOD_POWER2 as i16);
    let neg32 = _mm256_sub_epi16(thirty_two, a_r32);
    let result_r32 = _mm256_and_si256(neg32, _mm256_set1_epi16(MOD32_MASK as i16));

    // r3: (3 - a) mod 3
    let three = _mm256_set1_epi16(CRT_MOD_TRIALITY as i16);
    let neg3 = _mm256_sub_epi16(three, a_r3);
    // neg3 is in range [1, 3], so: result = (neg3 == 3) ? 0 : neg3
    let eq3 = _mm256_cmpeq_epi16(neg3, three);
    let result_r3 = _mm256_blendv_epi8(neg3, _mm256_setzero_si256(), eq3);

    (result_r32, result_r3)
}

/// Pure Cosmos FMA: target[i] = target[i] + a[i] × k
///
/// Triality dispatch at outer level - k.r3 determines computation path.
/// All operations use 16-lane SIMD with masked remainder handling.
/// No fallbacks - this IS the cosmos implementation.
///
/// # Safety
/// Requires AVX2 support (cosmos substrate requirement)
#[cfg(target_arch = "x86_64")]
#[target_feature(enable = "avx2")]
#[inline]
pub unsafe fn fma_scalar_crt_batch(target: &mut [ResCRT], a: &[ResCRT], k: ResCRT) {
    debug_assert_eq!(target.len(), a.len());
    fma_scalar_crt_batch_avx2(target, a, k);
}

/// AVX2 implementation of row-scalar FMA with monomorphized r3 dispatch
///
/// Dispatches to specialized function based on k.r3 value at the outer level,
/// eliminating the match in the hot inner loop.
#[cfg(target_arch = "x86_64")]
#[target_feature(enable = "avx2")]
unsafe fn fma_scalar_crt_batch_avx2(target: &mut [ResCRT], a: &[ResCRT], k: ResCRT) {
    // Dispatch based on k.r3 at outer level (once per call)
    match k.r3 {
        0 => fma_scalar_crt_batch_avx2_r3_zero(target, a, k.r32),
        1 => fma_scalar_crt_batch_avx2_r3_one(target, a, k.r32),
        2 => fma_scalar_crt_batch_avx2_r3_two(target, a, k.r32),
        _ => unreachable!(),
    }
}

/// Monomorphic FMA for k.r3 = 0: result.r3 = 0 (anything × 0 = 0)
/// Pure cosmos - uses masked SIMD for remainder, no scalar fallback
#[cfg(target_arch = "x86_64")]
#[target_feature(enable = "avx2")]
#[inline]
unsafe fn fma_scalar_crt_batch_avx2_r3_zero(target: &mut [ResCRT], a: &[ResCRT], k_r32: u8) {
    let n = target.len();
    let chunks = n / CRT_LANES;
    let remainder = n % CRT_LANES;
    let vk32 = _mm256_set1_epi16(k_r32 as i16);
    let mask32 = _mm256_set1_epi16(MOD32_MASK as i16);

    for i in 0..chunks {
        let offset = i * CRT_LANES;
        let t_ptr = target.as_mut_ptr().add(offset);
        let a_ptr = a.as_ptr().add(offset);

        let (t_r32, t_r3) = load_crt_16(t_ptr);
        let (a_r32, _a_r3) = load_crt_16(a_ptr);

        // r32: (a.r32 × k.r32) & 31
        let prod32 = _mm256_mullo_epi16(a_r32, vk32);
        let prod_r32 = _mm256_and_si256(prod32, mask32);

        // r3: 0 × anything = 0, so prod_r3 = 0
        // Add: t_r3 + 0 = t_r3 (unchanged)
        let sum_r32 = _mm256_and_si256(_mm256_add_epi16(t_r32, prod_r32), mask32);

        store_crt_16(t_ptr, sum_r32, t_r3);
    }

    // Remainder: masked SIMD (pure cosmos - no scalar fallback)
    if remainder > 0 {
        let k = ResCRT::new(k_r32, 0);
        let offset = chunks * CRT_LANES;
        let t_ptr = target.as_mut_ptr().add(offset);
        let a_ptr = a.as_ptr().add(offset);
        fma_crt_masked(t_ptr, a_ptr, k, remainder);
    }
}

/// Monomorphic FMA for k.r3 = 1: result.r3 = a.r3 (identity)
/// Pure cosmos - uses branchless mod-3 LUT and masked SIMD for remainder
#[cfg(target_arch = "x86_64")]
#[target_feature(enable = "avx2")]
#[inline]
unsafe fn fma_scalar_crt_batch_avx2_r3_one(target: &mut [ResCRT], a: &[ResCRT], k_r32: u8) {
    let n = target.len();
    let chunks = n / CRT_LANES;
    let remainder = n % CRT_LANES;
    let vk32 = _mm256_set1_epi16(k_r32 as i16);
    let mask32 = _mm256_set1_epi16(MOD32_MASK as i16);

    // Preload mod-3 LUT
    let mod3_lut =
        _mm256_broadcastsi128_si256(_mm_loadu_si128(MOD3_ADD_LUT.as_ptr() as *const __m128i));

    for i in 0..chunks {
        let offset = i * CRT_LANES;
        let t_ptr = target.as_mut_ptr().add(offset);
        let a_ptr = a.as_ptr().add(offset);

        let (t_r32, t_r3) = load_crt_16(t_ptr);
        let (a_r32, a_r3) = load_crt_16(a_ptr);

        // r32: (a.r32 × k.r32) & 31
        let prod32 = _mm256_mullo_epi16(a_r32, vk32);
        let prod_r32 = _mm256_and_si256(prod32, mask32);

        // r3: 1 × a.r3 = a.r3 (identity)
        let sum_r32 = _mm256_and_si256(_mm256_add_epi16(t_r32, prod_r32), mask32);

        // Add r3: (t_r3 + a_r3) mod 3 using branchless LUT
        let sum3 = _mm256_add_epi16(t_r3, a_r3);
        let sum3_lo = _mm256_and_si256(sum3, _mm256_set1_epi16(0x00FF));
        let sum_r3_bytes = _mm256_shuffle_epi8(mod3_lut, sum3_lo);
        let sum_r3 = _mm256_and_si256(sum_r3_bytes, _mm256_set1_epi16(0x00FF));

        store_crt_16(t_ptr, sum_r32, sum_r3);
    }

    // Remainder: masked SIMD (pure cosmos - no scalar fallback)
    if remainder > 0 {
        let k = ResCRT::new(k_r32, 1);
        let offset = chunks * CRT_LANES;
        let t_ptr = target.as_mut_ptr().add(offset);
        let a_ptr = a.as_ptr().add(offset);
        fma_crt_masked(t_ptr, a_ptr, k, remainder);
    }
}

/// Monomorphic FMA for k.r3 = 2: result.r3 = MULT3_BY2_LUT[a.r3]
/// Pure cosmos - uses branchless LUTs and masked SIMD for remainder
#[cfg(target_arch = "x86_64")]
#[target_feature(enable = "avx2")]
#[inline]
unsafe fn fma_scalar_crt_batch_avx2_r3_two(target: &mut [ResCRT], a: &[ResCRT], k_r32: u8) {
    let n = target.len();
    let chunks = n / CRT_LANES;
    let remainder = n % CRT_LANES;
    let vk32 = _mm256_set1_epi16(k_r32 as i16);
    let mask32 = _mm256_set1_epi16(MOD32_MASK as i16);

    // Preload LUTs (hoisted outside loop - cosmos optimization)
    let mult3_lut =
        _mm256_broadcastsi128_si256(_mm_loadu_si128(MULT3_BY2_LUT.as_ptr() as *const __m128i));
    let mod3_lut =
        _mm256_broadcastsi128_si256(_mm_loadu_si128(MOD3_ADD_LUT.as_ptr() as *const __m128i));

    for i in 0..chunks {
        let offset = i * CRT_LANES;
        let t_ptr = target.as_mut_ptr().add(offset);
        let a_ptr = a.as_ptr().add(offset);

        let (t_r32, t_r3) = load_crt_16(t_ptr);
        let (a_r32, a_r3) = load_crt_16(a_ptr);

        // r32: (a.r32 × k.r32) & 31
        let prod32 = _mm256_mullo_epi16(a_r32, vk32);
        let prod_r32 = _mm256_and_si256(prod32, mask32);

        // r3: 2 × a.r3 mod 3 using LUT: [0→0, 1→2, 2→1]
        let a_r3_lo = _mm256_and_si256(a_r3, _mm256_set1_epi16(0x00FF));
        let prod_r3_bytes = _mm256_shuffle_epi8(mult3_lut, a_r3_lo);
        let prod_r3 = _mm256_and_si256(prod_r3_bytes, _mm256_set1_epi16(0x00FF));

        let sum_r32 = _mm256_and_si256(_mm256_add_epi16(t_r32, prod_r32), mask32);

        // Add r3: (t_r3 + prod_r3) mod 3 using LUT
        let sum3 = _mm256_add_epi16(t_r3, prod_r3);
        let sum3_lo = _mm256_and_si256(sum3, _mm256_set1_epi16(0x00FF));
        let sum_r3_bytes = _mm256_shuffle_epi8(mod3_lut, sum3_lo);
        let sum_r3 = _mm256_and_si256(sum_r3_bytes, _mm256_set1_epi16(0x00FF));

        store_crt_16(t_ptr, sum_r32, sum_r3);
    }

    // Remainder: masked SIMD (pure cosmos - no scalar fallback)
    if remainder > 0 {
        let k = ResCRT::new(k_r32, 2);
        let offset = chunks * CRT_LANES;
        let t_ptr = target.as_mut_ptr().add(offset);
        let a_ptr = a.as_ptr().add(offset);
        fma_crt_masked(t_ptr, a_ptr, k, remainder);
    }
}

// Note: Scalar fallback removed (Phase 20 pure cosmos).
// All operations use SIMD. Masked SIMD handles remainders.

/// Pure Cosmos Batch Addition: target[i] = target[i] + a[i]
///
/// Uses 16-lane SIMD with masked remainder handling.
/// No fallbacks - this IS the cosmos implementation.
///
/// # Safety
/// Requires AVX2 support (cosmos substrate requirement)
#[cfg(target_arch = "x86_64")]
#[target_feature(enable = "avx2")]
#[inline]
pub unsafe fn add_crt_batch(target: &mut [ResCRT], a: &[ResCRT]) {
    debug_assert_eq!(target.len(), a.len());
    let n = target.len();
    let chunks = n / CRT_LANES;
    let remainder = n % CRT_LANES;

    for i in 0..chunks {
        let offset = i * CRT_LANES;
        let t_ptr = target.as_mut_ptr().add(offset);
        let a_ptr = a.as_ptr().add(offset);

        let (t_r32, t_r3) = load_crt_16(t_ptr);
        let (a_r32, a_r3) = load_crt_16(a_ptr);
        let (sum_r32, sum_r3) = add_crt_16(t_r32, t_r3, a_r32, a_r3);
        store_crt_16(t_ptr, sum_r32, sum_r3);
    }

    // Remainder: masked SIMD (pure cosmos - no scalar fallback)
    if remainder > 0 {
        let offset = chunks * CRT_LANES;
        let t_ptr = target.as_mut_ptr().add(offset);
        let a_ptr = a.as_ptr().add(offset);
        // For addition, we use fma_crt_masked with k=1 (identity multiply)
        fma_crt_masked(t_ptr, a_ptr, ResCRT::ONE, remainder);
    }
}

// =============================================================================
// Phase 17: Clock Synchronization - CRT-Native Budget Computation
// =============================================================================

/// Pure Cosmos FMA with Budget Delta Tracking
///
/// Returns the total budget delta for the entire operation:
/// Σᵢ (budget(target_new[i]) - budget(target_old[i]))
///
/// # Cosmos Derivation
///
/// Conservation law: Σ budget(cell) = constant over time evolution
/// This function tracks how FMA affects the total budget, enabling
/// verification during computation (synchronized clock) rather than after.
///
/// # Safety
/// Requires AVX2 support (cosmos substrate requirement)
#[cfg(target_arch = "x86_64")]
#[target_feature(enable = "avx2")]
#[inline]
pub unsafe fn fma_scalar_crt_batch_tracked(target: &mut [ResCRT], a: &[ResCRT], k: ResCRT) -> i64 {
    debug_assert_eq!(target.len(), a.len());
    fma_scalar_crt_batch_tracked_avx2(target, a, k)
}

/// AVX2 implementation of tracked FMA
#[cfg(target_arch = "x86_64")]
#[target_feature(enable = "avx2")]
unsafe fn fma_scalar_crt_batch_tracked_avx2(target: &mut [ResCRT], a: &[ResCRT], k: ResCRT) -> i64 {
    let n = target.len();
    let chunks = n / CRT_LANES;

    let mut delta_acc = _mm256_setzero_si256();

    let vk32 = _mm256_set1_epi16(k.r32 as i16);
    let mask32 = _mm256_set1_epi16(MOD32_MASK as i16);

    // Preload LUTs
    let mod3_lut =
        _mm256_broadcastsi128_si256(_mm_loadu_si128(MOD3_ADD_LUT.as_ptr() as *const __m128i));
    let mult3_lut =
        _mm256_broadcastsi128_si256(_mm_loadu_si128(MULT3_BY2_LUT.as_ptr() as *const __m128i));

    for i in 0..chunks {
        let offset = i * CRT_LANES;
        let t_ptr = target.as_mut_ptr().add(offset);
        let a_ptr = a.as_ptr().add(offset);

        let (t_r32, t_r3) = load_crt_16(t_ptr);
        let (a_r32, a_r3) = load_crt_16(a_ptr);

        // Compute old budget
        let old_budget = budget_crt_16(t_r32, t_r3);

        // Compute product: a × k
        let prod32 = _mm256_mullo_epi16(a_r32, vk32);
        let prod_r32 = _mm256_and_si256(prod32, mask32);

        let prod_r3 = match k.r3 {
            0 => _mm256_setzero_si256(),
            1 => a_r3,
            2 => {
                let a_r3_lo = _mm256_and_si256(a_r3, _mm256_set1_epi16(0x00FF));
                let prod_r3_bytes = _mm256_shuffle_epi8(mult3_lut, a_r3_lo);
                _mm256_and_si256(prod_r3_bytes, _mm256_set1_epi16(0x00FF))
            }
            _ => unreachable!(),
        };

        // Compute sum: target + product
        let sum_r32 = _mm256_and_si256(_mm256_add_epi16(t_r32, prod_r32), mask32);

        let sum3 = _mm256_add_epi16(t_r3, prod_r3);
        let sum3_lo = _mm256_and_si256(sum3, _mm256_set1_epi16(0x00FF));
        let sum_r3_bytes = _mm256_shuffle_epi8(mod3_lut, sum3_lo);
        let sum_r3 = _mm256_and_si256(sum_r3_bytes, _mm256_set1_epi16(0x00FF));

        // Compute new budget
        let new_budget = budget_crt_16(sum_r32, sum_r3);

        // Accumulate delta: new_budget - old_budget
        let budget_diff = _mm256_sub_epi16(new_budget, old_budget);

        // Sign-extend to 32-bit and accumulate
        let diff_lo = _mm256_cvtepi16_epi32(_mm256_extracti128_si256(budget_diff, 0));
        let diff_hi = _mm256_cvtepi16_epi32(_mm256_extracti128_si256(budget_diff, 1));
        delta_acc = _mm256_add_epi32(delta_acc, diff_lo);
        delta_acc = _mm256_add_epi32(delta_acc, diff_hi);

        // Store result
        store_crt_16(t_ptr, sum_r32, sum_r3);
    }

    // Horizontal sum of delta accumulator
    let delta_simd = horizontal_sum_i32(delta_acc) as i64;

    // Process remainder with scalar
    let remainder_start = chunks * CRT_LANES;
    let remainder_delta: i64 = (remainder_start..n)
        .map(|i| {
            let old_budget = target[i].budget_crt() as i64;
            let prod = a[i].mul(k);
            target[i] = target[i].add(prod);
            let new_budget = target[i].budget_crt() as i64;
            new_budget - old_budget
        })
        .sum();

    delta_simd + remainder_delta
}

/// Compute budget for 16 CRT values in parallel (SIMD)
///
/// # Cosmos Derivation
///
/// Budget is the signed representation of ZMod<96> values:
/// - val ∈ [0, 47]: budget = val (positive)
/// - val = 48: budget = 0 (fixed point)
/// - val ∈ [49, 95]: budget = val - 96 (negative)
///
/// CRT-native computation avoids reconstruction:
/// - k = CRT_LIFT[r32%3][r3] ∈ {0, 1, 2}
/// - k=0: val ∈ [0,31], budget = r32
/// - k=1: val ∈ [32,63], budget = r32+32 (if r32<16) else r32-64
/// - k=2: val ∈ [64,95], budget = r32-32
///
/// # Returns
/// 16-bit signed integers in each lane representing budget values in [-47, 47]
///
/// # Safety
///
/// The caller must ensure that the `avx2` CPU feature is available on the
/// target platform. This function uses AVX2 SIMD instructions which will
/// cause undefined behavior if executed on a CPU without AVX2 support.
#[cfg(target_arch = "x86_64")]
#[inline]
#[target_feature(enable = "avx2")]
pub unsafe fn budget_crt_16(r32: __m256i, r3: __m256i) -> __m256i {
    // Step 1: Compute k = ((r3 - r32%3 + 3) * 2) % 3 for all 16 values

    // r32 mod 3 via LUT (r32 values are 0-31, but mod 3 only needs 0-2)
    // We compute r32 mod 3 = r32 - 3*floor(r32/3)
    // For small values, we can use: r32 % 3 via subtraction
    // r32 ∈ [0,31]: r32 mod 3 can be computed as r32 - (r32/3)*3
    // But for SIMD, use arithmetic: subtract 3 until < 3

    // Alternative: use LUT for r32 mod 3 (values 0-31 → mod 3 result)
    // Create expanded mod3 LUT for 0-31
    let mod3_lut_lo = _mm_setr_epi8(
        0, 1, 2, 0, 1, 2, 0, 1, 2, 0, 1, 2, 0, 1, 2, 0, // 0-15
    );
    let mod3_lut_hi = _mm_setr_epi8(
        1, 2, 0, 1, 2, 0, 1, 2, 0, 1, 2, 0, 1, 2, 0, 1, // 16-31
    );

    // Extract low byte (r32 value) and compute mod 3
    let r32_lo = _mm256_and_si256(r32, _mm256_set1_epi16(0x00FF));

    // Check if r32 >= 16 (high bit in low byte)
    let r32_ge16 = _mm256_cmpgt_epi16(r32_lo, _mm256_set1_epi16(15));

    // For values 0-15, use mod3_lut_lo; for 16-31, use mod3_lut_hi with offset
    let lut_lo = _mm256_broadcastsi128_si256(mod3_lut_lo);
    let lut_hi = _mm256_broadcastsi128_si256(mod3_lut_hi);

    // Index for LUT (mod 16)
    let idx_lo = _mm256_and_si256(r32_lo, _mm256_set1_epi16(0x000F));

    // Lookup in both tables and blend based on r32 >= 16
    let result_lo = _mm256_shuffle_epi8(lut_lo, idx_lo);
    let result_hi = _mm256_shuffle_epi8(lut_hi, idx_lo);
    let r32_mod3 = _mm256_blendv_epi8(result_lo, result_hi, r32_ge16);
    let r32_mod3 = _mm256_and_si256(r32_mod3, _mm256_set1_epi16(0x00FF));

    // Step 2: diff = (r3 - r32_mod3 + 3) mod 3
    let three = _mm256_set1_epi16(3);
    let diff = _mm256_add_epi16(_mm256_sub_epi16(r3, r32_mod3), three);
    // diff is in [1, 5], need mod 3
    let diff_ge3 = _mm256_cmpgt_epi16(diff, _mm256_set1_epi16(2));
    let diff_mod3 = _mm256_blendv_epi8(diff, _mm256_sub_epi16(diff, three), diff_ge3);

    // Step 3: k = (diff * 2) mod 3 via LUT
    let k_lut =
        _mm256_broadcastsi128_si256(_mm_loadu_si128(CRT_LIFT_K_LUT.as_ptr() as *const __m128i));
    let k = _mm256_shuffle_epi8(k_lut, diff_mod3);
    let k = _mm256_and_si256(k, _mm256_set1_epi16(0x00FF));

    // Step 4: Compute budget based on k
    // k=0: budget = r32 (val in [0,31])
    // k=1: budget = r32+32 if r32<16, else r32-64 (val in [32,63])
    // k=2: budget = r32-32 (val in [64,95])

    let k_eq0 = _mm256_cmpeq_epi16(k, _mm256_setzero_si256());
    let k_eq1 = _mm256_cmpeq_epi16(k, _mm256_set1_epi16(1));
    let _k_eq2 = _mm256_cmpeq_epi16(k, _mm256_set1_epi16(2));

    // Budget for k=0: just r32 (always positive, [0,31])
    let budget_k0 = r32_lo;

    // Budget for k=1: r32+32 if r32<16, else r32-64
    let r32_lt16 = _mm256_cmpgt_epi16(_mm256_set1_epi16(16), r32_lo);
    let budget_k1_pos = _mm256_add_epi16(r32_lo, _mm256_set1_epi16(32)); // [32,47]
    let budget_k1_neg = _mm256_sub_epi16(r32_lo, _mm256_set1_epi16(64)); // [-48,-33]
    let budget_k1 = _mm256_blendv_epi8(budget_k1_neg, budget_k1_pos, r32_lt16);

    // Budget for k=2: r32-32 (always negative, [-32,-1])
    let budget_k2 = _mm256_sub_epi16(r32_lo, _mm256_set1_epi16(32));

    // Combine based on k value
    let budget = _mm256_blendv_epi8(
        _mm256_blendv_epi8(budget_k2, budget_k1, k_eq1),
        budget_k0,
        k_eq0,
    );

    // Special case: v=0 (r32=0, r3=0) → budget=0, v=48 (r32=16, r3=0) → budget=0
    // These are already handled correctly by the above logic:
    // v=0: k=0, budget=r32=0 ✓
    // v=48: r32=16, r3=0, r32_mod3=1, diff=(0-1+3)=2, k=(2*2)%3=1
    //       budget_k1: r32=16 is NOT <16, so budget=16-64=-48... but should be 0!

    // Fix: v=48 is the only case where r32=16 AND k=1 AND r3=0
    // For v=48: need to force budget=0
    let is_v48 = _mm256_and_si256(
        _mm256_and_si256(
            _mm256_cmpeq_epi16(r32_lo, _mm256_set1_epi16(16)),
            _mm256_cmpeq_epi16(r3, _mm256_setzero_si256()),
        ),
        k_eq1,
    );

    _mm256_blendv_epi8(budget, _mm256_setzero_si256(), is_v48)
}

/// Sum all budgets for an array of CRT values (SIMD-accelerated)
///
/// # Cosmos Derivation
///
/// Pure cosmos total budget computation
///
/// Conservation law: Σ budget(cell) = constant over time evolution
/// This function computes the total budget efficiently using SIMD.
///
/// # Returns
/// Total budget as i64 (to avoid overflow with large arrays)
///
/// # Safety
/// Requires AVX2 support (cosmos substrate requirement)
#[cfg(target_arch = "x86_64")]
#[target_feature(enable = "avx2")]
#[inline]
pub unsafe fn total_budget_crt(data: &[ResCRT]) -> i64 {
    let n = data.len();
    let chunks = n / CRT_LANES;

    // Accumulate in 32-bit to avoid overflow (16 × i16 per iteration)
    let mut acc = _mm256_setzero_si256();

    for i in 0..chunks {
        let offset = i * CRT_LANES;
        let ptr = data.as_ptr().add(offset);

        let (r32, r3) = load_crt_16(ptr);
        let budgets = budget_crt_16(r32, r3);

        // Sign-extend i16 to i32 and accumulate
        // Split into low and high halves
        let budgets_lo = _mm256_cvtepi16_epi32(_mm256_extracti128_si256(budgets, 0));
        let budgets_hi = _mm256_cvtepi16_epi32(_mm256_extracti128_si256(budgets, 1));

        acc = _mm256_add_epi32(acc, budgets_lo);
        acc = _mm256_add_epi32(acc, budgets_hi);
    }

    // Horizontal sum of 32-bit accumulators
    let sum = horizontal_sum_i32(acc);

    // Process remainder with scalar
    let remainder_start = chunks * CRT_LANES;
    let remainder_sum: i64 = data[remainder_start..]
        .iter()
        .map(|c| c.budget_crt() as i64)
        .sum();

    sum as i64 + remainder_sum
}

/// Horizontal sum of 8 × i32 in AVX2 register
#[cfg(target_arch = "x86_64")]
#[inline]
#[target_feature(enable = "avx2")]
unsafe fn horizontal_sum_i32(v: __m256i) -> i32 {
    // Add high 128 bits to low 128 bits
    let hi = _mm256_extracti128_si256(v, 1);
    let lo = _mm256_castsi256_si128(v);
    let sum128 = _mm_add_epi32(lo, hi);

    // Horizontal add within 128 bits
    let sum64 = _mm_hadd_epi32(sum128, sum128);
    let sum32 = _mm_hadd_epi32(sum64, sum64);

    _mm_cvtsi128_si32(sum32)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_crt_lanes() {
        assert_eq!(CRT_LANES, 16);
        assert_eq!(std::mem::size_of::<ResCRT>() * CRT_LANES, 32);
    }

    #[test]
    #[cfg(target_arch = "x86_64")]
    fn test_load_store_roundtrip() {
        let values: Vec<ResCRT> = (0..CRT_LANES as u32)
            .map(|i| ResCRT::from_val(i * 6)) // 0, 6, 12, ..., 90
            .collect();

        let mut output = vec![ResCRT::ZERO; CRT_LANES];

        unsafe {
            let (r32, r3) = load_crt_16(values.as_ptr());
            store_crt_16(output.as_mut_ptr(), r32, r3);
        }

        for i in 0..CRT_LANES {
            assert_eq!(output[i], values[i], "Mismatch at index {}", i);
        }
    }

    #[test]
    #[cfg(target_arch = "x86_64")]
    fn test_fma_scalar_crt_batch() {
        let n = 100;
        let a: Vec<ResCRT> = (0..n).map(|i| ResCRT::from_val(i as u32 % 96)).collect();
        let k = ResCRT::from_val(7);

        let mut target = vec![ResCRT::from_val(10); n];
        let mut expected = vec![ResCRT::from_val(10); n];

        // Compute expected result
        for i in 0..n {
            let prod = a[i].mul(k);
            expected[i] = expected[i].add(prod);
        }

        // Compute using batch function
        unsafe { fma_scalar_crt_batch(&mut target, &a, k) };

        for i in 0..n {
            assert_eq!(
                target[i].to_val(),
                expected[i].to_val(),
                "Mismatch at index {}: got {}, expected {}",
                i,
                target[i].to_val(),
                expected[i].to_val()
            );
        }
    }

    #[test]
    #[cfg(target_arch = "x86_64")]
    fn test_add_crt_batch() {
        let n = 100;
        let a: Vec<ResCRT> = (0..n).map(|i| ResCRT::from_val(i as u32 % 96)).collect();
        let b: Vec<ResCRT> = (0..n)
            .map(|i| ResCRT::from_val((i * 3) as u32 % 96))
            .collect();

        let mut target = a.clone();
        let mut expected = a.clone();

        // Compute expected result
        for i in 0..n {
            expected[i] = expected[i].add(b[i]);
        }

        // Compute using batch function
        unsafe { add_crt_batch(&mut target, &b) };

        for i in 0..n {
            assert_eq!(
                target[i].to_val(),
                expected[i].to_val(),
                "Mismatch at index {}: got {}, expected {}",
                i,
                target[i].to_val(),
                expected[i].to_val()
            );
        }
    }

    #[test]
    #[cfg(target_arch = "x86_64")]
    fn test_mul_scalar_crt_16_all_k3_values() {
        // Test all k.r3 values (0, 1, 2)
        for k_r3 in 0..3u8 {
            let k = ResCRT::new(5, k_r3);
            let values: Vec<ResCRT> = (0..CRT_LANES as u32)
                .map(|i| ResCRT::from_val(i * 3))
                .collect();

            let mut result = vec![ResCRT::ZERO; CRT_LANES];

            unsafe {
                let (a_r32, a_r3) = load_crt_16(values.as_ptr());
                let (prod_r32, prod_r3) = mul_scalar_crt_16(a_r32, a_r3, k.r32, k.r3);
                store_crt_16(result.as_mut_ptr(), prod_r32, prod_r3);
            }

            for i in 0..CRT_LANES {
                let expected = values[i].mul(k);
                assert_eq!(
                    result[i].to_val(),
                    expected.to_val(),
                    "k_r3={}, index={}: got {}, expected {}",
                    k_r3,
                    i,
                    result[i].to_val(),
                    expected.to_val()
                );
            }
        }
    }

    // =========================================================================
    // Phase 17: Budget SIMD Tests
    // =========================================================================

    #[test]
    #[cfg(target_arch = "x86_64")]
    fn test_budget_crt_16_matches_scalar() {
        // Test all 96 values in batches of 16
        for batch_start in (0..96u32).step_by(CRT_LANES) {
            let batch_end = (batch_start + CRT_LANES as u32).min(96);
            let values: Vec<ResCRT> = (batch_start..batch_end)
                .map(ResCRT::from_val)
                .chain(std::iter::repeat(ResCRT::ZERO))
                .take(CRT_LANES)
                .collect();

            unsafe {
                let (r32, r3) = load_crt_16(values.as_ptr());
                let budgets_simd = budget_crt_16(r32, r3);

                // Extract budgets from SIMD register
                let mut budget_arr = [0i16; 16];
                _mm256_storeu_si256(budget_arr.as_mut_ptr() as *mut __m256i, budgets_simd);

                for i in 0..(batch_end - batch_start) as usize {
                    let expected = values[i].budget_crt();
                    assert_eq!(
                        budget_arr[i],
                        expected as i16,
                        "Mismatch at v={}: SIMD={}, scalar={}",
                        batch_start as usize + i,
                        budget_arr[i],
                        expected
                    );
                }
            }
        }
    }

    #[test]
    #[cfg(target_arch = "x86_64")]
    fn test_budget_crt_16_fixed_points() {
        // Test fixed points: v=0 and v=48 should have budget=0
        let values: Vec<ResCRT> = vec![
            ResCRT::from_val(0),  // budget = 0
            ResCRT::from_val(48), // budget = 0
            ResCRT::from_val(1),  // budget = 1
            ResCRT::from_val(47), // budget = 47
            ResCRT::from_val(49), // budget = -47
            ResCRT::from_val(95), // budget = -1
            ResCRT::from_val(32), // budget = 32
            ResCRT::from_val(64), // budget = -32
            ResCRT::ZERO,
            ResCRT::ZERO,
            ResCRT::ZERO,
            ResCRT::ZERO,
            ResCRT::ZERO,
            ResCRT::ZERO,
            ResCRT::ZERO,
            ResCRT::ZERO,
        ];

        let expected_budgets: [i16; 8] = [0, 0, 1, 47, -47, -1, 32, -32];

        unsafe {
            let (r32, r3) = load_crt_16(values.as_ptr());
            let budgets_simd = budget_crt_16(r32, r3);

            let mut budget_arr = [0i16; 16];
            _mm256_storeu_si256(budget_arr.as_mut_ptr() as *mut __m256i, budgets_simd);

            for i in 0..8 {
                assert_eq!(
                    budget_arr[i], expected_budgets[i],
                    "Fixed point test failed at index {}: got {}, expected {}",
                    i, budget_arr[i], expected_budgets[i]
                );
            }
        }
    }

    #[test]
    #[cfg(target_arch = "x86_64")]
    fn test_total_budget_crt_matches_scalar() {
        // Create test data with known budget sum
        let data: Vec<ResCRT> = (0..100).map(|i| ResCRT::from_val(i % 96)).collect();

        let scalar_total: i64 = data.iter().map(|c| c.budget_crt() as i64).sum();

        let simd_total = unsafe { total_budget_crt(&data) };

        assert_eq!(
            scalar_total, simd_total,
            "Budget sum mismatch: scalar={}, simd={}",
            scalar_total, simd_total
        );
    }

    #[test]
    #[cfg(target_arch = "x86_64")]
    fn test_total_budget_crt_conservation() {
        // Conservation test: sum of all 96 values should be specific value
        let all_values: Vec<ResCRT> = (0..96).map(ResCRT::from_val).collect();

        // Sum: 0+1+...+47 - (48+49+...+95 - 96*48) = 0+1+...+47 - 1-2-...-47 = 0
        // Actually: sum(0..48) + sum(49..96 mapped to -47..-1)
        // = (0+1+...+47) + (-47-46-...-1) = 47*48/2 - 47*48/2 = 0
        let expected_sum = 0i64;
        let actual_sum = unsafe { total_budget_crt(&all_values) };

        assert_eq!(
            expected_sum, actual_sum,
            "Conservation broken: expected {}, got {}",
            expected_sum, actual_sum
        );
    }

    #[test]
    #[cfg(target_arch = "x86_64")]
    fn test_total_budget_crt_large_array() {
        // Test with array larger than SIMD lanes
        let data: Vec<ResCRT> = (0..1000)
            .map(|i| ResCRT::from_val((i * 7) as u32 % 96))
            .collect();

        let scalar_total: i64 = data.iter().map(|c| c.budget_crt() as i64).sum();

        let simd_total = unsafe { total_budget_crt(&data) };

        assert_eq!(
            scalar_total, simd_total,
            "Large array budget sum mismatch: scalar={}, simd={}",
            scalar_total, simd_total
        );
    }

    // =========================================================================
    // Phase 17: Tracked FMA Tests
    // =========================================================================

    #[test]
    #[cfg(target_arch = "x86_64")]
    fn test_fma_scalar_crt_batch_tracked_delta() {
        // Test that tracked FMA returns correct delta
        let n = 100;
        let a: Vec<ResCRT> = (0..n).map(|i| ResCRT::from_val(i as u32 % 96)).collect();
        let k = ResCRT::from_val(7);

        let mut target = vec![ResCRT::from_val(10); n];
        let mut target_copy = target.clone();

        // Compute budget before
        let budget_before: i64 = target.iter().map(|c| c.budget_crt() as i64).sum();

        // Apply tracked FMA
        let delta = unsafe { fma_scalar_crt_batch_tracked(&mut target, &a, k) };

        // Compute budget after
        let budget_after: i64 = target.iter().map(|c| c.budget_crt() as i64).sum();

        // Verify delta matches actual change
        let actual_delta = budget_after - budget_before;
        assert_eq!(
            delta, actual_delta,
            "Tracked FMA delta mismatch: returned {}, actual {}",
            delta, actual_delta
        );

        // Also verify values match non-tracked FMA
        unsafe { fma_scalar_crt_batch(&mut target_copy, &a, k) };
        for i in 0..n {
            assert_eq!(
                target[i].to_val(),
                target_copy[i].to_val(),
                "Tracked FMA produced different values at index {}",
                i
            );
        }
    }

    #[test]
    #[cfg(target_arch = "x86_64")]
    fn test_fma_scalar_crt_batch_tracked_all_k3() {
        // Test tracked FMA for all k.r3 values
        for k_r3 in 0..3u8 {
            let k = ResCRT::new(5, k_r3);
            let n = 64;

            let a: Vec<ResCRT> = (0..n)
                .map(|i| ResCRT::from_val((i * 3) as u32 % 96))
                .collect();
            let mut target: Vec<ResCRT> = (0..n)
                .map(|i| ResCRT::from_val((i * 5 + 20) as u32 % 96))
                .collect();

            let budget_before: i64 = target.iter().map(|c| c.budget_crt() as i64).sum();
            let delta = unsafe { fma_scalar_crt_batch_tracked(&mut target, &a, k) };
            let budget_after: i64 = target.iter().map(|c| c.budget_crt() as i64).sum();

            assert_eq!(
                delta,
                budget_after - budget_before,
                "k_r3={}: delta mismatch",
                k_r3
            );
        }
    }

    #[test]
    #[cfg(target_arch = "x86_64")]
    fn test_fma_tracked_remainder_handling() {
        // Test with sizes that have remainder (not multiple of CRT_LANES)
        for n in [17, 33, 50, 63, 65, 100] {
            let a: Vec<ResCRT> = (0..n).map(|i| ResCRT::from_val(i as u32 % 96)).collect();
            let k = ResCRT::from_val(11);
            let mut target: Vec<ResCRT> = (0..n)
                .map(|i| ResCRT::from_val((i * 2) as u32 % 96))
                .collect();

            let budget_before: i64 = target.iter().map(|c| c.budget_crt() as i64).sum();
            let delta = unsafe { fma_scalar_crt_batch_tracked(&mut target, &a, k) };
            let budget_after: i64 = target.iter().map(|c| c.budget_crt() as i64).sum();

            assert_eq!(
                delta,
                budget_after - budget_before,
                "n={}: delta mismatch",
                n
            );
        }
    }
}
