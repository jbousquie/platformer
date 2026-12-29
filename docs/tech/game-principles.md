---
type: Tech
title: Game Principles
description: Authoritative rules of the platformer: keys, door, blocks, explosive cubes, baddies, lives and score.
tags: [gameplay, rules, platformer]
sources: [tech/PROJECT.md, rules/DOCUMENTATION.md]
actor: automation/opencode
generated: true
verified: false
status: current
stale_after: 2027-12-29
---

# Game Principles

Reference document describing the rules and principles of the platformer, as
defined by the developer. It supersedes the obsolete GEMINI.md documentation.

## Overview

A 2D platformer in Rust (macroquad). The player progresses through levels by
collecting keys, then reaching the door. Level geometry can be modified by
moving blocks. Small explosive cubes can be used as weapons by the player
**and** by the baddies.

## Levels

Levels are **data files**, not code: each level is a RON file stored in
`assets/levels/` (loaded in filename order at startup — see
[src/world/level_defs.rs](../../src/world/level_defs.rs)). A level file
gives the level's size in **screen cells** (1024×768 px) and the counts of
cubes / blocks / baddies; the runtime applies the original calibrated
construction: three one-way 200×20 px platforms per cell at the original
offsets, a map bounded by 50 px ground/ceiling/walls, one key per cell, the
door at the center, and random spawns (blocks outside the player safe
zone). Adding a level means dropping a new file in that directory. There
are currently **6 levels**.

## Rendering and scale (calibration)

- The player, the terrain and the background are drawn from the art assets
  in `assets/pack/` (see `src/render/assets.rs`). The player sprite is drawn
  **2× taller than wide** (height = rectangle height, width = half, centered
  on the bottom edge — game-dev decision; trimmed content bbox as source);
  terrain tiles keep square cells. Physics dimensions and ratios never
  change when assets are applied.
- Baddies, cubes, blocks, keys and the door still render as flat-color
  rectangles (no enemy/item sprite in the pack yet).
- The camera shows the level at **half scale** (zoom `1/rect`, original
  scroll thresholds and clamps). This projection is part of the calibration:
  do not change it, it is what makes the original speeds and distances feel
  right.

## Menu and options

The game starts on a title **menu** (Play / Options / Quit):

- **Options** rebinds the four player actions (move left, move right, jump,
  interact), restores the default bindings, and toggles fullscreen. Bindings
  live in `Game::controls` ([src/core/controls.rs](../../src/core/controls.rs))
  and are passed to the player every frame.
- Menu navigation: arrow keys, ENTER confirms, ESC goes back (or quits from
  the main menu). The menu is also the landing point of the Game Over and
  Victory screens (ESC).

## Level objective

1. Collect **all keys** of the level.
2. Reach the **door** to go to the next level.

- The door **appears once all keys have been collected** (it is not drawn and
  has no collision before that).
- Reaching the armed door completes the level (+500 points) and loads the
  next one. Reaching the door of the **last** level wins the game (victory
  screen).

## The player

- Movement: left/right, jump, interact — four actions with **user-configurable
  key bindings** (default: arrows + `SPACE`), set from the menu's Options.
- Interaction (`SPACE`):
  - empty-handed: grab an explosive cube (priority) or a block;
  - holding a cube: drop it or **throw** it;
  - holding a block: release it (blocks cannot be thrown).
- The player dies on contact with:
  - a baddie;
  - an **armed** explosive cube (red state, see below).
- The player starts with **3 lives** (see *Lives and score* below). A death
  costs one life and respawns the player at the spawn point; the last death
  triggers the Game Over screen.

## The level

- Geometry is a **tilemap** ([src/world/tilemap.rs](../../src/world/tilemap.rs)):
  solid ground tiles (`#`) collide on all sides, one-way platform tiles (`=`)
  only catch bodies falling from above; out-of-bounds cells are solid, so
  bodies never leave the map.
- **Keys**: collectibles placed by the level file (a few per level). The
  collected-keys counter is displayed in the HUD.
- **Door**: level exit, placed by the level file; it **appears once every key
  has been collected** and ends the level when the player reaches it.
- Level geometry is **modifiable** by the player through blocks (build a
  staircase, a bridge, a wall, etc.); movable blocks are authored as `B`
  characters and spawned as entities.

## Blocks

- Solid objects: the player can stand on them, cubes bounce off them.
- Movable by the player (grab / release with `SPACE`); they change the level
  geometry.
- Cannot be thrown.
- Baddies can also grab and carry them.

## Explosive cubes

Small cubes that can be picked up and thrown. Their state is signalled by a
colour, and the colour defines whether they are armed:

| State | Colour | Armed? | Lethal? | Notes |
|---|---|---|---|---|
| Idle (on the ground) | Blue | No | No | Can be picked up again |
| Hooked (carried) | Yellow | Yes | No | Carried by the player or a baddie |
| Thrown (in flight) | Red | Yes | Yes | Kills anyone it collides with |

- **Arming**: a cube arms when a character (player or baddie) picks it up.
- **Lethality is limited to direct collision**: an armed red cube kills the
  character it collides with. There is no explosion, no blast area, no timer.
- **Disarming**: when the cube becomes blue again (it lands and settles), it
  is disarmed and can be picked up and used again.
- Both camps use them: a baddie can pick up a cube on the ground and throw it
  at the player; a thrown cube kills any baddie it hits (the cube is then
  consumed and disappears).

## Baddies

- Walk, jump randomly, turn around at walls and at platform edges (edge
  detection).
- Can grab and carry blocks (limited duration, ~3 to 10 s).
- Can pick up cubes and throw them at the player when facing them (limited
  hold duration, ~1 to 8 s).
- Periodically they "elevate" in a sine wave toward the ceiling and may drop
  whatever they carry.
- Contact with the player → death (see *Lives and score*).
- Can be eliminated by an armed (red) cube in flight.

## Lives and score

- The player starts with **3 lives**.
- On death with lives remaining: one life is lost, the player respawns at the
  spawn point and is **invincible for 2 seconds** (the player sprite blinks);
  whatever the player was carrying is dropped where it died.
- On the last death: **Game Over** screen — animated (pixel burst at the death
  position, title slam) — ENTER restarts the whole game, **ESC returns to the
  menu**.
- Score events:
  - collecting a key: **+100**;
  - eliminating a baddie (thrown-cube kill): **+50**;
  - completing a level: **+500**.
- Completing the last level shows the **Victory** screen with the final
  score.

## Visual style (16-bit)

- Flat-color rectangle rendering with the fixed original palette
  (see `BACKGROUND_COLOR`, `BOUNDS_COLOR`, `PLATFORM_COLOR`, `CUBE_*` in
  [src/core/constants.rs](../../src/core/constants.rs)).
- Half-scale camera (zoom `1/rect`) — part of the original calibration.
- The PNG assets in `assets/sprites/` are reserved for a future render
  pass; no procedural art is generated.

## Lethality summary

| Source | Target | Result |
|---|---|---|
| Baddie | Player | Death (life lost, respawn; Game Over at 0 lives) |
| Armed cube (red) | Player | Death (same as above) |
| Armed cube (red) | Baddie | Baddie + cube disappear (+50 points) |
| Disarmed cube (blue) | Anyone | No effect |
| Armed door | Player | Level completed (+500 points) |

## Implementation status

| Mechanic | Status |
|---|---|
| Player: movement, jump, grab/throw | ✅ implemented |
| Keys: collectible + HUD counter | ✅ implemented |
| Blocks: movable, solid | ✅ implemented |
| Cubes: blue/yellow/red states, throw, bounce | ✅ implemented |
| Red-cube lethality on contact (both camps) | ✅ implemented |
| Baddies: AI, carry blocks/cubes, throw | ✅ implemented |
| Door appearing after all keys | ✅ implemented |
| Next-level transition + level files in `assets/levels/` (6 levels) | ✅ implemented |
| Tilemap geometry (solid ground, one-way platforms) + tile collision | ✅ implemented |
| Title menu with options (key rebinding, fullscreen) | ✅ implemented |
| Animated Game Over screen (ESC → menu) | ✅ implemented |
| Victory screen after the last level | ✅ implemented |
| Real score (keys, baddies, levels) and lives with respawn | ✅ implemented |

## Code mapping

- Explosive cube = `Cube` ([src/entities/cube.rs](../../src/entities/cube.rs));
  its states are `CubeState::{Idle, Hooked, Thrown}` = blue / yellow / red.
- Keys = `Key` ([src/entities/key.rs](../../src/entities/key.rs)), stored in
  `Level::keys`.
- Door = `Door` ([src/entities/door.rs](../../src/entities/door.rs)); it is
  armed when `Level::keys` is empty (`Level::door_armed()`).
- Level files = `assets/levels/*.ron`, parsed by
  [src/world/level_defs.rs](../../src/world/level_defs.rs) (`load_levels`).
- Tilemap = `TileMap` ([src/world/tilemap.rs](../../src/world/tilemap.rs));
  body-vs-tile collision lives in `TileMap::resolve_body` (unit-tested).
- Control scheme = `ControlScheme`
  ([src/core/controls.rs](../../src/core/controls.rs)), rebound from the menu.
- Menu = [src/ui/menu.rs](../../src/ui/menu.rs).
- Death rules (baddie/cube contact, cube-vs-baddie resolution, door hit) live
  in [src/systems/lethality.rs](../../src/systems/lethality.rs) as pure,
  unit-tested functions.
- Game flow (level transitions, respawn, score) lives in
  [src/core/game.rs](../../src/core/game.rs).