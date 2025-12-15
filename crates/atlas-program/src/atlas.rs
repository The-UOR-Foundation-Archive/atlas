//! Atlas Category (Target of the Computation Functor)
//!
//! The Atlas Category has 513 objects (orbits) and morphisms representing
//! transitions between orbits.

/// Atlas object: an equivalence class of boundary states under automorphisms.
///
/// There are exactly 513 orbits, indexed 0..512.
///
/// # Mathematical Background
///
/// The 513 orbits come from:
/// - 513 = 27 × 19
/// - 27 = J₃(𝕆) Jordan algebra dimension = T^T = 3^3
/// - 19 is the largest prime dividing the Monster group order
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default)]
#[repr(transparent)]
pub struct AtlasObj(u32);

impl AtlasObj {
    /// Number of distinct orbits in the Atlas
    pub const ORBIT_COUNT: u32 = 513;

    /// Create a new Atlas object from an orbit index.
    ///
    /// # Panics
    ///
    /// Panics if `orbit >= 513`.
    #[must_use]
    #[inline(always)]
    pub const fn new(orbit: u32) -> Self {
        assert!(orbit < Self::ORBIT_COUNT, "Orbit index out of bounds");
        Self(orbit)
    }

    /// Create a new Atlas object, wrapping if out of bounds.
    #[must_use]
    #[inline(always)]
    pub const fn new_wrapping(orbit: u32) -> Self {
        Self(orbit % Self::ORBIT_COUNT)
    }

    /// Get the orbit index.
    #[must_use]
    #[inline(always)]
    pub const fn index(self) -> u32 {
        self.0
    }

    /// The identity orbit (orbit 0).
    pub const IDENTITY: Self = Self(0);

    /// Check if this is the identity orbit.
    #[must_use]
    #[inline(always)]
    pub const fn is_identity(self) -> bool {
        self.0 == 0
    }

    /// Get the triality sector of this orbit.
    ///
    /// Orbits are partitioned into 3 triality sectors:
    /// - Sector V: orbits 0..171
    /// - Sector S: orbits 171..342
    /// - Sector C: orbits 342..513
    #[must_use]
    #[inline(always)]
    pub const fn triality_sector(self) -> u8 {
        (self.0 / 171) as u8
    }

    /// Get the Jordan component of this orbit.
    ///
    /// Each orbit maps to one of 27 Jordan components.
    #[must_use]
    #[inline(always)]
    pub const fn jordan_component(self) -> u8 {
        (self.0 % 27) as u8
    }
}

impl std::fmt::Display for AtlasObj {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "Orbit({})", self.0)
    }
}

impl From<u32> for AtlasObj {
    fn from(orbit: u32) -> Self {
        Self::new_wrapping(orbit)
    }
}

impl From<AtlasObj> for u32 {
    fn from(obj: AtlasObj) -> Self {
        obj.0
    }
}

/// Atlas morphism: a transition between orbits.
///
/// # Category Structure
///
/// - **Source:** The starting orbit
/// - **Target:** The ending orbit
/// - **Index:** Distinguishes multiple morphisms between the same orbits
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct AtlasMor {
    /// Source orbit
    source: AtlasObj,
    /// Target orbit
    target: AtlasObj,
    /// Morphism index (for multiple morphisms between same orbits)
    idx: usize,
}

impl AtlasMor {
    /// Create a new Atlas morphism.
    #[must_use]
    #[inline(always)]
    pub const fn new(source: AtlasObj, target: AtlasObj, idx: usize) -> Self {
        Self {
            source,
            target,
            idx,
        }
    }

    /// Create an identity morphism on an orbit.
    #[must_use]
    #[inline(always)]
    pub const fn id(obj: AtlasObj) -> Self {
        Self {
            source: obj,
            target: obj,
            idx: 0,
        }
    }

    /// Get the source orbit.
    #[must_use]
    #[inline(always)]
    pub const fn source(&self) -> AtlasObj {
        self.source
    }

    /// Get the target orbit.
    #[must_use]
    #[inline(always)]
    pub const fn target(&self) -> AtlasObj {
        self.target
    }

    /// Get the morphism index.
    #[must_use]
    #[inline(always)]
    pub const fn index(&self) -> usize {
        self.idx
    }

    /// Check if this is an identity morphism.
    #[must_use]
    #[inline(always)]
    pub const fn is_identity(&self) -> bool {
        self.source.0 == self.target.0 && self.idx == 0
    }

    /// Compose two morphisms: self ∘ other (apply other first, then self).
    ///
    /// # Panics
    ///
    /// Panics if `other.target != self.source` (morphisms not composable).
    #[must_use]
    pub fn compose(&self, other: &Self) -> Self {
        assert_eq!(
            other.target, self.source,
            "Morphisms not composable: other.target({}) != self.source({})",
            other.target, self.source
        );

        Self {
            source: other.source,
            target: self.target,
            // Combine indices (mod some reasonable bound)
            idx: (other.idx + self.idx) % 1024,
        }
    }

    /// Try to compose two morphisms, returning None if not composable.
    #[must_use]
    pub fn try_compose(&self, other: &Self) -> Option<Self> {
        if other.target == self.source {
            Some(Self {
                source: other.source,
                target: self.target,
                idx: (other.idx + self.idx) % 1024,
            })
        } else {
            None
        }
    }
}

impl Default for AtlasMor {
    fn default() -> Self {
        Self::id(AtlasObj::IDENTITY)
    }
}

impl std::fmt::Display for AtlasMor {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(
            f,
            "Mor({} → {}, idx={})",
            self.source.0, self.target.0, self.idx
        )
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_atlas_obj_new() {
        let obj = AtlasObj::new(42);
        assert_eq!(obj.index(), 42);
    }

    #[test]
    fn test_atlas_obj_wrapping() {
        let obj = AtlasObj::new_wrapping(600);
        assert_eq!(obj.index(), 600 % 513);
    }

    #[test]
    #[should_panic(expected = "Orbit index out of bounds")]
    #[ignore = "Panic tests cause SIGSEGV with Lean FFI"]
    fn test_atlas_obj_out_of_bounds() {
        let _ = AtlasObj::new(513);
    }

    #[test]
    fn test_atlas_obj_triality_sector() {
        assert_eq!(AtlasObj::new(0).triality_sector(), 0);
        assert_eq!(AtlasObj::new(170).triality_sector(), 0);
        assert_eq!(AtlasObj::new(171).triality_sector(), 1);
        assert_eq!(AtlasObj::new(342).triality_sector(), 2);
        assert_eq!(AtlasObj::new(512).triality_sector(), 2);
    }

    #[test]
    fn test_atlas_obj_jordan_component() {
        assert_eq!(AtlasObj::new(0).jordan_component(), 0);
        assert_eq!(AtlasObj::new(26).jordan_component(), 26);
        assert_eq!(AtlasObj::new(27).jordan_component(), 0);
    }

    #[test]
    fn test_atlas_mor_identity() {
        let obj = AtlasObj::new(42);
        let mor = AtlasMor::id(obj);
        assert!(mor.is_identity());
        assert_eq!(mor.source(), obj);
        assert_eq!(mor.target(), obj);
    }

    #[test]
    fn test_atlas_mor_compose() {
        let a = AtlasObj::new(0);
        let b = AtlasObj::new(1);
        let c = AtlasObj::new(2);

        let f = AtlasMor::new(a, b, 1);
        let g = AtlasMor::new(b, c, 2);

        let gf = g.compose(&f);
        assert_eq!(gf.source(), a);
        assert_eq!(gf.target(), c);
        assert_eq!(gf.index(), 3);
    }

    #[test]
    fn test_atlas_mor_compose_identity_left() {
        let a = AtlasObj::new(0);
        let b = AtlasObj::new(1);
        let f = AtlasMor::new(a, b, 5);
        let id = AtlasMor::id(b);

        let composed = id.compose(&f);
        assert_eq!(composed.source(), a);
        assert_eq!(composed.target(), b);
    }

    #[test]
    fn test_atlas_mor_compose_identity_right() {
        let a = AtlasObj::new(0);
        let b = AtlasObj::new(1);
        let f = AtlasMor::new(a, b, 5);
        let id = AtlasMor::id(a);

        let composed = f.compose(&id);
        assert_eq!(composed.source(), a);
        assert_eq!(composed.target(), b);
    }

    #[test]
    #[should_panic(expected = "Morphisms not composable")]
    #[ignore = "Panic tests cause SIGSEGV with Lean FFI"]
    fn test_atlas_mor_compose_incompatible() {
        let a = AtlasObj::new(0);
        let b = AtlasObj::new(1);
        let c = AtlasObj::new(2);

        let f = AtlasMor::new(a, b, 1);
        let g = AtlasMor::new(a, c, 2); // g.target != f.source

        let _ = f.compose(&g); // Should panic
    }

    #[test]
    fn test_atlas_mor_try_compose() {
        let a = AtlasObj::new(0);
        let b = AtlasObj::new(1);
        let c = AtlasObj::new(2);

        let f = AtlasMor::new(a, b, 1);
        let g = AtlasMor::new(b, c, 2);
        let h = AtlasMor::new(a, c, 3);

        assert!(g.try_compose(&f).is_some());
        assert!(h.try_compose(&g).is_none()); // g.target != h.source
    }
}
