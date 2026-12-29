//! Render module
//!
//! Draws the game with the art assets of `assets/pack/` (and the slime
//! sprite from `assets/sprites/`): textures loaded once, frames on fixed
//! grids, and **aspect-preserving** draws — every sprite is fitted inside
//! the entity's current rectangle without distortion, so physics dimensions
//! and ratios are untouched.

pub mod assets;