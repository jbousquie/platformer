//! Level module
//!
//! Builds the runtime game world from a [`LevelDef`] (a level data file):
//! tilemap geometry, cubes, blocks, keys and the exit door. The same
//! construction logic applies to every level — levels differ only by their
//! data.

use crate::core::constants::{
    DOOR_SIZE, KEY_SIZE, PLAYER_SIZE, TILE_SIZE,
};
use crate::entities::block::Block;
use crate::entities::cube::Cube;
use crate::entities::door::Door;
use crate::entities::key::Key;
use crate::world::level_defs::{EntityKind, LevelDef, level_cols, level_rows, parse_tile_char};
use crate::world::tilemap::{Tile, TileMap};
use macroquad::prelude::*;

/// Represents the game level: tilemap geometry, entities and the exit door.
pub struct Level {
    /// Level width in world units.
    pub width: f32,
    /// Level height in world units.
    pub height: f32,
    /// Static geometry (ground, platforms); movable blocks are entities.
    pub tilemap: TileMap,
    pub cubes: Vec<Cube>,
    pub blocks: Vec<Block>,
    pub keys: Vec<Key>,
    pub total_keys: u32,
    pub door: Door,
    /// Resolved player spawn position (top-left corner), snapped to a
    /// standable cell of the tilemap.
    pub player_spawn: Vec2,
}

impl Level {
    /// Creates a new level from a definition: parses the tile grid, spawns
    /// the entities and resolves the player spawn cell.
    pub fn new(def: &LevelDef) -> Self {
        let cols = level_cols(def);
        let rows = level_rows(def);
        let mut tilemap = TileMap::new(cols, rows, TILE_SIZE);
        let mut blocks = vec![];

        // --- Tile grid + 'B' block spawns ---
        for (row, line) in def.tiles.iter().enumerate() {
            for (col, ch) in line.chars().enumerate() {
                if ch == 'B' {
                    // Movable block: entity, the static cell stays empty.
                    blocks.push(Block::new(tile_pos(col as i32, row as i32)));
                    continue;
                }
                match parse_tile_char(ch) {
                    Some(tile) => tilemap.set(col as i32, row as i32, tile),
                    None => panic!(
                        "level `{}`: unknown tile character '{ch}' at ({col}, {row})",
                        def.name
                    ),
                }
            }
        }

        // --- Entity spawns from the file ---
        let mut cubes = vec![];
        let mut keys = vec![];
        for spawn in &def.entities {
            let pos = tile_pos(spawn.tile.0, spawn.tile.1);
            match spawn.kind {
                EntityKind::Cube => cubes.push(Cube::new(pos)),
                EntityKind::Block => blocks.push(Block::new(pos)),
                EntityKind::Key => keys.push(Key::new(pos, KEY_SIZE)),
                // Baddies are owned by the game, not by the level.
                EntityKind::Baddie => {}
            }
        }
        let total_keys = keys.len() as u32;

        // --- Door: anchored at the bottom-left of its tile cell ---
        let door = Door::new(
            vec2(
                def.door.0 as f32 * TILE_SIZE,
                (def.door.1 + 1) as f32 * TILE_SIZE - DOOR_SIZE,
            ),
            DOOR_SIZE,
        );

        // --- Player spawn: snap to the nearest standable cell ---
        let (spawn_col, spawn_row) = find_stand_cell(&tilemap, def.player_spawn.0, def.player_spawn.1);
        let player_spawn = vec2(
            spawn_col as f32 * TILE_SIZE + (TILE_SIZE - PLAYER_SIZE) / 2.,
            (spawn_row + 1) as f32 * TILE_SIZE - PLAYER_SIZE,
        );

        let size = tilemap.size();
        Self {
            width: size.x,
            height: size.y,
            tilemap,
            cubes,
            blocks,
            keys,
            total_keys,
            door,
            player_spawn,
        }
    }

    /// True once every key has been collected: the door can be used.
    pub fn door_armed(&self) -> bool {
        self.keys.is_empty()
    }

    /// Draws the level: tilemap first, then entities, then the door (only
    /// once every key has been collected).
    pub fn draw(&self) {
        self.tilemap.draw();

        for block in &self.blocks {
            block.draw();
        }
        for key in &self.keys {
            key.draw();
        }
        for cube in &self.cubes {
            cube.draw();
        }

        if self.door_armed() {
            self.door.draw();
        }
    }
}

/// Top-left world position of a tile cell.
fn tile_pos(col: i32, row: i32) -> Vec2 {
    vec2(col as f32 * TILE_SIZE, row as f32 * TILE_SIZE)
}

/// Finds the cell `(col, row)` to spawn the player in: the given cell if it
/// is standable (empty with a solid or platform below), otherwise the closest
/// standable cell in the same column (up first, then down).
fn find_stand_cell(map: &TileMap, col: i32, row: i32) -> (i32, i32) {
    let standable = |r: i32| {
        map.get(col, r) == Tile::Empty && map.standable_at(col, r + 1)
    };
    if standable(row) {
        return (col, row);
    }
    for r in (0..row).rev() {
        if standable(r) {
            return (col, r);
        }
    }
    for r in (row + 1)..map.rows as i32 {
        if standable(r) {
            return (col, r);
        }
    }
    (col, row)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::world::level_defs::EntitySpawn;

    /// A small 8x6 level used by the tests below.
    fn test_def() -> LevelDef {
        LevelDef {
            name: "Test".to_string(),
            tiles: vec![
                "........".to_string(),
                "........".to_string(),
                "..=.....".to_string(),
                "........".to_string(),
                "........".to_string(),
                "########".to_string(),
            ],
            player_spawn: (1, 4),
            door: (6, 4),
            entities: vec![
                EntitySpawn { kind: EntityKind::Key, tile: (2, 2) },
                EntitySpawn { kind: EntityKind::Cube, tile: (4, 4) },
                EntitySpawn { kind: EntityKind::Block, tile: (5, 4) },
                EntitySpawn { kind: EntityKind::Baddie, tile: (3, 4) },
            ],
        }
    }

    #[test]
    fn level_sizes_follow_the_tile_grid() {
        let level = Level::new(&test_def());
        assert_eq!(level.width, 8. * TILE_SIZE);
        assert_eq!(level.height, 6. * TILE_SIZE);
        assert_eq!(level.tilemap.get(0, 5), Tile::Ground);
        assert_eq!(level.tilemap.get(2, 2), Tile::Platform);
        assert_eq!(level.tilemap.get(0, 0), Tile::Empty);
    }

    #[test]
    fn block_characters_spawn_block_entities() {
        let mut def = test_def();
        def.tiles[4] = "....B...".to_string();
        let level = Level::new(&def);
        // 'B' cell: one entity block from the grid + the one from `entities`.
        assert_eq!(level.blocks.len(), 2);
        assert_eq!(level.tilemap.get(4, 4), Tile::Empty);
        assert_eq!(level.blocks[0].position, tile_pos(4, 4));
    }

    #[test]
    fn door_is_armed_only_when_all_keys_collected() {
        let mut level = Level::new(&test_def());
        assert!(!level.door_armed());
        level.keys.clear();
        assert!(level.door_armed());
    }

    #[test]
    fn player_spawn_snaps_to_standable_cell() {
        let level = Level::new(&test_def());
        // Spawn (1, 4): empty cell right above the ground row 5; the player
        // stands with its feet at the bottom of that cell.
        assert_eq!(level.player_spawn.y + PLAYER_SIZE, 5. * TILE_SIZE);

        // A spawn inside solid ground snaps up to the cell above it.
        let mut def = test_def();
        def.player_spawn = (1, 5);
        let level = Level::new(&def);
        assert_eq!(level.player_spawn.y + PLAYER_SIZE, 5. * TILE_SIZE);
    }

    #[test]
    fn door_anchors_at_the_bottom_left_of_its_cell() {
        let level = Level::new(&test_def());
        // Door cell (6, 4): bottom of the cell = top of the ground row 5.
        assert_eq!(level.door.rect.bottom(), 5. * TILE_SIZE);
        assert_eq!(level.door.rect.left(), 6. * TILE_SIZE);
    }
}