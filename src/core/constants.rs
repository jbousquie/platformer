//! Constants Module
//!
//! This module contains constants used throughout the game.

use macroquad::prelude::Color;

// --- Tiles and entity sizes ---
/// Edge length of one tile, in world units. All level geometry is built from
/// this grid; entity sizes are multiples/fractions of it.
pub const TILE_SIZE: f32 = 32.;
/// Player collision box (a bit wider than one tile, two tiles tall-ish).
pub const PLAYER_SIZE: f32 = 50.;
pub const PLAYER_SPEED: f32 = 500.;
pub const JUMP_FORCE: f32 = 600.;
pub const GRAVITY: f32 = 1000.;
/// Movable blocks are two-by-two tiles.
pub const BLOCK_SIZE: f32 = TILE_SIZE * 2.;
/// Collectible keys are one-and-a-half tiles.
pub const KEY_SIZE: f32 = TILE_SIZE * 1.5;
/// Offset of a block held above a character's head.
pub const BLOCK_OFFSET: f32 = 20.;
/// The small distance to offset a held block from the baddy to prevent immediate self-collision.
pub const HELD_BLOCK_OFFSET: f32 = 1.0;
pub const BADDIE_SIZE: f32 = PLAYER_SIZE * 0.8;
pub const BADDIE_SPEED: f32 = 200.;
pub const BADDIE_JUMP_FORCE: f32 = 600.;
pub const BADDIE_JUMP_CHANCE: f32 = 0.005; // Roughly once every 20 seconds at 60fps
pub const BADDIE_ELEVATION_THRESHOLD: u32 = 2000;
pub const BADDIE_ELEVATION_SPEED: f32 = -150.0;
pub const BADDIE_ELEVATION_SINE_AMPLITUDE: f32 = 40.0;
pub const BADDIE_ELEVATION_SINE_FREQUENCY: f32 = 4.0;
pub const BADDIE_ELEVATION_DROP_CHANCE: f32 = 0.001; // 0.1% chance per frame
pub const BADDIE_GRAB_CHANCE: f32 = 0.05;
pub const BADDIE_MIN_GRAB_DURATION: f32 = 3.0;
pub const BADDIE_MAX_GRAB_DURATION: f32 = 10.0;
pub const BADDIE_MIN_CUBE_HOLD_DURATION: f32 = 1.0;
pub const BADDIE_MAX_CUBE_HOLD_DURATION: f32 = 8.0;
pub const BADDIE_GRAB_CUBE_CHANCE: f32 = 0.6;
pub const CUBE_SIZE: f32 = 25.0;
pub const CUBE_THROW_SPEED: f32 = 600.0;
/// The small distance to offset a thrown cube from the thrower to prevent immediate self-collision.
pub const CUBE_THROW_OFFSET: f32 = 1.0;
pub const CUBE_BOUNCE_ENERGY_LOSS: f32 = 0.7;
pub const CUBE_MIN_BOUNCE_SPEED: f32 = 60.0;

// --- Camera ---
pub const SCREEN_QUARTER_WIDTH_FACTOR: f32 = 0.25;
pub const SCREEN_QUARTER_HEIGHT_FACTOR: f32 = 0.25;

// --- Door, lives and scoring
/// Square size of the exit door.
pub const DOOR_SIZE: f32 = PLAYER_SIZE * 1.6;
/// Number of lives the player starts with.
pub const START_LIVES: u32 = 3;
/// Duration of the invincibility window after a respawn, in seconds.
pub const INVINCIBILITY_DURATION: f32 = 2.0;
/// Points awarded for collecting one key.
pub const SCORE_PER_KEY: u32 = 100;
/// Points awarded for eliminating one baddie.
pub const SCORE_PER_BADDIE: u32 = 50;
/// Points awarded for completing one level.
pub const SCORE_PER_LEVEL: u32 = 500;

// --- Colors (UI and legacy drawing)
pub const PLAYER_COLOR: Color = Color::new(1.0, 1.0, 1.0, 1.0); // WHITE
pub const BADDIE_COLOR: Color = Color::new(0.5, 0.5, 1.0, 1.0); // Light Blue
pub const BACKGROUND_COLOR: Color = Color::new(0.09, 0.1, 0.16, 1.0); // dark night blue
pub const CUBE_IDLE_COLOR: Color = Color::new(0.0, 0.0, 1.0, 1.0); // BLUE
pub const CUBE_HOOKED_COLOR: Color = Color::new(1.0, 1.0, 0.0, 1.0); // YELLOW
pub const CUBE_THROWN_COLOR: Color = Color::new(1.0, 0.0, 0.0, 1.0); // RED
pub const KEY_COLOR: Color = Color::new(0.5, 1.0, 0.5, 1.0); // Light Green
pub const DOOR_COLOR: Color = Color::new(0.8, 0.2, 1.0, 1.0); // Purple