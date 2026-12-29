//! Level definitions module
//!
//! Levels are **data files**, not code: each level is a RON file stored in
//! [`LEVEL_DIR`] (`assets/levels/`), loaded in filename order at startup.
//! Adding a level means dropping a new `.ron` file in that directory — no
//! other code change is required.
//!
//! A level file describes the level the way the original hand-calibrated
//! level did: its size in **screen cells** (1024×768 px each), how many
//! cubes / blocks / baddies are scattered in it. The runtime
//! [`Level`](crate::world::level::Level) applies the original construction
//! algorithm (platform layout per cell, bounded map, one key per cell, door
//! at the center, random spawns with a player safe zone) to those numbers.

use std::fs;

use serde::Deserialize;

/// Directory holding the level files, in progression order (filename sort).
pub const LEVEL_DIR: &str = "assets/levels";

/// Size of one screen-sized cell of a level, in world units.
pub const SCREEN_WIDTH: f32 = 1024.;
pub const SCREEN_HEIGHT: f32 = 768.;

/// Static description of a level, parsed from a RON file in [`LEVEL_DIR`].
#[derive(Debug, Clone, Deserialize)]
pub struct LevelDef {
    /// Display name shown in the HUD.
    pub name: String,
    /// Level width in screen cells.
    pub screen_cols: usize,
    /// Level height in screen cells.
    pub screen_rows: usize,
    /// Number of explosive cubes scattered in the level.
    pub cube_count: usize,
    /// Number of movable blocks scattered in the level.
    pub block_count: usize,
    /// Number of baddies scattered in the level.
    pub baddie_count: usize,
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

#[cfg(test)]
mod tests {
    use super::*;

    /// The shipped level directory must load: every file parses and describes
    /// a sane level.
    #[test]
    fn shipped_levels_load() {
        let levels = load_levels(LEVEL_DIR);
        assert!(levels.len() >= 6, "expected at least 6 levels");

        for def in &levels {
            assert!(!def.name.is_empty(), "level without a name");
            assert!(def.screen_cols >= 2 && def.screen_rows >= 2);
            assert!(def.cube_count > 0 && def.block_count > 0);
            assert!(def.baddie_count > 0);
        }
    }

    /// A RON fragment parses into a `LevelDef` with the expected fields.
    #[test]
    fn inline_ron_fragment_parses() {
        let text = r##"
            (
                name: "Fragment",
                screen_cols: 2,
                screen_rows: 2,
                cube_count: 8,
                block_count: 27,
                baddie_count: 8,
            )
        "##;
        let def: LevelDef = ron::from_str(text).expect("parse");
        assert_eq!(def.name, "Fragment");
        assert_eq!((def.screen_cols, def.screen_rows), (2, 2));
        assert_eq!((def.cube_count, def.block_count, def.baddie_count), (8, 27, 8));
    }
}