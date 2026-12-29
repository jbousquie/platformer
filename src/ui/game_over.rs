//! Game over screen
//!
//! Shown when the player has lost all lives; ENTER restarts the whole game.

use macroquad::prelude::*;

use crate::core::game::Game;
use crate::core::states::GameState;

/// Runs one frame of the game over screen.
pub async fn run_game_over(game: &mut Game) {
    clear_background(BLACK);
    draw_text(
        "GAME OVER",
        screen_width() / 2. - 150.,
        screen_height() / 2. - 40.,
        50.,
        WHITE,
    );
    draw_text(
        &format!("Final score: {}", game.score),
        screen_width() / 2. - 120.,
        screen_height() / 2. + 10.,
        30.,
        WHITE,
    );
    draw_text(
        "Press ENTER to restart",
        screen_width() / 2. - 160.,
        screen_height() / 2. + 60.,
        30.,
        WHITE,
    );

    if is_key_pressed(KeyCode::Enter) {
        *game = Game::new();
        game.gamestate = GameState::Playing;
    }
}