//! Game Module
//!
//! This module contains the main game loop, the global game state and the
//! game flow: menu, level transitions, respawn and scoring.

use std::time::Instant;

use macroquad::prelude::*;

use crate::core::constants::{
    BACKGROUND_COLOR, BLOCK_OFFSET, BADDIE_DEATH_DURATION, GROUND_HEIGHT, HELD_BLOCK_OFFSET,
    PLAYER_SIZE, PLAYER_SPAWN_X, SCORE_PER_BADDIE, SCORE_PER_KEY, SCORE_PER_LEVEL, START_LIVES,
};
use crate::core::controls::ControlScheme;
use crate::core::states::GameState;
use crate::entities::baddie::{Baddie, BaddieState};
use crate::entities::block::BlockState;
use crate::entities::cube::CubeState;
use crate::entities::player::{HeldObject, Player};
use crate::systems::{lethality, physics};
use crate::ui::gui::{Gui, HudInfo};
use crate::world::camera::Camera;
use crate::world::level::Level;
use crate::world::level_defs::{LevelDef, LEVEL_DIR, load_levels};
use ::rand::{rng, RngExt};

/// Number of frames between two console FPS logs.
const FPS_LOG_INTERVAL_FRAMES: u32 = 1000;

/// Represents the main game state.
pub struct Game {
    pub gamestate: GameState,
    pub player: Player,
    pub level: Level,
    pub camera: Camera,
    pub baddies: Vec<Baddie>,
    pub gui: Gui,
    /// Current score (keys, baddie kills, level completions).
    pub score: u32,
    /// Remaining lives; reaching 0 triggers the game over screen.
    pub lives: u32,
    /// Index of the current level in [`Game::levels`].
    pub level_index: usize,
    /// All levels, loaded from [`LEVEL_DIR`] at startup (filename order).
    pub levels: Vec<LevelDef>,
    /// User-configurable key bindings.
    pub controls: ControlScheme,
    /// Persistent menu UI state (screen, selections, rebinding).
    pub menu: crate::ui::menu::MenuUi,
    /// Time spent on the current full-screen state (game over / victory),
    /// in seconds; drives their animations. Reset on transition.
    pub screen_time: f32,
    /// World position of the player's last death (game over animation).
    pub last_death_pos: Vec2,
}

impl Game {
    /// Creates a new game instance: loads the level files, resets score and
    /// lives, builds the first level.
    pub fn new() -> Self {
        let levels = load_levels(LEVEL_DIR);
        let mut game = Self {
            gamestate: GameState::Menu,
            // Placeholder values, replaced by `build_current_level` below.
            player: Player::new(Vec2::ZERO),
            level: Level::new(&levels[0]),
            camera: Camera::new(0., 0.),
            baddies: Vec::new(),
            gui: Gui::new(),
            score: 0,
            lives: START_LIVES,
            level_index: 0,
            levels,
            controls: ControlScheme::default(),
            menu: crate::ui::menu::MenuUi::default(),
            screen_time: 0.,
            last_death_pos: Vec2::ZERO,
        };
        game.build_current_level();
        game
    }

    /// Runs the main game loop.
    async fn run(&mut self) {
        let mut frame_count = 0;
        let mut last_log_time = Instant::now();

        loop {
            let dt = get_frame_time();
            // Poll the gamepad once per frame in every state (the back
            // button is the ESC equivalent); drains stale presses.
            let gamepad_back = crate::core::gamepad::poll();

            match self.gamestate {
                GameState::Menu => {
                    crate::ui::menu::run_menu(self);
                }
                GameState::Playing => {
                    // ESC (or the gamepad back button) abandons the level
                    // and returns to the menu (game-dev request).
                    if is_key_pressed(KeyCode::Escape) || gamepad_back {
                        self.go_to_menu();
                    } else {
                        self.update_playing(dt);
                        self.draw_playing();
                    }
                }
                GameState::GameOver => {
                    crate::ui::game_over::run_game_over(self, dt);
                }
                GameState::Victory => {
                    crate::ui::victory::run_victory(self, dt);
                }
            }

            // Log FPS
            frame_count += 1;
            if frame_count >= FPS_LOG_INTERVAL_FRAMES {
                let elapsed_time = last_log_time.elapsed().as_secs_f32();
                let fps = frame_count as f32 / elapsed_time;
                println!("Average FPS over last {} frames: {:.2}", frame_count, fps);
                frame_count = 0;
                last_log_time = Instant::now();
            }

            next_frame().await
        }
    }

    /// Builds the runtime world (level, player, camera, baddies) for the
    /// current [`level_index`], keeping score and lives untouched.
    fn build_current_level(&mut self) {
        let def = &self.levels[self.level_index];
        let level = Level::new(def);
        let spawn = self.spawn_position_for(&level);

        let mut baddies = Vec::new();
        for _ in 0..def.baddie_count {
            let x = rng().random_range(0.0..level.width);
            let y = level.height / 2.0;
            baddies.push(Baddie::new(vec2(x, y)));
        }

        self.level = level;
        self.player = Player::new(spawn);
        self.camera = Camera::new(self.level.width, self.level.height);
        self.baddies = baddies;
    }

    /// Spawn position of the player on a freshly built level.
    fn spawn_position_for(&self, level: &Level) -> Vec2 {
        vec2(PLAYER_SPAWN_X, level.height - GROUND_HEIGHT - PLAYER_SIZE)
    }

    /// Starts a fresh run (score, lives, first level) from the menu or after
    /// a game over / victory. Keeps the level files and the controls.
    pub fn restart_run(&mut self) {
        self.score = 0;
        self.lives = START_LIVES;
        self.level_index = 0;
        self.build_current_level();
        self.gamestate = GameState::Playing;
    }

    /// Returns to the title menu (the current run is abandoned).
    pub fn go_to_menu(&mut self) {
        self.menu.screen = crate::ui::menu::MenuScreen::Main;
        self.menu.remapping = None;
        self.gamestate = GameState::Menu;
    }

    /// Advances to the next level, or to victory if the registry is exhausted.
    pub fn start_next_level(&mut self) {
        self.score += SCORE_PER_LEVEL;
        if self.level_index + 1 >= self.levels.len() {
            self.screen_time = 0.;
            self.gamestate = GameState::Victory;
        } else {
            self.level_index += 1;
            self.build_current_level();
        }
    }

    /// Handles the player's death: respawn with a life lost if any remain,
    /// otherwise the game over screen.
    pub fn respawn_or_game_over(&mut self) {
        if self.lives > 1 {
            self.lives -= 1;

            // Drop the held object where the player died: it lands and, for
            // a cube, becomes disarmed (blue) again.
            match self.player.held_object {
                Some(HeldObject::Cube(idx)) => {
                    if let Some(cube) = self.level.cubes.get_mut(idx) {
                        cube.state = CubeState::Idle;
                    }
                }
                Some(HeldObject::Block(idx)) => {
                    if let Some(block) = self.level.blocks.get_mut(idx) {
                        block.state = BlockState::Idle;
                    }
                }
                None => {}
            }

            self.player.respawn(self.spawn_position_for(&self.level));
        } else {
            self.lives = 0;
            let rect = self.player.rect();
            self.last_death_pos = vec2(rect.x + rect.w / 2., rect.y + rect.h / 2.);
            self.screen_time = 0.;
            self.gamestate = GameState::GameOver;
        }
    }

    /// Updates the game world for one frame of gameplay.
    fn update_playing(&mut self, dt: f32) {
        self.update_player_and_collisions(dt);
        self.update_world_objects(dt);
        self.update_baddies_and_collisions(dt);
        self.update_keys();
        self.check_door();

        self.camera.update(&self.player);

        // --- Lethality: baddie contact or armed (red) cube contact kills the
        // player, unless currently invincible after a respawn.
        if !self.player.invincible() {
            let player_rect = self.player.rect();
            let killed = lethality::player_touches_baddie(player_rect, &self.baddies)
                || lethality::player_touches_thrown_cube(player_rect, &self.level.cubes);
            if killed {
                self.respawn_or_game_over();
            }
        }
    }

    /// Handles the player's movement, interactions, and physics collisions.
    fn update_player_and_collisions(&mut self, dt: f32) {
        self.player.update(dt, &self.controls);
        // Player interactions can modify cubes and blocks, so it needs mutable access.
        self.player
            .process_interactions(&mut self.level.cubes, &mut self.level.blocks, &self.controls);

        physics::resolve_player_collisions(
            &mut self.player,
            &self.level.platforms,
            &self.level.cubes,
            &self.level.blocks,
            &self.level.ground,
            &self.level.left_wall,
            &self.level.right_wall,
            &self.level.ceiling,
            dt,
        );
    }

    /// Handles the updates and physics for all non-character objects in the
    /// world (cubes and blocks).
    fn update_world_objects(&mut self, dt: f32) {
        // Update cubes: gravity and collisions, or follow the carrier while hooked.
        for (i, cube) in self.level.cubes.iter_mut().enumerate() {
            if cube.state != CubeState::Hooked {
                if !cube.on_ground {
                    cube.update(dt);
                    physics::resolve_cube_collisions(
                        cube,
                        &self.level.platforms,
                        &self.level.blocks,
                        &self.level.ground,
                        &self.level.left_wall,
                        &self.level.right_wall,
                        dt,
                    );
                }
            } else {
                let mut is_held = false;
                if let Some(HeldObject::Cube(id)) = self.player.held_object {
                    if id == i {
                        is_held = true;
                    }
                }
                if !is_held {
                    for baddie in &self.baddies {
                        if let Some(id) = baddie.held_cube_id {
                            if id == i {
                                is_held = true;
                                break;
                            }
                        }
                    }
                }
                if !is_held {
                    cube.state = CubeState::Idle;
                }
            }
        }

        // --- Handling Mutable Borrows for Block-on-Block Collisions ---
        // `split_at_mut` divides the slice so the current block can be mutated
        // while the other blocks are only read.
        for i in 0..self.level.blocks.len() {
            let (blocks_before, blocks_after_with_current) = self.level.blocks.split_at_mut(i);
            let (block_slice, blocks_after) = blocks_after_with_current.split_at_mut(1);
            let block = &mut block_slice[0];

            if block.state != BlockState::Hooked {
                if !block.on_ground {
                    block.update(dt);
                    physics::resolve_block_collisions(
                        block,
                        &self.level.platforms,
                        blocks_before,
                        blocks_after,
                        &self.level.ground,
                        &self.level.left_wall,
                        &self.level.right_wall,
                        dt,
                    );
                }
            } else {
                if self.player.held_object.is_none() {
                    block.state = BlockState::Idle;
                }
            }
        }
    }

    /// Handles baddie movement, interactions, and collisions, including their
    /// interactions with thrown cubes.
    fn update_baddies_and_collisions(&mut self, dt: f32) {
        for baddie in self.baddies.iter_mut() {
            baddie.update(dt);
            baddie.process_interactions(&mut self.level.cubes, self.player.position);
            physics::resolve_baddie_collisions(
                baddie,
                &self.level.platforms,
                &mut self.level.blocks,
                &mut self.level.cubes,
                &self.level.ground,
                &self.level.left_wall,
                &self.level.right_wall,
                &self.level.ceiling,
                dt,
            );
        }

        // Update block positions for baddies that are holding them.
        for baddie in &self.baddies {
            if let Some(block_id) = baddie.grabbed_block_id {
                if let Some(block) = self.level.blocks.get_mut(block_id) {
                    // Vertically align the block with the baddy, using the original offset.
                    block.position.y = baddie.position.y - block.size.y + BLOCK_OFFSET;

                    // Horizontally position the block in front of the baddy with a small gap.
                    if baddie.facing_right {
                        block.position.x = baddie.rect().right() + HELD_BLOCK_OFFSET;
                    } else {
                        block.position.x =
                            baddie.rect().left() - block.size.x - HELD_BLOCK_OFFSET;
                    }
                }
            }
        }

        // --- Baddie vs. Thrown Cube Collisions ---
        // A thrown cube that hits a baddie is consumed; the baddie plays its
        // death animation (then leaves the world) instead of vanishing.
        let hits = lethality::thrown_cube_baddie_hits(&self.level.cubes, &self.baddies);

        // Corpses leave the world once their death animation has finished.
        self.baddies.retain(|b| !b.is_dead() || b.death_timer > 0.0);

        if hits.is_empty() {
            return;
        }

        self.score += hits.len() as u32 * SCORE_PER_BADDIE;

        let mut cubes_hit_mask = vec![false; self.level.cubes.len()];
        let mut cubes_to_drop: Vec<usize> = Vec::new();

        for &(cube_idx, baddie_idx) in &hits {
            cubes_hit_mask[cube_idx] = true;

            let baddie = &mut self.baddies[baddie_idx];
            baddie.state = BaddieState::Dead;
            baddie.death_timer = BADDIE_DEATH_DURATION;

            // If the baddie was holding a block, drop it.
            if let Some(block_id) = baddie.grabbed_block_id {
                if let Some(block) = self.level.blocks.get_mut(block_id) {
                    block.state = BlockState::Idle;
                }
            }

            // If the baddie was holding a cube, drop it.
            if let Some(cube_id) = self.baddies[baddie_idx].held_cube_id {
                cubes_to_drop.push(cube_id);
            }
        }

        for cube_id in cubes_to_drop {
            if let Some(cube) = self.level.cubes.get_mut(cube_id) {
                cube.state = CubeState::Idle;
            }
        }

        // Remove cubes that hit a baddie using the mask.
        let mut i = 0;
        self.level.cubes.retain(|_| {
            let keep = !cubes_hit_mask[i];
            i += 1;
            keep
        });
    }

    /// Collects keys touched by the player and awards points for them.
    fn update_keys(&mut self) {
        let player_rect = self.player.rect();
        let before = self.level.keys.len();
        self.level
            .keys
            .retain(|key| !key.rect.overlaps(&player_rect));
        let collected = (before - self.level.keys.len()) as u32;
        self.score += collected * SCORE_PER_KEY;
    }

    /// Completes the level when the player reaches the armed door.
    fn check_door(&mut self) {
        if lethality::door_hit(
            self.level.door.rect,
            self.level.door_armed(),
            self.player.rect(),
        ) {
            self.start_next_level();
        }
    }

    /// Draws the game world and the HUD.
    fn draw_playing(&self) {
        clear_background(BACKGROUND_COLOR);

        // Background strip in screen space (behind the level camera).
        crate::render::assets::assets().draw_background();

        set_camera(&macroquad::prelude::Camera2D {
            target: vec2(
                self.camera.rect.x + self.camera.rect.w / 2.,
                self.camera.rect.y + self.camera.rect.h / 2.,
            ),
            // Original camera mapping: the level is shown at half scale, as
            // in the hand-calibrated version (do not "fix" this to 2/rect —
            // it doubles the apparent speed and distance on screen).
            zoom: vec2(1. / self.camera.rect.w, 1. / self.camera.rect.h),
            ..Default::default()
        });

        self.level.draw();
        self.player.draw();
        for baddie in self.baddies.iter() {
            baddie.draw();
        }

        set_default_camera();

        let keys_collected = self.level.total_keys - self.level.keys.len() as u32;
        self.gui.draw(&HudInfo {
            keys_collected,
            total_keys: self.level.total_keys,
            score: self.score,
            lives: self.lives,
            door_armed: self.level.door_armed(),
            level_name: &self.levels[self.level_index].name,
        });
    }
}

/// Runs the main game loop.
pub async fn run() {
    let mut game = Game::new();
    game.run().await;
}