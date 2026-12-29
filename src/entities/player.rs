//! Player Module
//!
//! This module defines the player's behavior and properties.

use crate::core::constants::{
    BLOCK_OFFSET, DEBUG_PLAYER_RECT, GRAVITY, INVINCIBILITY_DURATION, JUMP_FORCE, PLAYER_SIZE,
    PLAYER_SPEED, CUBE_THROW_SPEED,
};
use crate::core::controls::ControlScheme;
use crate::entities::block::{Block, BlockState};
use crate::entities::cube::{Cube, CubeState};
use macroquad::prelude::*;

/// Represents the different states the player can be in.
#[derive(PartialEq)]
pub enum PlayerState {
    Idle,
    Run,
    Jump,
    Fall,
}

/// Represents the object a player is holding.
#[derive(PartialEq)]
pub enum HeldObject {
    Cube(usize),
    Block(usize),
}

/// Represents the player character in the game.
pub struct Player {
    pub position: Vec2,
    pub size: Vec2,
    pub velocity: Vec2,
    pub on_ground: bool,
    pub state: PlayerState,
    pub facing_right: bool,
    pub held_object: Option<HeldObject>,
    /// Remaining invincibility time after a respawn, in seconds. 0 = vulnerable.
    pub invincibility_timer: f32,
}

impl Player {
    /// Creates a new player instance spawning at the given position.
    pub fn new(spawn: Vec2) -> Self {
        Self {
            position: spawn,
            size: vec2(PLAYER_SIZE, PLAYER_SIZE),
            velocity: Vec2::new(0., 0.),
            on_ground: false,
            state: PlayerState::Idle,
            facing_right: true,
            held_object: None,
            invincibility_timer: 0.0,
        }
    }

    /// Returns the player's bounding box as a `Rect`.
    pub fn rect(&self) -> Rect {
        Rect::new(self.position.x, self.position.y, self.size.x, self.size.y)
    }

    /// True while the player cannot be killed (right after a respawn).
    pub fn invincible(&self) -> bool {
        self.invincibility_timer > 0.0
    }

    /// Resawns the player at the given position with a short invincibility window.
    pub fn respawn(&mut self, spawn: Vec2) {
        self.position = spawn;
        self.velocity = Vec2::ZERO;
        self.on_ground = false;
        self.held_object = None;
        self.invincibility_timer = INVINCIBILITY_DURATION;
    }

    /// Updates the player's state, including position, velocity, and state,
    /// based on the configured controls and physics.
    pub fn update(&mut self, dt: f32, controls: &ControlScheme) {
        // Tick down the post-respawn invincibility window.
        self.invincibility_timer = (self.invincibility_timer - dt).max(0.0);

        // Apply gravity
        self.velocity.y += GRAVITY * dt;

        // Handle input (user-configurable key bindings)
        if is_key_down(controls.right) {
            self.velocity.x = PLAYER_SPEED;
            self.facing_right = true;
        } else if is_key_down(controls.left) {
            self.velocity.x = -PLAYER_SPEED;
            self.facing_right = false;
        } else {
            self.velocity.x = 0.;
        }

        if is_key_pressed(controls.jump) && self.on_ground {
            self.velocity.y = -JUMP_FORCE;
            self.on_ground = false;
        }

        // Update position
        self.position += self.velocity * dt;

        // Update state
        if self.on_ground {
            if self.velocity.x.abs() > 0.1 {
                self.state = PlayerState::Run;
            } else {
                self.state = PlayerState::Idle;
            }
        } else {
            if self.velocity.y < 0. {
                self.state = PlayerState::Jump;
            } else {
                self.state = PlayerState::Fall;
            }
        }
    }

    /// Draws the player on the screen, blinking while invincible.
    pub fn draw(&self) {
        // Blink: skip drawing on alternating 100 ms ticks during invincibility.
        if self.invincible() && ((self.invincibility_timer * 10.0) as u32) % 2 == 1 {
            return;
        }
        // Animated frames per state. The sprite is drawn **2× the rectangle**
        // (50×100 world, 1:2 ratio) anchored on the rectangle's bottom edge:
        // the knight clearly dominates the baddies (40×40) with its head
        // above the hitbox (game-dev decision; the physics rectangle stays
        // the original 50×50). The trimmed content bbox is stretched into
        // that box.
        let assets = crate::render::assets::assets();
        let rect = self.rect();
        let sprite_w = rect.w;
        let sprite_h = rect.h * 2.;
        let dest = Rect::new(rect.x, rect.bottom() - sprite_h, sprite_w, sprite_h);
        let now = get_time() as f32;
        match self.state {
            PlayerState::Idle => assets.draw_strip_frame(
                &assets.idle,
                crate::render::assets::PLAYER_IDLE,
                (now * 4.0) as usize,
                dest,
                !self.facing_right,
                crate::render::assets::PLAYER_IDLE_TRIM
                    [(now * 4.0) as usize % crate::render::assets::PLAYER_IDLE.0],
            ),
            PlayerState::Run => assets.draw_strip_frame(
                &assets.run,
                crate::render::assets::PLAYER_RUN,
                (now * 10.0) as usize,
                dest,
                !self.facing_right,
                crate::render::assets::PLAYER_RUN_TRIM
                    [(now * 10.0) as usize % crate::render::assets::PLAYER_RUN.0],
            ),
            PlayerState::Jump | PlayerState::Fall => assets.draw_strip_frame(
                &assets.jump,
                crate::render::assets::PLAYER_JUMP,
                0,
                dest,
                !self.facing_right,
                crate::render::assets::PLAYER_JUMP_TRIM,
            ),
        }

        // Debug overlay: the initial rectangle (red) and the sprite box
        // (yellow), so the alignment can be inspected in game.
        if DEBUG_PLAYER_RECT {
            draw_debug_box(rect, 2.0, RED);
            draw_debug_box(dest, 1.0, YELLOW);
        }
    }

    /// Handles player interactions with cubes and blocks (grabbing, dropping,
    /// throwing), using the configured interact key.
    pub fn process_interactions(
        &mut self,
        cubes: &mut [Cube],
        blocks: &mut [Block],
        controls: &ControlScheme,
    ) {
        let space_pressed = is_key_pressed(controls.interact);

        match self.held_object {
            Some(HeldObject::Cube(idx)) => {
                let cube = &mut cubes[idx];
                if space_pressed {
                    cube.state = CubeState::Thrown;
                    cube.on_ground = false;
                    let dir = if self.facing_right { 1.0 } else { -1.0 };
                    cube.velocity = self.velocity + vec2(dir, -1.0).normalize() * CUBE_THROW_SPEED;
                    self.held_object = None;
                } else {
                    // Keep cube hooked to player
                    cube.position.y = self.position.y;
                    cube.position.x = if self.facing_right {
                        self.position.x + self.size.x
                    } else {
                        self.position.x - cube.size.x
                    };
                }
            }
            Some(HeldObject::Block(idx)) => {
                let block = &mut blocks[idx];
                if space_pressed {
                    block.state = BlockState::Idle;
                    block.on_ground = false;
                    self.held_object = None;
                } else {
                    // Keep block hooked to player
                    block.position.y = self.position.y - BLOCK_OFFSET;
                    block.position.x = if self.facing_right {
                        self.position.x + self.size.x
                    } else {
                        self.position.x - block.size.x
                    };
                }
            }
            None => {
                // Try to grab an object
                if space_pressed {
                    let player_rect = self.rect();
                    // Prioritize grabbing cubes
                    for (i, cube) in cubes.iter_mut().enumerate() {
                        if cube.state == CubeState::Idle && player_rect.overlaps(&cube.rect()) {
                            cube.state = CubeState::Hooked;
                            cube.velocity = Vec2::ZERO;
                            self.held_object = Some(HeldObject::Cube(i));
                            return; // Exit after grabbing one object
                        }
                    }
                    // If no cube was grabbed, try to grab a block
                    for (i, block) in blocks.iter_mut().enumerate() {
                        // Player cannot grab a block they are standing on.
                        let player_is_on_block = self.on_ground
                            && self.rect().bottom() >= block.rect().top()
                            && self.rect().bottom() <= block.rect().top() + 1.0
                            // Tolerance
                            && player_rect.overlaps(&block.rect());

                        if !player_is_on_block
                            && block.state == BlockState::Idle
                            && player_rect.overlaps(&block.rect())
                        {
                            block.state = BlockState::Hooked;
                            block.velocity = Vec2::ZERO;
                            self.held_object = Some(HeldObject::Block(i));
                            return;
                        }
                    }
                }
            }
        }
    }
}
/// Draws a rectangle outline with four thin filled rectangles (reliable
/// under the game camera, unlike draw_rectangle_lines here).
fn draw_debug_box(r: Rect, thickness: f32, color: Color) {
    draw_rectangle(r.x, r.y, r.w, thickness, color); // top
    draw_rectangle(r.x, r.bottom() - thickness, r.w, thickness, color); // bottom
    draw_rectangle(r.x, r.y, thickness, r.h, color); // left
    draw_rectangle(r.right() - thickness, r.y, thickness, r.h, color); // right
}
