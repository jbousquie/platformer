//! Victory screen
//!
//! Shown when the last level is completed; ENTER restarts the whole game.

use macroquad::prelude::*;

use crate::core::game::Game;

/// Runs one frame of the victory screen.
pub async fn run_victory(game: &mut Game) {
    clear_background(BLACK);
    draw_text(
        "YOU WIN!",
        screen_width() / 2. - 110.,
        screen_height() / 2. - 40.,
        50.,
        Color::new(0.5, 1.0, 0.5, 1.0),
    );
    draw_text(
        &format!("Final score: {}", game.score),
        screen_width() / 2. - 120.,
        screen_height() / 2. + 10.,
        30.,
        WHITE,
    );
    draw_text(
        "Press ENTER to play again",
        screen_width() / 2. - 170.,
        screen_height() / 2. + 60.,
        30.,
        WHITE,
    );

    if is_key_pressed(KeyCode::Enter) {
        *game = Game::new();
    }
}