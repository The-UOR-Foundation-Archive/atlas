//! Tile configuration for virtual memory paging

/// Configuration for tiling large operations into frames
///
/// Controls how virtual operations are decomposed into tiles that fit
/// within the physical boundary's 12,288-cell capacity.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct TileConfig {
    /// Size of each tile dimension in cells
    ///
    /// For matrices, this is the tile edge length (tile area = tile_size²).
    /// For vectors, this is the chunk size.
    pub tile_size: u32,

    /// Maximum cells allowed per frame
    ///
    /// Safety limit to ensure frames fit in physical boundary.
    /// Must be less than 12,288 (boundary size).
    pub max_cells_per_frame: u32,
}

impl Default for TileConfig {
    fn default() -> Self {
        Self {
            tile_size: 256,            // One page worth of cells
            max_cells_per_frame: 8192, // Safe margin below boundary size
        }
    }
}
