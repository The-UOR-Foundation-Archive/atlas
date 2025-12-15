//! Atlas Category Operations
//!
//! The Atlas is a category-theoretic model of computation with:
//! - **Objects**: 513 orbits (from Burnside's lemma)
//! - **Morphisms**: Resonance-preserving maps between orbits
//!
//! ## Formal Verification
//!
//! All operations are formally proven in Lean4:
//! - `lean/ComputationalCosmos/Tier2/Morphism.lean`
//!
//! Use `verify::verify_all_constants()` to verify at runtime that Rust and Lean4 agree.

use serde::{Deserialize, Serialize};

/// Atlas object (orbit index 0..512).
///
/// Represents an orbit in the Atlas category. There are exactly 513 orbits
/// (ORBIT_COUNT), derived via Burnside's lemma and formally proven in Lean4.
#[derive(Debug, Copy, Clone, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub struct AtlasObj {
    /// Orbit index
    pub idx: usize,
}

impl AtlasObj {
    /// Create a new Atlas object.
    ///
    /// Returns `None` if idx >= 513.
    #[must_use]
    pub fn new(idx: usize) -> Option<Self> {
        if idx < crate::constants::ORBIT_COUNT {
            Some(AtlasObj { idx })
        } else {
            None
        }
    }

    /// Create unchecked (panics if idx >= 513).
    #[must_use]
    pub fn new_unchecked(idx: usize) -> Self {
        assert!(
            idx < crate::constants::ORBIT_COUNT,
            "Orbit index out of range"
        );
        AtlasObj { idx }
    }

    /// Get orbit index.
    #[must_use]
    pub const fn index(self) -> usize {
        self.idx
    }
}

/// Compute orbit for the default program state.
///
/// The default program state (all zero resonance) maps to orbit 0.
/// This is formally proven in Lean4:
/// - `lean/ComputationalCosmos/Tier2/Morphism.lean:computeOrbit`
///
/// Use `verify::verify_default_orbit()` to verify this at runtime.
#[inline(always)]
#[must_use]
pub const fn compute_orbit() -> AtlasObj {
    AtlasObj { idx: 0 }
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
