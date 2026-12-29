//! Level module
//!
//! This module defines the game world's structure and layout: the original
//! construction algorithm (platforms per screen cell, bounded map, one key
//! per cell, door at the center, random spawns with a player safe zone)
//! applied to the numbers of a [`LevelDef`] data file.

use crate::core::constants::*;
use crate::entities::block::Block;
use crate::entities::cube::Cube;
use crate::entities::door::Door;
use crate::entities::key::Key;
use crate::world::level_defs::{LevelDef, SCREEN_HEIGHT, SCREEN_WIDTH};
use macroquad::prelude::*;
use macroquad::rand;

/// Represents the game level, including its boundaries, platforms and entities.
pub struct Level {
    /// Level width in world units.
    pub width: f32,
    /// Level height in world units.
    pub height: f32,
    pub ground: Rect,
    pub ceiling: Rect,
    pub left_wall: Rect,
    pub right_wall: Rect,
    pub platforms: Vec<Rect>,
    pub cubes: Vec<Cube>,
    pub blocks: Vec<Block>,
    pub keys: Vec<Key>,
    pub total_keys: u32,
    pub door: Door,
}

impl Level {
    /// Creates a new level from a definition, populating it with platforms
    /// and defining its boundaries (original layout algorithm).
    pub fn new(def: &LevelDef) -> Self {
        let width = def.screen_cols as f32 * SCREEN_WIDTH;
        let height = def.screen_rows as f32 * SCREEN_HEIGHT;

        // --- Platforms: three per screen cell, at the original offsets ---
        let mut platforms = vec![];
        for i in 0..def.screen_cols {
            // columns
            for j in 0..def.screen_rows {
                // rows
                let offset_x = i as f32 * SCREEN_WIDTH;
                let offset_y = j as f32 * SCREEN_HEIGHT;

                // Platform layout relative to a screen's top-left corner.
                let base_platforms = vec![
                    Rect::new(200., 120., 200., 20.),
                    Rect::new(500., 360., 200., 20.),
                    Rect::new(800., 568., 200., 20.),
                ];

                for platform in &base_platforms {
                    platforms.push(Rect::new(
                        offset_x + platform.x,
                        offset_y + platform.y,
                        platform.w,
                        platform.h,
                    ));
                }
            }
        }

        // --- Cubes: scattered at random positions ---
        let mut cubes = vec![];
        for _ in 0..def.cube_count {
            cubes.push(Cube::new(vec2(
                rand::gen_range(WALL_WIDTH, width - WALL_WIDTH - CUBE_SIZE),
                rand::gen_range(CEILING_HEIGHT, height - GROUND_HEIGHT - CUBE_SIZE),
            )));
        }

        // --- Blocks: random positions, outside the player safe zone ---
        let mut blocks = vec![];
        let player_spawn_rect = Rect::new(
            PLAYER_SPAWN_X,
            height - GROUND_HEIGHT - PLAYER_SIZE,
            PLAYER_SIZE,
            PLAYER_SIZE,
        );
        let safe_zone_margin = (PLAYER_SIZE * PLAYER_SAFE_ZONE_MULTIPLIER - PLAYER_SIZE) / 2.0;
        let player_safe_zone = Rect::new(
            player_spawn_rect.x - safe_zone_margin,
            CEILING_HEIGHT,
            player_spawn_rect.w + safe_zone_margin * 2.0,
            height - GROUND_HEIGHT - CEILING_HEIGHT,
        );

        for _ in 0..def.block_count {
            let mut block_pos;
            loop {
                block_pos = vec2(
                    rand::gen_range(WALL_WIDTH, width - WALL_WIDTH - BLOCK_SIZE),
                    rand::gen_range(CEILING_HEIGHT, height - GROUND_HEIGHT - BLOCK_SIZE),
                );
                let block_rect = Rect::new(block_pos.x, block_pos.y, BLOCK_SIZE, BLOCK_SIZE);
                if !block_rect.overlaps(&player_safe_zone) {
                    break;
                }
            }
            blocks.push(Block::new(block_pos));
        }

        // --- Keys: one per screen cell, near the top-right corner ---
        let mut keys = vec![];
        let key_size = PLAYER_SIZE * 1.2;
        for i in 0..def.screen_cols {
            // columns
            for j in 0..def.screen_rows {
                // rows
                let offset_x = i as f32 * SCREEN_WIDTH;
                let offset_y = j as f32 * SCREEN_HEIGHT;
                keys.push(Key::new(
                    vec2(
                        offset_x + SCREEN_WIDTH * 0.95 - key_size / 2.0,
                        offset_y + SCREEN_HEIGHT * 0.15 - key_size / 2.0,
                    ),
                    key_size,
                ));
            }
        }
        let total_keys = keys.len() as u32;

        // --- Door: stands on the ground, at the horizontal center ---
        let door = Door::new(
            vec2(width / 2. - DOOR_SIZE / 2., height - GROUND_HEIGHT - DOOR_SIZE),
            DOOR_SIZE,
        );

        Self {
            width,
            height,
            ground: Rect::new(0., height - GROUND_HEIGHT, width, GROUND_HEIGHT),
            ceiling: Rect::new(0., 0., width, CEILING_HEIGHT),
            left_wall: Rect::new(0., 0., WALL_WIDTH, height),
            right_wall: Rect::new(width - WALL_WIDTH, 0., WALL_WIDTH, height),
            platforms,
            cubes,
            blocks,
            keys,
            total_keys,
            door,
        }
    }

    /// True once every key has been collected: the door can be used.
    pub fn door_armed(&self) -> bool {
        self.keys.is_empty()
    }

    /// Draws the level: tileset tiles on the bounds and platforms, then
    /// the entities, then the door (only once all keys are collected).
    pub fn draw(&self) {
        let assets = crate::render::assets::assets();

        // Bounds: dirt ground topped by a grass cap strip (the visible
        // grass aligns with the collision top so feet stand on it), stone
        // ceiling and walls. Square cells keep the tile ratio; the rects
        // keep their calibrated size.
        assets.draw_tile_fill(
            crate::render::assets::TILE_DIRT,
            self.ground,
            self.ground.h,
        );
        let cap_h = self.ground.h * 7. / 32.;
        assets.draw_tile_tiled(
            crate::render::assets::TILE_GRASS_CAP,
            Rect::new(self.ground.x, self.ground.y, self.ground.w, cap_h),
            self.ground.h,
            cap_h,
        );
        assets.draw_tile_fill(
            crate::render::assets::TILE_STONE,
            self.ceiling,
            self.ceiling.h,
        );
        assets.draw_tile_fill(
            crate::render::assets::TILE_STONE,
            self.left_wall,
            self.left_wall.w,
        );
        assets.draw_tile_fill(
            crate::render::assets::TILE_STONE,
            self.right_wall,
            self.right_wall.w,
        );

        // Platforms: the grass cap strip stretched over the platform rect
        // (visible grass at the collision top, feet stand on it).
        for platform in &self.platforms {
            assets.draw_tile_stretch(
                crate::render::assets::TILE_GRASS_CAP,
                *platform,
                WHITE,
            );
        }

        // Draw blocks
        for block in &self.blocks {
            block.draw();
        }

        // Draw keys
        for key in &self.keys {
            key.draw();
        }

        // Draw cubes
        for cube in &self.cubes {
            cube.draw();
        }

        // The door only appears once all keys have been collected.
        if self.door_armed() {
            self.door.draw();
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn test_def() -> LevelDef {
        LevelDef {
            name: "Test".to_string(),
            screen_cols: 2,
            screen_rows: 2,
            cube_count: 2,
            block_count: 2,
            baddie_count: 1,
        }
    }

    #[test]
    fn level_sizes_follow_definition() {
        let level = Level::new(&test_def());
        assert_eq!(level.width, 2. * SCREEN_WIDTH);
        assert_eq!(level.height, 2. * SCREEN_HEIGHT);
        // One key per screen cell, three platforms per cell.
        assert_eq!(level.keys.len(), level.total_keys as usize);
        assert_eq!(level.keys.len(), 4);
        assert_eq!(level.platforms.len(), 12);
        assert_eq!(level.cubes.len(), 2);
        assert_eq!(level.blocks.len(), 2);
    }

    #[test]
    fn door_is_armed_only_when_all_keys_collected() {
        let mut level = Level::new(&test_def());
        assert!(!level.door_armed());
        level.keys.clear();
        assert!(level.door_armed());
    }

    #[test]
    fn door_stands_on_the_ground_inside_the_level() {
        let level = Level::new(&test_def());
        let door = level.door.rect;
        assert_eq!(door.bottom(), level.ground.y);
        assert!(door.x >= level.left_wall.right());
        assert!(door.right() <= level.right_wall.left());
    }

    #[test]
    fn blocks_stay_out_of_the_player_safe_zone() {
        let level = Level::new(&test_def());
        let margin = (PLAYER_SIZE * PLAYER_SAFE_ZONE_MULTIPLIER - PLAYER_SIZE) / 2.0;
        let safe = Rect::new(
            PLAYER_SPAWN_X - margin,
            CEILING_HEIGHT,
            PLAYER_SIZE + margin * 2.0,
            level.height - GROUND_HEIGHT - CEILING_HEIGHT,
        );
        for block in &level.blocks {
            assert!(!block.rect().overlaps(&safe));
        }
    }
}