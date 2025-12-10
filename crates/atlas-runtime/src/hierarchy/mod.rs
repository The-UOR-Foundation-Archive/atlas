//! Cosmos Hierarchy: First-Principles Architecture
//!
//! The Computational Cosmos is built from two axioms through mathematical derivation.
//! This module defines the hierarchy of concepts, each level building on the previous.
//!
//! # Hierarchy Levels
//!
//! ```text
//! Level 0: AXIOMS
//! ├── TRIALITY = 3
//! └── OCTONION_DIM = 8
//!
//! Level 1: DERIVED CONSTANTS
//! ├── CENTRAL_CHARGE = 24
//! ├── RESONANCE_COUNT = 96
//! ├── PAGE_COUNT = 48
//! ├── CELLS_PER_PAGE = 256
//! └── BOUNDARY_SIZE = 12,288
//!
//! Level 2: ALGEBRAIC STRUCTURE
//! ├── CRT: ZMod<96> ≅ ZMod<32> × ZMod<3>
//! ├── Mirror involution: a ↦ 96-a
//! └── Multiplication tables
//!
//! Level 3: SPATIAL STRUCTURE
//! ├── Triality sectors: V, S, C
//! ├── Toroidal topology
//! └── Compensator region
//! ```
//!
//! # Usage
//!
//! Import constants and types from the appropriate level:
//!
//! ```no_run
//! use atlas_runtime::hierarchy::{
//!     level0_axioms::{TRIALITY, OCTONION_DIM},
//!     level1_constants::RESONANCE_COUNT,
//!     level2_algebra::{mult_crt, mirror},
//!     level3_spatial::{Sector, CellAddr},
//! };
//! ```

pub mod level0_axioms;
pub mod level1_constants;
pub mod level2_algebra;
pub mod level3_spatial;

// Re-export commonly used items at hierarchy level
pub use level0_axioms::{OCTONION_DIM, TRIALITY};
pub use level1_constants::{
    BOUNDARY_SIZE, CELLS_PER_PAGE, CELLS_PER_SECTOR, CENTRAL_CHARGE, PAGES_PER_SECTOR, PAGE_COUNT,
    RESONANCE_COUNT,
};
pub use level2_algebra::{
    crt_reconstruct, mirror, mod3, mod32, mult_crt, CRT_COEFF_32_INV_MOD_3, CRT_FACTOR_ODD,
    CRT_FACTOR_POWER2, MIRROR_POINT, MOD32_MASK, MOD3_TABLE, MULT3_TABLE,
};
pub use level3_spatial::{
    CellAddr, PageAddr, Sector, COMPENSATOR_END, COMPENSATOR_SIZE, COMPENSATOR_START,
};
