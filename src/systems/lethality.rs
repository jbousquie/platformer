//! Lethality module
//!
//! Resolves the death rules of the game on plain geometric data, so the
//! rules can be unit-tested without a running game:
//!
//! - a baddie touching the player kills the player (corpses are inert);
//! - an armed (red / thrown) cube touching the player kills the player;
//! - an armed (red / thrown) cube touching a baddie kills the baddie and is
//!   consumed (one cube kills at most one baddie per frame; corpses cannot
//!   be hit again);
//! - an armed door (all keys collected) touching the player completes the level;
//! - disarmed (blue) cubes are harmless.

use crate::entities::baddie::{Baddie, BaddieState};
use crate::entities::cube::{Cube, CubeState};
use macroquad::prelude::Rect;

/// True if the player overlaps at least one living baddie (corpses are inert).
pub fn player_touches_baddie(player_rect: Rect, baddies: &[Baddie]) -> bool {
    baddies.iter().any(|baddie| {
        baddie.state != BaddieState::Dead && player_rect.overlaps(&baddie.rect())
    })
}

/// True if the player overlaps an armed cube (state `Thrown`, red).
/// Idle (blue) and hooked (yellow, carried) cubes are harmless.
pub fn player_touches_thrown_cube(player_rect: Rect, cubes: &[Cube]) -> bool {
    cubes.iter().any(|cube| {
        cube.state == CubeState::Thrown && player_rect.overlaps(&cube.rect())
    })
}

/// Pairs `(cube index, baddie index)` of thrown-cube hits this frame.
///
/// Greedy resolution matching the game rule "an armed cube kills whoever it
/// collides with, and is consumed": cubes are scanned in order, each thrown
/// cube kills the first baddie it overlaps that is not already killed, then
/// is consumed and cannot hit another baddie.
pub fn thrown_cube_baddie_hits(cubes: &[Cube], baddies: &[Baddie]) -> Vec<(usize, usize)> {
    let mut baddie_hit = vec![false; baddies.len()];
    let mut hits = Vec::new();

    for (cube_idx, cube) in cubes.iter().enumerate() {
        if cube.state != CubeState::Thrown {
            continue;
        }
        for (baddie_idx, baddie) in baddies.iter().enumerate() {
            if !baddie_hit[baddie_idx]
                && baddie.state != BaddieState::Dead
                && cube.rect().overlaps(&baddie.rect())
            {
                baddie_hit[baddie_idx] = true;
                hits.push((cube_idx, baddie_idx));
                break; // The cube is consumed on its first hit.
            }
        }
    }

    hits
}

/// True if the player reaches an armed door (all keys collected).
pub fn door_hit(door_rect: Rect, door_armed: bool, player_rect: Rect) -> bool {
    door_armed && player_rect.overlaps(&door_rect)
}

#[cfg(test)]
mod tests {
    use super::*;
    use macroquad::prelude::{vec2, Rect};

    /// Builds a cube at the given top-left position with the given state.
    fn cube_at(x: f32, y: f32, state: CubeState) -> Cube {
        let mut cube = Cube::new(vec2(x, y));
        cube.state = state;
        cube
    }

    /// Builds a baddie at the given top-left position.
    fn baddie_at(x: f32, y: f32) -> Baddie {
        Baddie::new(vec2(x, y))
    }

    fn rect_at(x: f32, y: f32, w: f32, h: f32) -> Rect {
        Rect::new(x, y, w, h)
    }

    #[test]
    fn baddie_contact_kills_player() {
        let player = rect_at(100., 100., 50., 50.);
        let far = vec![baddie_at(500., 500.)];
        assert!(!player_touches_baddie(player, &far));

        let overlapping = vec![baddie_at(120., 120.)];
        assert!(player_touches_baddie(player, &overlapping));
    }

    #[test]
    fn only_thrown_cubes_are_lethal_to_player() {
        let player = rect_at(100., 100., 50., 50.);

        let idle = vec![cube_at(110., 110., CubeState::Idle)];
        assert!(!player_touches_thrown_cube(player, &idle));

        let hooked = vec![cube_at(110., 110., CubeState::Hooked)];
        assert!(!player_touches_thrown_cube(player, &hooked));

        let thrown = vec![cube_at(110., 110., CubeState::Thrown)];
        assert!(player_touches_thrown_cube(player, &thrown));
    }

    #[test]
    fn thrown_cube_kills_one_baddie_and_is_consumed() {
        // One cube overlapping two baddies kills only the first (scan order).
        let cubes = vec![cube_at(100., 100., CubeState::Thrown)];
        let baddies = vec![baddie_at(105., 105.), baddie_at(110., 105.)];
        let hits = thrown_cube_baddie_hits(&cubes, &baddies);
        assert_eq!(hits, vec![(0, 0)]);
    }

    #[test]
    fn multiple_cubes_can_kill_multiple_baddies() {
        let cubes = vec![
            cube_at(100., 100., CubeState::Thrown),
            cube_at(300., 100., CubeState::Thrown),
        ];
        let baddies = vec![baddie_at(105., 105.), baddie_at(305., 105.)];
        let hits = thrown_cube_baddie_hits(&cubes, &baddies);
        assert_eq!(hits, vec![(0, 0), (1, 1)]);
    }

    #[test]
    fn idle_cubes_never_kill_baddies() {
        let cubes = vec![cube_at(100., 100., CubeState::Idle)];
        let baddies = vec![baddie_at(105., 105.)];
        assert!(thrown_cube_baddie_hits(&cubes, &baddies).is_empty());
    }

    #[test]
    fn corpses_are_inert() {
        // A dead baddie overlapping the player does not kill, and thrown
        // cubes pass through it instead of being consumed.
        let mut corpse = baddie_at(105., 105.);
        corpse.state = BaddieState::Dead;
        let baddies = vec![corpse];

        let player = rect_at(100., 100., 50., 50.);
        assert!(!player_touches_baddie(player, &baddies));

        let cubes = vec![cube_at(100., 100., CubeState::Thrown)];
        assert!(thrown_cube_baddie_hits(&cubes, &baddies).is_empty());
    }

    #[test]
    fn door_only_ends_level_when_armed() {
        let player = rect_at(100., 100., 50., 50.);
        let door = rect_at(110., 110., 80., 80.);

        // Locked door: no collision effect at all.
        assert!(!door_hit(door, false, player));
        // Armed door: contact completes the level.
        assert!(door_hit(door, true, player));
        // Armed door but no contact: nothing happens.
        let far_player = rect_at(900., 900., 50., 50.);
        assert!(!door_hit(door, true, far_player));
    }
}