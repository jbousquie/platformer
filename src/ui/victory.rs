//! Victory screen
//!
//! Shown when the last level is completed: fade-in title, final score,
//! ENTER replays the run, ESC returns to the menu.

use macroquad::prelude::*;

use crate::core::game::Game;

/// Time (s) before the prompts appear.
const PROMPTS_AT: f32 = 1.0;

/// Runs one frame of the victory screen.
pub fn run_victory(game: &mut Game, dt: f32) {
    game.screen_time += dt;
    let t = game.screen_time;

    clear_background(Color::new(0.05, 0.08, 0.12, 1.0));

    let cx = screen_width() / 2.;
    let alpha = t.min(1.0);
    let now = get_time() as f32;

    // Celebratory pixel confetti (deterministic, no state).
    for i in 0..30 {
        let x = (i as f32 * 137.0) % screen_width();
        let fall = (now * 60.0 + i as f32 * 53.0) % screen_height();
        let color = match i % 3 {
            0 => Color::new(0.95, 0.82, 0.23, alpha),
            1 => Color::new(0.35, 0.64, 0.31, alpha),
            _ => Color::new(0.27, 0.44, 0.90, alpha),
        };
        draw_rectangle(x, fall, 6., 6., color);
    }

    let title = "YOU WIN!";
    draw_text(
        title,
        cx - measure_text(title, None, 64, 0.0).width / 2.,
        screen_height() * 0.35,
        64.,
        Color::new(0.35, 0.9, 0.4, alpha),
    );

    let score_text = format!("Final score: {}", game.score);
    draw_text(
        &score_text,
        cx - measure_text(&score_text, None, 32, 0.0).width / 2.,
        screen_height() * 0.5,
        32.,
        Color::new(1.0, 1.0, 1.0, alpha),
    );

    if t > PROMPTS_AT {
        let prompts = ["Press ENTER to play again", "Press ESC for the menu"];
        for (i, prompt) in prompts.iter().enumerate() {
            draw_text(
                prompt,
                cx - measure_text(prompt, None, 26, 0.0).width / 2.,
                screen_height() * 0.64 + i as f32 * 36.,
                26.,
                Color::new(0.8, 0.8, 0.85, 1.0),
            );
        }

        if is_key_pressed(KeyCode::Enter) {
            game.restart_run();
        }
        if is_key_pressed(KeyCode::Escape) {
            game.go_to_menu();
        }
    }
}