//! Physics Module
//!
//! This module handles collision detection and resolution.

use crate::entities::baddie::{Baddie, BaddieState};
use crate::entities::block::{Block, BlockState};
use crate::core::constants::{
    BADDIE_GRAB_CHANCE, BADDIE_GRAB_CUBE_CHANCE, BADDIE_MAX_GRAB_DURATION,
    BADDIE_MAX_CUBE_HOLD_DURATION, BADDIE_MIN_GRAB_DURATION, BADDIE_MIN_CUBE_HOLD_DURATION,
    CUBE_BOUNCE_ENERGY_LOSS, CUBE_MIN_BOUNCE_SPEED,
};
use crate::entities::cube::{Cube, CubeState};
use crate::entities::player::{HeldObject, Player};
use ::rand::{rng, RngExt};
use macroquad::prelude::{vec2, Rect, Vec2};

/// Resolves collisions between the player and the level, including boundaries, platforms, and blocks.
pub fn resolve_player_collisions(
    player: &mut Player,
    platforms: &[Rect],
    cubes: &[Cube],
    blocks: &[Block],
    ground: &Rect,
    left_wall: &Rect,
    right_wall: &Rect,
    ceiling: &Rect,
    dt: f32,
) {
    player.on_ground = false;

    // Determine the width of the held object, if any, to adjust the player's bounding box.
    // This prevents the player from moving into walls while holding an object.
    let held_object_width = match player.held_object {
        Some(HeldObject::Cube(idx)) => cubes.get(idx).map_or(0.0, |item| item.size.x),
        Some(HeldObject::Block(idx)) => blocks.get(idx).map_or(0.0, |block| block.size.x),
        None => 0.0,
    };

    // --- Player vs. Level Bounds ---
    // Adjust player position to prevent moving beyond level boundaries.
    if player.facing_right {
        let player_right_edge = player.position.x + player.size.x + held_object_width;
        if player_right_edge > right_wall.left() {
            player.position.x = right_wall.left() - player.size.x - held_object_width;
        }
    } else {
        let player_left_edge = player.position.x - held_object_width;
        if player_left_edge < left_wall.right() {
            player.position.x = left_wall.right() + held_object_width;
        }
    }

    // Prevent player from moving through the ceiling.
    if player.rect().overlaps(ceiling) {
        player.position.y = ceiling.bottom();
        player.velocity.y = 0.;
    }

    // --- Player vs. Surfaces (Ground, Platforms, Blocks) ---
    // Create a unified list of all solid surfaces the player can land on.
    let mut surfaces = platforms.to_vec();
    surfaces.push(*ground);
    for block in blocks.iter() {
        if block.state == BlockState::Idle {
            surfaces.push(block.rect());
        }
    }

    // Check for vertical collisions.
    if player.velocity.y >= 0. {
        for surface in &surfaces {
            if player.rect().overlaps(surface) {
                // To prevent sinking, check if the player was above the surface in the previous frame.
                let previous_player_bottom =
                    player.position.y + player.size.y - player.velocity.y * dt;
                if previous_player_bottom <= surface.y {
                    player.position.y = surface.y - player.size.y;
                    player.velocity.y = 0.;
                    player.on_ground = true;
                }
            }
        }
    }

    // --- Player vs. Blocks (Side Collisions) ---
    // Handle horizontal collisions with blocks separately to prevent pushing.
    for block in blocks.iter() {
        if block.state == BlockState::Idle {
            let player_rect = player.rect();
            let block_rect = block.rect();
            if player_rect.overlaps(&block_rect) {
                let previous_player_right =
                    player.position.x + player.size.x - player.velocity.x * dt;
                let previous_player_left = player.position.x - player.velocity.x * dt;

                // Collision from the left.
                if previous_player_right <= block_rect.left()
                    && player_rect.right() > block_rect.left()
                {
                    player.position.x = block_rect.left() - player.size.x;
                }
                // Collision from the right.
                else if previous_player_left >= block_rect.right()
                    && player_rect.left() < block_rect.right()
                {
                    player.position.x = block_rect.right();
                }
            }
        }
    }
}

/// Resolves collisions for a single baddie with the level, including boundaries, platforms, and blocks.
pub fn resolve_baddie_collisions(
    baddie: &mut Baddie,
    platforms: &[Rect],
    blocks: &mut [Block],
    cubes: &mut [Cube],
    ground: &Rect,
    left_wall: &Rect,
    right_wall: &Rect,
    ceiling: &Rect,
    dt: f32,
) {
    baddie.on_ground = false;

    // Corpses still fall and land, but never grab blocks or cubes.
    let alive = baddie.state != BaddieState::Dead;

    let held_block_width = if let Some(block_id) = baddie.grabbed_block_id {
        blocks.get(block_id).map_or(0.0, |b| b.size.x)
    } else {
        0.0
    };

    let held_item_width = if let Some(item_id) = baddie.held_cube_id {
        cubes.get(item_id).map_or(0.0, |i| i.size.x)
    } else {
        0.0
    };

    let held_object_width = held_block_width + held_item_width;

    // --- Baddie vs. Walls ---
    // Reverse direction upon hitting a wall.
    if baddie.facing_right {
        if baddie.rect().right() + held_object_width > right_wall.left() {
            baddie.position.x = right_wall.left() - baddie.size.x - held_object_width;
            baddie.change_direction();
        }
    } else {
        if baddie.rect().left() - held_object_width < left_wall.right() {
            baddie.position.x = left_wall.right() + held_object_width;
            baddie.change_direction();
        }
    }

    // --- Baddie vs. Ceiling ---
    if baddie.state == BaddieState::Elevation && baddie.rect().overlaps(ceiling) {
        baddie.state = BaddieState::Idle;
        baddie.velocity.y = 0.;
        baddie.position.y = ceiling.bottom();
        baddie.drop_held_object();
        return; // Exit early as no other collision checks are needed
    }

    // --- Baddie vs. Surfaces (Ground, Platforms, Blocks) ---
    if baddie.state != BaddieState::Elevation {
        // Create a unified list of all solid surfaces the baddie can land on.
        let mut surfaces = platforms.to_vec();
        surfaces.push(*ground);
        for block in blocks.iter() {
            if block.state == BlockState::Idle {
                surfaces.push(block.rect());
            }
        }

        // Check for vertical collisions.
        if baddie.velocity.y >= 0. {
            for surface in &surfaces {
                if baddie.rect().overlaps(surface) {
                    let previous_baddie_bottom =
                        baddie.position.y + baddie.size.y - baddie.velocity.y * dt;
                    if previous_baddie_bottom <= surface.y {
                        baddie.position.y = surface.y - baddie.size.y;
                        baddie.velocity.y = 0.;
                        baddie.on_ground = true;
                    }
                }
            }
        }

        // --- Baddie vs. Blocks (Side Collisions) ---
        // Handle horizontal collisions with blocks.
        for (i, block) in blocks.iter_mut().enumerate() {
            if let Some(grabbed_id) = baddie.grabbed_block_id {
                if grabbed_id == i {
                    continue;
                }
            }

            if block.state == BlockState::Idle {
                let baddie_rect = baddie.rect();
                let block_rect = block.rect();
                if baddie_rect.overlaps(&block_rect) {
                    let previous_baddie_right =
                        baddie.position.x + baddie.size.x - baddie.velocity.x * dt;
                    let previous_baddie_left =
                        baddie.position.x - baddie.velocity.x * dt;

                    // Collision from the left.
                    if previous_baddie_right <= block_rect.left()
                        && baddie_rect.right() > block_rect.left()
                    {
                        baddie.position.x = block_rect.left() - baddie.size.x;
                        if alive
                            && baddie.held_cube_id.is_none()
                            && baddie.grabbed_block_id.is_none()
                            && rng().random_range(0.0..1.0) < BADDIE_GRAB_CHANCE
                        {
                            baddie.state = BaddieState::Grab;
                            baddie.grabbed_block_id = Some(i);
                            baddie.block_grab_timer = rng()
                                .random_range(BADDIE_MIN_GRAB_DURATION..BADDIE_MAX_GRAB_DURATION);
                            block.state = BlockState::Hooked;
                        } else {
                            baddie.change_direction();
                        }
                    }
                    // Collision from the right.
                    else if previous_baddie_left >= block_rect.right()
                        && baddie_rect.left() < block_rect.right()
                    {
                        baddie.position.x = block_rect.right();
                        if alive
                            && baddie.held_cube_id.is_none()
                            && baddie.grabbed_block_id.is_none()
                            && rng().random_range(0.0..1.0) < BADDIE_GRAB_CHANCE
                        {
                            baddie.state = BaddieState::Grab;
                            baddie.grabbed_block_id = Some(i);
                            baddie.block_grab_timer = rng()
                                .random_range(BADDIE_MIN_GRAB_DURATION..BADDIE_MAX_GRAB_DURATION);
                            block.state = BlockState::Hooked;
                        } else {
                            baddie.change_direction();
                        }
                    }
                }
            }
        }

        // --- Baddie vs. Items ---
        if alive && baddie.held_cube_id.is_none() && baddie.grabbed_block_id.is_none() {
            for (i, item) in cubes.iter_mut().enumerate() {
                if item.state == CubeState::Idle
                    && item.on_ground
                    && baddie.rect().overlaps(&item.rect())
                {
                    if rng().random_range(0.0..1.0) < BADDIE_GRAB_CUBE_CHANCE {
                        item.state = CubeState::Hooked;
                        baddie.held_cube_id = Some(i);
                        baddie.cube_hold_timer = rng().random_range(
                            BADDIE_MIN_CUBE_HOLD_DURATION..BADDIE_MAX_CUBE_HOLD_DURATION,
                        );
                        break;
                    }
                }
            }
        }

        // --- Edge Detection ---
        // Check if the baddie is about to fall off a platform or block.
        if baddie.on_ground {
            // Create a probe point just ahead of and below the baddie to check for ground.
            let probe_x = if baddie.facing_right {
                baddie.rect().right()
            } else {
                baddie.rect().left()
            };
            let probe_y = baddie.rect().bottom() + 1.0;
            let probe_point = vec2(probe_x, probe_y);

            let mut ground_ahead = false;
            for surface in &surfaces {
                if surface.contains(probe_point) {
                    ground_ahead = true;
                    break;
                }
            }

            // If there is no ground ahead, randomly decide whether to change direction or fall.
            if !ground_ahead {
                if rng().random_bool(0.1) {
                    baddie.change_direction();
                }
            }
        }
    }
}

/// Resolves collisions for a single cube with the level and blocks.
pub fn resolve_cube_collisions(
    item: &mut Cube,
    platforms: &[Rect],
    blocks: &[Block],
    ground: &Rect,
    left_wall: &Rect,
    right_wall: &Rect,
    dt: f32,
) {
    item.on_ground = false;
    let item_rect = item.rect();

    // Cube vs. Walls
    if item_rect.overlaps(left_wall) {
        item.position.x = left_wall.right();
        item.velocity.x = -item.velocity.x;
    }
    if item_rect.overlaps(right_wall) {
        item.position.x = right_wall.left() - item.size.x;
        item.velocity.x = -item.velocity.x;
    }

    // Combine all solid objects for collision detection
    let mut colliders = platforms.to_vec();
    colliders.push(*ground);
    for block in blocks.iter() {
        if block.state == BlockState::Idle {
            colliders.push(block.rect());
        }
    }

    // Cube vs. Surfaces (Ground, Platforms, Blocks)
    for surface in &colliders {
        if item_rect.overlaps(surface) {
            if item.velocity.y >= 0. {
                let previous_item_bottom =
                    item.position.y + item.size.y - item.velocity.y * dt;
                if previous_item_bottom <= surface.y {
                    // Collision from above
                    if let CubeState::Thrown = item.state {
                        if item.velocity.length() > CUBE_MIN_BOUNCE_SPEED {
                            item.position.y = surface.y - item.size.y;
                            item.velocity.y = -item.velocity.y * CUBE_BOUNCE_ENERGY_LOSS;
                            item.velocity.x *= 1.0 - CUBE_BOUNCE_ENERGY_LOSS;
                        } else {
                            item.state = CubeState::Idle;
                            item.on_ground = true;
                            item.velocity = Vec2::ZERO;
                            item.position.y = surface.y - item.size.y;
                        }
                    } else {
                        item.on_ground = true;
                        item.velocity = Vec2::ZERO;
                        item.position.y = surface.y - item.size.y;
                    }
                    return;
                }
            }
            if item_rect.overlaps(surface) {
                item.velocity.x = -item.velocity.x * CUBE_BOUNCE_ENERGY_LOSS;
                return;
            }
        }
    }
}

/// Resolves collisions for a single block with the level and other blocks.
pub fn resolve_block_collisions(
    block: &mut Block,
    platforms: &[Rect],
    blocks_before: &[Block],
    blocks_after: &[Block],
    ground: &Rect,
    left_wall: &Rect,
    right_wall: &Rect,
    dt: f32,
) {
    block.on_ground = false;
    let block_rect = block.rect();

    // Block vs. Walls
    if block_rect.overlaps(left_wall) {
        block.position.x = left_wall.right();
        block.velocity.x = 0.;
    }
    if block_rect.overlaps(right_wall) {
        block.position.x = right_wall.left() - block.size.x;
        block.velocity.x = 0.;
    }

    // Combine all other solid objects for collision
    let mut colliders = platforms.to_vec();
    colliders.push(*ground);
    for other_block in blocks_before.iter().chain(blocks_after.iter()) {
        if other_block.state == BlockState::Idle {
            colliders.push(other_block.rect());
        }
    }

    // Block vs. Surfaces (Ground, Platforms, other Blocks). One-way from
    // above, swept: the bottom must have been above the surface top last
    // frame and be at/below it now, so a fast fall cannot tunnel through a
    // thin platform (game-dev report: blocks landing "through" platforms).
    if block.velocity.y >= 0. {
        let current_bottom = block.position.y + block.size.y;
        let previous_block_bottom = current_bottom - block.velocity.y * dt;
        for surface in &colliders {
            let horizontally_on =
                block.position.x < surface.right() && block.rect().right() > surface.x;
            if horizontally_on
                && previous_block_bottom <= surface.y
                && current_bottom >= surface.y
            {
                block.position.y = surface.y - block.size.y;
                block.velocity = Vec2::ZERO;
                block.on_ground = true;
                return;
            }
        }
    }
}
#[cfg(test)]
mod tests {
    use super::*;

    /// A falling player lands and stays on a one-way platform, frame after
    /// frame (gravity keeps pushing, resolution keeps snapping).
    #[test]
    fn player_stays_on_platform() {
        let platform = Rect::new(0., 300., 200., 20.);
        let ground = Rect::new(0., 700., 1000., 50.);
        let walls = (
            Rect::new(-50., 0., 50., 1000.),
            Rect::new(1000., 0., 50., 1000.),
        );
        let ceiling = Rect::new(0., -50., 1000., 50.);
        let mut player = Player::new(vec2(50., 200.));
        // Fall onto the platform (~0.5 s of free fall, then several frames).
        for _ in 0..60 {
            player.velocity.y += 1000. * (1. / 60.);
            player.position += player.velocity * (1. / 60.);
            resolve_player_collisions(
                &mut player,
                &[platform],
                &[],
                &[],
                &ground,
                &walls.0,
                &walls.1,
                &ceiling,
                1. / 60.,
            );
        }
        assert!(player.on_ground);
        assert!((player.position.y + player.size.y - platform.y).abs() < 1.0);
        // Keep standing: a few more frames must not sink or bounce.
        for _ in 0..30 {
            player.velocity.y += 1000. * (1. / 60.);
            player.position += player.velocity * (1. / 60.);
            resolve_player_collisions(
                &mut player,
                &[platform],
                &[],
                &[],
                &ground,
                &walls.0,
                &walls.1,
                &ceiling,
                1. / 60.,
            );
        }
        assert!(player.on_ground);
        assert!((player.position.y + player.size.y - platform.y).abs() < 1.0);
    }

    /// A block in a fast fall (more than the platform thickness per frame)
    /// lands on a thin one-way platform instead of tunnelling through it.
    #[test]
    fn fast_falling_block_lands_on_platform() {
        let platform = Rect::new(0., 300., 200., 20.);
        let ground = Rect::new(0., 900., 1000., 50.);
        let walls = (
            Rect::new(-50., 0., 50., 2000.),
            Rect::new(1000., 0., 50., 2000.),
        );
        // Start 700 px above the platform: the fall reaches ~1180 px/s,
        // i.e. ~20 px per frame — the old overlap check tunneled there.
        let mut block = Block::new(vec2(50., 300. - 60. - 700.));
        for _ in 0..120 {
            block.velocity.y += 1000. * (1. / 60.);
            block.position += block.velocity * (1. / 60.);
            resolve_block_collisions(
                &mut block,
                &[platform],
                &[],
                &[],
                &ground,
                &walls.0,
                &walls.1,
                1. / 60.,
            );
        }
        assert!(block.on_ground);
        assert!((block.position.y + block.size.y - platform.y).abs() < 1.0);
    }
}
