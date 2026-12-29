# PLATFORMER GAME

A 2D platformer game built with Rust and [macroquad](https://macroquad.rs/).

Collect every key to unlock the exit door, reshape the level with movable
blocks, and fight baddies with explosive cubes — the same weapons they throw
at you.

## How to Play

-   **Menu**: the game starts on a title menu — `Play`, `Options` (rebind the
    four actions, toggle fullscreen, restore defaults), `Quit`.
-   **Move Left/Right**: Left and Right arrow keys (rebindable).
-   **Jump**: Up arrow key (rebindable).
-   **Grab/Throw**: `SPACE` (rebindable) to grab a nearby explosive cube or
    block. Press it again to throw the cube or release the block. Blocks
    cannot be thrown.
-   **Objective**: collect all keys — the exit door then appears — and reach
    it to go to the next level. The game has **6 levels** (data files in
    `assets/levels/`, built on the original screen-cell construction); you
    have 3 lives, and you score points for keys, baddie kills and level
    completions. On Game Over, `ENTER` replays and `ESC` returns to the menu.

## Documentation

-   **Player documentation** (French): [docs/user/](docs/user/README.md) —
    one page per in-game feature (controls, keys and door, blocks, explosive
    cubes, baddies, HUD, game over).
-   **Technical documentation**: [docs/tech/](docs/tech/README.md) — project
    vision (`PROJECT.md`), game rules (`game-principles.md`), implementation
    plan (`PLAN.md`), code architecture (`ARCHITECTURE.md`).
-   **Documentation rules**: [docs/rules/](docs/rules/README.md).

> The former `GEMINI.md` guide has been removed; the documentation above
> supersedes it.

## Game Entities

### Baddies

Baddies are enemies that roam the level. They walk back and forth, randomly
jump, and turn around at platform edges. They can grab and carry blocks, pick
up explosive cubes and throw them at the player. Touching a baddie is
lethal: Game Over. The only way to eliminate a baddie is a thrown (red)
explosive cube.

### Explosive Cubes

Small cubes that are blue when idle (disarmed), yellow when carried (armed)
and red when thrown (armed and lethal on contact). A red cube kills whoever
it touches — baddies or player — and becomes blue again once it lands, ready
to be picked up and used again.

### Keys

Keys are collectible items. Collecting all of them unlocks the exit door,
which ends the level.

## License & Credits

The player, terrain and background are drawn from the 32×32-style assets in
`assets/pack/` (fitted inside the game rectangles without distortion);
baddies/cubes/blocks/keys/door still render as flat-color rectangles.
`assets/mellow/`, `assets/fonts/` and `assets/sounds/` are reserved for
future passes. Credits for the asset packs:

### LICENSE for all assets:

Creative Commons Zero (CC0)

### CREDIT:

**SPRITES by analogStudios_:**
- knight (https://analogstudios.itch.io/camelot)
- slime (https://analogstudios.itch.io/dungeonsprites)
- platforms and coin (https://analogstudios.itch.io/four-seasons-platformer-sprites)

**SPRITES by RottingPixels:**
- world_tileset and fruit (https://rottingpixels.itch.io/four-seasons-platformer-tileset-16x16free)

**SOUNDS by Brackeys, Asbjørn Thirslund**

**MUSIC by Brackeys, Sofia Thirslund**

**FONTS by Jayvee Enaguas - HarvettFox96 - (https://www.dafont.com/pixel-operator.font?l[]=10&l[]=1)**