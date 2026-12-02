/// Most generally-used constants should wind up here.

/// The size of a tile, in world pixels.
pub const TILE_SIZE: f32 = 16.;

/// A chunk's width and height, in tiles.
pub const CHUNK_DIM: usize = 8;
/// A chunk's width and height, in world pixels. It's used enough to be convienent to have it's own const.
pub const CHUNK_SIZE: f32 = CHUNK_DIM as f32 * TILE_SIZE;
