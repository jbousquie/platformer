//! Sprites module
//!
//! Procedural spritesheet: every sprite is pixel art defined as an ASCII
//! grid (one character per pixel, see [`palette`]); at first use all grids
//! are packed into a single texture, drawn with nearest-neighbor filtering
//! and `flip_x` for the 16-bit look.

use std::collections::HashMap;
use std::sync::OnceLock;

use macroquad::prelude::*;

use super::palette::color_for;

/// One sprite: pixel rows, top to bottom; `'.'` is transparent.
pub struct SpriteDef {
    /// Frame name (the mirrored variant is `name_m`).
    pub name: &'static str,
    /// Pixel rows; all rows of one sprite share the same length.
    pub rows: &'static [&'static str],
}

/// All sprites of the game, in atlas order.
pub const SPRITES: &[SpriteDef] = &[
    // --- Player: idle (blink), run (2), jump, fall ---
    SpriteDef {
        name: "player_idle0",
        rows: &[
            "................",
            ".....hhhhhh.....",
            "....hhhhhhhh....",
            "....hhsssshh....",
            "....hsssssssh...",
            "....hsessesh....",
            "....hsssssssh...",
            ".....ssssss.....",
            "....cccccccc....",
            "...cccccccccc...",
            "...sccccccccs...",
            "...sCCCCCCCCs...",
            "....ppp..ppp....",
            "....ppp..ppp....",
            "....bbb..bbb....",
            "................",
        ],
    },
    SpriteDef {
        name: "player_idle1",
        rows: &[
            "................",
            ".....hhhhhh.....",
            "....hhhhhhhh....",
            "....hhsssshh....",
            "....hsssssssh...",
            "....hsssssssh...",
            "....hsssssssh...",
            ".....ssssss.....",
            "....cccccccc....",
            "...cccccccccc...",
            "...sccccccccs...",
            "...sCCCCCCCCs...",
            "....ppp..ppp....",
            "....ppp..ppp....",
            "....bbb..bbb....",
            "................",
        ],
    },
    SpriteDef {
        name: "player_run0",
        rows: &[
            "................",
            ".....hhhhhh.....",
            "....hhhhhhhh....",
            "....hhsssshh....",
            "....hsssssssh...",
            "....hsessesh....",
            "....hsssssssh...",
            ".....ssssss.....",
            "....cccccccc....",
            "...cccccccccc...",
            "..sccccccccccs..",
            "...CCCCCCCCCc...",
            "....ppp.ppp.....",
            "....pp...pp.....",
            "...bbb...bb.....",
            "................",
        ],
    },
    SpriteDef {
        name: "player_run1",
        rows: &[
            "................",
            "................",
            ".....hhhhhh.....",
            "....hhhhhhhh....",
            "....hhsssshh....",
            "....hsssssssh...",
            "....hsessesh....",
            "....hsssssssh...",
            ".....ssssss.....",
            "....cccccccc....",
            "...cccccccccc...",
            "..sccccccccccs..",
            "...CCCCCCCCCc...",
            ".....ppppp......",
            "....bb...bb.....",
            "................",
        ],
    },
    SpriteDef {
        name: "player_jump",
        rows: &[
            "................",
            ".....hhhhhh.....",
            "....hhhhhhhh....",
            "....hhsssshh....",
            "....hsssssssh...",
            "....hsessesh....",
            "....hsssssssh...",
            "s....ssssss....s",
            ".s..cccccc..s...",
            ".s.cccccccc.s...",
            "...CCCCCCCC.....",
            "....ppp.ppp.....",
            "....bb...bb.....",
            "................",
            "................",
            "................",
        ],
    },
    SpriteDef {
        name: "player_fall",
        rows: &[
            "................",
            ".....hhhhhh.....",
            "....hhhhhhhh....",
            "....hhsssshh....",
            "....hsssssssh...",
            "....hsessesh....",
            "....hsssssssh...",
            ".....ssssss.....",
            "s...cccccccc...s",
            ".s.cccccccccc.s.",
            "...CCCCCCCC.....",
            "....ppp.ppp.....",
            "....bb...bb.....",
            "................",
            "................",
            "................",
        ],
    },
    // --- Baddie: idle, run (2), jump ---
    SpriteDef {
        name: "baddie_idle0",
        rows: &[
            "................",
            "................",
            ".....qqqqqq.....",
            "....qqqqqqqq....",
            "...qqqqqqqqqq...",
            "...qeqqqqqqeq...",
            "...qqqqqqqqqq...",
            "...qqQQQQQQqq...",
            "..qqqqqqqqqqqq..",
            "..qqQQQQQQQQqq..",
            "..qqqqqqqqqqqq..",
            "...QQQQQQQQQQ...",
            "....QQ....QQ....",
            "................",
            "................",
            "................",
        ],
    },
    SpriteDef {
        name: "baddie_run0",
        rows: &[
            "................",
            "................",
            "................",
            ".....qqqqqq.....",
            "....qqqqqqqq....",
            "...qqqqqqqqqq...",
            "...qeqqqqqqeq...",
            "...qqqqqqqqqq...",
            "..qqQQQQQQQQqq..",
            "..qqqqqqqqqqqq..",
            ".qqQQQQQQQQQQqq.",
            ".QQQQQQQQQQQQQQ.",
            ".QQ..........QQ.",
            "................",
            "................",
            "................",
        ],
    },
    SpriteDef {
        name: "baddie_run1",
        rows: &[
            "................",
            "................",
            ".....qqqqqq.....",
            "....qqqqqqqq....",
            "...qqqqqqqqqq...",
            "...qeqqqqqqeq...",
            "...qqqqqqqqqq...",
            "...qqQQQQQQqq...",
            "..qqqqqqqqqqqq..",
            "..qqQQQQQQQQqq..",
            "..qqqqqqqqqqqq..",
            "...QQQQQQQQQQ...",
            ".....QQ..QQ.....",
            "................",
            "................",
            "................",
        ],
    },
    SpriteDef {
        name: "baddie_jump",
        rows: &[
            "......qqqq......",
            ".....qqqqqq.....",
            "....qqqqqqqq....",
            "....qeqqqqeq....",
            "....qqqqqqqq....",
            "....qqQQQQqq....",
            "....qqqqqqqq....",
            "....qQQQQQQq....",
            "....qqqqqqqq....",
            ".....QQQQQQ.....",
            "......QQQQ......",
            "................",
            "................",
            "................",
            "................",
            "................",
        ],
    },
    // --- Explosive cubes: idle (blue), hooked (yellow), thrown (red, 2) ---
    SpriteDef {
        name: "cube_idle",
        rows: &[
            "kkkkkkkk",
            "kuuuuuuk",
            "kuuuuuuk",
            "kuuuuuuk",
            "kUUUUUuk",
            "kUUUUUuk",
            "kUUUUUuk",
            "kkkkkkkk",
        ],
    },
    SpriteDef {
        name: "cube_hooked",
        rows: &[
            "kkkkkkkk",
            "kyyyyyyk",
            "kyyyyyyk",
            "kyyyyyyk",
            "kYYYYYyk",
            "kYYYYYyk",
            "kYYYYYyk",
            "kkkkkkkk",
        ],
    },
    SpriteDef {
        name: "cube_thrown0",
        rows: &[
            "kkkkkkkk",
            "kmmmmmmk",
            "kmmmmmmk",
            "kmmmmmmk",
            "kMMMMMmk",
            "kMMMMMmk",
            "kMMMMMmk",
            "kkkkkkkk",
        ],
    },
    SpriteDef {
        name: "cube_thrown1",
        rows: &[
            "kkkkkkkk",
            "kmMMMMmk",
            "kMMMMMMk",
            "kMMMMMMk",
            "kmmmmmmk",
            "kmmmmmmk",
            "kmmmmmmk",
            "kkkkkkkk",
        ],
    },
    // --- Key (2 sparkle frames), door, block ---
    SpriteDef {
        name: "key0",
        rows: &[
            ".yyy....",
            "y...y...",
            "y...y...",
            ".yyy....",
            "...y....",
            "...yy...",
            "...y....",
            "...yyy..",
        ],
    },
    SpriteDef {
        name: "key1",
        rows: &[
            ".YYY....",
            "Y...Y...",
            "Y...Y...",
            ".YYY....",
            "...Y....",
            "...YY...",
            "...Y....",
            "...YYY..",
        ],
    },
    SpriteDef {
        name: "door",
        rows: &[
            "................",
            "..VVVVVVVVVVVV..",
            "..VvvvvvvvvvvV..",
            "..VvvvvvvvvvvV..",
            "..VvvvvvvvvvvV..",
            "..VvvvvvvvvvvV..",
            "..VvvvvvvvvvvV..",
            "..VvvvvvvvvvvV..",
            "..VvvvvvvvvvvV..",
            "..VvvvvvvvvvvV..",
            "..VvvvvvyyvvvV..",
            "..VvvvvvyyvvvV..",
            "..VvvvvvvvvvvV..",
            "..VvvvvvvvvvvV..",
            "..VVVVVVVVVVVV..",
            "................",
        ],
    },
    SpriteDef {
        name: "block",
        rows: &[
            "kkkkkkkk",
            "knnnnnnk",
            "knNnnNnk",
            "knNnnNnk",
            "knNnnNnk",
            "knNnnNnk",
            "knnnnnnk",
            "kkkkkkkk",
        ],
    },
    // --- Tiles ---
    SpriteDef {
        name: "tile_ground",
        rows: &[
            "dddddddd",
            "ddDddddD",
            "dddddddd",
            "dDdddddd",
            "dddddddd",
            "dddDdddd",
            "dddddddd",
            "DddddDdd",
        ],
    },
    SpriteDef {
        name: "tile_ground_top",
        rows: &[
            "gggggggg",
            "ggGgggGg",
            "GGGGGGGG",
            "dddddddd",
            "ddDddddD",
            "dddddddd",
            "dDdddddd",
            "dddddddd",
        ],
    },
    SpriteDef {
        name: "tile_platform",
        rows: &[
            "nnnnnnnn",
            "nNnnnnNn",
            "nnnnnnnn",
            "NNNNNNNN",
            "........",
            "........",
            "........",
            "........",
        ],
    },
];

/// A packed spritesheet: one texture, named frames (and mirrored variants).
pub struct Sprites {
    texture: Texture2D,
    frames: HashMap<String, Rect>,
}

impl Sprites {
    /// Source rectangle of a frame inside the atlas.
    pub fn frame(&self, name: &str) -> Rect {
        *self.frames.get(name).unwrap_or_else(|| {
            panic!("unknown sprite frame '{name}'")
        })
    }

    /// Draws a frame at `pos` with world size `size`, mirrored when
    /// `flip_x` (facing left).
    pub fn draw(&self, name: &str, pos: Vec2, size: Vec2, flip_x: bool) {
        draw_texture_ex(
            &self.texture,
            pos.x,
            pos.y,
            WHITE,
            DrawTextureParams {
                dest_size: Some(size),
                source: Some(self.frame(name)),
                flip_x,
                ..Default::default()
            },
        );
    }
}

/// The global sprite atlas, built on first use.
pub fn atlas() -> &'static Sprites {
    static ATLAS: OnceLock<Sprites> = OnceLock::new();
    ATLAS.get_or_init(build)
}

/// Name of the animation frame `i` of `count` frames at `fps`, cycling over
/// time (no per-entity state needed).
pub fn anim(base: &str, count: usize, fps: f32) -> String {
    let i = (get_time() as f32 * fps) as usize % count;
    format!("{base}{i}")
}

/// Packs every sprite into one texture.
fn build() -> Sprites {
    // Layout: single column with 1 px padding between frames.
    let pad = 1;
    let width = SPRITES
        .iter()
        .map(|s| s.rows[0].chars().count())
        .max()
        .unwrap() as u16;
    let height: u16 = SPRITES
        .iter()
        .map(|s| s.rows.len() as u16 + pad)
        .sum::<u16>()
        + pad;

    let mut bytes = vec![0u8; (width as usize) * (height as usize) * 4];
    let mut frames = HashMap::new();
    let mut y = pad;

    for def in SPRITES {
        let h = def.rows.len() as u16;
        let w = def.rows[0].chars().count() as u16;
        frames.insert(def.name.to_string(), Rect::new(0., y as f32, w as f32, h as f32));
        blit(&mut bytes, width, pad, y, def.rows);
        y += h + pad;
    }

    let image = Image {
        bytes,
        width,
        height,
    };
    let texture = Texture2D::from_image(&image);
    // Crisp pixels for the 16-bit look: no bilinear blending.
    set_default_filter_mode(FilterMode::Nearest);

    Sprites { texture, frames }
}

/// Writes one sprite's pixels into the atlas buffer at `(pad, y)`.
fn blit(pixels: &mut [u8], atlas_width: u16, x0: u16, y0: u16, rows: &[&str]) {
    for (row_i, row) in rows.iter().enumerate() {
        for (col_i, ch) in row.chars().enumerate() {
            if let Some(color) = color_for(ch) {
                let x = x0 as usize + col_i;
                let y = y0 as usize + row_i;
                let idx = (y * atlas_width as usize + x) * 4;
                pixels[idx] = (color.r * 255.) as u8;
                pixels[idx + 1] = (color.g * 255.) as u8;
                pixels[idx + 2] = (color.b * 255.) as u8;
                pixels[idx + 3] = (color.a * 255.) as u8;
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// All sprite rows of one sprite must share the same length (rectangular
    /// art), otherwise the atlas would be misaligned.
    #[test]
    fn sprite_art_is_rectangular() {
        for def in SPRITES {
            let width = def.rows[0].chars().count();
            for (i, row) in def.rows.iter().enumerate() {
                assert_eq!(
                    row.chars().count(),
                    width,
                    "sprite `{}`: row {i} has {} chars, expected {width}",
                    def.name,
                    row.chars().count()
                );
            }
        }
    }

    /// Frame names must be unique.
    #[test]
    fn sprite_names_are_unique() {
        let mut names: Vec<&str> = SPRITES.iter().map(|s| s.name).collect();
        let before = names.len();
        names.sort_unstable();
        names.dedup();
        assert_eq!(names.len(), before, "duplicate sprite name");
    }
}