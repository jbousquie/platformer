//! Gui module
//!
//! This module draws the on-screen user interface (HUD).

use macroquad::prelude::*;

/// Snapshot of the values displayed by the HUD, built each frame by the game.
pub struct HudInfo<'a> {
    pub keys_collected: u32,
    pub total_keys: u32,
    pub score: u32,
    pub lives: u32,
    pub door_armed: bool,
    pub level_name: &'a str,
}

/// Represents the game's user interface.
pub struct Gui;

impl Gui {
    /// Creates a new GUI instance.
    pub fn new() -> Self {
        Self
    }

    /// Draws the HUD at the top of the screen: level, keys, score, lives and door state.
    pub fn draw(&self, info: &HudInfo) {
        draw_text(
            &format!("{}  |  Keys: {}/{}", info.level_name, info.keys_collected, info.total_keys),
            10.,
            30.,
            24.,
            WHITE,
        );
        draw_text(&format!("Score: {}", info.score), 10., 60., 24., WHITE);
        draw_text(&format!("Lives: {}", info.lives), 200., 60., 24., WHITE);

        let (door_label, door_color) = if info.door_armed {
            ("Door: open", Color::new(0.5, 1.0, 0.5, 1.0))
        } else {
            ("Door: locked", WHITE)
        };
        draw_text(door_label, 380., 60., 24., door_color);
    }
}