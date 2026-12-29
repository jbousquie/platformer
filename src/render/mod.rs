//! Render module
//!
//! The 16-bit style rendering: a fixed master palette and a procedural
//! spritesheet atlas (pixel art defined as ASCII grids, packed once into a
//! single texture with nearest-neighbor filtering).

pub mod palette;
pub mod sprites;