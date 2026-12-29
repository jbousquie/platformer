//! Tilemap module
//!
//! Grid-based level geometry. The static parts of a level (ground, walls,
//! platforms) are tiles stored in a [`TileMap`]; movable blocks are *not*
//! stored here — they are spawned as entities from the level definition and
//! live in [`crate::world::level::Level::blocks`].
//!
//! The tilemap is the data structure a future full tilemap renderer will use:
//! levels are authored as grids of tile characters (see
//! [`LevelDef`](crate::world::level_defs::LevelDef)), and this module provides
//! both collision and drawing against that grid.

use macroquad::prelude::*;

/// A static tile id. One tile = one square cell of [`TILE_SIZE`] world units.
#[derive(Debug, PartialEq, Clone, Copy)]
pub enum Tile {
    /// Nothing: no collision, no drawing.
    Empty,
    /// Solid terrain (dirt/rock). Collides on all sides.
    Ground,
    /// One-way platform: solid from above only, passable from the sides and
    /// below (matches the old `platforms: Vec<Rect>` behaviour).
    Platform,
}

/// Result of resolving one moving body against the tilemap.
#[derive(Debug, Default, Clone, Copy)]
pub struct TileHit {
    /// Resolved position (top-left corner of the body).
    pub position: Vec2,
    /// True if the body landed on a solid tile or platform this step.
    pub on_ground: bool,
    /// True if the body hit a solid tile horizontally (wall).
    pub hit_wall: bool,
    /// True if the body hit a solid tile from below (ceiling).
    pub hit_ceiling: bool,
}

/// A rectangular level grid of [`Tile`]s.
#[derive(Debug, Clone)]
pub struct TileMap {
    /// Tile edge length in world units.
    pub tile_size: f32,
    /// Number of columns.
    pub cols: usize,
    /// Number of rows.
    pub rows: usize,
    /// Cells, row-major (`cells[row * cols + col]`).
    cells: Vec<Tile>,
}

impl TileMap {
    /// Creates an empty grid of the given size.
    pub fn new(cols: usize, rows: usize, tile_size: f32) -> Self {
        Self {
            tile_size,
            cols,
            rows,
            cells: vec![Tile::Empty; cols * rows],
        }
    }

    /// The tile at `(col, row)`; out-of-bounds reads return [`Tile::Ground`]
    /// so bodies never leak outside the map.
    pub fn get(&self, col: i32, row: i32) -> Tile {
        if col < 0 || row < 0 || col >= self.cols as i32 || row >= self.rows as i32 {
            return Tile::Ground;
        }
        self.cells[row as usize * self.cols + col as usize]
    }

    /// Sets the tile at `(col, row)`; out-of-bounds writes are ignored.
    pub fn set(&mut self, col: i32, row: i32, tile: Tile) {
        if col < 0 || row < 0 || col >= self.cols as i32 || row >= self.rows as i32 {
            return;
        }
        self.cells[row as usize * self.cols + col as usize] = tile;
    }

    /// World size of the map.
    pub fn size(&self) -> Vec2 {
        vec2(self.cols as f32 * self.tile_size, self.rows as f32 * self.tile_size)
    }

    /// True if `(col, row)` is solid or a platform (used for edge detection).
    pub fn standable_at(&self, col: i32, row: i32) -> bool {
        !matches!(self.get(col, row), Tile::Empty)
    }

    /// Resolves a moving AABB against the tile grid.
    ///
    /// The body moves by `velocity * dt`; solid [`Tile::Ground`] cells block
    /// on all sides, [`Tile::Platform`] cells only catch the body when it
    /// falls onto them from above. One axis at a time (X first, then Y),
    /// clamping to the deepest penetration found along the move.
    pub fn resolve_body(
        &self,
        pos: Vec2,
        size: Vec2,
        velocity: Vec2,
        dt: f32,
    ) -> TileHit {
        let ts = self.tile_size;
        let mut hit = TileHit {
            position: pos + velocity * dt,
            ..Default::default()
        };

        // --- X axis: solid tiles block horizontal movement. ---
        if velocity.x != 0. {
            let top = hit.position.y;
            let bottom = hit.position.y + size.y - 1.0; // epsilon: touching a wall side is not overlap
            let row_range = self.rows_span(top, bottom);
            if velocity.x > 0. {
                let col = (hit.position.x + size.x) / ts;
                for row in row_range.clone() {
                    if self.get(col.floor() as i32, row) == Tile::Ground {
                        hit.position.x = col.floor() * ts - size.x;
                        hit.hit_wall = true;
                    }
                }
            } else {
                let col = hit.position.x / ts;
                for row in row_range.clone() {
                    if self.get(col.floor() as i32, row) == Tile::Ground {
                        hit.position.x = (col.floor() + 1.) * ts;
                        hit.hit_wall = true;
                    }
                }
            }
        }

        // --- Y axis: solid tiles block both ways; platforms only from above. ---
        if velocity.y > 0. {
            let left = hit.position.x + 1.0;
            let right = hit.position.x + size.x - 1.0;
            let col_range = self.cols_span(left, right);
            let prev_bottom = pos.y + size.y;
            let new_bottom = hit.position.y + size.y;
            let row_min = (prev_bottom / ts).floor().max(0.) as i32;
            let row_max = (new_bottom / ts).floor() as i32;
            for row in row_min..=row_max {
                for col in col_range.clone() {
                    let tile = self.get(col, row);
                    let catchable = match tile {
                        Tile::Ground => true,
                        // One-way: only catch if the body was above the tile top.
                        Tile::Platform => prev_bottom <= row as f32 * ts + 1.0,
                        Tile::Empty => false,
                    };
                    if catchable && new_bottom > row as f32 * ts {
                        hit.position.y = row as f32 * ts - size.y;
                        hit.on_ground = true;
                    }
                }
            }
        } else if velocity.y < 0. {
            // Rising: only the row of the body's top edge can be a ceiling
            // (checking the whole body span would catch the floor below).
            let left = hit.position.x + 1.0;
            let right = hit.position.x + size.x - 1.0;
            let col_range = self.cols_span(left, right);
            let row = (hit.position.y / ts).floor().max(0.) as i32;
            for col in col_range.clone() {
                if self.get(col, row) == Tile::Ground {
                    hit.position.y = (row + 1) as f32 * ts;
                    hit.hit_ceiling = true;
                }
            }
        }

        hit
    }

    /// Inclusive row range covering `[top, bottom]` world coordinates.
    fn rows_span(&self, top: f32, bottom: f32) -> std::ops::RangeInclusive<i32> {
        let r0 = (top / self.tile_size).floor().max(0.) as i32;
        let r1 = (bottom / self.tile_size).floor() as i32;
        r0..=r1.max(r0)
    }

    /// Inclusive column range covering `[left, right]` world coordinates.
    fn cols_span(&self, left: f32, right: f32) -> std::ops::RangeInclusive<i32> {
        let c0 = (left / self.tile_size).floor().max(0.) as i32;
        let c1 = (right / self.tile_size).floor() as i32;
        c0..=c1.max(c0)
    }

    /// Draws every non-empty tile of the grid.
    ///
    /// Placeholder renderer (flat colors); the sprite tileset replaces it in
    /// the rendering milestone. Ground tiles get a grass strip on top when
    /// the cell above is not ground (simple auto-tiling).
    pub fn draw(&self) {
        let ts = self.tile_size;
        let dirt = Color::new(0.54, 0.35, 0.20, 1.0);
        let dirt_dark = Color::new(0.40, 0.25, 0.14, 1.0);
        let grass = Color::new(0.35, 0.64, 0.31, 1.0);
        let wood = Color::new(0.72, 0.51, 0.29, 1.0);

        for row in 0..self.rows {
            for col in 0..self.cols {
                let x = col as f32 * ts;
                let y = row as f32 * ts;
                match self.get(col as i32, row as i32) {
                    Tile::Empty => {}
                    Tile::Ground => {
                        draw_rectangle(x, y, ts, ts, if row % 2 == 0 { dirt } else { dirt_dark });
                        if self.get(col as i32, row as i32 - 1) != Tile::Ground {
                            draw_rectangle(x, y, ts, ts * 0.3, grass);
                        }
                    }
                    Tile::Platform => {
                        draw_rectangle(x, y, ts, ts * 0.4, wood);
                    }
                }
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A 4x4 grid, 32-unit tiles, with a solid floor on the last row.
    fn floor_map() -> TileMap {
        let mut map = TileMap::new(4, 4, 32.);
        for col in 0..4 {
            map.set(col, 3, Tile::Ground);
        }
        map
    }

    #[test]
    fn body_lands_on_solid_floor() {
        let map = floor_map();
        // Body just above the floor, falling.
        let hit = map.resolve_body(vec2(10., 60.), vec2(20., 30.), vec2(0., 100.), 0.1);
        assert!(hit.on_ground);
        assert_eq!(hit.position.y, 3. * 32. - 30.);
    }

    #[test]
    fn body_passes_through_platform_from_below() {
        let mut map = floor_map();
        map.set(1, 2, Tile::Platform);
        // Rising through the platform row: no ceiling effect (platforms are
        // not solid from below).
        let hit = map.resolve_body(vec2(40., 80.), vec2(20., 20.), vec2(0., -200.), 0.1);
        assert!(!hit.on_ground);
        assert!(!hit.hit_ceiling);

        // Falling onto the same platform from above: caught.
        let hit = map.resolve_body(vec2(40., 40.), vec2(20., 20.), vec2(0., 200.), 0.1);
        assert!(hit.on_ground);
        assert_eq!(hit.position.y, 2. * 32. - 20.);
    }

    #[test]
    fn body_is_blocked_by_wall_and_reports_it() {
        let mut map = floor_map();
        map.set(2, 1, Tile::Ground);
        // Moving right into the wall column.
        let hit = map.resolve_body(vec2(30., 40.), vec2(20., 20.), vec2(300., 0.), 0.1);
        assert!(hit.hit_wall);
        assert_eq!(hit.position.x, 2. * 32. - 20.);
    }

    #[test]
    fn body_is_blocked_by_ceiling_when_rising() {
        let mut map = floor_map();
        map.set(0, 0, Tile::Ground);
        // Rising into the top solid tile.
        let hit = map.resolve_body(vec2(5., 40.), vec2(20., 20.), vec2(0., -300.), 0.1);
        assert!(hit.hit_ceiling);
        assert_eq!(hit.position.y, 1. * 32.);
    }

    #[test]
    fn out_of_bounds_is_solid() {
        let map = floor_map();
        assert_eq!(map.get(-1, 0), Tile::Ground);
        assert_eq!(map.get(0, -1), Tile::Ground);
        assert_eq!(map.get(99, 0), Tile::Ground);
        assert_eq!(map.get(0, 99), Tile::Ground);
    }
}