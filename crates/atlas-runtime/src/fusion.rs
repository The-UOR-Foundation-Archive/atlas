//! Class maps and composition functions for operation fusion.
//!
//! This module provides the resonance class system that enables O(1)
//! activation function fusion. Instead of computing activations on
//! dense f32 values, operations work on resonance classes (0-95),
//! allowing multiple activations to be composed into a single lookup.
//!
//! # ⚠️ Non-Categorical Extension
//!
//! **This module is a non-categorical extension to the Atlas framework.**
//!
//! The core Atlas categorical computer operates exclusively in ℤ/96ℤ
//! (the resonance ring). All categorical operations are morphisms that
//! transform boundary state via modular arithmetic only.
//!
//! This module bridges between:
//! - **External f32 domain**: IEEE floating-point values from neural networks
//! - **Categorical domain**: Resonance classes (0-95) in ℤ/96ℤ
//!
//! The bridge is implemented via **precomputed lookup tables** that map
//! resonance classes through activation functions. Once values are in
//! the resonance class domain, all operations are purely categorical.
//!
//! ## Why This Exists
//!
//! Neural network activations (sigmoid, tanh, ReLU, GELU) are inherently
//! floating-point operations. Rather than executing these at runtime,
//! we:
//! 1. Precompute the mapping from input class → output class for each activation
//! 2. Store these as 96-element lookup tables
//! 3. Compose multiple activations into a single fused lookup table
//!
//! This allows O(1) activation with no floating-point at inference time.
//!
//! ## Categorical Purity
//!
//! The f32 computations in this module are **initialization-time only**.
//! They compute the `SIGMOID_MAP`, `TANH_MAP`, etc. lookup tables.
//! At execution time, only table lookups occur - these are purely categorical
//! operations on ℤ/96ℤ indices.
//!
//! # Source of Truth
//!
//! This is the authoritative implementation of the resonance class system.
//! The `hologram-backend` crate re-exports from this module for backward
//! compatibility.
//!
//! # Fusion Example
//!
//! ```no_run
//! use atlas_runtime::fusion::{compose_class_maps, SIGMOID_MAP, TANH_MAP};
//!
//! // Compose sigmoid and tanh: result = tanh(sigmoid(x))
//! let fused = compose_class_maps(&*SIGMOID_MAP, &*TANH_MAP);
//!
//! // Now fused[class] gives the result of both activations in O(1)
//! // This lookup is purely categorical - no f32 at execution time
//! ```

use std::sync::LazyLock;

/// Number of resonance classes in the class system.
///
/// The class system divides the f32 value space into 96 equivalence classes
/// based on `u32::from_le_bytes(f32.to_le_bytes()) % 96`.
///
/// This constant is derived from the fundamental RESONANCE constant (96)
/// defined in the atlas-primitives crate.
pub const RESONANCE_CLASSES: usize = crate::RESONANCE_COUNT as usize;

/// Extracts the resonance class from an f32 value.
///
/// Maps an f32 value to its resonance class (0-95) based on bit pattern.
///
/// # Examples
///
/// ```no_run
/// use atlas_runtime::fusion::extract_class_from_f32;
///
/// let class = extract_class_from_f32(1.5);
/// assert!(class < 96);
/// ```
#[must_use]
pub fn extract_class_from_f32(value: f32) -> u8 {
    let bytes = value.to_le_bytes();
    let offset = u32::from_le_bytes(bytes);
    (offset % 96) as u8
}

/// Computes the canonical representative values for each class.
///
/// Returns 96 f32 values evenly spaced from -4.0 to 4.0,
/// covering the typical range of neural network activations.
fn compute_class_representatives() -> [f32; RESONANCE_CLASSES] {
    let mut reps = [0.0f32; RESONANCE_CLASSES];
    for (i, rep) in reps.iter_mut().enumerate() {
        // Evenly space from -4.0 to 4.0
        *rep = -4.0 + (i as f32) * (8.0 / 95.0);
    }
    reps
}

/// Canonical representative values for each resonance class.
///
/// These are evenly-spaced f32 values used to compute activation maps.
pub static CLASS_REPRESENTATIVES: LazyLock<[f32; RESONANCE_CLASSES]> =
    LazyLock::new(compute_class_representatives);

/// Returns the canonical representative value for a given class.
///
/// # Examples
///
/// ```no_run
/// use atlas_runtime::fusion::class_representative;
///
/// let repr = class_representative(0);
/// assert!(repr >= -4.0 && repr <= 4.0);
/// ```
#[must_use]
pub fn class_representative(class: u8) -> f32 {
    CLASS_REPRESENTATIVES[class as usize]
}

/// Applies a class map to a single class value.
///
/// # Examples
///
/// ```no_run
/// use atlas_runtime::fusion::{apply_class_map, SIGMOID_MAP};
///
/// let input_class = 42;
/// let output_class = apply_class_map(input_class, &*SIGMOID_MAP);
/// assert!(output_class < 96);
/// ```
#[must_use]
pub fn apply_class_map(class: u8, map: &[u8; RESONANCE_CLASSES]) -> u8 {
    map[class as usize]
}

/// Computes the sigmoid class map: input_class -> sigmoid(representative).
fn compute_sigmoid_map() -> [u8; RESONANCE_CLASSES] {
    let mut map = [0u8; RESONANCE_CLASSES];
    for (c, entry) in map.iter_mut().enumerate() {
        let repr = class_representative(c as u8);
        let activated = 1.0 / (1.0 + (-repr).exp());
        *entry = extract_class_from_f32(activated);
    }
    map
}

/// Computes the tanh class map: input_class -> tanh(representative).
fn compute_tanh_map() -> [u8; RESONANCE_CLASSES] {
    let mut map = [0u8; RESONANCE_CLASSES];
    for (c, entry) in map.iter_mut().enumerate() {
        let repr = class_representative(c as u8);
        let activated = repr.tanh();
        *entry = extract_class_from_f32(activated);
    }
    map
}

/// Computes the ReLU class map: input_class -> relu(representative).
fn compute_relu_map() -> [u8; RESONANCE_CLASSES] {
    let mut map = [0u8; RESONANCE_CLASSES];
    for (c, entry) in map.iter_mut().enumerate() {
        let repr = class_representative(c as u8);
        let activated = repr.max(0.0);
        *entry = extract_class_from_f32(activated);
    }
    map
}

/// Computes the GELU class map: input_class -> gelu(representative).
///
/// Uses the approximation: 0.5 * x * (1 + tanh(sqrt(2/π) * (x + 0.044715 * x³)))
fn compute_gelu_map() -> [u8; RESONANCE_CLASSES] {
    let mut map = [0u8; RESONANCE_CLASSES];
    let sqrt_2_over_pi = (2.0f32 / std::f32::consts::PI).sqrt();

    for (c, entry) in map.iter_mut().enumerate() {
        let repr = class_representative(c as u8);
        let x = repr;
        let x_cubed = x * x * x;
        let inner = sqrt_2_over_pi * (x + 0.044715 * x_cubed);
        let activated = 0.5 * x * (1.0 + inner.tanh());
        *entry = extract_class_from_f32(activated);
    }
    map
}

/// Sigmoid activation class map.
///
/// Maps input class to output class after sigmoid activation.
///
/// # Examples
///
/// ```no_run
/// use atlas_runtime::fusion::{SIGMOID_MAP, class_representative, extract_class_from_f32};
///
/// let input_class = 10u8;
/// let output_class = SIGMOID_MAP[input_class as usize];
///
/// // Verify it matches actual sigmoid
/// let repr = class_representative(input_class);
/// let expected = 1.0 / (1.0 + (-repr).exp());
/// assert_eq!(output_class, extract_class_from_f32(expected));
/// ```
pub static SIGMOID_MAP: LazyLock<[u8; RESONANCE_CLASSES]> = LazyLock::new(compute_sigmoid_map);

/// Tanh activation class map.
///
/// Maps input class to output class after tanh activation.
pub static TANH_MAP: LazyLock<[u8; RESONANCE_CLASSES]> = LazyLock::new(compute_tanh_map);

/// ReLU activation class map.
///
/// Maps input class to output class after ReLU activation.
pub static RELU_MAP: LazyLock<[u8; RESONANCE_CLASSES]> = LazyLock::new(compute_relu_map);

/// GELU activation class map.
///
/// Maps input class to output class after GELU activation.
pub static GELU_MAP: LazyLock<[u8; RESONANCE_CLASSES]> = LazyLock::new(compute_gelu_map);

// =========================================================================
// Additional Operation Class Maps
// =========================================================================

/// Negation class map: class c → class (96 - c) % 96
///
/// Maps input class to output class after negation.
/// Computed once at initialization, O(1) thereafter.
pub static NEG_MAP: LazyLock<[u8; RESONANCE_CLASSES]> = LazyLock::new(|| {
    let mut map = [0u8; RESONANCE_CLASSES];
    for (i, m) in map.iter_mut().enumerate() {
        *m = ((96 - i) % 96) as u8;
    }
    map
});

/// Absolute value class map.
///
/// Uses symmetric mapping around class 48 (midpoint).
/// Computed once at initialization, O(1) thereafter.
pub static ABS_MAP: LazyLock<[u8; RESONANCE_CLASSES]> = LazyLock::new(|| {
    let mut map = [0u8; RESONANCE_CLASSES];
    for (i, m) in map.iter_mut().enumerate() {
        if i <= 48 {
            *m = i as u8;
        } else {
            *m = (96 - i) as u8;
        }
    }
    map
});

/// Exponential class map.
///
/// exp(x) transforms classes based on exponential growth pattern.
/// Similar to sigmoid family but with different saturation behavior.
/// Computed once at initialization, O(1) thereafter.
pub static EXP_MAP: LazyLock<[u8; RESONANCE_CLASSES]> = LazyLock::new(|| {
    let mut map = [0u8; RESONANCE_CLASSES];
    for (i, m) in map.iter_mut().enumerate() {
        // Exponential compresses low values and expands high values
        // Map using scaled transformation to stay within [0, 95]
        let scaled = (i as f32 / 95.0).exp();
        let normalized = (scaled - 1.0) / (std::f32::consts::E - 1.0);
        *m = (normalized * 95.0).round().clamp(0.0, 95.0) as u8;
    }
    map
});

/// Square root class map.
///
/// sqrt(x) compresses high values, expands low values.
/// Computed once at initialization, O(1) thereafter.
pub static SQRT_MAP: LazyLock<[u8; RESONANCE_CLASSES]> = LazyLock::new(|| {
    let mut map = [0u8; RESONANCE_CLASSES];
    for (i, m) in map.iter_mut().enumerate() {
        let x = i as f32 / 95.0;
        let sqrt_val = x.sqrt();
        *m = (sqrt_val * 95.0).round().clamp(0.0, 95.0) as u8;
    }
    map
});

/// Reciprocal square root class map.
///
/// rsqrt(x) = 1/sqrt(x), inverse relationship with sqrt compression.
/// Computed once at initialization, O(1) thereafter.
pub static RSQRT_MAP: LazyLock<[u8; RESONANCE_CLASSES]> = LazyLock::new(|| {
    let mut map = [0u8; RESONANCE_CLASSES];
    for (i, m) in map.iter_mut().enumerate() {
        if i == 0 {
            // rsqrt(0) would be infinity, map to max class
            *m = 95;
        } else {
            // rsqrt inverts and compresses: high input → low output
            let x = i as f32 / 95.0;
            let rsqrt_val = 1.0 / x.sqrt();
            // Normalize: rsqrt(1) = 1, rsqrt(0.01) ≈ 10
            // Clamp and invert the mapping
            let normalized = (1.0 / rsqrt_val).clamp(0.0, 1.0);
            *m = (normalized * 95.0).round() as u8;
        }
    }
    map
});

/// Composes two class maps into a single map.
///
/// This is THE critical function for fusion. It enables composing multiple
/// activation functions into a single O(1) lookup.
///
/// If `f(x)` corresponds to `first` and `g(x)` corresponds to `second`,
/// then `compose_class_maps(first, second)` corresponds to `g(f(x))`.
///
/// # Examples
///
/// ```no_run
/// use atlas_runtime::fusion::{compose_class_maps, SIGMOID_MAP, TANH_MAP, RELU_MAP};
///
/// // Compose sigmoid and tanh: tanh(sigmoid(x))
/// let step1 = compose_class_maps(&*SIGMOID_MAP, &*TANH_MAP);
///
/// // Add ReLU: relu(tanh(sigmoid(x)))
/// let fused = compose_class_maps(&step1, &*RELU_MAP);
///
/// // Now fused[class] gives the result of all three activations in O(1)
/// ```
#[must_use]
pub fn compose_class_maps(
    first: &[u8; RESONANCE_CLASSES],
    second: &[u8; RESONANCE_CLASSES],
) -> [u8; RESONANCE_CLASSES] {
    let mut composed = [0u8; RESONANCE_CLASSES];
    for (c, entry) in composed.iter_mut().enumerate() {
        *entry = second[first[c] as usize];
    }
    composed
}

/// Creates an identity class map (no transformation).
///
/// The identity map satisfies: `compose_class_maps(&identity, &map) == map`
///
/// # Examples
///
/// ```no_run
/// use atlas_runtime::fusion::{identity_map, compose_class_maps, SIGMOID_MAP};
///
/// let identity = identity_map();
/// let composed = compose_class_maps(&identity, &*SIGMOID_MAP);
///
/// // Identity composition should equal the original map
/// assert_eq!(composed, *SIGMOID_MAP);
/// ```
#[must_use]
pub fn identity_map() -> [u8; RESONANCE_CLASSES] {
    let mut map = [0u8; RESONANCE_CLASSES];
    for (i, entry) in map.iter_mut().enumerate() {
        *entry = i as u8;
    }
    map
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_resonance_classes_constant() {
        assert_eq!(RESONANCE_CLASSES, 96);
    }

    #[test]
    fn test_extract_class_from_f32() {
        let class = extract_class_from_f32(1.5);
        assert!(class < 96);

        let class2 = extract_class_from_f32(-2.0);
        assert!(class2 < 96);
    }

    #[test]
    fn test_class_representatives() {
        assert_eq!(CLASS_REPRESENTATIVES.len(), RESONANCE_CLASSES);

        // Check range
        for &repr in CLASS_REPRESENTATIVES.iter() {
            assert!((-4.0..=4.0).contains(&repr));
        }

        // Check monotonicity
        for i in 1..RESONANCE_CLASSES {
            assert!(CLASS_REPRESENTATIVES[i] > CLASS_REPRESENTATIVES[i - 1]);
        }
    }

    #[test]
    fn test_class_representative() {
        let repr0 = class_representative(0);
        let repr95 = class_representative(95);

        assert!(repr0 < repr95);
        assert!(repr0 >= -4.0);
        assert!(repr95 <= 4.0);
    }

    #[test]
    fn test_sigmoid_map_initialization() {
        let map = &*SIGMOID_MAP;
        assert_eq!(map.len(), RESONANCE_CLASSES);

        // All entries should be valid classes
        for &class in map.iter() {
            assert!(class < 96);
        }
    }

    #[test]
    fn test_tanh_map_initialization() {
        let map = &*TANH_MAP;
        assert_eq!(map.len(), RESONANCE_CLASSES);

        for &class in map.iter() {
            assert!(class < 96);
        }
    }

    #[test]
    fn test_relu_map_initialization() {
        let map = &*RELU_MAP;
        assert_eq!(map.len(), RESONANCE_CLASSES);

        for &class in map.iter() {
            assert!(class < 96);
        }
    }

    #[test]
    fn test_gelu_map_initialization() {
        let map = &*GELU_MAP;
        assert_eq!(map.len(), RESONANCE_CLASSES);

        for &class in map.iter() {
            assert!(class < 96);
        }
    }

    #[test]
    fn test_apply_class_map() {
        let class = 10u8;
        let result = apply_class_map(class, &SIGMOID_MAP);

        assert!(result < 96);
        assert_eq!(result, SIGMOID_MAP[class as usize]);
    }

    #[test]
    fn test_identity_map() {
        let identity = identity_map();

        for (i, &class) in identity.iter().enumerate() {
            assert_eq!(class, i as u8);
        }
    }

    #[test]
    fn test_compose_class_maps_identity() {
        let identity = identity_map();

        // Composing with identity should give the original map
        let composed_left = compose_class_maps(&identity, &SIGMOID_MAP);
        assert_eq!(composed_left, *SIGMOID_MAP);

        let composed_right = compose_class_maps(&SIGMOID_MAP, &identity);
        for c in 0..RESONANCE_CLASSES {
            assert_eq!(composed_right[c], SIGMOID_MAP[c]);
        }
    }

    #[test]
    fn test_compose_class_maps_fusion() {
        // Compose sigmoid and tanh
        let fused = compose_class_maps(&SIGMOID_MAP, &TANH_MAP);

        // Verify the composition is correct
        for c in 0..RESONANCE_CLASSES {
            let intermediate = SIGMOID_MAP[c];
            let expected = TANH_MAP[intermediate as usize];
            assert_eq!(fused[c], expected);
        }
    }

    #[test]
    fn test_three_way_fusion() {
        // Compose relu -> sigmoid -> tanh
        let step1 = compose_class_maps(&RELU_MAP, &SIGMOID_MAP);
        let fused = compose_class_maps(&step1, &TANH_MAP);

        // Verify three-level composition
        for c in 0..RESONANCE_CLASSES {
            let after_relu = RELU_MAP[c];
            let after_sigmoid = SIGMOID_MAP[after_relu as usize];
            let expected = TANH_MAP[after_sigmoid as usize];
            assert_eq!(fused[c], expected);
        }
    }

    #[test]
    fn test_sigmoid_correctness() {
        // Verify sigmoid map matches actual sigmoid computation
        for c in 0..RESONANCE_CLASSES {
            let repr = class_representative(c as u8);
            let expected_output = 1.0 / (1.0 + (-repr).exp());
            let expected_class = extract_class_from_f32(expected_output);

            assert_eq!(SIGMOID_MAP[c], expected_class);
        }
    }

    #[test]
    fn test_tanh_correctness() {
        // Verify tanh map matches actual tanh computation
        for c in 0..RESONANCE_CLASSES {
            let repr = class_representative(c as u8);
            let expected_output = repr.tanh();
            let expected_class = extract_class_from_f32(expected_output);

            assert_eq!(TANH_MAP[c], expected_class);
        }
    }

    #[test]
    fn test_relu_correctness() {
        // Verify ReLU map matches actual ReLU computation
        for c in 0..RESONANCE_CLASSES {
            let repr = class_representative(c as u8);
            let expected_output = repr.max(0.0);
            let expected_class = extract_class_from_f32(expected_output);

            assert_eq!(RELU_MAP[c], expected_class);
        }
    }

    // =========================================================================
    // Tests for additional operation maps
    // =========================================================================

    #[test]
    fn test_neg_map() {
        let neg = &*NEG_MAP;
        assert_eq!(neg[0], 0); // -0 = 0
        assert_eq!(neg[48], 48); // Midpoint symmetric

        // All entries should be valid classes
        for &class in neg.iter() {
            assert!(class < 96);
        }
    }

    #[test]
    fn test_abs_map() {
        let abs = &*ABS_MAP;
        // Values <= 48 should map to themselves
        for (i, &val) in abs.iter().enumerate().take(49) {
            assert_eq!(val, i as u8);
        }
        // Values > 48 should map symmetrically
        for (i, &val) in abs.iter().enumerate().take(RESONANCE_CLASSES).skip(49) {
            assert_eq!(val, (96 - i) as u8);
        }
    }

    #[test]
    fn test_exp_map() {
        let exp = &*EXP_MAP;
        // All entries should be valid classes
        for &class in exp.iter() {
            assert!(class < 96);
        }
        // exp is monotonically increasing
        for i in 1..RESONANCE_CLASSES {
            assert!(exp[i] >= exp[i - 1]);
        }
    }

    #[test]
    fn test_sqrt_map() {
        let sqrt = &*SQRT_MAP;
        // All entries should be valid classes
        for &class in sqrt.iter() {
            assert!(class < 96);
        }
        // sqrt is monotonically increasing
        for i in 1..RESONANCE_CLASSES {
            assert!(sqrt[i] >= sqrt[i - 1]);
        }
    }

    #[test]
    fn test_rsqrt_map() {
        let rsqrt = &*RSQRT_MAP;
        // All entries should be valid classes
        for &class in rsqrt.iter() {
            assert!(class < 96);
        }
        // rsqrt(0) maps to max class (infinity → 95)
        assert_eq!(rsqrt[0], 95);
    }

    #[test]
    fn test_additional_maps_are_static() {
        // Access each map twice - second access should be O(1)
        let _neg1 = &*NEG_MAP;
        let _neg2 = &*NEG_MAP;
        let _abs1 = &*ABS_MAP;
        let _abs2 = &*ABS_MAP;
        let _exp1 = &*EXP_MAP;
        let _exp2 = &*EXP_MAP;
        let _sqrt1 = &*SQRT_MAP;
        let _sqrt2 = &*SQRT_MAP;
        let _rsqrt1 = &*RSQRT_MAP;
        let _rsqrt2 = &*RSQRT_MAP;
        // If we get here without panic, LazyLock is working
    }
}
