//! Virtual Boundary - Paged Access to Large Tensors
//!
//! The VirtualBoundary provides access to virtual address spaces larger than
//! the physical 12,288-cell boundary. It uses an LRU cache to manage which
//! pages are currently loaded into the physical boundary.

use crate::page_store::{CachedPage, PageResult, PageStore};
use crate::atlas_core::generated::{Res96, PAGE_COUNT};
use crate::atlas_core::r#virtual::{VirtualAddress, VirtualRange};
use std::collections::{HashMap, VecDeque};

/// Maximum pages that can be cached (physical boundary size / page size)
pub const MAX_CACHED_PAGES: usize = PAGE_COUNT as usize;

/// Virtual boundary with paged access
pub struct VirtualBoundary<S: PageStore> {
    /// The backing page store
    store: S,
    /// Currently cached pages (page number -> cached page)
    cache: HashMap<u64, CachedPage>,
    /// LRU order (front = least recently used)
    lru: VecDeque<u64>,
    /// Total virtual cells
    total_cells: u64,
}

impl<S: PageStore> VirtualBoundary<S> {
    /// Create a new virtual boundary
    pub fn new(store: S, total_cells: u64) -> Self {
        Self {
            store,
            cache: HashMap::with_capacity(MAX_CACHED_PAGES),
            lru: VecDeque::with_capacity(MAX_CACHED_PAGES),
            total_cells,
        }
    }

    /// Get the total number of virtual cells
    pub fn total_cells(&self) -> u64 {
        self.total_cells
    }

    /// Get a value at a virtual address
    pub fn get(&mut self, addr: VirtualAddress) -> PageResult<Res96> {
        let page = addr.page();
        let offset = addr.offset() as u32;

        self.ensure_loaded(page)?;
        let cached = self.cache.get(&page).unwrap();
        Ok(cached.get(offset))
    }

    /// Set a value at a virtual address
    pub fn set(&mut self, addr: VirtualAddress, value: Res96) -> PageResult<()> {
        let page = addr.page();
        let offset = addr.offset() as u32;

        self.ensure_loaded(page)?;
        let cached = self.cache.get_mut(&page).unwrap();
        cached.set(offset, value);
        Ok(())
    }

    /// Ensure a page is loaded into cache
    fn ensure_loaded(&mut self, page: u64) -> PageResult<()> {
        if self.cache.contains_key(&page) {
            // Already loaded - update LRU
            self.touch(page);
            return Ok(());
        }

        // Need to load the page
        // First, evict if cache is full
        if self.cache.len() >= MAX_CACHED_PAGES {
            self.evict_lru()?;
        }

        // Load the page
        let mut cached = CachedPage::new(page);
        if self.store.has_page(page) {
            self.store.load_page(page, &mut cached.data)?;
        }
        // If page doesn't exist, it's initialized to zeros

        self.cache.insert(page, cached);
        self.lru.push_back(page);
        Ok(())
    }

    /// Touch a page (move to end of LRU)
    fn touch(&mut self, page: u64) {
        if let Some(pos) = self.lru.iter().position(|&p| p == page) {
            self.lru.remove(pos);
            self.lru.push_back(page);
        }
    }

    /// Evict the least recently used page
    fn evict_lru(&mut self) -> PageResult<()> {
        if let Some(page) = self.lru.pop_front() {
            if let Some(cached) = self.cache.remove(&page) {
                if cached.dirty {
                    self.store.store_page(page, &cached.data)?;
                }
            }
        }
        Ok(())
    }

    /// Flush all dirty pages to storage
    pub fn flush(&mut self) -> PageResult<()> {
        for cached in self.cache.values() {
            if cached.dirty {
                self.store.store_page(cached.page, &cached.data)?;
            }
        }
        // Mark all as clean
        for cached in self.cache.values_mut() {
            cached.dirty = false;
        }
        Ok(())
    }

    /// Load a range of pages into cache
    ///
    /// This is useful for preparing pages before executing operations.
    pub fn preload(&mut self, range: VirtualRange) -> PageResult<()> {
        for page in range.pages() {
            self.ensure_loaded(page)?;
        }
        Ok(())
    }

    /// Get mutable reference to the store
    pub fn store_mut(&mut self) -> &mut S {
        &mut self.store
    }

    /// Number of currently cached pages
    pub fn cached_pages(&self) -> usize {
        self.cache.len()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::page_store::MemoryPageStore;

    #[test]
    fn test_virtual_boundary_basic() {
        let store = MemoryPageStore::new();
        let mut vb = VirtualBoundary::new(store, 1000);

        // Set and get values
        vb.set(VirtualAddress::new(100), Res96::new(42)).unwrap();
        let val = vb.get(VirtualAddress::new(100)).unwrap();
        assert_eq!(val.value(), 42);
    }

    #[test]
    fn test_virtual_boundary_cross_page() {
        let store = MemoryPageStore::new();
        let mut vb = VirtualBoundary::new(store, 1000);

        // Set values across page boundary
        vb.set(VirtualAddress::new(255), Res96::new(1)).unwrap();
        vb.set(VirtualAddress::new(256), Res96::new(2)).unwrap();

        assert_eq!(vb.get(VirtualAddress::new(255)).unwrap().value(), 1);
        assert_eq!(vb.get(VirtualAddress::new(256)).unwrap().value(), 2);

        // Should have 2 pages cached
        assert_eq!(vb.cached_pages(), 2);
    }

    #[test]
    fn test_virtual_boundary_persistence() {
        let mut store = MemoryPageStore::new();

        // Create VB, set values, flush
        {
            let mut vb = VirtualBoundary::new(&mut store, 1000);
            vb.set(VirtualAddress::new(100), Res96::new(42)).unwrap();
            vb.flush().unwrap();
        }

        // Create new VB with same store, verify value persists
        {
            let mut vb = VirtualBoundary::new(&mut store, 1000);
            let val = vb.get(VirtualAddress::new(100)).unwrap();
            assert_eq!(val.value(), 42);
        }
    }
}
