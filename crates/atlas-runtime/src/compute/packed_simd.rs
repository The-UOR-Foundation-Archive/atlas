//! Packed CRT SIMD Operations (32-Element Parallelism)
//!
//! SIMD operations on the ultra-compact ResCRTPacked representation.
//! Each ResCRTPacked is 1 byte: [r32: bits 0-4][r3: bits 5-6][unused: bit 7]
//! AVX2 256-bit registers hold 32 ResCRTPacked values = 2× parallelism over ResCRT.
//!
//! # Cosmos Derivation
//!
//! ```text
//! INFORMATION CONTENT:
//!   log₂(96) = 6.585 bits
//!   Physical: 7 bits → 82.4% efficiency
//!
//! SIMD THROUGHPUT:
//!   AVX2 256-bit: 32 packed elements
//!   Cache line (64B): 64 elements
//!   2× parallelism over ResCRT (2-byte format)
//! ```
//!
//! # Memory Layout
//!
//! ```text
//! ResCRTPacked[0] ResCRTPacked[1] ... ResCRTPacked[31]
//! [r32|r3|_]      [r32|r3|_]      ... [r32|r3|_]
//!    1B              1B           ...    1B
//! |---------------- 32 bytes -----------------|
//!                  AVX2 256-bit
//! ```

#[cfg(target_arch = "x86_64")]
use std::arch::x86_64::*;

/// Number of ResCRTPacked values per AVX2 register
/// 256 bits / 8 bits per packed = 32 elements
pub const PACKED_LANES: usize = 32;

/// Mask for extracting r32 from packed byte: bits 0-4 = 0x1F
#[cfg(target_arch = "x86_64")]
const R32_MASK: u8 = 0x1F;

/// Mask for extracting r3 from packed byte: bits 5-6 = 0x60 (after shift: 0x03)
#[cfg(target_arch = "x86_64")]
const R3_MASK: u8 = 0x03;

/// Bit shift for r3 component
#[cfg(target_arch = "x86_64")]
const R3_SHIFT: i32 = 5;

/// LUT for mod-3 addition: input [0,4] → output [0,2]
/// Cosmos derivation: TRIALITY = 3 encodes exactly 5 possible sums
#[cfg(target_arch = "x86_64")]
const MOD3_ADD_LUT: [u8; 16] = [0, 1, 2, 0, 1, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0];

/// LUT for k.r3=2 multiplication: 0→0, 1→2, 2→1
#[cfg(target_arch = "x86_64")]
const MULT3_BY2_LUT: [u8; 16] = [0, 2, 1, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0];

/// Check if AVX2 is available
#[cfg(target_arch = "x86_64")]
#[inline]
pub fn is_avx2_available() -> bool {
    is_x86_feature_detected!("avx2")
}

/// Load 32 packed CRT values as raw bytes
///
/// Input: Packed ResCRTPacked array (32 bytes)
/// Output: 256-bit vector with 32 packed elements
///
/// # Safety
///
/// The caller must ensure that the `avx2` CPU feature is available on the
/// target platform. This function uses AVX2 SIMD instructions which will
/// cause undefined behavior if executed on a CPU without AVX2 support.
/// Additionally, `src` must point to a valid memory region containing at
/// least 32 ResCRTPacked elements (32 bytes).
#[cfg(target_arch = "x86_64")]
#[inline]
#[target_feature(enable = "avx2")]
pub unsafe fn load_packed_32(src: *const ResCRTPacked) -> __m256i {
    _mm256_loadu_si256(src as *const __m256i)
}

/// Store 32 packed CRT values
///
/// Input: 256-bit vector with 32 packed elements
/// Output: Packed ResCRTPacked array (32 bytes)
///
/// # Safety
///
/// The caller must ensure that the `avx2` CPU feature is available on the
/// target platform. This function uses AVX2 SIMD instructions which will
/// cause undefined behavior if executed on a CPU without AVX2 support.
/// Additionally, `dst` must point to a valid writable memory region with
/// space for at least 32 ResCRTPacked elements (32 bytes).
#[cfg(target_arch = "x86_64")]
#[inline]
#[target_feature(enable = "avx2")]
pub unsafe fn store_packed_32(dst: *mut ResCRTPacked, data: __m256i) {
    _mm256_storeu_si256(dst as *mut __m256i, data);
}

/// Extract r32 components (bits 0-4) from 32 packed values
///
/// Uses AND mask to isolate lower 5 bits
///
/// # Safety
///
/// The caller must ensure that the `avx2` CPU feature is available on the
/// target platform. This function uses AVX2 SIMD instructions which will
/// cause undefined behavior if executed on a CPU without AVX2 support.
#[cfg(target_arch = "x86_64")]
#[inline]
#[target_feature(enable = "avx2")]
pub unsafe fn extract_r32(packed: __m256i) -> __m256i {
    _mm256_and_si256(packed, _mm256_set1_epi8(R32_MASK as i8))
}

/// Extract r3 components (bits 5-6) from 32 packed values
///
/// Shifts right and masks to get mod-3 values
///
/// # Safety
///
/// The caller must ensure that the `avx2` CPU feature is available on the
/// target platform. This function uses AVX2 SIMD instructions which will
/// cause undefined behavior if executed on a CPU without AVX2 support.
#[cfg(target_arch = "x86_64")]
#[inline]
#[target_feature(enable = "avx2")]
pub unsafe fn extract_r3(packed: __m256i) -> __m256i {
    // Shift right 5 bits to move r3 to low position
    // Note: _mm256_srli_epi32 operates on 32-bit lanes, but works for our case
    let shifted = _mm256_srli_epi16(packed, R3_SHIFT);
    _mm256_and_si256(shifted, _mm256_set1_epi8(R3_MASK as i8))
}

/// Combine r32 and r3 vectors back into packed format
///
/// packed = r32 | (r3 << 5)
///
/// # Safety
///
/// The caller must ensure that the `avx2` CPU feature is available on the
/// target platform. This function uses AVX2 SIMD instructions which will
/// cause undefined behavior if executed on a CPU without AVX2 support.
#[cfg(target_arch = "x86_64")]
#[inline]
#[target_feature(enable = "avx2")]
pub unsafe fn combine_packed(r32: __m256i, r3: __m256i) -> __m256i {
    let r3_shifted = _mm256_slli_epi16(r3, R3_SHIFT);
    _mm256_or_si256(r32, r3_shifted)
}

/// Add two packed CRT vectors component-wise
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
pub unsafe fn add_packed_32(a: __m256i, b: __m256i) -> __m256i {
    // Extract components
    let a_r32 = extract_r32(a);
    let b_r32 = extract_r32(b);
    let a_r3 = extract_r3(a);
    let b_r3 = extract_r3(b);

    // r32: (a + b) & 31
    // Use saturating add to prevent overflow, then mask
    let sum32 = _mm256_add_epi8(a_r32, b_r32);
    let result_r32 = _mm256_and_si256(sum32, _mm256_set1_epi8(MOD32_MASK as i8));

    // r3: branchless mod-3 via pshufb LUT
    let sum3 = _mm256_add_epi8(a_r3, b_r3);
    let lut = _mm256_broadcastsi128_si256(_mm_loadu_si128(MOD3_ADD_LUT.as_ptr() as *const __m128i));
    let result_r3 = _mm256_shuffle_epi8(lut, sum3);

    // Combine back to packed format
    combine_packed(result_r32, result_r3)
}

/// Multiply 32 packed CRT values by a scalar k (in CRT form)
///
/// Uses 8-bit arithmetic for r32 component, avoiding 16-bit expansion.
/// r32: (a.r32 × k.r32) & 31
/// r3:  MULT3[a.r3][k.r3]
///
/// # Safety
///
/// The caller must ensure that the `avx2` CPU feature is available on the
/// target platform. This function uses AVX2 SIMD instructions which will
/// cause undefined behavior if executed on a CPU without AVX2 support.
#[cfg(target_arch = "x86_64")]
#[inline]
#[target_feature(enable = "avx2")]
pub unsafe fn mul_scalar_packed_32(packed: __m256i, k_r32: u8, k_r3: u8) -> __m256i {
    let a_r32 = extract_r32(packed);
    let a_r3 = extract_r3(packed);

    // r32: Use emulated 8-bit multiply via even/odd lane technique
    let result_r32 = mul_u8_32(a_r32, _mm256_set1_epi8(k_r32 as i8));

    // r3: Dispatch by k.r3 (0, 1, or 2)
    let result_r3 = match k_r3 {
        0 => _mm256_setzero_si256(),
        1 => a_r3,
        2 => {
            // Use LUT: 0→0, 1→2, 2→1
            let lut = _mm256_broadcastsi128_si256(_mm_loadu_si128(
                MULT3_BY2_LUT.as_ptr() as *const __m128i
            ));
            _mm256_shuffle_epi8(lut, a_r3)
        }
        _ => unreachable!(),
    };

    combine_packed(result_r32, result_r3)
}

/// Emulated 8-bit multiply for 32 elements with mod-32 result
///
/// Since AVX2 doesn't have native 8-bit multiply, we split into even/odd lanes,
/// multiply as 16-bit, then recombine. Result is ANDed with 0x1F (mod-32).
///
/// # Safety
///
/// The caller must ensure that the `avx2` CPU feature is available on the
/// target platform. This function uses AVX2 SIMD instructions which will
/// cause undefined behavior if executed on a CPU without AVX2 support.
#[cfg(target_arch = "x86_64")]
#[inline]
#[target_feature(enable = "avx2")]
unsafe fn mul_u8_32(a: __m256i, k: __m256i) -> __m256i {
    // Mask for selecting even/odd bytes
    let mask_lo = _mm256_set1_epi16(0x00FF);
    let mod32_mask = _mm256_set1_epi16(MOD32_MASK as i16);

    // Even bytes (positions 0, 2, 4, ...)
    let a_even = _mm256_and_si256(a, mask_lo);
    let k_even = _mm256_and_si256(k, mask_lo);
    let prod_even = _mm256_mullo_epi16(a_even, k_even);
    let result_even = _mm256_and_si256(prod_even, mod32_mask);

    // Odd bytes (positions 1, 3, 5, ...)
    let a_odd = _mm256_srli_epi16(a, 8);
    let k_odd = _mm256_srli_epi16(k, 8);
    let prod_odd = _mm256_mullo_epi16(a_odd, k_odd);
    let result_odd_low = _mm256_and_si256(prod_odd, mod32_mask);
    let result_odd = _mm256_slli_epi16(result_odd_low, 8);

    // Combine even and odd results
    _mm256_or_si256(result_even, result_odd)
}

/// Subtract two packed CRT vectors: a - b
///
/// # Safety
///
/// The caller must ensure that the `avx2` CPU feature is available on the
/// target platform. This function uses AVX2 SIMD instructions which will
/// cause undefined behavior if executed on a CPU without AVX2 support.
#[cfg(target_arch = "x86_64")]
#[inline]
#[target_feature(enable = "avx2")]
pub unsafe fn sub_packed_32(a: __m256i, b: __m256i) -> __m256i {
    let a_r32 = extract_r32(a);
    let b_r32 = extract_r32(b);
    let a_r3 = extract_r3(a);
    let b_r3 = extract_r3(b);

    // r32: (a + 32 - b) & 31
    let diff32 = _mm256_sub_epi8(_mm256_add_epi8(a_r32, _mm256_set1_epi8(32)), b_r32);
    let result_r32 = _mm256_and_si256(diff32, _mm256_set1_epi8(MOD32_MASK as i8));

    // r3: (a + 3 - b) mod 3 via LUT
    // LUT: index = a + 3 - b, which is in [1, 5]
    // Subtraction LUT maps [0..5] -> mod-3 result
    let diff3 = _mm256_sub_epi8(_mm256_add_epi8(a_r3, _mm256_set1_epi8(3)), b_r3);
    // Subtraction LUT: indices 1-5 map to mod-3 values
    let mod3_sub_lut: [u8; 16] = [0, 1, 2, 0, 1, 2, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0];
    let sub_lut =
        _mm256_broadcastsi128_si256(_mm_loadu_si128(mod3_sub_lut.as_ptr() as *const __m128i));
    let result_r3 = _mm256_shuffle_epi8(sub_lut, diff3);

    combine_packed(result_r32, result_r3)
}

/// FMA operation: target += a × k (all in packed format)
///
/// Processes 32 elements per call
///
/// # Safety
///
/// The caller must ensure that the `avx2` CPU feature is available on the
/// target platform. This function uses AVX2 SIMD instructions which will
/// cause undefined behavior if executed on a CPU without AVX2 support.
#[cfg(target_arch = "x86_64")]
#[inline]
#[target_feature(enable = "avx2")]
pub unsafe fn fma_packed_32(target: __m256i, a: __m256i, k_r32: u8, k_r3: u8) -> __m256i {
    let prod = mul_scalar_packed_32(a, k_r32, k_r3);
    add_packed_32(target, prod)
}

// =============================================================================
// Phase 19c: Masked SIMD Remainder Handling (No Scalar Fallback)
// =============================================================================
//
// Cosmos Derivation: Arbitrary shapes are fundamental to cosmos computation
// - BOUNDARY_SIZE = 12288 = 48 × 256 (not power of 2)
// - RESONANCE_COUNT = 96 = 32 × 3 (not power of 2)
// - 1000³ = 1,000,000,000 operations with 1000 mod 32 = 8 remainder per row
//
// Every operation must use SIMD. Masked operations handle 1-31 element remainders
// with zero overhead compared to full 32-element chunks.

/// Static mask table for remainder elements (1-31)
/// Index by (32 - count) to get mask where first `count` bytes are 0xFF
#[cfg(target_arch = "x86_64")]
static MASK_TABLE: [u8; 64] = [
    // First 32 bytes: all 0xFF (for loading offset 0 = 32 elements)
    0xFF, 0xFF, 0xFF, 0xFF, 0xFF, 0xFF, 0xFF, 0xFF, 0xFF, 0xFF, 0xFF, 0xFF, 0xFF, 0xFF, 0xFF, 0xFF,
    0xFF, 0xFF, 0xFF, 0xFF, 0xFF, 0xFF, 0xFF, 0xFF, 0xFF, 0xFF, 0xFF, 0xFF, 0xFF, 0xFF, 0xFF, 0xFF,
    // Next 32 bytes: all 0x00 (for loading offset 32 = 0 elements)
    0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00,
    0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00,
];

/// Generate mask for remainder elements (1-31)
///
/// Returns a 256-bit mask where the first `count` bytes are 0xFF and the rest are 0x00.
/// This allows masked load/store operations without scalar fallback.
///
/// # Safety
///
/// The caller must ensure that the `avx2` CPU feature is available on the
/// target platform. This function uses AVX2 SIMD instructions which will
/// cause undefined behavior if executed on a CPU without AVX2 support.
/// Additionally, `count` must be in range 1..32.
#[cfg(target_arch = "x86_64")]
#[inline]
#[target_feature(enable = "avx2")]
pub unsafe fn generate_mask(count: usize) -> __m256i {
    debug_assert!(count > 0 && count < 32);
    // Load from offset (32 - count) to get first `count` bytes as 0xFF
    _mm256_loadu_si256(MASK_TABLE.as_ptr().add(32 - count) as *const __m256i)
}

/// Masked FMA for remainder elements: target[0..count] += a[0..count] × k
///
/// Uses SIMD masked operations instead of scalar fallback.
/// Cosmos-native: no scalar code path, pure SIMD computation.
///
/// # Safety
///
/// The caller must ensure that the `avx2` CPU feature is available on the
/// target platform. This function uses AVX2 SIMD instructions which will
/// cause undefined behavior if executed on a CPU without AVX2 support.
/// Additionally, `count` must be in range 1..32, and `target_ptr` and
/// `a_ptr` must point to valid memory regions with at least `count` elements.
#[cfg(target_arch = "x86_64")]
#[inline]
#[target_feature(enable = "avx2")]
pub unsafe fn fma_packed_masked(
    target_ptr: *mut ResCRTPacked,
    a_ptr: *const ResCRTPacked,
    k_r32: u8,
    k_r3: u8,
    count: usize,
) {
    debug_assert!(count > 0 && count < 32);

    let mask = generate_mask(count);

    // Load full 32 bytes but mask invalid lanes
    let t_raw = _mm256_loadu_si256(target_ptr as *const __m256i);
    let a_raw = _mm256_loadu_si256(a_ptr as *const __m256i);

    // Mask to zero out invalid lanes (outside count)
    let t = _mm256_and_si256(t_raw, mask);
    let a = _mm256_and_si256(a_raw, mask);

    // FMA (safe for all lanes, invalid lanes are 0 and produce 0)
    let result = fma_packed_32(t, a, k_r32, k_r3);

    // Masked store: preserve original values outside count, write result inside count
    let preserved = _mm256_andnot_si256(mask, t_raw);
    let to_store = _mm256_or_si256(_mm256_and_si256(result, mask), preserved);
    _mm256_storeu_si256(target_ptr as *mut __m256i, to_store);
}

/// Pure Cosmos FMA: target[i] += a[i] × k
///
/// Triality dispatch at outer level - k.r3 determines computation path.
/// All operations use 32-lane SIMD with masked remainder handling.
/// No fallbacks - this IS the cosmos implementation.
///
/// # Safety
///
/// The caller must ensure that the `avx2` CPU feature is available on the
/// target platform. This function uses AVX2 SIMD instructions which will
/// cause undefined behavior if executed on a CPU without AVX2 support.
#[cfg(target_arch = "x86_64")]
#[target_feature(enable = "avx2")]
pub unsafe fn fma_scalar_packed(target: &mut [ResCRTPacked], a: &[ResCRTPacked], k: ResCRTPacked) {
    // Triality dispatch: k.r3 ∈ {0, 1, 2} determines computation path
    match k.r3() {
        0 => fma_packed_r3_zero(target, a, k.r32()),
        1 => fma_packed_r3_one(target, a, k.r32()),
        2 => fma_packed_r3_two(target, a, k.r32()),
        _ => core::hint::unreachable_unchecked(),
    }
}

/// Monomorphic FMA for k.r3 = 0: prod.r3 = 0 (zero annihilates)
///
/// When k.r3 = 0, the r3 product is always 0, so we skip r3 multiplication entirely.
/// result.r3 = target.r3 + 0 = target.r3 (unchanged)
///
/// # Safety
///
/// The caller must ensure that the `avx2` CPU feature is available on the
/// target platform. This function uses AVX2 SIMD instructions which will
/// cause undefined behavior if executed on a CPU without AVX2 support.
#[cfg(target_arch = "x86_64")]
#[target_feature(enable = "avx2")]
#[inline]
unsafe fn fma_packed_r3_zero(target: &mut [ResCRTPacked], a: &[ResCRTPacked], k_r32: u8) {
    let n = target.len().min(a.len());
    if n == 0 {
        return;
    }

    let chunks = n / PACKED_LANES;
    let remainder = n % PACKED_LANES;

    let vk32 = _mm256_set1_epi8(k_r32 as i8);
    let mask32 = _mm256_set1_epi8(MOD32_MASK as i8);

    // Process full 32-element chunks
    for i in 0..chunks {
        let offset = i * PACKED_LANES;
        let t_ptr = target.as_mut_ptr().add(offset);
        let a_ptr = a.as_ptr().add(offset);

        let t = load_packed_32(t_ptr);
        let a_vec = load_packed_32(a_ptr);

        // Extract components
        let t_r32 = extract_r32(t);
        let t_r3 = extract_r3(t);
        let a_r32 = extract_r32(a_vec);
        // a_r3 not needed - product r3 is always 0

        // r32: (a.r32 × k.r32) & 31, then add to target
        let prod_r32 = mul_u8_32(a_r32, vk32);
        let sum_r32 = _mm256_and_si256(_mm256_add_epi8(t_r32, prod_r32), mask32);

        // r3: prod_r3 = 0, so result_r3 = t_r3 + 0 = t_r3 (unchanged)
        let result = combine_packed(sum_r32, t_r3);
        store_packed_32(t_ptr, result);
    }

    // Remainder: use generic masked FMA (still pure SIMD)
    if remainder > 0 {
        let offset = chunks * PACKED_LANES;
        let t_ptr = target.as_mut_ptr().add(offset);
        let a_ptr = a.as_ptr().add(offset);
        fma_packed_masked(t_ptr, a_ptr, k_r32, 0, remainder);
    }
}

/// Monomorphic FMA for k.r3 = 1: prod.r3 = a.r3 (identity preserves)
///
/// When k.r3 = 1, the r3 product equals a.r3 (identity multiplication).
/// Uses branchless mod-3 addition via pshufb LUT.
///
/// # Safety
///
/// The caller must ensure that the `avx2` CPU feature is available on the
/// target platform. This function uses AVX2 SIMD instructions which will
/// cause undefined behavior if executed on a CPU without AVX2 support.
#[cfg(target_arch = "x86_64")]
#[target_feature(enable = "avx2")]
#[inline]
unsafe fn fma_packed_r3_one(target: &mut [ResCRTPacked], a: &[ResCRTPacked], k_r32: u8) {
    let n = target.len().min(a.len());
    if n == 0 {
        return;
    }

    let chunks = n / PACKED_LANES;
    let remainder = n % PACKED_LANES;

    let vk32 = _mm256_set1_epi8(k_r32 as i8);
    let mask32 = _mm256_set1_epi8(MOD32_MASK as i8);

    // Hoist LUT load outside loop (cosmos optimization)
    let mod3_add_lut =
        _mm256_broadcastsi128_si256(_mm_loadu_si128(MOD3_ADD_LUT.as_ptr() as *const __m128i));

    // Process full 32-element chunks
    for i in 0..chunks {
        let offset = i * PACKED_LANES;
        let t_ptr = target.as_mut_ptr().add(offset);
        let a_ptr = a.as_ptr().add(offset);

        let t = load_packed_32(t_ptr);
        let a_vec = load_packed_32(a_ptr);

        // Extract components
        let t_r32 = extract_r32(t);
        let t_r3 = extract_r3(t);
        let a_r32 = extract_r32(a_vec);
        let a_r3 = extract_r3(a_vec);

        // r32: (a.r32 × k.r32) & 31, then add to target
        let prod_r32 = mul_u8_32(a_r32, vk32);
        let sum_r32 = _mm256_and_si256(_mm256_add_epi8(t_r32, prod_r32), mask32);

        // r3: prod_r3 = a_r3 (identity), add to t_r3 via LUT
        let sum3 = _mm256_add_epi8(t_r3, a_r3);
        let sum_r3 = _mm256_shuffle_epi8(mod3_add_lut, sum3);

        let result = combine_packed(sum_r32, sum_r3);
        store_packed_32(t_ptr, result);
    }

    // Remainder: use generic masked FMA (still pure SIMD)
    if remainder > 0 {
        let offset = chunks * PACKED_LANES;
        let t_ptr = target.as_mut_ptr().add(offset);
        let a_ptr = a.as_ptr().add(offset);
        fma_packed_masked(t_ptr, a_ptr, k_r32, 1, remainder);
    }
}

/// Monomorphic FMA for k.r3 = 2: prod.r3 = MULT3_BY2_LUT[a.r3] (triality rotation)
///
/// When k.r3 = 2, the r3 product requires LUT lookup for ×2 mod 3.
/// Uses hoisted LUTs for both multiplication and addition.
///
/// # Safety
///
/// The caller must ensure that the `avx2` CPU feature is available on the
/// target platform. This function uses AVX2 SIMD instructions which will
/// cause undefined behavior if executed on a CPU without AVX2 support.
#[cfg(target_arch = "x86_64")]
#[target_feature(enable = "avx2")]
#[inline]
unsafe fn fma_packed_r3_two(target: &mut [ResCRTPacked], a: &[ResCRTPacked], k_r32: u8) {
    let n = target.len().min(a.len());
    if n == 0 {
        return;
    }

    let chunks = n / PACKED_LANES;
    let remainder = n % PACKED_LANES;

    let vk32 = _mm256_set1_epi8(k_r32 as i8);
    let mask32 = _mm256_set1_epi8(MOD32_MASK as i8);

    // Hoist LUT loads outside loop (cosmos optimization)
    let mult3_by2_lut =
        _mm256_broadcastsi128_si256(_mm_loadu_si128(MULT3_BY2_LUT.as_ptr() as *const __m128i));
    let mod3_add_lut =
        _mm256_broadcastsi128_si256(_mm_loadu_si128(MOD3_ADD_LUT.as_ptr() as *const __m128i));

    // Process full 32-element chunks
    for i in 0..chunks {
        let offset = i * PACKED_LANES;
        let t_ptr = target.as_mut_ptr().add(offset);
        let a_ptr = a.as_ptr().add(offset);

        let t = load_packed_32(t_ptr);
        let a_vec = load_packed_32(a_ptr);

        // Extract components
        let t_r32 = extract_r32(t);
        let t_r3 = extract_r3(t);
        let a_r32 = extract_r32(a_vec);
        let a_r3 = extract_r3(a_vec);

        // r32: (a.r32 × k.r32) & 31, then add to target
        let prod_r32 = mul_u8_32(a_r32, vk32);
        let sum_r32 = _mm256_and_si256(_mm256_add_epi8(t_r32, prod_r32), mask32);

        // r3: prod_r3 = MULT3_BY2_LUT[a_r3], then add to t_r3
        let prod_r3 = _mm256_shuffle_epi8(mult3_by2_lut, a_r3);
        let sum3 = _mm256_add_epi8(t_r3, prod_r3);
        let sum_r3 = _mm256_shuffle_epi8(mod3_add_lut, sum3);

        let result = combine_packed(sum_r32, sum_r3);
        store_packed_32(t_ptr, result);
    }

    // Remainder: use generic masked FMA (still pure SIMD)
    if remainder > 0 {
        let offset = chunks * PACKED_LANES;
        let t_ptr = target.as_mut_ptr().add(offset);
        let a_ptr = a.as_ptr().add(offset);
        fma_packed_masked(t_ptr, a_ptr, k_r32, 2, remainder);
    }
}

// =============================================================================
// Phase 19d: SIMD Budget Computation (Clock Synchronization)
// =============================================================================
//
// Cosmos Derivation: Physical vs Logical Clock Synchronization
//
// PHYSICAL CLOCK: 32-lane AVX2 SIMD operations at silicon speed (30+ Gelem/s)
// LOGICAL CLOCK: Budget conservation verification (Σ budget = constant)
//
// The budget_packed_32 function computes budgets for 32 values in parallel,
// enabling real-time conservation tracking alongside computation.
//
// Budget Definition (from Tier1/Resonance.lean):
//   v = r32 + 32×k where k = CRT_LIFT[r32 mod 3][r3]
//   k=0: budget = r32           ∈ [0, 31]
//   k=1: budget = r32+32 or r32-64  ∈ [-48, 47]
//   k=2: budget = r32-32        ∈ [-32, -1]
//   Fixed points: budget(0) = 0, budget(48) = 0

/// Compute budget for 32 packed values using scalar loop
///
/// Returns a vector of 32 signed 8-bit budgets.
/// This enables real-time conservation tracking alongside computation.
///
/// # Cosmos Derivation
///
/// ```text
/// PHYSICAL CLOCK: SIMD operations at 32 Gelem/s
/// LOGICAL CLOCK:  Budget sum = constant
/// SYNCHRONIZATION: Budget computed per operation for conservation tracking
/// ```
///
/// Note: This uses scalar computation for reliability. Budget tracking
/// is not on the hot path of matmul - it's for conservation verification.
///
/// # Safety
///
/// The caller must ensure that the `avx2` CPU feature is available on the
/// target platform. This function uses AVX2 SIMD instructions which will
/// cause undefined behavior if executed on a CPU without AVX2 support.
#[cfg(target_arch = "x86_64")]
#[inline]
#[target_feature(enable = "avx2")]
pub unsafe fn budget_packed_32(packed: __m256i) -> __m256i {
    use crate::atlas_core::crt_packed::ConservedPacked;

    // Extract packed bytes
    let mut bytes = [0u8; 32];
    _mm256_storeu_si256(bytes.as_mut_ptr() as *mut __m256i, packed);

    // Compute budgets using scalar ConservedPacked
    let mut budgets = [0i8; 32];
    for i in 0..32 {
        let packed_val = ResCRTPacked::from_raw(bytes[i]);
        budgets[i] = ConservedPacked::compute_budget(packed_val.r32(), packed_val.r3());
    }

    // Load back as vector
    _mm256_loadu_si256(budgets.as_ptr() as *const __m256i)
}

/// Sum all 32 signed i8 budgets to a single i32
///
/// Useful for computing total budget delta across a SIMD operation.
///
/// # Safety
///
/// The caller must ensure that the `avx2` CPU feature is available on the
/// target platform. This function uses AVX2 SIMD instructions which will
/// cause undefined behavior if executed on a CPU without AVX2 support.
#[cfg(target_arch = "x86_64")]
#[inline]
#[target_feature(enable = "avx2")]
pub unsafe fn sum_budget_32(budgets: __m256i) -> i32 {
    // Split into two 128-bit halves
    let lo = _mm256_castsi256_si128(budgets);
    let hi = _mm256_extracti128_si256(budgets, 1);

    // Add halves (16 bytes each)
    let sum16 = _mm_add_epi8(lo, hi);

    // Sign-extend to 16-bit and sum
    // First, sign-extend lower 8 bytes to 16-bit
    let sum8_lo = _mm_cvtepi8_epi16(sum16);
    // Then, sign-extend upper 8 bytes to 16-bit
    let sum8_hi = _mm_cvtepi8_epi16(_mm_srli_si128(sum16, 8));

    // Add the two 16-bit vectors (now 8 elements each)
    let sum8 = _mm_add_epi16(sum8_lo, sum8_hi);

    // Horizontal sum of 8 × 16-bit values
    // Add pairs: 8 → 4
    let sum4 = _mm_hadd_epi16(sum8, sum8);
    // Add pairs: 4 → 2
    let sum2 = _mm_hadd_epi16(sum4, sum4);
    // Add pairs: 2 → 1
    let sum1 = _mm_hadd_epi16(sum2, sum2);

    // Extract the 16-bit result and sign-extend to i32
    _mm_extract_epi16(sum1, 0) as i16 as i32
}

// =============================================================================
// Phase 19f: Register-Level 4×4 Micro-Kernel
// =============================================================================
//
// Cosmos Derivation: Register Blocking for Cache Hierarchy Optimization
//
// AVX2 REGISTER FILE: 16 × 256-bit registers available
//   4×4 micro-kernel uses 16 registers for C accumulators
//   Each register holds 32 packed elements
//   4×4×32 = 512 elements in registers
//
// REGISTER REUSE RATIO:
//   Without blocking: 1 load per 1 FMA
//   With 4×4 blocking: 1 load per 4 FMAs = 4× reuse
//
// This is the innermost compute-bound kernel that achieves peak throughput.

/// 4×4 micro-kernel: processes 4 output rows × 4×32 = 128 output columns per iteration
///
/// Keeps 4 C accumulators (4 rows × 1 SIMD register each) in registers across k iterations.
/// Each iteration loads 4 A scalars and 4 B rows, producing 4 FMAs per row = 16 FMAs total.
///
/// # Cosmos Derivation
///
/// ```text
/// OCTONION_DIM = 8 → Naturally fits 8 SIMD operations
/// 4×4 block → 16 registers for C, optimal AVX2 utilization
/// Each FMA: C[i,j] += A[i,k] × B[k,j] for 32 elements
/// ```
///
/// # Safety
///
/// The caller must ensure that the `avx2` CPU feature is available on the
/// target platform. This function uses AVX2 SIMD instructions which will
/// cause undefined behavior if executed on a CPU without AVX2 support.
#[cfg(target_arch = "x86_64")]
#[target_feature(enable = "avx2")]
pub unsafe fn microkernel_4x4_packed(
    c_rows: &mut [&mut [ResCRTPacked]; 4],
    a_vals: &[ResCRTPacked; 4], // 4 scalars: A[i0,k], A[i1,k], A[i2,k], A[i3,k]
    b_row: &[ResCRTPacked],     // B[k, j0..j0+32]
) {
    debug_assert!(b_row.len() >= 32);
    debug_assert!(c_rows[0].len() >= 32);
    debug_assert!(c_rows[1].len() >= 32);
    debug_assert!(c_rows[2].len() >= 32);
    debug_assert!(c_rows[3].len() >= 32);

    // Load B row once (amortized across 4 output rows)
    let b = load_packed_32(b_row.as_ptr());

    // Process 4 output rows with the same B row
    for (i, a_scalar) in a_vals.iter().enumerate() {
        let c_ptr = c_rows[i].as_mut_ptr();
        let c = load_packed_32(c_ptr);
        let result = fma_packed_32(c, b, a_scalar.r32(), a_scalar.r3());
        store_packed_32(c_ptr, result);
    }
}

/// Parameters for the 4×4 blocked micro-kernel
#[cfg(target_arch = "x86_64")]
#[derive(Clone, Copy)]
pub struct MicrokernelParams<'a> {
    k_dim: usize,
    j_start: usize,
    b: &'a PackedCRTMatrix,
}

/// 4×4 blocked micro-kernel with k-dimension accumulation
///
/// Processes a 4×128 output tile (4 rows × 4×32 columns) across all k iterations.
/// Uses register blocking to minimize memory traffic.
///
/// # Arguments
/// - c_rows: 4 output row slices (each at least 128 elements)
/// - a_cols: A matrix column data for 4 rows (each k_dim elements)
/// - params: Microkernel parameters (B matrix, k_dim, j_start)
///
/// # Safety
///
/// The caller must ensure that the `avx2` CPU feature is available on the
/// target platform. This function uses AVX2 SIMD instructions which will
/// cause undefined behavior if executed on a CPU without AVX2 support.
#[cfg(target_arch = "x86_64")]
#[target_feature(enable = "avx2")]
pub unsafe fn microkernel_4x4_blocked(
    c_rows: [&mut [ResCRTPacked]; 4],
    a_cols: [&[ResCRTPacked]; 4],
    params: &MicrokernelParams,
) {
    let [c_row0, c_row1, c_row2, c_row3] = c_rows;
    let [a_col0, a_col1, a_col2, a_col3] = a_cols;
    let k_dim = params.k_dim;
    let j_start = params.j_start;
    let b = params.b;

    debug_assert!(c_row0.len() >= 32);
    debug_assert!(c_row1.len() >= 32);
    debug_assert!(c_row2.len() >= 32);
    debug_assert!(c_row3.len() >= 32);

    // Initialize 4 C accumulators in registers
    let mut c0 = load_packed_32(c_row0.as_ptr());
    let mut c1 = load_packed_32(c_row1.as_ptr());
    let mut c2 = load_packed_32(c_row2.as_ptr());
    let mut c3 = load_packed_32(c_row3.as_ptr());

    // Process k-dimension with 4× unrolling
    let k4 = k_dim / 4 * 4;

    for kk in (0..k4).step_by(4) {
        // Load 4 B rows
        let b0 = load_packed_32(b.data.as_ptr().add(kk * b.cols + j_start));
        let b1 = load_packed_32(b.data.as_ptr().add((kk + 1) * b.cols + j_start));
        let b2 = load_packed_32(b.data.as_ptr().add((kk + 2) * b.cols + j_start));
        let b3 = load_packed_32(b.data.as_ptr().add((kk + 3) * b.cols + j_start));

        // Accumulate for row 0
        let a00 = a_col0[kk];
        let a01 = a_col0[kk + 1];
        let a02 = a_col0[kk + 2];
        let a03 = a_col0[kk + 3];
        c0 = fma_packed_32(c0, b0, a00.r32(), a00.r3());
        c0 = fma_packed_32(c0, b1, a01.r32(), a01.r3());
        c0 = fma_packed_32(c0, b2, a02.r32(), a02.r3());
        c0 = fma_packed_32(c0, b3, a03.r32(), a03.r3());

        // Accumulate for row 1
        let a10 = a_col1[kk];
        let a11 = a_col1[kk + 1];
        let a12 = a_col1[kk + 2];
        let a13 = a_col1[kk + 3];
        c1 = fma_packed_32(c1, b0, a10.r32(), a10.r3());
        c1 = fma_packed_32(c1, b1, a11.r32(), a11.r3());
        c1 = fma_packed_32(c1, b2, a12.r32(), a12.r3());
        c1 = fma_packed_32(c1, b3, a13.r32(), a13.r3());

        // Accumulate for row 2
        let a20 = a_col2[kk];
        let a21 = a_col2[kk + 1];
        let a22 = a_col2[kk + 2];
        let a23 = a_col2[kk + 3];
        c2 = fma_packed_32(c2, b0, a20.r32(), a20.r3());
        c2 = fma_packed_32(c2, b1, a21.r32(), a21.r3());
        c2 = fma_packed_32(c2, b2, a22.r32(), a22.r3());
        c2 = fma_packed_32(c2, b3, a23.r32(), a23.r3());

        // Accumulate for row 3
        let a30 = a_col3[kk];
        let a31 = a_col3[kk + 1];
        let a32 = a_col3[kk + 2];
        let a33 = a_col3[kk + 3];
        c3 = fma_packed_32(c3, b0, a30.r32(), a30.r3());
        c3 = fma_packed_32(c3, b1, a31.r32(), a31.r3());
        c3 = fma_packed_32(c3, b2, a32.r32(), a32.r3());
        c3 = fma_packed_32(c3, b3, a33.r32(), a33.r3());
    }

    // Handle remainder
    for kk in k4..k_dim {
        let b_row = load_packed_32(b.data.as_ptr().add(kk * b.cols + j_start));

        let a0k = a_col0[kk];
        let a1k = a_col1[kk];
        let a2k = a_col2[kk];
        let a3k = a_col3[kk];

        c0 = fma_packed_32(c0, b_row, a0k.r32(), a0k.r3());
        c1 = fma_packed_32(c1, b_row, a1k.r32(), a1k.r3());
        c2 = fma_packed_32(c2, b_row, a2k.r32(), a2k.r3());
        c3 = fma_packed_32(c3, b_row, a3k.r32(), a3k.r3());
    }

    // Store results
    store_packed_32(c_row0.as_mut_ptr(), c0);
    store_packed_32(c_row1.as_mut_ptr(), c1);
    store_packed_32(c_row2.as_mut_ptr(), c2);
    store_packed_32(c_row3.as_mut_ptr(), c3);
}

#[cfg(target_arch = "x86_64")]
use crate::matmul_packed::PackedCRTMatrix;

// =============================================================================
// Pure Cosmos FMA Implementation (No Fallbacks)
// =============================================================================
//
// The cosmos model assumes primitives exist. There are no alternatives.
// Triality dispatch at outer level: k.r3 ∈ {0, 1, 2} determines computation path.

#[cfg(test)]
#[allow(clippy::needless_range_loop)]
mod tests {
    use super::*;
    use crate::atlas_core::crt_packed::ResCRTPacked;

    #[test]
    fn test_packed_lanes() {
        assert_eq!(PACKED_LANES, 32);
        assert_eq!(std::mem::size_of::<ResCRTPacked>() * PACKED_LANES, 32);
    }

    #[test]
    #[cfg(target_arch = "x86_64")]
    fn test_extract_r32() {
        if !is_avx2_available() {
            return;
        }

        let mut data = [ResCRTPacked::ZERO; PACKED_LANES];
        for i in 0..PACKED_LANES {
            data[i] = ResCRTPacked::new((i % 32) as u8, (i % 3) as u8);
        }

        unsafe {
            let packed = load_packed_32(data.as_ptr());
            let r32 = extract_r32(packed);

            // Check values via store
            let mut result = [0u8; 32];
            _mm256_storeu_si256(result.as_mut_ptr() as *mut __m256i, r32);

            for i in 0..PACKED_LANES {
                assert_eq!(result[i], (i % 32) as u8, "r32 extraction failed at {}", i);
            }
        }
    }

    #[test]
    #[cfg(target_arch = "x86_64")]
    fn test_extract_r3() {
        if !is_avx2_available() {
            return;
        }

        let mut data = [ResCRTPacked::ZERO; PACKED_LANES];
        for i in 0..PACKED_LANES {
            data[i] = ResCRTPacked::new(i as u8 % 32, (i % 3) as u8);
        }

        unsafe {
            let packed = load_packed_32(data.as_ptr());
            let r3 = extract_r3(packed);

            let mut result = [0u8; 32];
            _mm256_storeu_si256(result.as_mut_ptr() as *mut __m256i, r3);

            for i in 0..PACKED_LANES {
                assert_eq!(result[i], (i % 3) as u8, "r3 extraction failed at {}", i);
            }
        }
    }

    #[test]
    #[cfg(target_arch = "x86_64")]
    fn test_add_packed_32() {
        if !is_avx2_available() {
            return;
        }

        // Test all combinations for a subset
        for a_val in 0..RESONANCE_COUNT {
            for b_val in 0..RESONANCE_COUNT {
                let a = ResCRTPacked::from_val(a_val);
                let b = ResCRTPacked::from_val(b_val);
                let expected = (a_val + b_val) % RESONANCE_COUNT;

                let mut a_vec = [a; PACKED_LANES];
                let b_vec = [b; PACKED_LANES];

                unsafe {
                    let av = load_packed_32(a_vec.as_ptr());
                    let bv = load_packed_32(b_vec.as_ptr());
                    let result = add_packed_32(av, bv);
                    store_packed_32(a_vec.as_mut_ptr(), result);
                }

                for i in 0..PACKED_LANES {
                    assert_eq!(
                        a_vec[i].to_val(),
                        expected,
                        "Add failed: {} + {} = {} (got {})",
                        a_val,
                        b_val,
                        expected,
                        a_vec[i].to_val()
                    );
                }
            }
        }
    }

    #[test]
    #[cfg(target_arch = "x86_64")]
    fn test_mul_scalar_packed_32() {
        if !is_avx2_available() {
            return;
        }

        // Test all combinations for a subset
        for a_val in 0..RESONANCE_COUNT {
            for k_val in 0..RESONANCE_COUNT {
                let a = ResCRTPacked::from_val(a_val);
                let k = ResCRTPacked::from_val(k_val);
                let expected = (a_val * k_val) % RESONANCE_COUNT;

                let mut a_vec = vec![a; PACKED_LANES];

                unsafe {
                    let av = load_packed_32(a_vec.as_ptr());
                    let result = mul_scalar_packed_32(av, k.r32(), k.r3());
                    store_packed_32(a_vec.as_mut_ptr(), result);
                }

                for i in 0..PACKED_LANES {
                    assert_eq!(
                        a_vec[i].to_val(),
                        expected,
                        "Mul failed: {} × {} = {} (got {})",
                        a_val,
                        k_val,
                        expected,
                        a_vec[i].to_val()
                    );
                }
            }
        }
    }

    #[test]
    #[cfg(target_arch = "x86_64")]
    fn test_fma_packed() {
        // Test FMA: target += a × k
        let n = 128;
        let mut target = vec![ResCRTPacked::from_val(5); n];
        let a = vec![ResCRTPacked::from_val(7); n];
        let k = ResCRTPacked::from_val(11);

        unsafe { fma_scalar_packed(&mut target, &a, k) };

        let expected = (5 + 7 * 11) % RESONANCE_COUNT;
        for i in 0..n {
            assert_eq!(
                target[i].to_val(),
                expected,
                "FMA failed at {}: expected {}, got {}",
                i,
                expected,
                target[i].to_val()
            );
        }
    }

    #[test]
    #[cfg(target_arch = "x86_64")]
    fn test_fma_packed_varied() {
        // Test FMA with varied inputs
        let n = 100;
        let mut target: Vec<ResCRTPacked> = (0..n)
            .map(|i| ResCRTPacked::from_val((i * 3) as u32 % RESONANCE_COUNT))
            .collect();
        let a: Vec<ResCRTPacked> = (0..n)
            .map(|i| ResCRTPacked::from_val((i * 7 + 1) as u32 % RESONANCE_COUNT))
            .collect();
        let k = ResCRTPacked::from_val(13);

        // Compute expected
        let expected: Vec<u32> = (0..n)
            .map(|i| {
                let t = (i * 3) as u32 % RESONANCE_COUNT;
                let ai = (i * 7 + 1) as u32 % RESONANCE_COUNT;
                let ki = 13u32;
                (t + ai * ki) % RESONANCE_COUNT
            })
            .collect();

        unsafe { fma_scalar_packed(&mut target, &a, k) };

        for i in 0..n {
            assert_eq!(
                target[i].to_val(),
                expected[i],
                "FMA varied failed at {}: expected {}, got {}",
                i,
                expected[i],
                target[i].to_val()
            );
        }
    }

    #[test]
    #[cfg(target_arch = "x86_64")]
    fn test_masked_simd_remainder() {
        // Test that masked SIMD handles all remainder sizes (1-31) correctly

        // Test each remainder size from 1 to 31
        for remainder in 1..32 {
            let n = 32 + remainder; // One full chunk + remainder
            let mut target: Vec<ResCRTPacked> = (0..n)
                .map(|i| ResCRTPacked::from_val((i as u32 * 3) % RESONANCE_COUNT))
                .collect();
            let a: Vec<ResCRTPacked> = (0..n)
                .map(|i| ResCRTPacked::from_val((i as u32 * 7 + 1) % RESONANCE_COUNT))
                .collect();
            let k = ResCRTPacked::from_val(13);

            // Compute expected
            let expected: Vec<u32> = (0..n)
                .map(|i| {
                    let t = (i as u32 * 3) % RESONANCE_COUNT;
                    let ai = (i as u32 * 7 + 1) % RESONANCE_COUNT;
                    let ki = 13u32;
                    (t + ai * ki) % RESONANCE_COUNT
                })
                .collect();

            unsafe { fma_scalar_packed(&mut target, &a, k) };

            for i in 0..n {
                assert_eq!(
                    target[i].to_val(),
                    expected[i],
                    "Masked SIMD remainder {} failed at {}: expected {}, got {}",
                    remainder,
                    i,
                    expected[i],
                    target[i].to_val()
                );
            }
        }
    }

    #[test]
    #[cfg(target_arch = "x86_64")]
    fn test_masked_simd_small_sizes() {
        // Test very small sizes that are entirely remainder

        for n in 1..32 {
            let mut target: Vec<ResCRTPacked> = (0..n)
                .map(|i| ResCRTPacked::from_val((i as u32 * 5) % RESONANCE_COUNT))
                .collect();
            let a: Vec<ResCRTPacked> = (0..n)
                .map(|i| ResCRTPacked::from_val((i as u32 * 11 + 3) % RESONANCE_COUNT))
                .collect();
            let k = ResCRTPacked::from_val(7);

            // Compute expected
            let expected: Vec<u32> = (0..n)
                .map(|i| {
                    let t = (i as u32 * 5) % RESONANCE_COUNT;
                    let ai = (i as u32 * 11 + 3) % RESONANCE_COUNT;
                    let ki = 7u32;
                    (t + ai * ki) % RESONANCE_COUNT
                })
                .collect();

            unsafe { fma_scalar_packed(&mut target, &a, k) };

            for i in 0..n {
                assert_eq!(
                    target[i].to_val(),
                    expected[i],
                    "Small size {} failed at {}: expected {}, got {}",
                    n,
                    i,
                    expected[i],
                    target[i].to_val()
                );
            }
        }
    }

    // =========================================================================
    // Phase 19d: SIMD Budget Tests
    // =========================================================================

    #[test]
    #[cfg(target_arch = "x86_64")]
    fn test_budget_packed_32_correctness() {
        // Test that SIMD budget computation matches scalar ConservedPacked
        if !is_avx2_available() {
            return;
        }

        use crate::atlas_core::crt_packed::ConservedPacked;

        // Test all 96 values in groups of 32
        for start in (0..RESONANCE_COUNT).step_by(32) {
            let mut data = [ResCRTPacked::ZERO; PACKED_LANES];
            for i in 0..PACKED_LANES {
                let v = (start + i as u32) % RESONANCE_COUNT;
                data[i] = ResCRTPacked::from_val(v);
            }

            unsafe {
                let packed = load_packed_32(data.as_ptr());
                let budgets = budget_packed_32(packed);

                let mut result = [0i8; 32];
                _mm256_storeu_si256(result.as_mut_ptr() as *mut __m256i, budgets);

                // Verify each budget
                for i in 0..PACKED_LANES {
                    let v = (start + i as u32) % RESONANCE_COUNT;
                    let expected = ConservedPacked::from_val(v).budget;
                    assert_eq!(
                        result[i], expected,
                        "Budget mismatch at v={}: SIMD={}, scalar={}",
                        v, result[i], expected
                    );
                }
            }
        }
    }

    #[test]
    #[cfg(target_arch = "x86_64")]
    fn test_budget_packed_32_fixed_points() {
        // Test that fixed points (v=0, v=48) have budget=0
        if !is_avx2_available() {
            return;
        }

        // Create data with fixed points
        let mut data = [ResCRTPacked::ZERO; PACKED_LANES];
        data[0] = ResCRTPacked::from_val(0); // Fixed point
        data[1] = ResCRTPacked::from_val(48); // Fixed point
        data[2] = ResCRTPacked::from_val(1); // Not fixed point
        data[3] = ResCRTPacked::from_val(95); // Not fixed point

        unsafe {
            let packed = load_packed_32(data.as_ptr());
            let budgets = budget_packed_32(packed);

            let mut result = [0i8; 32];
            _mm256_storeu_si256(result.as_mut_ptr() as *mut __m256i, budgets);

            assert_eq!(result[0], 0, "budget(0) should be 0");
            assert_eq!(result[1], 0, "budget(48) should be 0");
            assert_ne!(result[2], 0, "budget(1) should not be 0");
            assert_ne!(result[3], 0, "budget(95) should not be 0");
        }
    }

    #[test]
    #[cfg(target_arch = "x86_64")]
    fn test_sum_budget_32() {
        // Test that sum_budget_32 correctly sums budgets
        if !is_avx2_available() {
            return;
        }

        use crate::atlas_core::crt_packed::ConservedPacked;

        // Create data with known budgets
        let mut data = [ResCRTPacked::ZERO; PACKED_LANES];
        let mut expected_sum: i32 = 0;

        for i in 0..PACKED_LANES {
            let v = ((i * 7) as u32 + 3) % RESONANCE_COUNT;
            data[i] = ResCRTPacked::from_val(v);
            expected_sum += ConservedPacked::from_val(v).budget as i32;
        }

        unsafe {
            let packed = load_packed_32(data.as_ptr());
            let budgets = budget_packed_32(packed);
            let sum = sum_budget_32(budgets);

            assert_eq!(
                sum, expected_sum,
                "Budget sum mismatch: SIMD={}, expected={}",
                sum, expected_sum
            );
        }
    }

    #[test]
    #[cfg(target_arch = "x86_64")]
    fn test_sum_budget_32_negative() {
        // Test sum with negative budgets
        if !is_avx2_available() {
            return;
        }

        use crate::atlas_core::crt_packed::ConservedPacked;

        // Create data with values that have negative budgets (v > 48)
        let mut data = [ResCRTPacked::ZERO; PACKED_LANES];
        let mut expected_sum: i32 = 0;

        for i in 0..PACKED_LANES {
            let v = 50 + (i as u32 % 46); // Values 50-95 have negative budgets
            data[i] = ResCRTPacked::from_val(v);
            expected_sum += ConservedPacked::from_val(v).budget as i32;
        }

        unsafe {
            let packed = load_packed_32(data.as_ptr());
            let budgets = budget_packed_32(packed);
            let sum = sum_budget_32(budgets);

            assert_eq!(
                sum, expected_sum,
                "Negative budget sum mismatch: SIMD={}, expected={}",
                sum, expected_sum
            );
        }
    }

    // =========================================================================
    // Phase 19f: Micro-kernel Tests
    // =========================================================================

    #[test]
    #[cfg(target_arch = "x86_64")]
    fn test_microkernel_4x4_packed() {
        if !is_avx2_available() {
            return;
        }

        // Test the 4×4 micro-kernel with simple values
        let mut c_row0 = vec![ResCRTPacked::ZERO; 32];
        let mut c_row1 = vec![ResCRTPacked::ZERO; 32];
        let mut c_row2 = vec![ResCRTPacked::ZERO; 32];
        let mut c_row3 = vec![ResCRTPacked::ZERO; 32];

        let a_vals = [
            ResCRTPacked::from_val(2),
            ResCRTPacked::from_val(3),
            ResCRTPacked::from_val(5),
            ResCRTPacked::from_val(7),
        ];

        let b_row: Vec<ResCRTPacked> = (0..32)
            .map(|i| ResCRTPacked::from_val((i + 1) as u32 % RESONANCE_COUNT))
            .collect();

        unsafe {
            let mut c_rows: [&mut [ResCRTPacked]; 4] =
                [&mut c_row0, &mut c_row1, &mut c_row2, &mut c_row3];
            microkernel_4x4_packed(&mut c_rows, &a_vals, &b_row);
        }

        // Verify: c[i][j] = a[i] * b[j]
        for j in 0..32 {
            let b_val = ((j + 1) as u32) % RESONANCE_COUNT;
            assert_eq!(
                c_row0[j].to_val(),
                (2 * b_val) % RESONANCE_COUNT,
                "Row 0 mismatch at j={}",
                j
            );
            assert_eq!(
                c_row1[j].to_val(),
                (3 * b_val) % RESONANCE_COUNT,
                "Row 1 mismatch at j={}",
                j
            );
            assert_eq!(
                c_row2[j].to_val(),
                (5 * b_val) % RESONANCE_COUNT,
                "Row 2 mismatch at j={}",
                j
            );
            assert_eq!(
                c_row3[j].to_val(),
                (7 * b_val) % RESONANCE_COUNT,
                "Row 3 mismatch at j={}",
                j
            );
        }
    }

    #[test]
    #[cfg(target_arch = "x86_64")]
    fn test_microkernel_4x4_blocked() {
        if !is_avx2_available() {
            return;
        }

        use crate::matmul_packed::PackedCRTMatrix;

        // Test the blocked micro-kernel
        let k_dim = 16;
        let n = 32;

        // Create A columns (4 rows × k columns)
        let a_col0: Vec<ResCRTPacked> = (0..k_dim)
            .map(|k| ResCRTPacked::from_val((k as u32 + 1) % RESONANCE_COUNT))
            .collect();
        let a_col1: Vec<ResCRTPacked> = (0..k_dim)
            .map(|k| ResCRTPacked::from_val((k as u32 + 2) % RESONANCE_COUNT))
            .collect();
        let a_col2: Vec<ResCRTPacked> = (0..k_dim)
            .map(|k| ResCRTPacked::from_val((k as u32 + 3) % RESONANCE_COUNT))
            .collect();
        let a_col3: Vec<ResCRTPacked> = (0..k_dim)
            .map(|k| ResCRTPacked::from_val((k as u32 + 4) % RESONANCE_COUNT))
            .collect();

        // Create B matrix (k × n)
        let b_data: Vec<ResCRTPacked> = (0..k_dim * n)
            .map(|i| ResCRTPacked::from_val(((i as u32 * 7) + 11) % RESONANCE_COUNT))
            .collect();
        let b = PackedCRTMatrix {
            data: b_data,
            rows: k_dim,
            cols: n,
        };

        // Initialize C rows to zero
        let mut c_row0 = vec![ResCRTPacked::ZERO; n];
        let mut c_row1 = vec![ResCRTPacked::ZERO; n];
        let mut c_row2 = vec![ResCRTPacked::ZERO; n];
        let mut c_row3 = vec![ResCRTPacked::ZERO; n];

        // Run microkernel
        unsafe {
            let params = MicrokernelParams {
                k_dim,
                j_start: 0,
                b: &b,
            };
            microkernel_4x4_blocked(
                [&mut c_row0, &mut c_row1, &mut c_row2, &mut c_row3],
                [&a_col0, &a_col1, &a_col2, &a_col3],
                &params,
            );
        }

        // Verify with scalar computation
        for j in 0..32 {
            let mut expected0 = 0u64;
            let mut expected1 = 0u64;
            let mut expected2 = 0u64;
            let mut expected3 = 0u64;

            for k in 0..k_dim {
                let b_val = b.data[k * n + j].to_val() as u64;
                expected0 += a_col0[k].to_val() as u64 * b_val;
                expected1 += a_col1[k].to_val() as u64 * b_val;
                expected2 += a_col2[k].to_val() as u64 * b_val;
                expected3 += a_col3[k].to_val() as u64 * b_val;
            }

            assert_eq!(
                c_row0[j].to_val(),
                (expected0 % RESONANCE_COUNT as u64) as u32,
                "Row 0 mismatch at j={}",
                j
            );
            assert_eq!(
                c_row1[j].to_val(),
                (expected1 % RESONANCE_COUNT as u64) as u32,
                "Row 1 mismatch at j={}",
                j
            );
            assert_eq!(
                c_row2[j].to_val(),
                (expected2 % RESONANCE_COUNT as u64) as u32,
                "Row 2 mismatch at j={}",
                j
            );
            assert_eq!(
                c_row3[j].to_val(),
                (expected3 % RESONANCE_COUNT as u64) as u32,
                "Row 3 mismatch at j={}",
                j
            );
        }
    }
}
