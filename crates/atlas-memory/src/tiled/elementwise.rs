//! Tiled element-wise operations

use super::{BoundaryMutation, CompiledFrame, TileConfig, VirtualOp};
use crate::types::CellRange;
use crate::types::VirtualAddress;
use crate::types::{Frame, FrameSequence};
use crate::ResonanceCoupling;
use atlas_primitives::Cell;

/// Tiled element-wise operation
///
/// Performs element-wise operations (add, multiply, subtract) on virtual vectors
/// by decomposing them into tiles that fit in physical memory.
#[derive(Debug, Clone)]
pub struct TiledElementwise {
    /// Number of elements
    size: u64,
    /// Operation to perform
    operation: ResonanceCoupling,
    /// Virtual address of input A
    a_addr: Option<VirtualAddress>,
    /// Virtual address of input B (None for unary operations)
    b_addr: Option<VirtualAddress>,
    /// Virtual address of output
    out_addr: Option<VirtualAddress>,
}

impl TiledElementwise {
    /// Create a binary element-wise operation
    ///
    /// # Arguments
    /// * `size` - Number of elements
    /// * `operation` - Operation to perform (Add, Multiply, Subtract)
    ///
    /// # Example
    /// ```no_run
    /// use atlas_memory::{TiledElementwise, ResonanceCoupling};
    ///
    /// let ew = TiledElementwise::binary(1000, ResonanceCoupling::Add);
    /// ```
    pub fn binary(size: u64, operation: ResonanceCoupling) -> Self {
        Self {
            size,
            operation,
            a_addr: None,
            b_addr: None,
            out_addr: None,
        }
    }

    /// Set virtual memory addresses for inputs and output
    ///
    /// # Arguments
    /// * `a_addr` - Virtual address of input A
    /// * `b_addr` - Virtual address of input B (None for unary operations)
    /// * `out_addr` - Virtual address of output
    pub fn with_addresses(
        mut self,
        a_addr: VirtualAddress,
        b_addr: Option<VirtualAddress>,
        out_addr: VirtualAddress,
    ) -> Self {
        self.a_addr = Some(a_addr);
        self.b_addr = b_addr;
        self.out_addr = Some(out_addr);
        self
    }
}

impl VirtualOp for TiledElementwise {
    fn schedule(&self, config: &TileConfig) -> FrameSequence {
        let mut frames = Vec::new();
        let tile_size = config.tile_size as u64;

        let a_base = self.a_addr.unwrap_or(VirtualAddress::new(0));
        let _b_base = self.b_addr.unwrap_or(VirtualAddress::new(0));
        let out_base = self.out_addr.unwrap_or(VirtualAddress::new(0));

        // Process in chunks of tile_size
        let mut offset = 0u64;
        while offset < self.size {
            let chunk_size = (self.size - offset).min(tile_size);
            let chunk_size_u32 = chunk_size as u32;

            // Create virtual ranges
            let a_vrange = crate::types::VirtualRange::new(a_base.add(offset), chunk_size);
            let out_vrange = crate::types::VirtualRange::new(out_base.add(offset), chunk_size);

            // Allocate physical cells sequentially:
            // A: 0..chunk_size
            // B: chunk_size..2*chunk_size
            // Out: 2*chunk_size..3*chunk_size
            let a_prange = CellRange::from_offset_count(0, chunk_size_u32 as usize);
            let out_prange =
                CellRange::from_offset_count((2 * chunk_size) as usize, chunk_size_u32 as usize);

            let mut inputs = vec![(a_vrange, a_prange)];
            let outputs = vec![(out_vrange, out_prange)];

            // Add B input if present
            if let Some(b_base) = self.b_addr {
                let b_vrange = crate::types::VirtualRange::new(b_base.add(offset), chunk_size);
                let b_prange =
                    CellRange::from_offset_count(chunk_size as usize, chunk_size_u32 as usize);
                inputs.push((b_vrange, b_prange));
            }

            frames.push(Frame { inputs, outputs });
            offset += chunk_size;
        }

        FrameSequence { frames }
    }

    fn compile_frame(&self, frame: &Frame) -> CompiledFrame {
        let mut mutations = Vec::new();

        // Extract physical ranges
        let a_prange = frame.inputs[0].1;
        let b_prange = if frame.inputs.len() > 1 {
            frame.inputs[1].1
        } else {
            a_prange // Fallback (won't be used for binary ops)
        };
        let out_prange = frame.outputs[0].1;

        let chunk_size = a_prange.count;

        // Step 1: Copy A to output
        for i in 0..chunk_size {
            let a_cell = Cell::from_index(a_prange.start + i);
            let out_cell = Cell::from_index(out_prange.start + i);
            mutations.push(BoundaryMutation::Copy {
                from: a_cell,
                to: out_cell,
            });
        }

        // Step 2: Apply operation from B to output
        if self.b_addr.is_some() {
            for i in 0..chunk_size {
                let b_cell = Cell::from_index(b_prange.start + i);
                let out_cell = Cell::from_index(out_prange.start + i);

                let mutation = match self.operation {
                    ResonanceCoupling::Add => BoundaryMutation::AddFrom {
                        source: b_cell,
                        target: out_cell,
                    },
                    ResonanceCoupling::Multiply => BoundaryMutation::MulFrom {
                        source: b_cell,
                        target: out_cell,
                    },
                    ResonanceCoupling::Subtract => BoundaryMutation::SubFrom {
                        source: b_cell,
                        target: out_cell,
                    },
                };

                mutations.push(mutation);
            }
        }

        CompiledFrame { mutations }
    }
}
