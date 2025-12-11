//! Tiled operation scheduling and compilation

mod config;
mod mutations;
mod virtual_op;

pub mod elementwise;
pub mod matmul;

pub use config::TileConfig;
pub use mutations::BoundaryMutation;
pub use virtual_op::{CompiledFrame, VirtualOp};

// Re-export implementations
pub use elementwise::TiledElementwise;
pub use matmul::TiledMatmul;
