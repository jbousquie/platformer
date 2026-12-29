//! Baddies Module
//!
//! This module defines the baddie's behavior and properties.

use crate::core::constants::{
    BADDIE_ELEVATION_DROP_CHANCE, BADDIE_ELEVATION_SINE_AMPLITUDE,
    BADDIE_ELEVATION_SINE_FREQUENCY, BADDIE_ELEVATION_SPEED, BADDIE_ELEVATION_THRESHOLD,
    BADDIE_JUMP_CHANCE, BADDIE_JUMP_FORCE, BADDIE_SIZE, BADDIE_SPEED, GRAVITY,
    CUBE_THROW_OFFSET, CUBE_THROW_SPEED,
};
use crate::entities::cube::{Cube, CubeState};
use ::rand::{rng, RngExt};
use macroquad::prelude::*;

/// Represents the different states a baddie can be in.
#[derive(PartialEq)]
pub enum BaddieState {
    Idle,
    Run,
    Jump,
    Fall,
    Grab,
    Elevation,
}

/// Represents a baddie character in the game.
pub struct Baddie {
    pub position: Vec2,
    pub size: Vec2,
    pub velocity: Vec2,
    pub on_ground: bool,
    pub state: BaddieState,
    pub facing_right: bool,
    pub on_ground_frames: u32,
    pub elevation_x_axis: f32,
    pub elevation_time: f32,
    pub grabbed_block_id: Option<usize>,
    pub held_cube_id: Option<usize>,
    pub block_grab_timer: f32,
    pub cube_hold_timer: f32,
}

impl Baddie {
    /// Creates a new baddie instance at a given position.
    pub fn new(pos: Vec2) -> Self {
        Self {
            position: pos,
            size: vec2(BADDIE_SIZE, BADDIE_SIZE),
            velocity: vec2(BADDIE_SPEED, 0.),
            on_ground: false,
            state: BaddieState::Run,
            facing_right: rng().random_bool(0.5),
            on_ground_frames: 0,
            elevation_x_axis: 0.0,
            elevation_time: 0.0,
            grabbed_block_id: None,
            held_cube_id: None,
            block_grab_timer: 0.0,
            cube_hold_timer: 0.0,
        }
    }

    /// Returns the baddie's bounding box as a `Rect`.
    pub fn rect(&self) -> Rect {
        Rect::new(self.position.x, self.position.y, self.size.x, self.size.y)
    }

    /// Updates the baddie's state, including position, velocity, and state, based on physics.
    pub fn update(&mut self, dt: f32) {
        // Apply gravity to all states except Elevation
        if self.state != BaddieState::Elevation {
            self.velocity.y += GRAVITY * dt;
        }

        if self.state == BaddieState::Elevation {
            self.velocity.y = BADDIE_ELEVATION_SPEED;
            self.velocity.x = 0.0;
            self.elevation_time += dt;
            self.position.x = self.elevation_x_axis
                + (self.elevation_time * BADDIE_ELEVATION_SINE_FREQUENCY).sin()
                    * BADDIE_ELEVATION_SINE_AMPLITUDE;

            if self.grabbed_block_id.is_some() || self.held_cube_id.is_some() {
                if rng().random_range(0.0..1.0) < BADDIE_ELEVATION_DROP_CHANCE {
                    self.drop_held_object();
                }
            }
        } else if self.state == BaddieState::Grab {
            self.velocity.x = if self.facing_right {
                BADDIE_SPEED
            } else {
                -BADDIE_SPEED
            };
            self.block_grab_timer -= dt;
            if self.block_grab_timer <= 0.0 {
                self.grabbed_block_id = None;
                self.change_direction();
                self.state = BaddieState::Idle;
            }
        } else {
            // Set horizontal velocity based on direction
            self.velocity.x = if self.facing_right {
                BADDIE_SPEED
            } else {
                -BADDIE_SPEED
            };

            // Randomly jump if on the ground
            if self.on_ground && rng().random_range(0.0..1.0) < BADDIE_JUMP_CHANCE {
                self.velocity.y = -BADDIE_JUMP_FORCE;
                self.on_ground = false;
            }
        }

        if self.held_cube_id.is_some() {
            self.cube_hold_timer -= dt;
        }

        // Update position
        self.position += self.velocity * dt;

        // Update state
        if self.on_ground {
            self.on_ground_frames += 1;
            if self.velocity.x.abs() > 0.1 {
                if self.state != BaddieState::Grab {
                    self.state = BaddieState::Run;
                }
            } else {
                if self.state != BaddieState::Grab {
                    self.state = BaddieState::Idle;
                }
            }
        } else {
            self.on_ground_frames = 0;
            if self.state != BaddieState::Elevation && self.state != BaddieState::Grab {
                if self.velocity.y < 0. {
                    self.state = BaddieState::Jump;
                } else {
                    self.state = BaddieState::Fall;
                }
            }
        }

        if self.on_ground_frames > BADDIE_ELEVATION_THRESHOLD {
            self.state = BaddieState::Elevation;
            self.elevation_x_axis = self.position.x;
            self.on_ground_frames = 0;
        }
    }

    /// Draws the baddie on the screen.
    pub fn draw(&self) {
        let frame = match self.state {
            BaddieState::Idle | BaddieState::Grab => "baddie_idle0".to_string(),
            BaddieState::Run => crate::render::sprites::anim("baddie_run", 2, 8.0),
            BaddieState::Jump | BaddieState::Fall | BaddieState::Elevation => {
                "baddie_jump".to_string()
            }
        };
        crate::render::sprites::atlas().draw(
            &frame,
            self.position,
            self.size,
            !self.facing_right,
        );
    }

    pub fn drop_held_object(&mut self) {
        if self.grabbed_block_id.is_some() {
            self.grabbed_block_id = None;
        }
        if self.held_cube_id.is_some() {
            self.held_cube_id = None;
        }
    }

    /// Reverses the baddie's horizontal direction.
    pub fn change_direction(&mut self) {
        self.facing_right = !self.facing_right;
    }

    /// Handles baddie interactions with cubes (grabbing, throwing).
    pub fn process_interactions(&mut self, cubes: &mut [Cube], player_pos: Vec2) {
        if let Some(cube_id) = self.held_cube_id {
            // First, ensure the cube ID is valid. If not, the cube has been removed,
            // so the baddie should drop its reference to it.
            if cube_id >= cubes.len() {
                self.held_cube_id = None;
                return;
            }

            // Check if the hold timer has elapsed.
            if self.cube_hold_timer <= 0.0 {
                // If the timer is up, check if the baddie is facing the player.
                let player_is_to_right = player_pos.x > self.position.x;
                let baddie_is_facing_player = self.facing_right == player_is_to_right;

                if baddie_is_facing_player {
                    // If both conditions are met, throw the cube.
                    let cube = &mut cubes[cube_id];
                    cube.state = CubeState::Thrown;
                    cube.on_ground = false;
                    let dir = if self.facing_right { 1.0 } else { -1.0 };
                    cube.velocity = self.velocity + vec2(dir, -1.0).normalize() * CUBE_THROW_SPEED;

                    // Offset the cube's starting position to avoid immediate self-collision
                    if self.facing_right {
                        cube.position.x = self.rect().right() + CUBE_THROW_OFFSET;
                    } else {
                        cube.position.x = self.rect().left() - cube.size.x - CUBE_THROW_OFFSET;
                    }

                    self.held_cube_id = None;
                    return; // Exit early, as the cube has been thrown.
                }
            }

            // If the cube wasn't thrown (either because the timer isn't up or the
            // baddie isn't facing the player), keep it hooked.
            let cube = &mut cubes[cube_id];
            cube.position.y = self.position.y;
            cube.position.x = if self.facing_right {
                self.position.x + self.size.x
            } else {
                self.position.x - cube.size.x
            };
        }
    }
}