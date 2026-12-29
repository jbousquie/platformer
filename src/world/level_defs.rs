//! Level definitions module
//!
//! Levels are **data files**, not code: each level is a RON file stored in
//! [`LEVEL_DIR`] (`assets/levels/`), loaded in filename order at startup.
//! Adding a level means dropping a new `.ron` file in that directory — no
//! other code change is required.
//!
//! A level file describes:
//!
//! - `name`: display name shown in the HUD;
//! - `tiles`: the tilemap, one string per row (top to bottom), one character
//!   per tile — `.` empty, `#` solid ground, `=` one-way platform,
//!   `B` movable block (spawned as an entity, the static cell stays empty);
//! - `player_spawn`: `(col, row)` cell the player appears in (the loader
//!   snaps it to the nearest standable cell in that column);
//! - `door`: `(col, row)` cell whose **bottom-left** corner anchors the exit
//!   door (the door stands on the tile below that cell);
//! - `entities`: list of `(kind, tile)` spawns — `Key`, `Cube`, `Block`,
//!   `Baddie` — placed at the top-left corner of the given tile cell.

use std::fs;

use serde::Deserialize;

/// Directory holding the level files, in progression order (filename sort).
pub const LEVEL_DIR: &str = "assets/levels";

/// One entity spawn request from a level file.
#[derive(Debug, Clone, Copy, PartialEq, Deserialize)]
pub enum EntityKind {
    /// Collectible key.
    Key,
    /// Explosive cube.
    Cube,
    /// Movable block.
    Block,
    /// Enemy.
    Baddie,
}

/// One entity spawn: what to spawn and where (tile cell).
#[derive(Debug, Clone, Copy, Deserialize)]
pub struct EntitySpawn {
    /// What to spawn.
    pub kind: EntityKind,
    /// Tile cell `(col, row)`; the entity's top-left corner is anchored here.
    pub tile: (i32, i32),
}

/// Static description of a level, parsed from a RON file in [`LEVEL_DIR`].
/// The runtime [`Level`](crate::world::level::Level) is built from a
/// definition.
#[derive(Debug, Clone, Deserialize)]
pub struct LevelDef {
    /// Display name shown in the HUD.
    pub name: String,
    /// Tilemap rows, top to bottom; see the module docs for the legend.
    pub tiles: Vec<String>,
    /// `(col, row)` cell the player appears in.
    pub player_spawn: (i32, i32),
    /// `(col, row)` cell anchoring the exit door (bottom-left corner).
    pub door: (i32, i32),
    /// Entity spawns (keys, cubes, blocks, baddies).
    pub entities: Vec<EntitySpawn>,
}

/// Loads every level file of `dir`, sorted by filename (progression order).
///
/// Panics with an explicit message if the directory is missing, empty, or if
/// a file fails to parse — level authoring mistakes must fail loudly.
pub fn load_levels(dir: &str) -> Vec<LevelDef> {
    let entries = match fs::read_dir(dir) {
        Ok(entries) => entries,
        Err(err) => panic!(
            "level directory `{dir}` not found ({err}); \
             run the game from the project root (cargo run)",
        ),
    };

    let mut paths: Vec<_> = entries
        .filter_map(|e| e.ok().map(|e| e.path()))
        .filter(|p| p.extension().is_some_and(|ext| ext == "ron"))
        .collect();
    paths.sort();

    assert!(!paths.is_empty(), "no level file (*.ron) in `{dir}`");

    paths
        .iter()
        .map(|path| {
            let text = fs::read_to_string(path)
                .unwrap_or_else(|err| panic!("cannot read {}: {err}", path.display()));
            ron::from_str(&text)
                .unwrap_or_else(|err| panic!("cannot parse {}: {err}", path.display()))
        })
        .collect()
}

/// Number of rows of a level definition.
pub fn level_rows(def: &LevelDef) -> usize {
    def.tiles.len()
}

/// Number of columns of a level definition (widest row).
pub fn level_cols(def: &LevelDef) -> usize {
    def.tiles.iter().map(|row| row.chars().count()).max().unwrap_or(0)
}

/// Parses one tile character into its [`Tile`](crate::world::tilemap::Tile).
///
/// Returns `None` for `B` (movable block: spawned as an entity, not stored in
/// the static grid) and for unknown characters (authoring error).
pub fn parse_tile_char(ch: char) -> Option<crate::world::tilemap::Tile> {
    use crate::world::tilemap::Tile;
    match ch {
        '.' | ' ' => Some(Tile::Empty),
        '#' => Some(Tile::Ground),
        '=' => Some(Tile::Platform),
        _ => None,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The shipped level directory must load: every file parses, rows are
    /// rectangular, and each level has a spawn, a door and a few entities.
    #[test]
    fn shipped_levels_load() {
        let levels = load_levels(LEVEL_DIR);
        assert!(levels.len() >= 6, "expected at least 6 levels");

        for def in &levels {
            assert!(!def.name.is_empty(), "level without a name");
            assert!(!def.tiles.is_empty(), "level `{}` has no tiles", def.name);

            let cols = level_cols(def);
            for row in &def.tiles {
                assert_eq!(
                    row.chars().count(),
                    cols,
                    "level `{}`: ragged tile rows",
                    def.name
                );
            }

            // Spawn and door cells must exist inside the grid.
            let rows = level_rows(def) as i32;
            let (sc, sr) = def.player_spawn;
            assert!(
                (0..cols as i32).contains(&sc) && (0..rows).contains(&sr),
                "level `{}`: spawn out of bounds",
                def.name
            );
            let (dc, dr) = def.door;
            assert!(
                (0..cols as i32).contains(&dc) && (0..rows).contains(&dr),
                "level `{}`: door out of bounds",
                def.name
            );

            // A level needs keys (the door objective) and at least one baddie.
            assert!(
                def.entities.iter().any(|e| e.kind == EntityKind::Key),
                "level `{}` has no keys",
                def.name
            );
            assert!(
                def.entities.iter().any(|e| e.kind == EntityKind::Baddie),
                "level `{}` has no baddies",
                def.name
            );

            // The runtime level must build from the definition.
            let level = crate::world::level::Level::new(def);
            assert!(level.width > 0. && level.height > 0.);
            assert_eq!(level.total_keys, def.entities.iter().filter(|e| e.kind == EntityKind::Key).count() as u32);
        }
    }

    /// A RON fragment parses into a `LevelDef` with the expected fields.
    #[test]
    fn inline_ron_fragment_parses() {
        let text = r##"
            (
                name: "Fragment",
                tiles: [".", "#"],
                player_spawn: (0, 0),
                door: (0, 0),
                entities: [(kind: Key, tile: (0, 0))],
            )
        "##;
        let def: LevelDef = ron::from_str(text).expect("parse");
        assert_eq!(def.name, "Fragment");
        assert_eq!(level_cols(&def), 1);
        assert_eq!(level_rows(&def), 2);
        assert_eq!(def.entities[0].kind, EntityKind::Key);
        assert_eq!(def.entities[0].tile, (0, 0));
    }
}