# assets/

Runtime data of the game, loaded at startup. Two families:

## `levels/`

One **RON file per level** (`01.ron`, `02.ron`, …), loaded in filename order
(= progression order). A level file describes the tilemap (one character per
tile: `.` empty, `#` solid ground, `=` one-way platform, `B` movable block),
the entity spawns (`Key`, `Cube`, `Block`, `Baddie`), the player spawn cell
and the door cell. See
[src/world/level_defs.rs](../src/world/level_defs.rs) for the exact format.

## `sprites/` (reserved — not used yet)

Future home of the **art assets**. The rendering code currently draws a
procedural placeholder spritesheet (pixel art grids in
[src/render/sprites.rs](../src/render/sprites.rs)); when real assets land,
they go here and the placeholder is replaced — nothing else in the codebase
should change, entities only ask the atlas for named frames
(`player_run0`, `cube_idle`, …).

Intended layout (to be finalized with the first asset drop):

```
assets/sprites/
├── manifest.ron        frame names -> source rect in the sheet + fps
├── characters.png      player / baddies spritesheet
├── items.png           cubes, keys, door, blocks
└── tiles.png           ground / platform tileset
```

Rules:

- one PNG per family, frames on a fixed grid (16×16 or 8×8 px), recorded in
  `manifest.ron` (no magic numbers in the code);
- nearest-neighbor sampling (pixel art), transparent background;
- frame names stay the ones the code already uses (`render::sprites`).