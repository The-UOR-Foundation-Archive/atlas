//! CRT Decomposition for ZMod<96> Arithmetic
//!
//! The Chinese Remainder Theorem gives us:
//!
//! ```text
//! ZMod<96> ≅ ZMod<32> × ZMod<3>
//! ```
//!
//! This isomorphism enables parallelism:
//! - Mod-32 operations are pure bitwise (AND mask)
//! - Mod-3 operations use tiny tables (3×3 = 9 entries)
//! - Both can execute independently
//!
//! # Module Structure
//!
//! - `mod32`: Bitwise operations mod 32
//! - `mod3`: Small table operations mod 3
//! - `reconstruct`: CRT reconstruction to mod 96
//!
//! # Performance
//!
//! CRT multiplication is slightly more expensive than direct modulo
//! for scalar code, but enables better SIMD parallelism because:
//! 1. Mod-32 is a single AND instruction
//! 2. Mod-3 can be computed via magic division
//! 3. Reconstruction uses shifts and adds only

pub mod mod3;
pub mod mod32;
pub mod mod96;
pub mod reconstruct;

// Re-export commonly used functions
pub use mod3::{mod3_arith, mod3_table, mul_mod3, mul_mod3_full};
pub use mod32::{add_mod32, mod32, mul_mod32};
pub use mod96::{div96, divmod96, extract_digit96_fast, mod96};
pub use reconstruct::{mult_via_crt, reconstruct};

#[cfg(target_arch = "x86_64")]
pub mod avx2 {
    //! AVX2 SIMD implementations of CRT operations

    pub use super::mod3::avx2::{mod3_8, mod3_small_8, mul_mod3_8};
    pub use super::mod32::avx2::{add_mod32_8, mul_mod32_8, project_mod32_8};
    pub use super::reconstruct::avx2::{mult_crt_8, reconstruct_8};
}
