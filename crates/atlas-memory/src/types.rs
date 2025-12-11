//! Core types for virtual memory operations

/// Virtual address in extended boundary
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub struct VirtualAddress(u64);

impl VirtualAddress {
    /// Create a new virtual address
    pub const fn new(addr: u64) -> Self {
        Self(addr)
    }

    /// Get the page number
    pub const fn page(self) -> u64 {
        self.0 / 256
    }

    /// Get the offset within the page
    pub const fn offset(self) -> u64 {
        self.0 % 256
    }

    /// Get the raw address value
    pub const fn value(self) -> u64 {
        self.0
    }

    /// Get the raw address value (alias for value)
    pub const fn as_u64(self) -> u64 {
        self.0
    }

    /// Add an offset to the virtual address
    pub const fn add(self, offset: u64) -> Self {
        Self(self.0 + offset)
    }
}

/// Cell range in the physical boundary
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct CellRange {
    /// Starting cell index
    pub start: usize,
    /// Number of cells in range
    pub count: usize,
}

impl CellRange {
    /// Create a cell range from start index and count (u32 parameters)
    pub fn new(start: u32, count: u32) -> Self {
        Self {
            start: start as usize,
            count: count as usize,
        }
    }

    /// Create a cell range from start index and count (usize parameters)
    pub fn from_offset_count(start: usize, count: usize) -> Self {
        Self { start, count }
    }
}

/// Virtual address range
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct VirtualRange {
    /// Starting virtual address
    pub start: VirtualAddress,
    /// Ending virtual address
    pub end: VirtualAddress,
    /// Number of cells in range
    pub count: u64,
}

impl VirtualRange {
    /// Create a new virtual range
    pub fn new(start: VirtualAddress, count: u64) -> Self {
        let end = start.add(count.saturating_sub(1));
        Self { start, end, count }
    }

    /// Split virtual range into per-page chunks
    ///
    /// Returns an iterator of (page_number, chunk_range) pairs.
    /// Each chunk represents a contiguous portion within a single page.
    pub fn page_chunks(self) -> impl Iterator<Item = (u64, VirtualRange)> {
        let mut current = self.start;
        let end_addr = self.end;

        std::iter::from_fn(move || {
            if current.value() > end_addr.value() {
                return None;
            }

            let page = current.page();
            let _page_start = VirtualAddress::new(page * 256);
            let page_end = VirtualAddress::new((page + 1) * 256 - 1);

            let chunk_start = current;
            let chunk_end = if end_addr.value() < page_end.value() {
                end_addr
            } else {
                page_end
            };

            let chunk_count = chunk_end.value() - chunk_start.value() + 1;
            let chunk = VirtualRange::new(chunk_start, chunk_count);

            current = chunk_end.add(1);

            Some((page, chunk))
        })
    }
}

/// A single frame of work
///
/// Frames map virtual address ranges to physical cell ranges for execution.
#[derive(Clone, Debug)]
pub struct Frame {
    /// Input virtual ranges mapped to physical cells
    pub inputs: Vec<(VirtualRange, CellRange)>,
    /// Output virtual ranges mapped to physical cells
    pub outputs: Vec<(VirtualRange, CellRange)>,
}

/// A sequence of frames to execute
#[derive(Clone, Debug)]
pub struct FrameSequence {
    /// Frames to execute in order
    pub frames: Vec<Frame>,
}
