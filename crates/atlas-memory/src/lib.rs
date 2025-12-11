//! Virtual memory tiling and scheduling for Atlas runtime
//!
//! This crate provides tiling and scheduling functionality for large virtual operations
//! that exceed the physical boundary's 12,288-cell capacity. It enables:
//!
//! - **Matrix multiplication** via tiled decomposition
//! - **Element-wise operations** via chunked processing
//! - **Custom operations** via the `VirtualOp` trait
//!
//! # Architecture
//!
//! Operations are decomposed into **frames** that fit in physical memory:
//! 1. **Scheduling**: Break virtual operation into tiles (via `VirtualOp::schedule`)
//! 2. **Compilation**: Generate boundary mutations for each frame (via `VirtualOp::compile_frame`)
//! 3. **Execution**: Apply mutations to physical boundary (handled by `PagingExecutor`)
//!
//! # Example
//!
//! ```no_run
//! use atlas_memory::tiled::{TiledMatmul, TileConfig, VirtualOp};
//! use atlas_memory::VirtualAddress;
//!
//! // Create 100×100 matrix multiplication
//! let mm = TiledMatmul::new(100, 100, 100)
//!     .with_addresses(
//!         VirtualAddress::new(0),      // Matrix A
//!         VirtualAddress::new(10000),  // Matrix B
//!         VirtualAddress::new(20000),  // Matrix C (output)
//!     );
//!
//! // Schedule with default tile configuration
//! let config = TileConfig::default();
//! let sequence = mm.schedule(&config);
//! ```

pub mod coupling;
pub mod tiled;
pub mod types;

// Re-export common types
pub use coupling::ResonanceCoupling;
pub use tiled::{
    BoundaryMutation, CompiledFrame, TileConfig, TiledElementwise, TiledMatmul, VirtualOp,
};
pub use types::{CellRange, Frame, FrameSequence, VirtualAddress, VirtualRange};
