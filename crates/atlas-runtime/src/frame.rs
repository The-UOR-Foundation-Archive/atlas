//! Frame Scheduling for Virtual Operations
//!
//! A Frame represents a unit of work that can be executed on the physical
//! boundary. Large virtual operations are decomposed into sequences of frames
//! that fit within the physical boundary's capacity.

use crate::atlas_core::boundary::CellRange;
use crate::atlas_core::generated::BYTES_PER_PAGE;
use crate::atlas_core::r#virtual::VirtualRange;

/// A mapping from virtual range to physical cell range
#[derive(Clone, Debug)]
pub struct PageMapping {
    /// Virtual page number
    pub virtual_page: u64,
    /// Physical cell range in the boundary
    pub physical_range: CellRange,
}

/// A single frame of work
#[derive(Clone, Debug)]
pub struct Frame {
    /// Frame sequence number
    pub sequence: u32,
    /// Pages to load for this frame
    pub load_pages: Vec<PageMapping>,
    /// Input virtual ranges mapped to physical cells
    pub inputs: Vec<(VirtualRange, CellRange)>,
    /// Output virtual ranges mapped to physical cells
    pub outputs: Vec<(VirtualRange, CellRange)>,
}

impl Frame {
    /// Create a new frame
    pub fn new(sequence: u32) -> Self {
        Self {
            sequence,
            load_pages: Vec::new(),
            inputs: Vec::new(),
            outputs: Vec::new(),
        }
    }

    /// Add a page to load
    pub fn add_page(&mut self, virtual_page: u64, physical_start: u32) {
        self.load_pages.push(PageMapping {
            virtual_page,
            physical_range: CellRange::from_offset_count(
                physical_start as usize,
                BYTES_PER_PAGE as usize,
            ),
        });
    }

    /// Add an input mapping
    pub fn add_input(&mut self, virtual_range: VirtualRange, physical_range: CellRange) {
        self.inputs.push((virtual_range, physical_range));
    }

    /// Add an output mapping
    pub fn add_output(&mut self, virtual_range: VirtualRange, physical_range: CellRange) {
        self.outputs.push((virtual_range, physical_range));
    }

    /// Total pages in this frame
    pub fn page_count(&self) -> usize {
        self.load_pages.len()
    }
}

/// A sequence of frames to execute
#[derive(Clone, Debug)]
pub struct FrameSequence {
    /// Name of the operation
    pub name: String,
    /// Frames to execute in order
    pub frames: Vec<Frame>,
}

impl FrameSequence {
    /// Create a new frame sequence
    pub fn new(name: impl Into<String>) -> Self {
        Self {
            name: name.into(),
            frames: Vec::new(),
        }
    }

    /// Add a frame to the sequence
    pub fn push(&mut self, frame: Frame) {
        self.frames.push(frame);
    }

    /// Total number of frames
    pub fn len(&self) -> usize {
        self.frames.len()
    }

    /// Check if empty
    pub fn is_empty(&self) -> bool {
        self.frames.is_empty()
    }
}

/// Tile configuration for decomposing large operations
#[derive(Clone, Copy, Debug)]
pub struct TileConfig {
    /// Size of each tile (in cells)
    pub tile_size: u32,
    /// Maximum pages per frame
    pub max_pages_per_frame: u32,
}

impl Default for TileConfig {
    fn default() -> Self {
        Self {
            tile_size: 256,          // One page
            max_pages_per_frame: 32, // Keep some pages free for intermediate results
        }
    }
}

impl TileConfig {
    /// Create a tile config with specific tile size
    pub fn with_tile_size(tile_size: u32) -> Self {
        Self {
            tile_size,
            ..Default::default()
        }
    }

    /// Maximum cells per frame
    pub fn max_cells_per_frame(&self) -> u32 {
        self.tile_size * self.max_pages_per_frame
    }
}

/// Decompose a 1D operation into frames
pub fn schedule_1d(
    input_ranges: &[VirtualRange],
    output_range: VirtualRange,
    config: &TileConfig,
) -> FrameSequence {
    let mut sequence = FrameSequence::new("1d_op");
    let total = output_range.count;

    let mut offset = 0u64;
    let mut frame_seq = 0u32;

    while offset < total {
        let chunk_size = (total - offset).min(config.tile_size as u64);
        let mut frame = Frame::new(frame_seq);

        // Map output tile
        let out_start = output_range.start.add(offset);
        let out_virtual = VirtualRange::new(out_start, chunk_size);
        let out_physical = CellRange::from_offset_count(0, chunk_size as usize);
        frame.add_output(out_virtual, out_physical);

        // Map corresponding input tiles
        let mut physical_offset = chunk_size as usize;
        for input_range in input_ranges {
            if offset < input_range.count {
                let in_start = input_range.start.add(offset);
                let in_size = chunk_size.min(input_range.count - offset);
                let in_virtual = VirtualRange::new(in_start, in_size);
                let in_physical = CellRange::from_offset_count(physical_offset, in_size as usize);
                frame.add_input(in_virtual, in_physical);
                physical_offset += in_size as usize;
            }
        }

        sequence.push(frame);
        offset += chunk_size;
        frame_seq += 1;
    }

    sequence
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::atlas_core::r#virtual::VirtualAddress;

    #[test]
    fn test_frame_basic() {
        let mut frame = Frame::new(0);
        frame.add_page(0, 0);
        frame.add_page(1, 256);

        assert_eq!(frame.page_count(), 2);
        assert_eq!(frame.sequence, 0);
    }

    #[test]
    fn test_schedule_1d() {
        let input = VirtualRange::new(VirtualAddress::new(0), 1000);
        let output = VirtualRange::new(VirtualAddress::new(10000), 1000);

        let config = TileConfig::with_tile_size(256);
        let sequence = schedule_1d(&[input], output, &config);

        // Should have ceil(1000 / 256) = 4 frames
        assert_eq!(sequence.len(), 4);

        // First frame should process 256 elements
        assert_eq!(sequence.frames[0].outputs[0].1.count(), 256);
    }
}
