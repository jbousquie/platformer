//! Constants Module
//!
//! This module contains constants used throughout the game.

use macroquad::prelude::Color;

pub const PLAYER_SIZE: f32 = 50.;
pub const PLAYER_SPEED: f32 = 500.;
pub const JUMP_FORCE: f32 = 600.;
pub const GRAVITY: f32 = 1000.;
pub const PLAYER_SPAWN_X: f32 = 100.0;
pub const PLAYER_SAFE_ZONE_MULTIPLIER: f32 = 3.0;
pub const SCREEN_QUARTER_WIDTH_FACTOR: f32 = 0.25;
pub const SCREEN_QUARTER_HEIGHT_FACTOR: f32 = 0.25;
pub const GROUND_HEIGHT: f32 = 50.;
pub const CEILING_HEIGHT: f32 = 50.;
pub const WALL_WIDTH: f32 = 50.;
pub const CUBE_SIZE: f32 = 25.0;
pub const CUBE_THROW_SPEED: f32 = 600.0;
/// The small distance to offset a thrown cube from the thrower to prevent immediate self-collision.
pub const CUBE_THROW_OFFSET: f32 = 1.0;
pub const CUBE_BOUNCE_ENERGY_LOSS: f32 = 0.7;
pub const CUBE_MIN_BOUNCE_SPEED: f32 = 60.0;
pub const BLOCK_SIZE: f32 = PLAYER_SIZE * 1.2;
pub const BLOCK_OFFSET: f32 = 20.;
/// The small distance to offset a held block from the baddy to prevent immediate self-collision.
pub const HELD_BLOCK_OFFSET: f32 = 1.0;
/// Baddie square size. Game-dev decision: enlarged from the original
/// 0.8× (40) to full player size (50) — the baddies should read as nearly
/// as big as a movable block (60).
pub const BADDIE_SIZE: f32 = PLAYER_SIZE;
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
/// Duration of the baddie death animation (robot wreck frames), in seconds;
/// the corpse is removed when it elapses.
pub const BADDIE_DEATH_DURATION: f32 = 0.7;
/// Sprite draw magnification over the baddie rectangle (game-dev decision:
/// the robot must look nearly as big as a movable block — 50×1.3 = 65 world,
/// a touch above the 60 block). Bottom-anchored like the player sprite so
/// the feet stay on the ground.
pub const BADDIE_SPRITE_SCALE: f32 = 1.3;
/// Vertical lift of the sprite over its rectangle, in world px (game-dev:
/// the thin legs blended into the grass cap; 4 world px ≈ 2 screen px at
/// the game camera scale lifts them clear of the grass line).
pub const BADDIE_SPRITE_LIFT: f32 = 4.0;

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

/// Debug visualization (game-dev request): draw the player's initial
/// rectangle (red) and the sprite draw box (yellow) over the player, so the
/// sprite/rectangle alignment can be inspected in game. Set to `true` to
/// re-enable the overlay.
pub const DEBUG_PLAYER_RECT: bool = false;

// --- Colors
pub const BACKGROUND_COLOR: Color = Color::new(0.0, 0.0, 0.0, 1.0); // BLACK
pub const CUBE_IDLE_COLOR: Color = Color::new(0.0, 0.0, 1.0, 1.0); // BLUE
pub const CUBE_HOOKED_COLOR: Color = Color::new(1.0, 1.0, 0.0, 1.0); // YELLOW
pub const CUBE_THROWN_COLOR: Color = Color::new(1.0, 0.0, 0.0, 1.0); // RED
pub const KEY_COLOR: Color = Color::new(0.5, 1.0, 0.5, 1.0); // Light Green
pub const DOOR_COLOR: Color = Color::new(0.8, 0.2, 1.0, 1.0); // Purple