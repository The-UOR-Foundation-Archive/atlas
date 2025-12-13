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
//!
//! ## Tracing
//!
//! This crate emits structured tracing events when the `tracing` feature is enabled (on by default).
//! To capture tracing output, initialize a subscriber in your application:
//!
//! ```ignore
//! use tracing_subscriber::{fmt, EnvFilter};
//!
//! tracing_subscriber::fmt()
//!     .with_env_filter(EnvFilter::from_default_env())
//!     .init();
//! ```
//!
//! See the [docs/TRACING.md](../../docs/TRACING.md) guide for detailed configuration options.

pub mod coupling;
pub mod tiled;
pub mod types;

// Re-export common types
pub use coupling::ResonanceCoupling;
pub use tiled::{
    BoundaryMutation, CompiledFrame, TileConfig, TiledElementwise, TiledMatmul, VirtualOp,
};
pub use types::{CellRange, Frame, FrameSequence, VirtualAddress, VirtualRange};
