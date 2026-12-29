//! Level definitions module
//!
//! Static registry describing every level of the game. Adding a level means
//! appending a [`LevelDef`] here — no other code change is required.

/// Size of one screen-sized cell of a level, in world units.
pub const SCREEN_WIDTH: f32 = 1024.;
pub const SCREEN_HEIGHT: f32 = 768.;

/// Static description of a level: its size in screen cells and how it is
/// populated. The runtime [`Level`](crate::world::level::Level) is built
/// from a definition.
pub struct LevelDef {
    /// Display name shown in the HUD.
    pub name: &'static str,
    /// Level width in screen cells.
    pub screen_cols: usize,
    /// Level height in screen cells.
    pub screen_rows: usize,
    /// Number of explosive cubes spawned at random positions.
    pub cube_count: usize,
    /// Number of movable blocks spawned at random positions.
    pub block_count: usize,
    /// Number of baddies spawned at random positions.
    pub baddie_count: usize,
}

/// Registry of the game levels, in progression order.
pub const LEVEL_DEFS: &[LevelDef] = &[
    LevelDef {
        name: "Level 1",
        screen_cols: 2,
        screen_rows: 2,
        cube_count: 8,
        block_count: 27,
        baddie_count: 8,
    },
    LevelDef {
        name: "Level 2",
        screen_cols: 3,
        screen_rows: 2,
        cube_count: 10,
        block_count: 30,
        baddie_count: 10,
    },
    LevelDef {
        name: "Level 3",
        screen_cols: 2,
        screen_rows: 3,
        cube_count: 12,
        block_count: 33,
        baddie_count: 12,
    },
];