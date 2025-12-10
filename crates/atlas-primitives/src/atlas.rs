//! Atlas Category Operations
//!
//! The Atlas is a category-theoretic model of computation with:
//! - **Objects**: 513 orbits (from Burnside's lemma)
//! - **Morphisms**: Resonance-preserving maps between orbits
//!
//! All operations delegate to Lean4 for formal verification.

use serde::{Deserialize, Serialize};
use atlas_lean_ffi::raw;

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
        assert!(idx < crate::constants::ORBIT_COUNT, "Orbit index out of range");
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
#[must_use]
pub fn compute_orbit() -> AtlasObj {
    let idx = unsafe { raw::lean_computeOrbit(std::ptr::null_mut()) };
    AtlasObj::new(idx as usize)
        .expect("Lean4 returned invalid orbit index")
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
        // This delegates to Lean4
        // Default state maps to orbit 0 (proven in Lean4)
        let orbit = compute_orbit();
        assert_eq!(orbit.index(), 0);
    }

    #[test]
    #[should_panic]
    fn test_atlas_obj_panic() {
        AtlasObj::new_unchecked(513);
    }
}
