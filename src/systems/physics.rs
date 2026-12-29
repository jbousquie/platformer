//! Physics Module
//!
//! Collision detection and resolution. Static level geometry is resolved
//! against the [`TileMap`] (see [`TileMap::resolve_body`]); movable blocks
//! and cubes keep their entity-based resolution.

use crate::entities::baddie::{Baddie, BaddieState};
use crate::entities::block::{Block, BlockState};
use crate::entities::cube::{Cube, CubeState};
use crate::entities::player::Player;
use crate::core::constants::{
    BADDIE_GRAB_CHANCE, BADDIE_GRAB_CUBE_CHANCE, BADDIE_MAX_GRAB_DURATION,
    BADDIE_MAX_CUBE_HOLD_DURATION, BADDIE_MIN_GRAB_DURATION, BADDIE_MIN_CUBE_HOLD_DURATION,
    CUBE_BOUNCE_ENERGY_LOSS, CUBE_MIN_BOUNCE_SPEED,
};
use crate::world::tilemap::TileMap;
use ::rand::{rng, RngExt};
use macroquad::prelude::{get_frame_time, vec2, Vec2};

/// Resolves collisions between the player and the level: tilemap geometry
/// and idle (unheld) blocks.
pub fn resolve_player_collisions(player: &mut Player, tilemap: &TileMap, blocks: &[Block]) {
    player.on_ground = false;
    let dt = get_frame_time();
    let prev_pos = player.position;

    // --- Tilemap: ground, walls, platforms ---
    let hit = tilemap.resolve_body(player.position, player.size, player.velocity, dt);
    player.position = hit.position;
    if hit.on_ground {
        player.velocity.y = 0.;
        player.on_ground = true;
    }
    if hit.hit_ceiling {
        player.velocity.y = 0.;
    }
    if hit.hit_wall {
        player.velocity.x = 0.;
    }

    // --- Idle blocks: land on top, push out horizontally ---
    for block in blocks.iter() {
        if block.state != BlockState::Idle {
            continue;
        }
        let block_rect = block.rect();
        if !player.rect().overlaps(&block_rect) {
            continue;
        }

        // Vertical: land on the block if the player was above it.
        let prev_bottom = prev_pos.y + player.size.y;
        if player.velocity.y >= 0. && prev_bottom <= block_rect.top() + 1.0 {
            player.position.y = block_rect.top() - player.size.y;
            player.velocity.y = 0.;
            player.on_ground = true;
            continue;
        }

        // Horizontal: push the player out of the block.
        let prev_right = prev_pos.x + player.size.x;
        let prev_left = prev_pos.x;
        if prev_right <= block_rect.left() && player.rect().right() > block_rect.left() {
            player.position.x = block_rect.left() - player.size.x;
            player.velocity.x = 0.;
        } else if prev_left >= block_rect.right() && player.rect().left() < block_rect.right() {
            player.position.x = block_rect.right();
            player.velocity.x = 0.;
        }
    }
}

/// Resolves collisions for a single baddie with the level, blocks and cubes:
/// tilemap geometry, idle blocks (with grab attempts) and cube pickups.
pub fn resolve_baddie_collisions(
    baddie: &mut Baddie,
    tilemap: &TileMap,
    blocks: &mut [Block],
    cubes: &mut [Cube],
) {
    baddie.on_ground = false;
    let dt = get_frame_time();
    let prev_pos = baddie.position;

    // --- Tilemap ---
    let hit = tilemap.resolve_body(baddie.position, baddie.size, baddie.velocity, dt);
    baddie.position = hit.position;

    // Walls: reverse direction upon hitting one.
    if hit.hit_wall {
        baddie.change_direction();
        baddie.velocity.x = 0.;
    }

    // Ceiling: an elevated baddie stops and drops whatever it carries.
    if hit.hit_ceiling {
        if baddie.state == BaddieState::Elevation {
            baddie.state = BaddieState::Idle;
            baddie.velocity.y = 0.;
            baddie.drop_held_object();
            return;
        }
        baddie.velocity.y = 0.;
    }

    if hit.on_ground {
        baddie.velocity.y = 0.;
        baddie.on_ground = true;
    }

    // Elevated baddies ignore everything else this frame.
    if baddie.state == BaddieState::Elevation {
        return;
    }

    // --- Idle blocks: land on top, side collisions with grab attempts ---
    for (i, block) in blocks.iter_mut().enumerate() {
        if block.state != BlockState::Idle {
            continue;
        }
        if baddie.grabbed_block_id == Some(i) {
            continue;
        }
        let block_rect = block.rect();
        if !baddie.rect().overlaps(&block_rect) {
            continue;
        }

        // Vertical: land on the block if the baddie was above it.
        let prev_bottom = prev_pos.y + baddie.size.y;
        if baddie.velocity.y >= 0. && prev_bottom <= block_rect.top() + 1.0 {
            baddie.position.y = block_rect.top() - baddie.size.y;
            baddie.velocity.y = 0.;
            baddie.on_ground = true;
            continue;
        }

        // Horizontal: try to grab the block, otherwise turn around.
        let prev_right = prev_pos.x + baddie.size.x;
        let prev_left = prev_pos.x;
        let hit_from = if prev_right <= block_rect.left() && baddie.rect().right() > block_rect.left() {
            Some(BlockSide::Left)
        } else if prev_left >= block_rect.right() && baddie.rect().left() < block_rect.right() {
            Some(BlockSide::Right)
        } else {
            None
        };

        if let Some(side) = hit_from {
            let can_grab = baddie.held_cube_id.is_none()
                && baddie.grabbed_block_id.is_none()
                && rng().random_range(0.0..1.0) < BADDIE_GRAB_CHANCE;
            if can_grab {
                baddie.state = BaddieState::Grab;
                baddie.grabbed_block_id = Some(i);
                baddie.block_grab_timer =
                    rng().random_range(BADDIE_MIN_GRAB_DURATION..BADDIE_MAX_GRAB_DURATION);
                block.state = BlockState::Hooked;
            } else {
                match side {
                    BlockSide::Left => baddie.position.x = block_rect.left() - baddie.size.x,
                    BlockSide::Right => baddie.position.x = block_rect.right(),
                }
                baddie.change_direction();
            }
        }
    }

    // --- Cube pickups ---
    if baddie.held_cube_id.is_none() && baddie.grabbed_block_id.is_none() {
        for (i, cube) in cubes.iter_mut().enumerate() {
            if cube.state == CubeState::Idle
                && cube.on_ground
                && baddie.rect().overlaps(&cube.rect())
            {
                if rng().random_range(0.0..1.0) < BADDIE_GRAB_CUBE_CHANCE {
                    cube.state = CubeState::Hooked;
                    baddie.held_cube_id = Some(i);
                    baddie.cube_hold_timer =
                        rng().random_range(BADDIE_MIN_CUBE_HOLD_DURATION..BADDIE_MAX_CUBE_HOLD_DURATION);
                    break;
                }
            }
        }
    }

    // --- Edge detection ---
    // Probe just ahead of and below the baddie: stop at ledges.
    if baddie.on_ground {
        let probe_x = if baddie.facing_right {
            baddie.rect().right()
        } else {
            baddie.rect().left()
        };
        let probe_y = baddie.rect().bottom() + 1.0;
        let probe_col = (probe_x / tilemap.tile_size).floor() as i32;
        let probe_row = (probe_y / tilemap.tile_size).floor() as i32;

        let mut ground_ahead = tilemap.standable_at(probe_col, probe_row);
        if !ground_ahead {
            for block in blocks.iter() {
                if block.state == BlockState::Idle && block.rect().contains(vec2(probe_x, probe_y)) {
                    ground_ahead = true;
                    break;
                }
            }
        }

        if !ground_ahead && rng().random_bool(0.1) {
            baddie.change_direction();
        }
    }
}

/// Which side of a block a baddie bumped into.
#[derive(Debug, Clone, Copy, PartialEq)]
enum BlockSide {
    Left,
    Right,
}

/// Resolves collisions for a single cube with the level and idle blocks.
pub fn resolve_cube_collisions(cube: &mut Cube, tilemap: &TileMap, blocks: &[Block]) {
    cube.on_ground = false;
    let dt = get_frame_time();

    // --- Tilemap ---
    let hit = tilemap.resolve_body(cube.position, cube.size, cube.velocity, dt);
    cube.position = hit.position;

    if hit.hit_wall {
        cube.velocity.x = -cube.velocity.x * CUBE_BOUNCE_ENERGY_LOSS;
    }
    if hit.hit_ceiling {
        cube.velocity.y = -cube.velocity.y * CUBE_BOUNCE_ENERGY_LOSS;
    }

    if hit.on_ground {
        settle_or_bounce(cube);
        return;
    }

    // --- Idle blocks: bounce off the sides, land on top ---
    for block in blocks.iter() {
        if block.state != BlockState::Idle {
            continue;
        }
        let block_rect = block.rect();
        if !cube.rect().overlaps(&block_rect) {
            continue;
        }
        if cube.velocity.y >= 0. {
            let prev_bottom = cube.position.y + cube.size.y - cube.velocity.y * dt;
            if prev_bottom <= block_rect.top() + 1.0 {
                cube.position.y = block_rect.top() - cube.size.y;
                settle_or_bounce(cube);
                return;
            }
        }
        cube.velocity.x = -cube.velocity.x * CUBE_BOUNCE_ENERGY_LOSS;
    }
}

/// A cube touching the ground either bounces (thrown, fast enough) or lands
/// and becomes idle (disarmed, reusable).
fn settle_or_bounce(cube: &mut Cube) {
    if let CubeState::Thrown = cube.state {
        if cube.velocity.length() > CUBE_MIN_BOUNCE_SPEED {
            cube.velocity.y = -cube.velocity.y * CUBE_BOUNCE_ENERGY_LOSS;
            cube.velocity.x *= 1.0 - CUBE_BOUNCE_ENERGY_LOSS;
        } else {
            cube.state = CubeState::Idle;
            cube.velocity = Vec2::ZERO;
            cube.on_ground = true;
        }
    } else {
        cube.on_ground = true;
        cube.velocity = Vec2::ZERO;
    }
}

/// Resolves collisions for a single block with the level and other blocks.
pub fn resolve_block_collisions(
    block: &mut Block,
    tilemap: &TileMap,
    blocks_before: &[Block],
    blocks_after: &[Block],
) {
    block.on_ground = false;
    let dt = get_frame_time();
    let prev_pos = block.position;

    // --- Tilemap ---
    let hit = tilemap.resolve_body(block.position, block.size, block.velocity, dt);
    block.position = hit.position;
    if hit.hit_wall {
        block.velocity.x = 0.;
    }
    if hit.hit_ceiling {
        block.velocity.y = 0.;
    }
    if hit.on_ground {
        block.velocity.y = 0.;
        block.on_ground = true;
        return;
    }

    // --- Other idle blocks: land on top ---
    if block.velocity.y >= 0. {
        for other in blocks_before.iter().chain(blocks_after.iter()) {
            if other.state != BlockState::Idle {
                continue;
            }
            let other_rect = other.rect();
            if block.rect().overlaps(&other_rect) {
                let prev_bottom = prev_pos.y + block.size.y;
                if prev_bottom <= other_rect.top() + 1.0 {
                    block.position.y = other_rect.top() - block.size.y;
                    block.velocity = Vec2::ZERO;
                    block.on_ground = true;
                    return;
                }
            }
        }
    }
}