//! Camera module
//!
//! This module defines the camera that follows the player, clamped to the
//! level bounds.

use crate::core::constants::{SCREEN_QUARTER_HEIGHT_FACTOR, SCREEN_QUARTER_WIDTH_FACTOR};
use crate::entities::player::Player;
use macroquad::prelude::*;

/// Represents the game camera, which follows the player.
pub struct Camera {
    pub rect: Rect,
    /// Width of the level the camera is clamped to.
    level_width: f32,
    /// Height of the level the camera is clamped to.
    level_height: f32,
}

impl Camera {
    /// Creates a new camera for a level of the given size.
    pub fn new(level_width: f32, level_height: f32) -> Self {
        Self {
            rect: Rect::new(
                0.,
                level_height - screen_height(),
                screen_width(),
                screen_height(),
            ),
            level_width,
            level_height,
        }
    }

    /// Updates the camera's position to follow the player, clamping it to the level bounds.
    pub fn update(&mut self, player: &Player) {
        let screen_quarter_w = screen_width() * SCREEN_QUARTER_WIDTH_FACTOR;
        let screen_quarter_h = screen_height() * SCREEN_QUARTER_HEIGHT_FACTOR;
        let player_rect = player.rect();

        // Scroll left
        if player_rect.x < self.rect.x - screen_quarter_w {
            self.rect.x = player_rect.x + screen_quarter_w;
        }
        // Scroll right
        if player_rect.right() > self.rect.right() + screen_quarter_w
            && self.rect.right() < self.level_width
        {
            self.rect.x = player_rect.right() - self.rect.w - screen_quarter_w;
        }
        // Scroll up
        if player_rect.y < self.rect.y + screen_quarter_h && self.rect.y > 0. {
            self.rect.y = player_rect.y - screen_quarter_h;
        }
        // Scroll down
        if player_rect.bottom() > self.rect.bottom() - screen_quarter_h
            && self.rect.bottom() < self.level_height
        {
            self.rect.y = player_rect.bottom() - self.rect.h + screen_quarter_h;
        }

        // Clamp camera to level bounds
        self.rect.x = self.rect.x.max(0.).min(self.level_width - self.rect.w);
        self.rect.y = self.rect.y.max(0.).min(self.level_height - self.rect.h);
    }
}