//! Cube module
//!
//! This module defines the explosive cubes that appear in the game world.
//! A cube is disarmed (blue) when idle, armed when picked up (yellow) and
//! armed + lethal on contact while thrown (red). It becomes blue again once
//! it lands, ready to be used again.

use crate::core::constants::{
    CUBE_HOOKED_COLOR, CUBE_IDLE_COLOR, CUBE_SIZE, CUBE_THROWN_COLOR, GRAVITY,
};
use macroquad::prelude::*;

/// Represents the state of an explosive cube.
#[derive(PartialEq)]
pub enum CubeState {
    /// On the ground: disarmed (blue), can be picked up again.
    Idle,
    /// Carried by a character: armed (yellow), harmless until thrown.
    Hooked,
    /// In flight: armed and lethal (red), kills whoever it touches.
    Thrown,
}

/// Represents an explosive cube in the game world.
pub struct Cube {
    pub position: Vec2,
    pub size: Vec2,
    pub velocity: Vec2,
    pub on_ground: bool,
    pub state: CubeState,
}

impl Cube {
    /// Creates a new cube at a specific position.
    pub fn new(pos: Vec2) -> Self {
        Self {
            position: pos,
            size: vec2(CUBE_SIZE, CUBE_SIZE),
            velocity: Vec2::ZERO,
            on_ground: false,
            state: CubeState::Idle,
        }
    }

    /// Returns the cube's bounding box as a `Rect`.
    pub fn rect(&self) -> Rect {
        Rect::new(self.position.x, self.position.y, self.size.x, self.size.y)
    }

    /// Updates the cube's state, applying gravity only if it's not on the ground.
    pub fn update(&mut self, dt: f32) {
        if !self.on_ground {
            self.velocity.y += GRAVITY * dt;
            self.position += self.velocity * dt;
        }
    }

    /// Draws the cube on the screen (colour = state: blue / yellow / red).
    pub fn draw(&self) {
        let color = match self.state {
            CubeState::Idle => CUBE_IDLE_COLOR,
            CubeState::Hooked => CUBE_HOOKED_COLOR,
            CubeState::Thrown => CUBE_THROWN_COLOR,
        };
        draw_rectangle(
            self.position.x,
            self.position.y,
            self.size.x,
            self.size.y,
            color,
        );
    }
}