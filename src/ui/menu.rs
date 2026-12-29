//! Menu module
//!
//! The title menu shown at startup and between runs: start a run, configure
//! the controls (key rebinding, fullscreen), quit. Navigation with the arrow
//! keys, confirmation with ENTER, ESC goes back (or quits from the main menu).

use macroquad::prelude::*;

use crate::core::controls::{ACTION_NAMES, key_name};
use crate::core::game::Game;

/// Which menu screen is shown.
#[derive(Debug, PartialEq, Clone, Copy)]
pub enum MenuScreen {
    /// Main menu: Play / Options / Quit.
    Main,
    /// Options: control rebinding, fullscreen, defaults.
    Options,
}

/// Persistent menu UI state (selections, screen, rebinding target).
#[derive(Debug)]
pub struct MenuUi {
    /// Current screen.
    pub screen: MenuScreen,
    /// Selected entry on the main menu.
    pub main_sel: usize,
    /// Selected entry on the options screen.
    pub options_sel: usize,
    /// Action index waiting for a key press, if any.
    pub remapping: Option<usize>,
    /// Fullscreen state tracked by the game (macroquad has no getter).
    pub fullscreen: bool,
}

impl Default for MenuUi {
    fn default() -> Self {
        Self {
            screen: MenuScreen::Main,
            main_sel: 0,
            options_sel: 0,
            remapping: None,
            fullscreen: false,
        }
    }
}

/// Main menu entries.
const MAIN_ENTRIES: [&str; 3] = ["Play", "Options", "Quit"];

/// Runs one frame of the menu.
pub fn run_menu(game: &mut Game) {
    clear_background(BLACK);
    draw_menu_background();
    match game.menu.screen {
        MenuScreen::Main => run_main_menu(game),
        MenuScreen::Options => run_options(game),
    }
}

/// Measures text with the default font at the given size.
fn text_width(text: &str, size: u16) -> f32 {
    measure_text(text, None, size, 0.0).width
}

/// Main menu: Play / Options / Quit.
fn run_main_menu(game: &mut Game) {
    if is_key_pressed(KeyCode::Down) {
        game.menu.main_sel = (game.menu.main_sel + 1) % MAIN_ENTRIES.len();
    }
    if is_key_pressed(KeyCode::Up) {
        game.menu.main_sel = (game.menu.main_sel + MAIN_ENTRIES.len() - 1) % MAIN_ENTRIES.len();
    }

    if is_key_pressed(KeyCode::Enter) {
        match game.menu.main_sel {
            0 => game.restart_run(),
            1 => {
                game.menu.screen = MenuScreen::Options;
                game.menu.options_sel = 0;
            }
            _ => std::process::exit(0),
        }
    }
    if is_key_pressed(KeyCode::Escape) {
        std::process::exit(0);
    }

    // Title
    let cx = screen_width() / 2.;
    draw_text(
        "PLATFORMER",
        cx - text_width("PLATFORMER", 64) / 2.,
        screen_height() * 0.28,
        64.,
        WHITE,
    );
    draw_text(
        "a 16-bit style demo",
        cx - text_width("a 16-bit style demo", 24) / 2.,
        screen_height() * 0.28 + 34.,
        24.,
        Color::new(0.6, 0.6, 0.7, 1.0),
    );

    // Entries
    let base_y = screen_height() * 0.5;
    for (i, entry) in MAIN_ENTRIES.iter().enumerate() {
        let selected = i == game.menu.main_sel;
        let color = if selected { YELLOW } else { WHITE };
        let prefix = if selected { "> " } else { "  " };
        let text = format!("{prefix}{entry}");
        draw_text(
            &text,
            cx - text_width(&text, 32) / 2.,
            base_y + i as f32 * 44.,
            32.,
            color,
        );
    }

    draw_text(
        "Arrows: navigate   Enter: select   Esc: quit",
        10.,
        screen_height() - 54.,
        18.,
        Color::new(0.5, 0.5, 0.6, 1.0),
    );
}

/// Options screen: rebind the four actions, toggle fullscreen, reset
/// defaults, go back.
fn run_options(game: &mut Game) {
    // ESC cancels a rebinding, otherwise goes back to the main menu.
    if is_key_pressed(KeyCode::Escape) {
        if game.menu.remapping.is_some() {
            game.menu.remapping = None;
        } else {
            game.menu.screen = MenuScreen::Main;
        }
        return;
    }

    // Rebinding in progress: capture the next key pressed.
    if let Some(action) = game.menu.remapping {
        if let Some(key) = get_keys_pressed().into_iter().find(|k| *k != KeyCode::Escape) {
            ACTION_NAMES[action].2(&mut game.controls, key);
            game.menu.remapping = None;
        }
        return;
    }

    let entry_count = ACTION_NAMES.len() + 3; // actions + reset + fullscreen + back
    if is_key_pressed(KeyCode::Down) {
        game.menu.options_sel = (game.menu.options_sel + 1) % entry_count;
    }
    if is_key_pressed(KeyCode::Up) {
        game.menu.options_sel = (game.menu.options_sel + entry_count - 1) % entry_count;
    }

    if is_key_pressed(KeyCode::Enter) {
        let sel = game.menu.options_sel;
        if sel < ACTION_NAMES.len() {
            game.menu.remapping = Some(sel);
        } else if sel == ACTION_NAMES.len() {
            game.controls = Default::default();
        } else if sel == ACTION_NAMES.len() + 1 {
            game.menu.fullscreen = !game.menu.fullscreen;
            set_fullscreen(game.menu.fullscreen);
        } else {
            game.menu.screen = MenuScreen::Main;
        }
    }

    // Title
    let cx = screen_width() / 2.;
    draw_text(
        "OPTIONS",
        cx - text_width("OPTIONS", 48) / 2.,
        screen_height() * 0.14,
        48.,
        WHITE,
    );

    // Action bindings
    let base_y = screen_height() * 0.28;
    for (i, (name, getter, _)) in ACTION_NAMES.iter().enumerate() {
        let selected = i == game.menu.options_sel;
        let color = if selected { YELLOW } else { WHITE };
        let prefix = if selected { "> " } else { "  " };
        let text = format!("{prefix}{name}: {}", key_name(getter(&game.controls)));
        draw_text(
            &text,
            cx - text_width(&text, 26) / 2.,
            base_y + i as f32 * 36.,
            26.,
            color,
        );
    }

    // Other entries
    let fs_label = if game.menu.fullscreen { "On" } else { "Off" };
    let others = [
        "Restore default controls".to_string(),
        format!("Fullscreen: {fs_label}"),
        "Back".to_string(),
    ];
    let others_y = base_y + ACTION_NAMES.len() as f32 * 36. + 24.;
    for (j, entry) in others.iter().enumerate() {
        let i = ACTION_NAMES.len() + j;
        let selected = i == game.menu.options_sel;
        let color = if selected { YELLOW } else { WHITE };
        let prefix = if selected { "> " } else { "  " };
        let text = format!("{prefix}{entry}");
        draw_text(
            &text,
            cx - text_width(&text, 26) / 2.,
            others_y + j as f32 * 36.,
            26.,
            color,
        );
    }

    // Rebinding prompt
    if game.menu.remapping.is_some() {
        let action = game.menu.remapping.unwrap();
        let prompt = format!("Press a key for \"{}\"... (Esc cancels)", ACTION_NAMES[action].0);
        draw_text(
            &prompt,
            cx - text_width(&prompt, 24) / 2.,
            screen_height() - 70.,
            24.,
            YELLOW,
        );
    } else {
        draw_text(
            "Enter: select   Esc: back",
            10.,
            screen_height() - 54.,
            18.,
            Color::new(0.5, 0.5, 0.6, 1.0),
        );
    }
}

/// Shared menu background: a grass-and-dirt ground strip at the bottom.
fn draw_menu_background() {
    draw_rectangle(
        0.,
        screen_height() - 40.,
        screen_width(),
        40.,
        Color::new(0.23, 0.48, 0.22, 1.0),
    );
    draw_rectangle(
        0.,
        screen_height() - 28.,
        screen_width(),
        28.,
        Color::new(0.40, 0.25, 0.14, 1.0),
    );
}