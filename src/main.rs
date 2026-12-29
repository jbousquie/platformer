//! Main Module
//!
//! This is the entry point of the platformer game.

mod core;
mod entities;
mod render;
mod systems;
mod ui;
mod world;

/// Configures the game window.
fn window_conf() -> macroquad::prelude::Conf {
    macroquad::prelude::Conf {
        window_title: "Platformer".to_owned(),
        fullscreen: false,
        ..Default::default()
    }
}

/// The entry point of the application.
#[macroquad::main(window_conf)]
async fn main() {
    core::game::run().await;
}