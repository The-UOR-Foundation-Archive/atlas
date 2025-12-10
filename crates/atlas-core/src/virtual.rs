//! Virtual Address Space Types
//!
//! These types allow operations on data sets larger than the physical
//! 12,288-cell boundary. Virtual addresses are mapped to physical cells
//! through a paging mechanism.

use crate::generated::BYTES_PER_PAGE;

/// A virtual address in the extended cosmos address space
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct VirtualAddress(pub u64);

impl VirtualAddress {
    /// Create a new virtual address
    #[inline]
    pub const fn new(addr: u64) -> Self {
        Self(addr)
    }

    /// Get the raw address value
    #[inline]
    pub const fn val(self) -> u64 {
        self.0
    }

    /// Get the virtual page number
    #[inline]
    pub const fn page(self) -> u64 {
        self.0 / BYTES_PER_PAGE as u64
    }

    /// Get the offset within the page
    #[inline]
    pub const fn offset(self) -> u32 {
        (self.0 % BYTES_PER_PAGE as u64) as u32
    }

    /// Add an offset to the address
    #[inline]
    pub const fn add(self, offset: u64) -> Self {
        Self(self.0 + offset)
    }
}

impl From<u64> for VirtualAddress {
    fn from(val: u64) -> Self {
        Self(val)
    }
}

impl From<VirtualAddress> for u64 {
    fn from(addr: VirtualAddress) -> Self {
        addr.0
    }
}

/// A contiguous range in virtual address space
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct VirtualRange {
    /// Start address
    pub start: VirtualAddress,
    /// Number of cells in the range
    pub count: u64,
}

impl VirtualRange {
    /// Create a new virtual range
    pub const fn new(start: VirtualAddress, count: u64) -> Self {
        Self { start, count }
    }

    /// End address (exclusive)
    pub const fn end(self) -> VirtualAddress {
        VirtualAddress(self.start.0 + self.count)
    }

    /// Check if this range contains an address
    pub const fn contains(self, addr: VirtualAddress) -> bool {
        addr.0 >= self.start.0 && addr.0 < self.start.0 + self.count
    }

    /// Get the pages spanned by this range
    pub fn pages(self) -> impl Iterator<Item = u64> {
        let start_page = self.start.page();
        let end_page = self.end().page();
        // If end is exactly on page boundary, don't include that page
        let end_page = if self.end().offset() == 0 && end_page > start_page {
            end_page
        } else {
            end_page + 1
        };
        start_page..end_page
    }

    /// Split range into page-aligned chunks
    pub fn page_chunks(self) -> Vec<(u64, VirtualRange)> {
        let mut chunks = Vec::new();
        let mut current = self.start;
        let end = self.end();

        while current.0 < end.0 {
            let page = current.page();
            let page_end = (page + 1) * BYTES_PER_PAGE as u64;
            let chunk_end = page_end.min(end.0);
            let count = chunk_end - current.0;

            chunks.push((
                page,
                VirtualRange {
                    start: current,
                    count,
                },
            ));

            current = VirtualAddress(chunk_end);
        }

        chunks
    }
}

/// A virtual tensor description
#[derive(Clone, Debug)]
pub struct VirtualTensor {
    /// Name of the tensor
    pub name: String,
    /// Virtual address range
    pub range: VirtualRange,
    /// Shape (for multi-dimensional tensors)
    pub shape: Vec<u64>,
}

impl VirtualTensor {
    /// Create a 1D tensor
    pub fn new_1d(name: impl Into<String>, start: u64, size: u64) -> Self {
        Self {
            name: name.into(),
            range: VirtualRange::new(VirtualAddress(start), size),
            shape: vec![size],
        }
    }

    /// Create a 2D tensor (row-major)
    pub fn new_2d(name: impl Into<String>, start: u64, rows: u64, cols: u64) -> Self {
        Self {
            name: name.into(),
            range: VirtualRange::new(VirtualAddress(start), rows * cols),
            shape: vec![rows, cols],
        }
    }

    /// Total number of elements
    pub fn size(&self) -> u64 {
        self.range.count
    }

    /// Get the 1D index for 2D coordinates (row-major)
    pub fn index_2d(&self, row: u64, col: u64) -> VirtualAddress {
        debug_assert!(self.shape.len() == 2);
        let cols = self.shape[1];
        self.range.start.add(row * cols + col)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_virtual_address() {
        let addr = VirtualAddress::new(1000);
        assert_eq!(addr.val(), 1000);
        assert_eq!(addr.page(), 1000 / 256);
        assert_eq!(addr.offset(), 1000 % 256);
    }

    #[test]
    fn test_virtual_range() {
        let range = VirtualRange::new(VirtualAddress(100), 500);
        assert!(range.contains(VirtualAddress(100)));
        assert!(range.contains(VirtualAddress(599)));
        assert!(!range.contains(VirtualAddress(600)));
    }

    #[test]
    fn test_page_chunks() {
        // Range spanning multiple pages
        let range = VirtualRange::new(VirtualAddress(250), 300);
        let chunks = range.page_chunks();

        // Should span pages 0, 1, and 2
        assert_eq!(chunks.len(), 3);
        assert_eq!(chunks[0].0, 0); // Page 0
        assert_eq!(chunks[1].0, 1); // Page 1
        assert_eq!(chunks[2].0, 2); // Page 2

        // Total count should match
        let total: u64 = chunks.iter().map(|(_, r)| r.count).sum();
        assert_eq!(total, 300);
    }

    #[test]
    fn test_virtual_tensor_2d() {
        let tensor = VirtualTensor::new_2d("A", 0, 4, 5);
        assert_eq!(tensor.size(), 20);

        // Element at (2, 3) should be at index 2*5 + 3 = 13
        let addr = tensor.index_2d(2, 3);
        assert_eq!(addr.val(), 13);
    }
}
