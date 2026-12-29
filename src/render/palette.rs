//! Palette module
//!
//! The game's fixed master palette: every pixel of every sprite is one of
//! these colors (16-bit era constraint — a defined, limited palette, in the
//! spirit of the NES/Sega masters). Sprite art refers to colors by single
//! characters; `'.'` is transparent.

use macroquad::prelude::Color;

/// Maps one art character to its palette color; `None` for transparent (`.`).
pub fn color_for(ch: char) -> Option<Color> {
    let c = match ch {
        '.' => return None,
        // Outline / ink
        'k' => Color::new(0.10, 0.09, 0.15, 1.0),
        'w' => Color::new(0.95, 0.95, 0.92, 1.0),
        // Player
        's' => Color::new(0.93, 0.72, 0.55, 1.0), // skin
        'h' => Color::new(0.45, 0.27, 0.15, 1.0), // hair
        'c' => Color::new(0.25, 0.47, 0.88, 1.0), // tunic
        'C' => Color::new(0.16, 0.31, 0.62, 1.0), // tunic dark
        'p' => Color::new(0.50, 0.31, 0.18, 1.0), // pants
        'b' => Color::new(0.28, 0.17, 0.10, 1.0), // boots
        'e' => Color::new(0.10, 0.10, 0.18, 1.0), // eye
        // Terrain
        'g' => Color::new(0.36, 0.66, 0.30, 1.0), // grass
        'G' => Color::new(0.24, 0.47, 0.21, 1.0), // grass dark
        'd' => Color::new(0.55, 0.36, 0.21, 1.0), // dirt
        'D' => Color::new(0.41, 0.26, 0.15, 1.0), // dirt dark
        'r' => Color::new(0.52, 0.52, 0.58, 1.0), // stone light
        'R' => Color::new(0.34, 0.34, 0.40, 1.0), // stone dark
        'n' => Color::new(0.74, 0.53, 0.30, 1.0), // wood
        'N' => Color::new(0.55, 0.38, 0.21, 1.0), // wood dark
        // Items
        'y' => Color::new(0.96, 0.83, 0.25, 1.0), // gold light
        'Y' => Color::new(0.72, 0.58, 0.13, 1.0), // gold dark
        'u' => Color::new(0.30, 0.48, 0.92, 1.0), // cube blue
        'U' => Color::new(0.19, 0.31, 0.66, 1.0), // cube blue dark
        'm' => Color::new(0.90, 0.26, 0.26, 1.0), // red light
        'M' => Color::new(0.64, 0.15, 0.15, 1.0), // red dark
        'v' => Color::new(0.62, 0.33, 0.84, 1.0), // door purple
        'V' => Color::new(0.44, 0.21, 0.60, 1.0), // door purple dark
        // Baddie
        'q' => Color::new(0.55, 0.62, 0.95, 1.0), // baddie light
        'Q' => Color::new(0.36, 0.42, 0.72, 1.0), // baddie dark
        _ => panic!("unknown palette character '{ch}'"),
    };
    Some(c)
}