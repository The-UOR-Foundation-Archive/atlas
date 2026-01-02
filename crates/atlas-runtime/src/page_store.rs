//! Page Storage Trait and Implementations
//!
//! This module provides the abstraction for storing and loading pages
//! of resonance values. This enables virtual boundary paging where
//! large tensors are paged through the physical 12,288-cell boundary.

use crate::atlas_core::generated::{Res96, BYTES_PER_PAGE};
use ahash::AHashMap;
use std::io;

#[cfg(feature = "mmap")]
use ahash::AHashSet;
#[cfg(feature = "mmap")]
use memmap2::MmapMut;
#[cfg(feature = "mmap")]
use std::path::Path;

/// Result type for page store operations
pub type PageResult<T> = Result<T, PageError>;

/// Errors that can occur during page operations
#[derive(Clone, Debug)]
pub enum PageError {
    /// Page not found in store
    PageNotFound { page: u64 },
    /// I/O error
    IoError(String),
    /// Page corrupted or invalid
    InvalidPage { page: u64, reason: String },
}

impl From<io::Error> for PageError {
    fn from(err: io::Error) -> Self {
        PageError::IoError(err.to_string())
    }
}

impl PageError {
    /// Log this error with appropriate tracing level
    #[cfg(feature = "tracing")]
    pub fn log(&self) {
        match self {
            PageError::PageNotFound { page } => {
                tracing::error!(page, "Page not found in store");
            }
            PageError::IoError(msg) => {
                tracing::error!(error = %msg, "Page I/O error");
            }
            PageError::InvalidPage { page, reason } => {
                tracing::error!(page, reason = %reason, "Invalid page");
            }
        }
    }
}

/// Trait for page storage backends
pub trait PageStore {
    /// Load a page from storage into a buffer
    ///
    /// The buffer must have at least BYTES_PER_PAGE elements.
    fn load_page(&self, page: u64, buffer: &mut [Res96]) -> PageResult<()>;

    /// Try to load a page, returning true if loaded, false if page doesn't exist.
    /// This avoids the double HashMap lookup of `has_page()` + `load_page()`.
    ///
    /// Default implementation calls `has_page()` then `load_page()`, but
    /// implementations can override for O(1) single-lookup behavior.
    #[inline]
    fn try_load_page(&self, page: u64, buffer: &mut [Res96]) -> PageResult<bool> {
        if self.has_page(page) {
            self.load_page(page, buffer)?;
            Ok(true)
        } else {
            Ok(false)
        }
    }

    /// Store a page from buffer to storage
    ///
    /// The buffer must have at least BYTES_PER_PAGE elements.
    fn store_page(&mut self, page: u64, buffer: &[Res96]) -> PageResult<()>;

    /// Check if a page exists in storage
    fn has_page(&self, page: u64) -> bool;

    /// Get the total number of pages
    fn page_count(&self) -> u64;
}

/// In-memory page store
///
/// Stores pages in a HashMap with fast AHash hasher. Suitable for testing and small datasets.
#[derive(Clone, Debug, Default)]
pub struct MemoryPageStore {
    pages: AHashMap<u64, Vec<Res96>>,
}

impl MemoryPageStore {
    /// Create a new empty memory page store
    pub fn new() -> Self {
        Self {
            pages: AHashMap::new(),
        }
    }

    /// Create with pre-allocated capacity
    pub fn with_capacity(num_pages: usize) -> Self {
        Self {
            pages: AHashMap::with_capacity(num_pages),
        }
    }

    /// Initialize a page with zeros
    pub fn init_page(&mut self, page: u64) {
        let data = vec![Res96::ZERO; BYTES_PER_PAGE as usize];
        self.pages.insert(page, data);
    }

    /// Initialize a range of pages
    pub fn init_pages(&mut self, start: u64, count: u64) {
        for page in start..start + count {
            self.init_page(page);
        }
    }
}

impl PageStore for MemoryPageStore {
    fn load_page(&self, page: u64, buffer: &mut [Res96]) -> PageResult<()> {
        let data = self
            .pages
            .get(&page)
            .ok_or(PageError::PageNotFound { page })?;

        let len = buffer.len().min(data.len());
        buffer[..len].copy_from_slice(&data[..len]);
        Ok(())
    }

    /// Optimized single-lookup try_load_page for MemoryPageStore
    #[inline]
    fn try_load_page(&self, page: u64, buffer: &mut [Res96]) -> PageResult<bool> {
        if let Some(data) = self.pages.get(&page) {
            let len = buffer.len().min(data.len());
            buffer[..len].copy_from_slice(&data[..len]);
            Ok(true)
        } else {
            Ok(false)
        }
    }

    fn store_page(&mut self, page: u64, buffer: &[Res96]) -> PageResult<()> {
        let len = buffer.len().min(BYTES_PER_PAGE as usize);
        let mut data = vec![Res96::ZERO; BYTES_PER_PAGE as usize];
        data[..len].copy_from_slice(&buffer[..len]);
        self.pages.insert(page, data);
        Ok(())
    }

    fn has_page(&self, page: u64) -> bool {
        self.pages.contains_key(&page)
    }

    fn page_count(&self) -> u64 {
        self.pages.len() as u64
    }
}

/// Implement PageStore for mutable references to PageStore
impl<S: PageStore> PageStore for &mut S {
    fn load_page(&self, page: u64, buffer: &mut [Res96]) -> PageResult<()> {
        (**self).load_page(page, buffer)
    }

    fn store_page(&mut self, page: u64, buffer: &[Res96]) -> PageResult<()> {
        (**self).store_page(page, buffer)
    }

    fn has_page(&self, page: u64) -> bool {
        (**self).has_page(page)
    }

    fn page_count(&self) -> u64 {
        (**self).page_count()
    }
}

/// Read-only view of a page store
pub struct ReadOnlyPageStore<'a, S: PageStore> {
    inner: &'a S,
}

impl<'a, S: PageStore> ReadOnlyPageStore<'a, S> {
    pub fn new(store: &'a S) -> Self {
        Self { inner: store }
    }
}

impl<S: PageStore> PageStore for ReadOnlyPageStore<'_, S> {
    fn load_page(&self, page: u64, buffer: &mut [Res96]) -> PageResult<()> {
        self.inner.load_page(page, buffer)
    }

    fn store_page(&mut self, _page: u64, _buffer: &[Res96]) -> PageResult<()> {
        Err(PageError::IoError("Read-only page store".to_string()))
    }

    fn has_page(&self, page: u64) -> bool {
        self.inner.has_page(page)
    }

    fn page_count(&self) -> u64 {
        self.inner.page_count()
    }
}

// ============================================================================
// MmapPageStore - Memory-mapped file storage
// ============================================================================

/// Size of each page in bytes (256 cells × 8 bytes per cell as u64)
pub const PAGE_SIZE_BYTES: usize = BYTES_PER_PAGE as usize * 8;

/// Memory-mapped file page store
///
/// Provides persistent, file-backed storage for large virtual boundaries.
/// Pages are stored at fixed offsets: page N at offset N * PAGE_SIZE_BYTES.
#[cfg(feature = "mmap")]
pub struct MmapPageStore {
    /// Memory-mapped file
    mmap: MmapMut,
    /// Set of pages that have been written (uses fast AHash)
    allocated_pages: AHashSet<u64>,
    /// Maximum number of pages supported
    max_pages: u64,
}

#[cfg(feature = "mmap")]
impl MmapPageStore {
    /// Create a new memory-mapped page store backed by a file
    ///
    /// The file will be created if it doesn't exist, or truncated if it does.
    /// The file size will be `max_pages * PAGE_SIZE_BYTES` bytes.
    pub fn new(path: &Path, max_pages: u64) -> io::Result<Self> {
        use std::fs::OpenOptions;

        let file_size = max_pages as usize * PAGE_SIZE_BYTES;

        // Create or open the file
        let file = OpenOptions::new()
            .read(true)
            .write(true)
            .create(true)
            .truncate(true)
            .open(path)?;

        // Set the file size
        file.set_len(file_size as u64)?;

        // Memory-map the file
        let mmap = unsafe { MmapMut::map_mut(&file)? };

        Ok(Self {
            mmap,
            allocated_pages: AHashSet::new(),
            max_pages,
        })
    }

    /// Open an existing memory-mapped page store
    ///
    /// The file must already exist. The max_pages is inferred from file size.
    pub fn open(path: &Path) -> io::Result<Self> {
        use std::fs::OpenOptions;

        let file = OpenOptions::new().read(true).write(true).open(path)?;

        let file_size = file.metadata()?.len() as usize;
        let max_pages = (file_size / PAGE_SIZE_BYTES) as u64;

        let mmap = unsafe { MmapMut::map_mut(&file)? };

        // Scan to find allocated pages (non-zero pages)
        let mut allocated_pages = AHashSet::new();
        for page in 0..max_pages {
            let offset = page as usize * PAGE_SIZE_BYTES;
            let page_bytes = &mmap[offset..offset + PAGE_SIZE_BYTES];

            // Check if page has any non-zero data
            if page_bytes.iter().any(|&b| b != 0) {
                allocated_pages.insert(page);
            }
        }

        Ok(Self {
            mmap,
            allocated_pages,
            max_pages,
        })
    }

    /// Flush changes to disk
    pub fn flush(&self) -> io::Result<()> {
        self.mmap.flush()
    }

    /// Get the maximum number of pages this store can hold
    pub fn max_pages(&self) -> u64 {
        self.max_pages
    }

    /// Get the offset in the file for a given page
    #[inline]
    fn page_offset(&self, page: u64) -> usize {
        page as usize * PAGE_SIZE_BYTES
    }
}

#[cfg(feature = "mmap")]
impl PageStore for MmapPageStore {
    fn load_page(&self, page: u64, buffer: &mut [Res96]) -> PageResult<()> {
        if page >= self.max_pages {
            return Err(PageError::PageNotFound { page });
        }

        let offset = self.page_offset(page);
        let page_bytes = &self.mmap[offset..offset + PAGE_SIZE_BYTES];

        // Convert bytes to Res96 values (little-endian u64)
        let len = buffer.len().min(BYTES_PER_PAGE as usize);
        for (i, chunk) in page_bytes.chunks_exact(8).take(len).enumerate() {
            let val = u64::from_le_bytes([
                chunk[0], chunk[1], chunk[2], chunk[3], chunk[4], chunk[5], chunk[6], chunk[7],
            ]);
            buffer[i] = Res96::new(val % 96); // Ensure valid range
        }

        Ok(())
    }

    fn store_page(&mut self, page: u64, buffer: &[Res96]) -> PageResult<()> {
        if page >= self.max_pages {
            return Err(PageError::IoError(format!(
                "Page {} exceeds max_pages {}",
                page, self.max_pages
            )));
        }

        let offset = self.page_offset(page);
        let page_bytes = &mut self.mmap[offset..offset + PAGE_SIZE_BYTES];

        // Convert Res96 values to bytes (little-endian u64)
        let len = buffer.len().min(BYTES_PER_PAGE as usize);
        for (i, &res) in buffer.iter().take(len).enumerate() {
            let bytes = res.value().to_le_bytes();
            let byte_offset = i * 8;
            page_bytes[byte_offset..byte_offset + 8].copy_from_slice(&bytes);
        }

        // Zero out remaining bytes if buffer is shorter than page size
        for i in len..BYTES_PER_PAGE as usize {
            let byte_offset = i * 8;
            page_bytes[byte_offset..byte_offset + 8].copy_from_slice(&[0, 0, 0, 0, 0, 0, 0, 0]);
        }

        self.allocated_pages.insert(page);
        Ok(())
    }

    fn has_page(&self, page: u64) -> bool {
        self.allocated_pages.contains(&page)
    }

    fn page_count(&self) -> u64 {
        self.allocated_pages.len() as u64
    }
}

/// A cached page with dirty tracking
#[derive(Clone)]
pub struct CachedPage {
    /// Page number
    pub page: u64,
    /// Page data
    pub data: Vec<Res96>,
    /// Whether the page has been modified
    pub dirty: bool,
}

impl CachedPage {
    /// Create a new cached page
    pub fn new(page: u64) -> Self {
        Self {
            page,
            data: vec![Res96::ZERO; BYTES_PER_PAGE as usize],
            dirty: false,
        }
    }

    /// Get a cell value
    #[inline]
    pub fn get(&self, offset: u32) -> Res96 {
        self.data[offset as usize]
    }

    /// Set a cell value (marks page as dirty)
    #[inline]
    pub fn set(&mut self, offset: u32, value: Res96) {
        self.data[offset as usize] = value;
        self.dirty = true;
    }
}

#[cfg(test)]
#[allow(clippy::needless_range_loop)]
mod tests {
    use super::*;

    #[test]
    fn test_memory_page_store() {
        let mut store = MemoryPageStore::new();

        // Initialize and write to a page
        let page_data = vec![Res96::new(42); BYTES_PER_PAGE as usize];
        store.store_page(0, &page_data).unwrap();

        // Read it back
        let mut buffer = vec![Res96::ZERO; BYTES_PER_PAGE as usize];
        store.load_page(0, &mut buffer).unwrap();

        assert_eq!(buffer[0].value(), 42);
        assert!(store.has_page(0));
        assert!(!store.has_page(1));
    }

    #[test]
    fn test_page_not_found() {
        let store = MemoryPageStore::new();
        let mut buffer = vec![Res96::ZERO; BYTES_PER_PAGE as usize];

        let result = store.load_page(999, &mut buffer);
        assert!(matches!(result, Err(PageError::PageNotFound { page: 999 })));
    }

    #[test]
    fn test_cached_page() {
        let mut page = CachedPage::new(0);
        assert!(!page.dirty);

        page.set(10, Res96::new(50));
        assert!(page.dirty);
        assert_eq!(page.get(10).value(), 50);
    }

    #[cfg(feature = "mmap")]
    mod mmap_tests {
        use super::*;
        use std::fs;

        #[test]
        fn test_mmap_page_store_basic() {
            let temp_dir = std::env::temp_dir();
            let test_file = temp_dir.join("atlas_mmap_test_basic.dat");

            // Clean up any existing file
            let _ = fs::remove_file(&test_file);

            // Create a new mmap store with 10 pages
            let mut store = MmapPageStore::new(&test_file, 10).unwrap();

            // Write to page 0
            let page_data: Vec<Res96> = (0..BYTES_PER_PAGE).map(|i| Res96::new(i % 96)).collect();
            store.store_page(0, &page_data).unwrap();

            // Read it back
            let mut buffer = vec![Res96::ZERO; BYTES_PER_PAGE as usize];
            store.load_page(0, &mut buffer).unwrap();

            for i in 0..BYTES_PER_PAGE as usize {
                assert_eq!(buffer[i].value(), ((i as u32) % 96) as u64);
            }

            // Verify has_page
            assert!(store.has_page(0));
            assert!(!store.has_page(1));

            // Flush and cleanup
            store.flush().unwrap();
            drop(store);
            let _ = fs::remove_file(&test_file);
        }

        #[test]
        fn test_mmap_page_store_persistence() {
            let temp_dir = std::env::temp_dir();
            let test_file = temp_dir.join("atlas_mmap_test_persist.dat");

            // Clean up any existing file
            let _ = fs::remove_file(&test_file);

            // Create and write
            {
                let mut store = MmapPageStore::new(&test_file, 10).unwrap();
                let page_data = vec![Res96::new(42); BYTES_PER_PAGE as usize];
                store.store_page(5, &page_data).unwrap();
                store.flush().unwrap();
            }

            // Open and verify
            {
                let store = MmapPageStore::open(&test_file).unwrap();
                let mut buffer = vec![Res96::ZERO; BYTES_PER_PAGE as usize];
                store.load_page(5, &mut buffer).unwrap();

                assert_eq!(buffer[0].value(), 42);
                assert!(store.has_page(5));
            }

            // Cleanup
            let _ = fs::remove_file(&test_file);
        }

        #[test]
        fn test_mmap_page_store_multiple_pages() {
            let temp_dir = std::env::temp_dir();
            let test_file = temp_dir.join("atlas_mmap_test_multi.dat");
            let _ = fs::remove_file(&test_file);

            let mut store = MmapPageStore::new(&test_file, 100).unwrap();

            // Write to multiple pages
            for page_num in [0, 10, 50, 99].iter() {
                let page_data: Vec<Res96> = (0..BYTES_PER_PAGE)
                    .map(|_| Res96::new((*page_num as u32 % 96) as u64))
                    .collect();
                store.store_page(*page_num, &page_data).unwrap();
            }

            // Verify all pages
            for page_num in [0, 10, 50, 99].iter() {
                let mut buffer = vec![Res96::ZERO; BYTES_PER_PAGE as usize];
                store.load_page(*page_num, &mut buffer).unwrap();
                assert_eq!(buffer[0].value(), (*page_num as u32 % 96) as u64);
            }

            assert_eq!(store.page_count(), 4);
            drop(store);
            let _ = fs::remove_file(&test_file);
        }

        #[test]
        fn test_mmap_page_store_out_of_bounds() {
            let temp_dir = std::env::temp_dir();
            let test_file = temp_dir.join("atlas_mmap_test_oob.dat");
            let _ = fs::remove_file(&test_file);

            let mut store = MmapPageStore::new(&test_file, 5).unwrap();

            // Try to write beyond max_pages
            let page_data = vec![Res96::new(1); BYTES_PER_PAGE as usize];
            let result = store.store_page(10, &page_data);
            assert!(result.is_err());

            // Try to read beyond max_pages
            let mut buffer = vec![Res96::ZERO; BYTES_PER_PAGE as usize];
            let result = store.load_page(10, &mut buffer);
            assert!(matches!(result, Err(PageError::PageNotFound { page: 10 })));

            drop(store);
            let _ = fs::remove_file(&test_file);
        }
    }

    #[test]
    #[cfg(feature = "tracing")]
    fn test_page_error_logging() {
        // Test that PageError logging methods work correctly
        // This verifies the tracing instrumentation on error types

        // Test PageNotFound
        let err = PageError::PageNotFound { page: 42 };
        err.log(); // Should not panic

        // Test IoError
        let err2 = PageError::IoError("Test I/O error".to_string());
        err2.log(); // Should not panic

        // Test InvalidPage
        let err3 = PageError::InvalidPage {
            page: 10,
            reason: "Test invalid page".to_string(),
        };
        err3.log(); // Should not panic

        // Note: This test works with or without an active subscriber
        // The log() methods use tracing macros that are no-ops without a subscriber
    }
}
