# assets/

Runtime data and art assets of the game.

## `levels/`

One **RON file per level** (`01.ron`, `02.ron`, …), loaded in filename order
(= progression order). A level file gives the level's size in screen cells
(1024×768 px) and the counts of cubes / blocks / baddies; the runtime
applies the original calibrated construction (platforms per cell, bounded
map, one key per cell, door at center, random spawns). See
[src/world/level_defs.rs](../src/world/level_defs.rs) for the exact format.

## `sprites/`, `fonts/`, `sounds/` — original assets, not wired yet

These directories hold the **original CC0 assets** (credits in
`LICENSE & CREDITS.txt` and the root README): knight, slimes, world
tileset, platforms, coin, fruit spritesheets, a pixel font and sound
effects. They are **not loaded by the code yet**: the game currently
renders flat-color rectangles with the original palette. When a render
pass wires them in, this is the seam to use — entities keep their physics
and rules, only the drawing changes (nearest-neighbor sampling for the
pixel-art look).