//! Resonance coupling operations for element-wise computations

/// Element-wise resonance coupling operations
///
/// Defines how two resonance values combine in element-wise operations.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ResonanceCoupling {
    /// Element-wise addition: `out[i] = a[i] + b[i] (mod 96)`
    Add,
    /// Element-wise multiplication: `out[i] = a[i] * b[i] (mod 96)`
    Multiply,
    /// Element-wise subtraction: `out[i] = a[i] - b[i] (mod 96)`
    Subtract,
}
