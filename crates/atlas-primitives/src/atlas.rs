//! Atlas Category Operations
//!
//! The Atlas is a category-theoretic model of computation with:
//! - **Objects**: 513 orbits (from Burnside's lemma)
//! - **Morphisms**: Resonance-preserving maps between orbits
//!
//! All operations delegate to Lean4 for formal verification.

#[cfg(feature = "lean-ffi")]
use atlas_lean_ffi::{io, raw};
use serde::{Deserialize, Serialize};

/// Atlas object (orbit index 0..512)
#[derive(Debug, Copy, Clone, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub struct AtlasObj {
    /// Orbit index
    pub idx: usize,
}

impl AtlasObj {
    /// Create a new Atlas object
    ///
    /// Returns `None` if idx >= 513
    #[must_use]
    pub fn new(idx: usize) -> Option<Self> {
        if idx < crate::constants::ORBIT_COUNT {
            Some(AtlasObj { idx })
        } else {
            None
        }
    }

    /// Create unchecked (panics if idx >= 513)
    #[must_use]
    pub fn new_unchecked(idx: usize) -> Self {
        assert!(
            idx < crate::constants::ORBIT_COUNT,
            "Orbit index out of range"
        );
        AtlasObj { idx }
    }

    /// Get orbit index
    #[must_use]
    pub fn index(self) -> usize {
        self.idx
    }
}

/// Compute orbit from program state
///
/// # Source
///
/// `lean/ComputationalCosmos/Tier2/Morphism.lean:computeOrbit`
///
/// Currently computes orbit for the default program state (all zero resonance).
/// Returns orbit 0, as proven in Lean4: default state → orbit 0.
///
/// # Safety
///
/// This function ensures the Lean runtime is initialized before calling into FFI.
#[cfg(feature = "lean-ffi")]
#[must_use]
pub fn compute_orbit() -> AtlasObj {
    ensure_lean_initialized();
    let idx = unsafe { raw::lean_computeOrbit(io::lean_unit()) };
    AtlasObj::new(idx as usize).expect("Lean4 returned invalid orbit index")
}

/// Compute orbit from program state (compile-time constant when lean-ffi is disabled)
///
/// Default program state always returns orbit 0 (as proven in Lean4).
#[cfg(not(feature = "lean-ffi"))]
#[must_use]
pub const fn compute_orbit() -> AtlasObj {
    AtlasObj { idx: 0 }
}

/// Ensure Lean runtime is initialized before calling FFI functions
#[cfg(feature = "lean-ffi")]
fn ensure_lean_initialized() {
    use std::sync::Once;
    static INIT: Once = Once::new();
    INIT.call_once(|| {
        atlas_lean_ffi::init::initialize();
    });
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_atlas_obj_creation() {
        assert!(AtlasObj::new(0).is_some());
        assert!(AtlasObj::new(512).is_some());
        assert!(AtlasObj::new(513).is_none());
    }

    #[test]
    fn test_compute_orbit() {
        // Default state maps to orbit 0 (proven in Lean4)
        let orbit = compute_orbit();
        assert_eq!(orbit.index(), 0);
    }

    #[test]
    #[should_panic]
    #[ignore = "Panic test causes SIGSEGV with Lean FFI"]
    fn test_atlas_obj_panic() {
        let _ = AtlasObj::new_unchecked(513);
    }
}
