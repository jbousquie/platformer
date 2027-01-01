# assets/

Runtime data and art assets of the game.

## `levels/`

One **RON file per level** (`01.ron`, `02.ron`, …), loaded in filename order
(= progression order). A level file gives the level's size in screen cells
(1024×768 px) and the counts of cubes / blocks / baddies; the runtime
applies the original calibrated construction (platforms per cell, bounded
map, one key per cell, door at center, random spawns). See
[src/world/level_defs.rs](../src/world/level_defs.rs) for the exact format.

## `pack/` — wired in (32×32-style assets)

Used by `src/render/assets.rs`:

- `pack/Player/Player_Idle.png` (4 frames 32×40), `Player_run.png`
  (8 frames 30×40), `Player_jump.png` (1 frame): player animation;
- `pack/Tileset/Tileset.png` (32×32 cells): dirt fill (ground), grass cap
  strip (top of ground, platforms — the cap cell is a 7-row band, its top
  25 rows are transparent), dirt (ceiling), stone (walls), orange speckled
  tile cell (7, 5) (movable blocks; its top 7 rows are transparent and
  cropped out of the source rect);
- `pack/Background/Background.png` (160×480): screen-space background
  strip, tiled horizontally, drawn at `BACKGROUND_SCALE`× (currently 1× —
  the 2× experiment was reverted by the game-dev);
- `pack/Robots/itchio_full_frames_robot.png` (210×195, hand-laid rows
  Sprite+Idle / Attack / Walk / Run+Life / Dead / Jump / Extra): baddie
  robot sprites — Idle (3), Walk (4, mirrored for left/right), Jump (9)
  and Dead (10) rows cropped as per-frame source cells
  (`ROBOT_IDLE`, `ROBOT_WALK`, `ROBOT_JUMP`, `ROBOT_DEAD`); the sprite is
  drawn magnified by `BADDIE_SPRITE_SCALE` (1.3× → 65 world over the 50×50
  rectangle, a touch above the 60 block), bottom-anchored then lifted by
  `BADDIE_SPRITE_LIFT` (4 world px ≈ 2 screen px) so the thin legs clear
  the grass cap. `BADDIE_SIZE` was enlarged from the original 40 to 50
  (full player size) per game-dev request; hitbox = rectangle.

The player sprite is drawn **2× its rectangle** (50×100 world, 1:2 ratio),
bottom-anchored on the rectangle's bottom edge (game-dev decision: the
knight dominates the baddies); the hitbox stays the original 50×50. The
frame's trimmed content bbox (measured on the sheet) is stretched into that
box. Frame grids and trims live in `src/render/assets.rs` (constants
`PLAYER_IDLE`, `PLAYER_RUN`, `PLAYER_JUMP`, `*_TRIM`, `TILE_*`,
`BACKGROUND_SCALE`).

## `mellow/` — reserved

Additional tileset/parallax pack (Mellow Platformer): not wired yet, kept
as an alternative art source.

## `fonts/`, `sounds/` — not wired yet

Pixel font and sound effects, present in the repo but not loaded by the
code yet.

The former `sprites/` directory (knight, slimes, tileset, coin…) was
removed by the developer when `pack/` landed; baddies now render with the
`pack/Robots/` robot sheet (see above).