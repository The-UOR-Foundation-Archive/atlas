//! Types - Cosmos-derived type definitions
//!
//! GENERATED FROM: Tier1/Primitives.lean, Foundation/Triality.lean
//! DO NOT EDIT - Regenerate with `cosmos-codegen`
//!
//! All types are derived from Computational Cosmos primitives.

use super::constants::*;
use crate::zmod::ZMod;

/// Source: Foundation/Triality.lean:21
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
#[repr(u8)]
pub enum TrialityIndex {
    V = 0,
    S = 1,
    C = 2,
}

impl TrialityIndex {
    /// All variants in order
    pub const ALL: [Self; 3] = [Self::V, Self::S, Self::C];

    /// Cyclic rotation: V → S → C → V
    #[inline]
    pub const fn cycle(self) -> Self {
        match self {
            Self::V => Self::S,
            Self::S => Self::C,
            Self::C => Self::V,
        }
    }

    /// Swap: S ↔ C, fix V
    #[inline]
    pub const fn swap(self) -> Self {
        match self {
            Self::V => Self::V,
            Self::S => Self::C,
            Self::C => Self::S,
        }
    }

    /// Sector offset in boundary (4096 cells per sector)
    #[inline]
    pub const fn sector_offset(self) -> u32 {
        (self as u32) * 4096
    }
}

/// Source: Tier1/Resonance.lean:49
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
#[repr(u8)]
pub enum ResonanceClass {
    Positive = 0,
    Negative = 1,
    FixedZero = 2,
    Fixed48 = 3,
}

/// Source: Tier1/Primitives.lean:1
pub type Page = ZMod<PAGE_COUNT>;

/// Source: Tier1/Primitives.lean:1
pub type Byte = ZMod<BYTES_PER_PAGE>;

/// Source: Tier1/Primitives.lean:1
pub type Res96 = ZMod<RESONANCE_COUNT>;

/// Atlas object: one of 513 orbits
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct AtlasObj {
    idx: u16,
}

impl AtlasObj {
    /// Create a new AtlasObj (panics if idx >= 513)
    #[inline]
    pub const fn new(idx: u16) -> Self {
        assert!(idx < ORBIT_COUNT as u16);
        Self { idx }
    }

    /// Get the index
    #[inline]
    pub const fn index(self) -> u16 {
        self.idx
    }
}
