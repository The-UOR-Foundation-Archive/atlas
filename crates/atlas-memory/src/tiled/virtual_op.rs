//! Virtual operation trait for tiled execution

use super::{BoundaryMutation, TileConfig};
use crate::types::{Frame, FrameSequence};

/// Result of compiling a frame into boundary mutations
#[derive(Debug, Clone)]
pub struct CompiledFrame {
    /// Boundary mutations to execute for this frame
    pub mutations: Vec<BoundaryMutation>,
}

/// Trait for operations that can be tiled and executed via virtual memory paging
///
/// Types implementing this trait can decompose themselves into frames that fit
/// within the physical boundary, and compile each frame into boundary mutations.
pub trait VirtualOp {
    /// Decompose the operation into frames that fit in physical memory
    ///
    /// Given a tile configuration, this method schedules the operation by:
    /// 1. Dividing the virtual address space into tiles
    /// 2. Creating frames that load/store tiles from virtual to physical memory
    /// 3. Ensuring each frame respects memory constraints
    ///
    /// # Arguments
    /// * `config` - Tiling configuration (tile size, memory limits)
    ///
    /// # Returns
    /// A sequence of frames describing all load/compute/store operations
    fn schedule(&self, config: &TileConfig) -> FrameSequence;

    /// Compile a specific frame into boundary mutations
    ///
    /// Given a frame from the schedule, this method generates the actual
    /// boundary mutations that perform the computation for this frame.
    ///
    /// # Arguments
    /// * `frame` - The frame to compile (with input/output mappings)
    ///
    /// # Returns
    /// Compiled mutations ready for execution on the boundary
    fn compile_frame(&self, frame: &Frame) -> CompiledFrame;
}
