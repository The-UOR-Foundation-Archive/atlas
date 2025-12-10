//! Compatibility shim for atlas_core
//!
//! This module provides backwards compatibility with the old atlas_core structure
//! while delegating to the new atlas_primitives Lean4-backed implementation.

pub mod boundary {
    pub use crate::{CellCoord, ToroidalBoundary};

    /// Cell range in the boundary
    #[derive(Debug, Clone, Copy, PartialEq, Eq)]
    pub struct CellRange {
        pub start: CellCoord,
        pub end: CellCoord,
    }

    impl CellRange {
        pub fn new(start: CellCoord, end: CellCoord) -> Self {
            Self { start, end }
        }

        /// Create a range from a start index and count
        pub fn from_offset_count(start_idx: usize, count: usize) -> Self {
            let start = CellCoord::from_index(start_idx);
            let end = CellCoord::from_index(start_idx + count.saturating_sub(1));
            Self { start, end }
        }

        /// Get the number of cells in this range
        pub fn count(&self) -> usize {
            let start_idx = self.start.index();
            let end_idx = self.end.index();
            if end_idx >= start_idx {
                end_idx - start_idx + 1
            } else {
                0
            }
        }
    }
}

pub mod generated {
    pub use atlas_primitives::{Res96, RESONANCE, BYTES, PAGES};

    /// Resonance count = 96
    pub const RESONANCE_COUNT: u64 = RESONANCE;
    /// Bytes per page = 256
    pub const BYTES_PER_PAGE: u64 = BYTES;
    /// Page count = 48
    pub const PAGE_COUNT: u64 = PAGES;
    /// Cells per sector = 4096
    pub const CELLS_PER_SECTOR: usize = 4096;

    /// Triality indices (Vector, Spinor, Conjugate Spinor)
    #[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
    pub enum TrialityIndex {
        V = 0,
        S = 1,
        C = 2,
    }
}

pub mod crt {
    /// CRT representation: (mod-32, mod-3)
    #[derive(Debug, Clone, Copy, PartialEq, Eq)]
    #[repr(C)]
    pub struct ResCRT {
        pub r32: u8,
        pub r3: u8,
    }

    impl ResCRT {
        pub const fn new(r32: u8, r3: u8) -> Self {
            Self { r32, r3 }
        }

        pub const fn zero() -> Self {
            Self { r32: 0, r3: 0 }
        }

        /// Convert from value using CRT
        pub const fn from_val(v: u32) -> Self {
            Self {
                r32: (v % 32) as u8,
                r3: (v % 3) as u8,
            }
        }

        /// Convert to value using CRT reconstruction
        pub const fn to_val(self) -> u32 {
            // CRT reconstruction: find x such that x ≡ r32 (mod 32) and x ≡ r3 (mod 3)
            let r32 = self.r32 as u32;
            let r3 = self.r3 as u32;
            // k = ((r3 - r32 % 3) * 2) % 3 (since 32^-1 ≡ 2 (mod 3))
            let k = ((r3 + 3 - r32 % 3) * 2) % 3;
            r32 + k * 32
        }

        /// Const zero value for use in array initialization
        pub const ZERO: Self = Self { r32: 0, r3: 0 };

        /// Add two CRT values
        pub const fn add(self, other: Self) -> Self {
            Self {
                r32: ((self.r32 + other.r32) % 32),
                r3: ((self.r3 + other.r3) % 3),
            }
        }

        /// Multiply two CRT values
        pub const fn mul(self, other: Self) -> Self {
            Self {
                r32: ((self.r32 * other.r32) % 32),
                r3: ((self.r3 * other.r3) % 3),
            }
        }
    }

    /// Modulus for CRT power-of-2 component
    pub const CRT_MOD_POWER2: u64 = 32;
    /// Modulus for CRT triality component
    pub const CRT_MOD_TRIALITY: u64 = 3;
    /// Mask for mod-32 component
    pub const MOD32_MASK: u8 = 31;
}

pub mod crt_packed {
    /// Packed CRT representation for SIMD
    #[derive(Debug, Clone, Copy, PartialEq, Eq)]
    #[repr(C, align(2))]
    pub struct ResCRTPacked(pub u16);

    impl ResCRTPacked {
        pub const fn new(r32: u8, r3: u8) -> Self {
            Self((r32 as u16) | ((r3 as u16) << 8))
        }

        pub const fn zero() -> Self {
            Self(0)
        }

        pub const fn r32(self) -> u8 {
            (self.0 & 0xFF) as u8
        }

        pub const fn r3(self) -> u8 {
            ((self.0 >> 8) & 0xFF) as u8
        }
    }
}

pub mod r#virtual {
    /// Virtual address in extended boundary
    #[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
    pub struct VirtualAddress(u64);

    impl VirtualAddress {
        pub const fn new(addr: u64) -> Self {
            Self(addr)
        }

        pub const fn page(self) -> u64 {
            self.0 / 256
        }

        pub const fn offset(self) -> u64 {
            self.0 % 256
        }

        pub const fn as_u64(self) -> u64 {
            self.0
        }

        /// Add an offset to the virtual address
        pub const fn add(self, offset: u64) -> Self {
            Self(self.0 + offset)
        }
    }

    /// Virtual address range
    #[derive(Debug, Clone, Copy, PartialEq, Eq)]
    pub struct VirtualRange {
        pub start: VirtualAddress,
        pub end: VirtualAddress,
        pub count: u64,
    }

    impl VirtualRange {
        pub fn new(start: VirtualAddress, count: u64) -> Self {
            let end = start.add(count.saturating_sub(1));
            Self { start, end, count }
        }

        pub fn from_addresses(start: VirtualAddress, end: VirtualAddress) -> Self {
            let count = if end.as_u64() >= start.as_u64() {
                end.as_u64() - start.as_u64() + 1
            } else {
                0
            };
            Self { start, end, count }
        }

        pub fn pages(self) -> impl Iterator<Item = u64> {
            let start_page = self.start.page();
            let end_page = self.end.page();
            start_page..=end_page
        }
    }
}

pub mod typestate {
    /// Type-state marker for conservation-preserving operations
    pub trait ConservationPreserving {
        /// The boundary type this operation applies to
        type Boundary;

        /// Apply the operation to the boundary
        fn apply(&self, boundary: &mut Self::Boundary);

        /// Check if the operation preserves conservation
        fn is_conserving(&self) -> bool;
    }

    /// Marker type for conservation-preserving operations
    pub struct Conserved;
}
