//! Keys Module
//!
//! This module defines the collectible keys placed in the level.

use macroquad::prelude::*;

/// Represents a collectible key in the game world.
pub struct Key {
    pub rect: Rect,
}

impl Key {
    /// Creates a new key at a given position, with a given square size.
    pub fn new(pos: Vec2, size: f32) -> Self {
        Self {
            rect: Rect::new(pos.x, pos.y, size, size),
        }
    }

    /// Draws the key on the screen (two-frame sparkle).
    pub fn draw(&self) {
        let frame = crate::render::sprites::anim("key", 2, 3.0);
        crate::render::sprites::atlas().draw(
            &frame,
            vec2(self.rect.x, self.rect.y),
            vec2(self.rect.w, self.rect.h),
            false,
        );
    }
}