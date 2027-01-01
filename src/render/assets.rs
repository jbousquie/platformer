//! Assets module
//!
//! Loads the game's art assets once (`assets/pack/`) and provides
//! aspect-preserving draw helpers. Frame grids are fixed constants
//! documented per sheet; the game's rectangles stay the physics ones, and
//! sprites are fitted inside them (contain, centered) so nothing is
//! stretched.

use std::sync::OnceLock;

use macroquad::prelude::*;

/// Number of frames, frame width and frame height of a vertical strip
/// sheet (frames stacked top to bottom at column 0).
type Strip = (usize, u32, u32);

// --- Frame grids (sheet size / frame size) ---
/// Player idle: 32×160 sheet, 4 frames of 32×40.
pub const PLAYER_IDLE: Strip = (4, 32, 40);
/// Player run: 30×320 sheet, 8 frames of 30×40.
pub const PLAYER_RUN: Strip = (8, 30, 40);
/// Player jump: 30×40 sheet, 1 frame.
pub const PLAYER_JUMP: Strip = (1, 30, 40);

// --- Trimmed content bbox per frame (x, y, w, h inside the frame cell) ---
// Measured on the shipped sheets (non-transparent pixels); the sprite is
// stretched from this bbox to fill the entity rectangle exactly (game-dev
// decision: the character fills its old rectangle, physics untouched).
/// Idle frames: all four share the same bbox.
pub const PLAYER_IDLE_TRIM: [(i32, i32, i32, i32); 4] = [(10, 4, 11, 35); 4];
/// Run frames: per-frame bbox (poses vary).
pub const PLAYER_RUN_TRIM: [(i32, i32, i32, i32); 8] = [
    (3, 4, 23, 35),
    (4, 4, 20, 35),
    (6, 4, 15, 35),
    (8, 4, 16, 35),
    (3, 4, 23, 35),
    (4, 4, 20, 35),
    (6, 4, 14, 35),
    (8, 4, 15, 35),
];
/// Jump frame bbox.
pub const PLAYER_JUMP_TRIM: (i32, i32, i32, i32) = (8, 4, 15, 35);
/// Tileset cell edge in the 960×320 sheet (30×10 cells).
pub const TILESET_CELL: u32 = 32;
/// Grass cap strip: source rect in the tileset sheet (tile cell (1, 1) at
/// sheet (32, 32); the cell's grass band is its bottom 7 rows, i.e. sheet
/// y 57..64 — the top 25 rows of the cell are transparent). Drawn as a
/// strip on top of dirt so the visible grass aligns with the collision top
/// (feet stand on the grass, not float above it).
pub const TILE_GRASS_CAP: (i32, i32, i32, i32) = (32, 57, 32, 7);
/// Orange speckled tile, tileset cell (7, 5) — the orange half of the door:
/// texture of the movable blocks (game-dev decision). The cell's top 7 rows
/// are transparent; the source rect crops them out so the drawn texture
/// fills the block rect edge to edge (block dimensions stay 60×60).
pub const TILE_BLOCK: (i32, i32, i32, i32) = (7 * 32, 5 * 32 + 7, 32, 25);
// --- Robot baddie sheet (210×195, hand-laid rows: Sprite+Idle, Attack,
// Walk, Run+Life bar, Dead, Jump, Extra). Per-frame source cells measured
// on the sheet (uniform cells per row so frames don't jitter); each cell is
// stretched over the baddie rectangle, which stays the physics one
// (game-dev decision: the robot occupies exactly the old baddie rect). ---
/// Robot sheet size, for the fit tests below.
#[cfg(test)]
pub const ROBOT_SHEET: (i32, i32) = (210, 195);
/// Idle row: 3 frames (the leftmost robot of the row is the "Sprite"
/// reference frame and is not part of the animation).
pub const ROBOT_IDLE: [(i32, i32, i32, i32); 3] =
    [(44, 8, 11, 15), (59, 8, 11, 15), (73, 8, 11, 15)];
/// Walk row: 4 frames.
pub const ROBOT_WALK: [(i32, i32, i32, i32); 4] = [
    (1, 66, 13, 14),
    (16, 66, 13, 14),
    (32, 66, 13, 14),
    (47, 66, 13, 14),
];
/// Dead row: 10 frames (collapse into a sparking wreck).
pub const ROBOT_DEAD: [(i32, i32, i32, i32); 10] = [
    (0, 125, 14, 13),
    (14, 125, 14, 13),
    (28, 125, 14, 13),
    (42, 125, 14, 13),
    (55, 125, 14, 13),
    (68, 125, 14, 13),
    (82, 125, 14, 13),
    (98, 125, 14, 13),
    (115, 125, 14, 13),
    (133, 125, 14, 13),
];
/// Jump row: 9 frames (crouch, launch, airborne, land).
pub const ROBOT_JUMP: [(i32, i32, i32, i32); 9] = [
    (1, 151, 11, 15),
    (17, 151, 11, 15),
    (33, 151, 11, 15),
    (49, 151, 11, 15),
    (65, 151, 11, 15),
    (81, 151, 11, 15),
    (96, 151, 11, 15),
    (111, 151, 11, 15),
    (126, 151, 11, 15),
];
/// Plain dirt tile, tileset cell (col, row).
pub const TILE_DIRT: (i32, i32) = (0, 2);
/// Stone tile, tileset cell (col, row).
pub const TILE_STONE: (i32, i32) = (5, 2);
/// Background decor magnification (game-dev decision: the 2× experiment
/// was reverted — 1× means the screen-height fit of the original
/// calibration).
pub const BACKGROUND_SCALE: f32 = 1.0;

/// The loaded art assets, built on first use.
pub struct Assets {
    pub idle: Texture2D,
    pub run: Texture2D,
    pub jump: Texture2D,
    pub background: Texture2D,
    pub tileset: Texture2D,
    pub robots: Texture2D,
}

/// The global assets, loaded once with nearest-neighbor filtering.
pub fn assets() -> &'static Assets {
    static ASSETS: OnceLock<Assets> = OnceLock::new();
    ASSETS.get_or_init(|| {
        set_default_filter_mode(FilterMode::Nearest);
        Assets {
            idle: load("assets/pack/Player/Player_Idle.png"),
            run: load("assets/pack/Player/Player_run.png"),
            jump: load("assets/pack/Player/Player_jump.png"),
            background: load("assets/pack/Background/Background.png"),
            tileset: load("assets/pack/Tileset/Tileset.png"),
            robots: load("assets/pack/Robots/itchio_full_frames_robot.png"),
        }
    })
}

/// Synchronous texture load (the game runs single-threaded and loads the
/// whole pack once, at first draw).
fn load(path: &str) -> Texture2D {
    let bytes = std::fs::read(path)
        .unwrap_or_else(|err| panic!("cannot read asset `{path}`: {err}"));
    Texture2D::from_file_with_format(&bytes, None)
}

impl Assets {
    /// Draws one frame of a vertical strip sheet, **stretched to fill
    /// `rect` exactly** (the frame's trimmed content bbox, measured on the
    /// sheet, fills the entity rectangle; the character fills its old
    /// rectangle, physics dimensions untouched). `flip_x` mirrors the frame.
    pub fn draw_strip_frame(
        &self,
        tex: &Texture2D,
        strip: Strip,
        frame: usize,
        rect: Rect,
        flip_x: bool,
        trim: (i32, i32, i32, i32),
    ) {
        let (count, _fw, fh) = strip;
        let frame = frame % count.max(1);
        let src = Rect::new(
            trim.0 as f32,
            frame as f32 * fh as f32 + trim.1 as f32,
            trim.2 as f32,
            trim.3 as f32,
        );
        draw_texture_ex(
            tex,
            rect.x,
            rect.y,
            WHITE,
            DrawTextureParams {
                dest_size: Some(vec2(rect.w, rect.h)),
                source: Some(src),
                flip_x,
                ..Default::default()
            },
        );
    }

    /// Draws one robot frame (sheet-coord source rect) stretched to fill
    /// `rect` exactly — the robot sprite occupies exactly the old baddie
    /// rectangle, physics dimensions untouched. `flip_x` mirrors the frame
    /// for the left/right facing.
    pub fn draw_robot(&self, src: (i32, i32, i32, i32), rect: Rect, flip_x: bool) {
        draw_texture_ex(
            &self.robots,
            rect.x,
            rect.y,
            WHITE,
            DrawTextureParams {
                dest_size: Some(vec2(rect.w, rect.h)),
                source: Some(Rect::new(
                    src.0 as f32,
                    src.1 as f32,
                    src.2 as f32,
                    src.3 as f32,
                )),
                flip_x,
                ..Default::default()
            },
        );
    }

    /// Fills `rect` with one tileset cell, using square cells of edge
    /// `cell` (the tile is never distorted); tiles are laid from the
    /// top-left of `rect`.
    pub fn draw_tile_fill(&self, cell: (i32, i32), rect: Rect, cell_size: f32) {
        let src = (
            cell.0 * TILESET_CELL as i32,
            cell.1 * TILESET_CELL as i32,
            TILESET_CELL as i32,
            TILESET_CELL as i32,
        );
        self.draw_tile_tiled(src, rect, cell_size, cell_size);
    }

    /// Stretches one source rectangle of the tileset over `rect` (single
    /// draw; used for the grass cap strip over a platform and the block
    /// texture). `tint` multiplies the texture color.
    pub fn draw_tile_stretch(
        &self,
        src: (i32, i32, i32, i32),
        rect: Rect,
        tint: Color,
    ) {
        draw_texture_ex(
            &self.tileset,
            rect.x,
            rect.y,
            tint,
            DrawTextureParams {
                dest_size: Some(vec2(rect.w, rect.h)),
                source: Some(Rect::new(
                    src.0 as f32,
                    src.1 as f32,
                    src.2 as f32,
                    src.3 as f32,
                )),
                ..Default::default()
            },
        );
    }

    /// Tiles a source rectangle over `rect` with `cell_w`×`cell_h` cells,
    /// from the top-left; stops at the rect edges (last cell may clip).
    pub fn draw_tile_tiled(
        &self,
        src: (i32, i32, i32, i32),
        rect: Rect,
        cell_w: f32,
        cell_h: f32,
    ) {
        let mut y = rect.y;
        while y < rect.y + rect.h - 0.5 {
            let mut x = rect.x;
            while x < rect.x + rect.w - 0.5 {
                draw_texture_ex(
                    &self.tileset,
                    x,
                    y,
                    WHITE,
                    DrawTextureParams {
                        dest_size: Some(vec2(cell_w, cell_h)),
                        source: Some(Rect::new(
                            src.0 as f32,
                            src.1 as f32,
                            src.2 as f32,
                            src.3 as f32,
                        )),
                        ..Default::default()
                    },
                );
                x += cell_w;
            }
            y += cell_h;
        }
    }

    /// Draws the background strip across the whole screen (screen space),
    /// magnified by [`BACKGROUND_SCALE`] on both axes and tiled
    /// horizontally. The strip is vertically centred, so at 1× it fills
    /// the screen exactly as the original calibration did.
    pub fn draw_background(&self) {
        let sw = screen_width();
        let sh = screen_height();
        let scale = (sh / 480.) * BACKGROUND_SCALE;
        let cell_w = 160. * scale;
        let cell_h = 480. * scale;
        let y0 = (sh - cell_h) / 2.0;
        let mut x = 0.;
        while x < sw {
            draw_texture_ex(
                &self.background,
                x,
                y0,
                WHITE,
                DrawTextureParams {
                    dest_size: Some(vec2(cell_w, cell_h)),
                    ..Default::default()
                },
            );
            x += cell_w;
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Every trim bbox stays inside its frame cell.
    #[test]
    fn trims_fit_inside_frames() {
        for (strip, trims) in [
            (PLAYER_IDLE, PLAYER_IDLE_TRIM.iter()),
            (PLAYER_RUN, PLAYER_RUN_TRIM.iter()),
        ] {
            for &(x, y, w, h) in trims {
                assert!(x >= 0 && y >= 0);
                assert!(
                    x + w <= strip.1 as i32 && y + h <= strip.2 as i32,
                    "trim ({x},{y},{w},{h}) outside frame {:?}×{}",
                    strip.1,
                    strip.2
                );
            }
        }
        let (x, y, w, h) = PLAYER_JUMP_TRIM;
        assert!(x + w <= PLAYER_JUMP.1 as i32 && y + h <= PLAYER_JUMP.2 as i32);
    }

    /// Every robot frame cell stays inside the 210×195 sheet.
    #[test]
    fn robot_frames_fit_inside_sheet() {
        for cells in [
            ROBOT_IDLE.iter(),
            ROBOT_WALK.iter(),
            ROBOT_DEAD.iter(),
            ROBOT_JUMP.iter(),
        ] {
            for &(x, y, w, h) in cells {
                assert!(
                    x >= 0 && y >= 0 && x + w <= ROBOT_SHEET.0 && y + h <= ROBOT_SHEET.1,
                    "robot cell ({x},{y},{w},{h}) outside {}×{}",
                    ROBOT_SHEET.0,
                    ROBOT_SHEET.1
                );
            }
        }
    }

    /// The frame grids match the shipped sheet sizes.
    #[test]
    fn frame_grids_match_sheets() {
        // (count * frame_h == sheet height) for the strip sheets.
        assert_eq!(PLAYER_IDLE.0 * PLAYER_IDLE.2 as usize, 160);
        assert_eq!(PLAYER_RUN.0 * PLAYER_RUN.2 as usize, 320);
        assert_eq!(PLAYER_JUMP.0 * PLAYER_JUMP.2 as usize, 40);
        assert_eq!(TILESET_CELL, 32);
    }
}