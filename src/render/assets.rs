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
/// Tileset cell edge in the 960×320 sheet (30×10 cells).
pub const TILESET_CELL: u32 = 32;
/// Grass-topped dirt tile, tileset cell (col, row).
pub const TILE_GRASS_TOP: (i32, i32) = (0, 1);
/// Plain dirt tile, tileset cell (col, row).
pub const TILE_DIRT: (i32, i32) = (0, 2);
/// Stone tile, tileset cell (col, row).
pub const TILE_STONE: (i32, i32) = (5, 2);

/// The loaded art assets, built on first use.
pub struct Assets {
    pub idle: Texture2D,
    pub run: Texture2D,
    pub jump: Texture2D,
    pub background: Texture2D,
    pub tileset: Texture2D,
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

/// Largest `src_ratio`-shaped rectangle (w/h) fitted inside `rect`,
/// centered — the sprite keeps its ratio, the rect keeps its size.
pub fn fit_rect(rect: Rect, src_ratio: f32) -> Rect {
    if rect.w / rect.h > src_ratio {
        // Rect is wider than the source: fit the height.
        let w = rect.h * src_ratio;
        Rect::new(rect.x + (rect.w - w) / 2., rect.y, w, rect.h)
    } else {
        // Rect is taller than the source: fit the width.
        let h = rect.w / src_ratio;
        Rect::new(rect.x, rect.y + (rect.h - h) / 2., rect.w, h)
    }
}

impl Assets {
    /// Draws one frame of a vertical strip sheet inside `rect`, preserving
    /// the frame ratio; `flip_x` mirrors the frame (facing left).
    pub fn draw_strip_frame(
        &self,
        tex: &Texture2D,
        strip: Strip,
        frame: usize,
        rect: Rect,
        flip_x: bool,
    ) {
        let (count, fw, fh) = strip;
        let frame = frame % count.max(1);
        let src = Rect::new(0., frame as f32 * fh as f32, fw as f32, fh as f32);
        let dest = fit_rect(rect, fw as f32 / fh as f32);
        draw_texture_ex(
            tex,
            dest.x,
            dest.y,
            WHITE,
            DrawTextureParams {
                dest_size: Some(vec2(dest.w, dest.h)),
                source: Some(src),
                flip_x,
                ..Default::default()
            },
        );
    }

    /// Fills `rect` with one tileset cell, using square cells of edge
    /// `cell` (the tile is never distorted); tiles are laid from the
    /// top-left of `rect`.
    pub fn draw_tile_fill(&self, cell: (i32, i32), rect: Rect, cell_size: f32) {
        let src = Rect::new(
            cell.0 as f32 * TILESET_CELL as f32,
            cell.1 as f32 * TILESET_CELL as f32,
            TILESET_CELL as f32,
            TILESET_CELL as f32,
        );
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
                        dest_size: Some(vec2(cell_size, cell_size)),
                        source: Some(src),
                        ..Default::default()
                    },
                );
                x += cell_size;
            }
            y += cell_size;
        }
    }

    /// Draws the background strip across the whole screen (screen space),
    /// uniformly scaled to the screen height and tiled horizontally.
    pub fn draw_background(&self) {
        let sw = screen_width();
        let sh = screen_height();
        let scale = sh / 480.;
        let cell_w = 160. * scale;
        let mut x = 0.;
        while x < sw {
            draw_texture_ex(
                &self.background,
                x,
                0.,
                WHITE,
                DrawTextureParams {
                    dest_size: Some(vec2(cell_w, sh)),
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

    /// A sprite fitted in a wider rect keeps its ratio and stays centered.
    #[test]
    fn fit_in_wide_rect_is_height_fitted_and_centered() {
        let fitted = fit_rect(Rect::new(0., 0., 100., 40.), 30. / 40.);
        assert!((fitted.h - 40.).abs() < 0.01);
        assert!((fitted.w - 30.).abs() < 0.01);
        assert!((fitted.x - 35.).abs() < 0.01);
    }

    /// A sprite fitted in a taller rect keeps its ratio and stays centered.
    #[test]
    fn fit_in_tall_rect_is_width_fitted_and_centered() {
        let fitted = fit_rect(Rect::new(0., 0., 40., 100.), 32. / 40.);
        assert!((fitted.w - 40.).abs() < 0.01);
        assert!((fitted.h - 50.).abs() < 0.01);
        assert!((fitted.y - 25.).abs() < 0.01);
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