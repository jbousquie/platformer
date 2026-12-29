//! Intro screen
//!
//! Title screen shown before the game starts; ENTER begins play.

use macroquad::prelude::*;

use crate::core::game::Game;
use crate::core::states::GameState;

/// Runs one frame of the intro screen.
pub async fn run_intro(game: &mut Game) {
    clear_background(BLACK);
    draw_text(
        "PLATFORMER",
        screen_width() / 2. - 150.,
        screen_height() / 2. - 40.,
        50.,
        WHITE,
    );
    draw_text(
        "Press ENTER to start",
        screen_width() / 2. - 130.,
        screen_height() / 2. + 20.,
        30.,
        WHITE,
    );

    if is_key_pressed(KeyCode::Enter) {
        game.gamestate = GameState::Playing;
    }
}