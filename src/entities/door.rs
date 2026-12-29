//! Door module
//!
//! This module defines the level exit door. The door appears once all keys
//! of the level have been collected; reaching it completes the level.

use crate::core::constants::DOOR_COLOR;
use macroquad::prelude::*;

/// Represents the exit door of a level.
pub struct Door {
    pub rect: Rect,
}

impl Door {
    /// Creates a new door at a given position, with a given square size.
    pub fn new(pos: Vec2, size: f32) -> Self {
        Self {
            rect: Rect::new(pos.x, pos.y, size, size),
        }
    }

    /// Draws the door on the screen.
    pub fn draw(&self) {
        draw_rectangle(self.rect.x, self.rect.y, self.rect.w, self.rect.h, DOOR_COLOR);
    }
}