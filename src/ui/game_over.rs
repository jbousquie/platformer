//! Game over screen
//!
//! Animated death screen: a pixel burst at the player's last position, a
//! screen shake, then the "GAME OVER" title slams in. ENTER replays the run,
//! ESC returns to the menu.

use macroquad::prelude::*;

use crate::core::game::Game;

/// Time (s) before the title slams in.
const TITLE_AT: f32 = 1.2;
/// Time (s) the slam animation takes.
const SLAM_DURATION: f32 = 0.25;
/// Time (s) before the prompts appear.
const PROMPTS_AT: f32 = 1.9;
/// Number of burst particles.
const PARTICLE_COUNT: usize = 42;

/// Measures text with the default font at the given size.
fn text_width(text: &str, size: u16) -> f32 {
    measure_text(text, None, size, 0.0).width
}

/// Runs one frame of the animated game over screen.
pub fn run_game_over(game: &mut Game, dt: f32) {
    game.screen_time += dt;
    let t = game.screen_time;
    let now = get_time() as f32;

    clear_background(Color::new(0.06, 0.06, 0.09, 1.0));

    // --- Phase 1: pixel burst at the death position, with screen shake ---
    if t < TITLE_AT {
        let shake = (1.0 - t / TITLE_AT) * 8.0;
        let ox = (now * 63.0).sin() * shake;
        let oy = (now * 71.0).cos() * shake;

        for i in 0..PARTICLE_COUNT {
            // Deterministic burst: golden-angle directions, no state needed.
            let angle = i as f32 * 2.399_96;
            let speed = 180.0 + (i as f32 * 37.0) % 220.0;
            let tt = t.min(1.0);
            let x = game.last_death_pos.x + angle.cos() * speed * tt + ox;
            // Gravity pulls the particles down after the burst.
            let y = game.last_death_pos.y + angle.sin() * speed * tt + 500.0 * tt * tt + oy;
            let fade = (1.0 - t / TITLE_AT).max(0.0);
            let size = 6.0 + (i % 3) as f32 * 3.0;
            draw_rectangle(x, y, size, size, Color::new(0.89, 0.23, 0.23, fade));
        }
    }

    // --- Phase 2: fade to black over the burst ---
    let fade = (t / TITLE_AT).clamp(0.0, 1.0);
    draw_rectangle(
        0.,
        0.,
        screen_width(),
        screen_height(),
        Color::new(0.06, 0.06, 0.09, fade * 0.9),
    );

    // --- Phase 3: title slam, score and prompts ---
    if t > TITLE_AT {
        let cx = screen_width() / 2.;
        let slam = ((t - TITLE_AT) / SLAM_DURATION).min(1.0);
        // Ease-out: fast slam then settle.
        let eased = 1.0 - (1.0 - slam) * (1.0 - slam) * (1.0 - slam);
        let font_size = 160.0 - 96.0 * eased;

        let title = "GAME OVER";
        draw_text(
            title,
            cx - text_width(title, font_size as u16) / 2.,
            screen_height() * 0.42,
            font_size,
            Color::new(0.89, 0.23, 0.23, 1.0),
        );

        if t > PROMPTS_AT - 0.4 {
            let alpha = ((t - (PROMPTS_AT - 0.4)) / 0.4).min(1.0);
            let score_text = format!("Final score: {}", game.score);
            draw_text(
                &score_text,
                cx - text_width(&score_text, 30) / 2.,
                screen_height() * 0.55,
                30.,
                Color::new(1.0, 1.0, 1.0, alpha),
            );
        }

        if t > PROMPTS_AT {
            let blink = (now * 2.0) as u32 % 2 == 0;
            let prompts = ["Press ENTER to play again", "Press ESC for the menu"];
            for (i, prompt) in prompts.iter().enumerate() {
                let color = if i == 0 && blink {
                    YELLOW
                } else {
                    Color::new(0.8, 0.8, 0.85, 1.0)
                };
                draw_text(
                    prompt,
                    cx - text_width(prompt, 26) / 2.,
                    screen_height() * 0.68 + i as f32 * 36.,
                    26.,
                    color,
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
}