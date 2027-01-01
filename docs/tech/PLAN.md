---
type: Tech
title: Plan
description: Plan d'implémentation par jalons, avec statut d'avancement et critères d'acceptation.
tags: [plan, milestones, platformer]
sources: [tech/PROJECT.md, tech/game-principles.md]
actor: automation/opencode
generated: true
verified: false
status: current
stale_after: 2027-12-29
---

# Plan d'implémentation

Jalons ordonnés ; chaque jalonné implémenté met à jour son statut, reçoit son
bilan technique (`docs/tech/`) et sa page utilisateur (`docs/user/`, français)
— règles 3 et 6 de [CONSISTENCY.md](../rules/CONSISTENCY.md).

| Jalon | Contenu | Statut |
|---|---|---|
| M0 | Socle : dépendances à jour (macroquad 0.4.16, rand 0.10.5), compilation sans warning | ✅ fait |
| M1 | Architecture documentaire (OKF, README par répertoire, principles/plan/vision) | ✅ fait |
| M2 | Porte + niveaux : porte visible quand toutes les clés sont prises, transition niveau suivant, registre de niveaux | ✅ fait |
| M3 | Score et vies réels (HUD) | ✅ fait |
| M4 | Refactor architecture code (voir ARCHITECTURE.md §Évaluation) | ✅ fait |
| M5 | Tests des primitives (collecte, léthalités, collisions) | ✅ fait |
| M6 | Niveaux data-driven : fichiers RON dans `assets/levels/`, tilemap, collision tuiles, correctif caméra | ✅ fait |
| M7 | Menu + options (remapping, fullscreen), Game Over animé (ESC → menu), 6 niveaux | ✅ fait |
| M8 | Rendu 16 bits : spritesheets procéduraux, palette fixe, tuiles dessinées | ✅ fait |
| M9 | Retour à la calibration d'origine (niveaux ~4 écrans, grille par cellules, densité) + organisation `assets/` pour les futurs assets d'art | ✅ fait |
| M10 | Revert gameplay : caméra/physique/couleurs/niveaux d'origine (undo M8-M9 gameplay), menu et files conservés | ✅ fait |
| M11 | Branchement des assets `assets/pack/` (joueur, tileset, fond) avec ratios préservés | ✅ fait |
| M12 | ESC/gamepad → menu pendant un niveau, correctif plate-forme invisible, échelle du fond réglée à ×1 (essai ×2 reverté) | ✅ fait |
| M13 | Baddies texturés avec la sheet Robots (idle/marche/saut/mort) + animation de mort | ✅ fait |

## Bilan M2 — Porte et niveaux

Critères d'acceptation initiaux :

- La porte n'existe (ni collisions ni rendu) que si `clés collectées == total`
  → `Level::door_armed()` (`keys.is_empty()`), rendu et collision gated par ce
  predicate ([src/world/level.rs](../../src/world/level.rs),
  [src/entities/door.rs](../../src/entities/door.rs)). ✅
- Le contact joueur + porte armée déclenche la transition vers le niveau
  suivant (ou l'écran de victoire si dernier niveau) → `Game::check_door` +
  `Game::start_next_level`, écran `ui/victory.rs`. ✅
- Le HUD affiche l'état de la porte (« Door: locked/open ») →
  [src/ui/gui.rs](../../src/ui/gui.rs). ✅
- Tests : collecte des clés → porte armée ; contact avant → rien →
  `world::level::tests::door_is_armed_only_when_all_keys_collected` +
  `systems::lethality::tests::door_only_ends_level_when_armed`. ✅
- Registre de niveaux : `LEVEL_DEFS` (3 niveaux : 2×2, 3×2, 2×3 écrans). ✅

## Bilan M3 — Score et vies

- Le HUD affiche de vraies valeurs (plus de placeholders figés). ✅
- Source des points (décision autonome, modifiable par le développeur) :
  clé **+100**, baddie éliminé **+50**, niveau terminé **+500** ; l'écran de
  Game Over et de Victoire affichent le score final.
- Vies : **3** au départ ; mort → perte d'une vie + respawn au point d'apparition
  avec **2 s d'invincibilité** (sprite clignotant), l'objet porté est lâché là
  où le joueur est mort ; dernière mort → Game Over.

## Bilan M4 — Refactor

L'architecture plate a été remplacée par `core/ world/ entities/ systems/ ui/`
et `Item` → `Cube` ; voir [ARCHITECTURE.md](ARCHITECTURE.md). Changement
coordonné code + docs + tests dans la même modification (règles 5 et 7).

## Bilan M5 — Tests

`cargo test` : 9 tests unitaires sur les primitives, sans fenêtre :

- léthalités : contact baddie, seul le cube rouge tue le joueur, un cube lancé
  tue au plus un baddie (consommé), plusieurs cubes plusieurs baddies, cube
  bleu inoffensif, porte armée seulement ;
- niveau : tailles dérivées du registre, porte armée seulement si plus de
  clé, porte posée au sol dans les bornes.

## Bilan M6 — Niveaux data-driven et tilemap

- Les niveaux ne sont plus du code : chaque niveau est un fichier RON dans
  `assets/levels/` (tri par nom = ordre de progression), parsé par
  `load_levels` ([src/world/level_defs.rs](../../src/world/level_defs.rs)).
  La même logique de niveau sert à tous les niveaux : la donnée varie.
- Format d'un fichier : `name`, `tiles` (une chaîne par rangée, une tuile par
  caractère : `.` vide, `#` sol, `=` plate-forme un-voie, `B` bloc mobile),
  `player_spawn`, `door`, `entities` (clés, cubes, blocs, baddies).
- Tilemap ([src/world/tilemap.rs](../../src/world/tilemap.rs)) : `Tile` +
  `TileMap::resolve_body` (AABB contre la grille, axe par axe) remplace les
  `Rect` de plateformes/sol/murs ; la physique consomme la grille
  ([src/systems/physics.rs](../../src/systems/physics.rs)). Structure prête
  pour un vrai renderer de tilemap.
- Correctif caméra : le zoom passait de `1/rect` à `2/rect`
  (`Camera2D::from_display_rect` en macroquad) — les bandes noires à gauche
  du niveau disparaissent.
- Tests : 18 au total (tilemap : atterrissage, plate-forme un-voie, mur,
  plafond, hors-bornes ; niveau : grille, blocs `B`, spawn, porte ; loader :
  les 6 fichiers livrés se chargent, fragment RON inline).

## Bilan M7 — Menu, options, Game Over animé

- Menu titre (`ui/menu.rs`) : Play / Options / Quit ; Options : remapping des
  quatre actions (`ControlScheme` passé au joueur chaque frame), restauration
  des défauts, fullscreen. Navigation flèches, ENTER valide, ESC recule.
- Game Over animé (`ui/game_over.rs`) : explosion de pixels à la position de
  mort, screen shake, titre « slam » ; ENTER rejoue, **ESC retourne au menu**.
  Victoire : ESC retourne au menu aussi.
- 6 niveaux livrés (`assets/levels/01..06.ron`) : Meadow, Quarry, Caverns,
  Skybridge, Fortress, Gauntlet — tailles, reliefs et peuplements croissants.

## Bilan M8 — Rendu 16 bits

- **Palette maîtresse fixe** ([src/render/palette.rs](../../src/render/palette.rs)) :
  ~28 couleurs nommées par un caractère ; tout le pixel art du jeu en découle.
- **Spritesheet procédural** ([src/render/sprites.rs](../../src/render/sprites.rs)) :
  chaque sprite est une grille ASCII (joueur idle/run/jump/fall, baddie,
  cubes bleu/jaune/rouge, clé, porte, bloc, tuiles sol/herbe/plate-forme) ;
  packé au démarrage dans une seule texture, filtrage `Nearest`, miroir via
  `flip_x`. Animations = cycles de frames sur l'horloge globale.
- La tilemap dessine ses tuiles avec ce tileset (auto-tiling herbe/terre) ;
  le ciel devient bleu.
- **Correctif « pieds dans le vide »** : la cellule herbe du tileset n'est
  qu'une bande (25 rangées transparentes au-dessus) ; l'étirer en pleine
  cellule faisait flotter le joueur au-dessus de l'herbe visible. Le sol est
  désormais dessiné en terre + bande de couronne d'herbe (cap) collée au
  haut de la cellule de collision, les plate-formes en cap étiré : les pieds
  posent exactement sur l'herbe visible.
- Tests : la grille ASCII de chaque sprite doit être rectangulaire et les
  noms de frames uniques (`render::sprites::tests`) — 20 tests au total.

## Bilan M9 — Calibration d'origine et organisation des assets

Constat : les niveaux générés par reliefs (M6/M7) étaient plus petits et
plus vides que le niveau d'origine ; la mesure et la densité d'obstacles
étaient perdues. Retour à la calibration :

- **Grille par cellules écran** : 1 cellule = 32×24 tuiles (1024×768 px) ;
  niveaux = 2×2, 3×2, 2×3, 3×3, 4×2, 3×4 cellules — le niveau 1 fait de
  nouveau ~4 écrans comme à l'origine.
- **Plate-formes par cellule** aux offsets d'origine (`(6,4)`, `(16,11)`,
  `(25,18)`, 6 tuiles), carte bornée (2 tuiles de sol/plafond/murs), une clé
  par cellule, porte au centre, spawn en bas à gauche.
- **Densité d'obstacles d'origine** : ≈ 5 blocs + 2 cubes + 2 baddies par
  cellule (27 blocs au niveau 1) — les montées en empilant les blocs, qui
  rendaient le niveau dynamique, fonctionnent de nouveau.
- **Tailles d'entités reviennent aux valeurs d'origine** (`BLOCK_SIZE` /
  `KEY_SIZE` = `PLAYER_SIZE × 1.2`) ; les constantes de déplacement
  (vitesse, saut, gravité, IA baddie) n'avaient pas changé et le restent.
- **Organisation des assets** : `assets/README.md` décrit `levels/` (existant)
  et `sprites/` (réservé aux futurs assets d'art : manifest + PNG par
  famille) ; le rendu ne demande que des frames nommés à l'atlas, donc les
  vrais assets remplaceront le placeholder procédural sans toucher au reste
  du code. Aucun asset n'est ajouté pour l'instant.

## Bilan M10 — Retour à la calibration d'origine (revert gameplay)

Constat utilisateur : après M9, le jeu restait injouable — l'échelle à
l'écran doublée (zoom « corrigé » de `1/rect` à `2/rect`), collisions
tuiles différentes des collisions d'origine, couleurs/sprites ajoutés.
Revert du gameplay vers le code calibré d'origine (`caa2eb1`) :

- **Caméra** : zoom d'origine `1/rect` (vue à demi-échelle, seuils de scroll
  d'origine) — le « correctif » `2/rect` doublait vitesse et distances
  perçues ; le code caméra (seuils `SCREEN_QUARTER_*`, clamps) est celui
  d'origine.
- **Physique** : résolutions de collisions d'origine (rectangles :
  plateformes un-voie, sol/plafond/murs, blocs) — la tilemap et sa
  collision `resolve_body` sont supprimées.
- **Niveaux** : construction d'origine appliquée aux données du fichier
  (plateformes 200×20 par cellule d'écran 1024×768, bornes 50 px, une clé
  par cellule, porte au centre, spawns aléatoires avec zone de sécurité
  joueur) ; le fichier RON ne garde que `screen_cols/rows` et les
  comptages cubes/blocs/baddies.
- **Rendu** : rectangles aux couleurs d'origine (fond noir, bornes jaunes,
  plateformes vertes, cubes bleu/jaune/rouge…) ; le spritesheet procédural
  et la palette ajoutés en M8 sont supprimés.
- Conservés : menu/options (remapping, fullscreen), Game Over animé
  (ESC → menu), score/vies/porte, stockage des niveaux en fichiers.
- Tests : 12 (léthalités 6, niveau 4, loader 2).

## Bilan M11 — Branchement des assets `pack/`

- `src/render/assets.rs` charge une fois les textures du pack
  (`Player_Idle/run/jump`, `Tileset`, `Background`) avec filtrage
  `Nearest` ; grilles de frames en constantes documentées.
- **Proportions du sprite joueur** (décision game-dev après revue visuelle) :
  le sprite est dessiné **2× plus haut que large** (hauteur = hauteur du
  rectangle 50×50, largeur = 25, centré et ancré au sol ; bbox de contenu
  mesurée sur le sheet comme source) ; les tuiles restent en cellules
  carrées ; les rectangles de collision ne bougent pas.
- Terrain : sol = rangée de tuiles herbe/terre, plafond = terre, murs =
  pierre, plate-formes = rangée herbe/terre à leur hauteur ; fond = bande
  160×480 étalée en espace écran derrière la caméra.
- Les baddies restent en rectangle de couleur d'origine (pas de sprite
  ennemi dans le pack) ; l'ancien `assets/sprites/` a été supprimé par le
  développeur, `assets/mellow/` reste réservé.
- Tests : ajustement de rectangle (ratio + centrage) et grilles de frames
  vs tailles des sheets — 15 tests au total.

## Bilan M12 — Retour menu, échelle du fond, plate-forme

- Pendant un niveau, `Échap` (ou l'équivalent manette : `B` Xbox / cercle PS /
  `B` Switch / `Select`, via `gilrs` pollé une fois par frame —
  [src/core/gamepad.rs](../../src/core/gamepad.rs)) abandonne la partie et
  revient au menu titre.
- Décor du fond : facteur `BACKGROUND_SCALE` paramétrable dans
  [src/render/assets.rs](../../src/render/assets.rs) ; l'essai ×2 (montagnes
  deux fois plus hautes et plus larges) a été **reverté à ×1** à la demande
  du game-dev — le strip remplit l'écran comme dans la calibration d'origine.
- Correctif plate-forme invisible : `TILE_GRASS_CAP` pointait sur une région
  vide du tileset (rangée 0) ; la bande d'herbe vit en (32, 57, 32, 7). Les
  plate-formes se dessinent à nouveau — le joueur ne « flotte » plus sur un
  rectangle invisible ; couronne d'herbe du sol alignée sur le haut de
  collision.
- Blocs mobiles texturés (tuile orangée cellule (7,5)) ; les 7 premières
  rangées de la cellule étant transparentes, la source est recadrée en
  (224, 167, 32, 25) pour que la texture remplisse tout le rectangle 60×60
  (dimensions conservées).
- Correctif « blocs qui traversent les plate-formes » : la collision un-voie
  des blocs devient balayée (bottom précédent au-dessus du haut de surface,
  bottom courant en dessous), donc une chute rapide ne tunnelise plus une
  plate-forme de 20 px.
- Tests : 16 (dont `fast_falling_block_lands_on_platform`).

## Bilan M13 — Baddies robot, animation de mort

- Les baddies ne sont plus des rectangles de couleur : ils sont texturés
  avec `pack/Robots/itchio_full_frames_robot.png` (sheet posée à la main,
  210×195). Cellules source mesurées par ligne (uniformes par animation
  pour éviter le jitter) : `ROBOT_IDLE` (3), `ROBOT_WALK` (4),
  `ROBOT_JUMP` (9), `ROBOT_DEAD` (10) dans
  [src/render/assets.rs](../../src/render/assets.rs).
- Chaque cellule est étirée sur le rectangle de dessin, magnifié par
  `BADDIE_SPRITE_SCALE` (1.3×), ancré en bas sur le rectangle (précédent du
  sprite joueur) puis relevé de `BADDIE_SPRITE_LIFT` (4 px monde ≈ 2 px
  écran) pour que les jambes fines se détachent de la couronne d'herbe ;
  `BADDIE_SIZE` passe de 0.8× à 1×
  `PLAYER_SIZE` (50×50) à la demande du game-dev (les baddies doivent se
  lire presque aussi grands qu'un bloc mobile : sprite 50×1.3 = 65 monde,
  un chouïa au-dessus des 60 des blocs). `flip_x` couvre la marche à
  gauche/droite (sprite de face).
- Mapping état → animation ([src/entities/baddie.rs](../../src/entities/baddie.rs)) :
  Run/Grab → marche, Idle → idle, Jump/Fall/Elevation → saut, Dead → mort.
- Nouveau état `BaddieState::Dead` : un cube lancé qui touche un baddie ne
  le fait plus disparaître instantanément — il déclenche l'animation de
  mort (0,7 s, 10 frames puis le corps quitte le monde). Les corps sont
  inertes : ne tuent pas le joueur, ne sont pas retouchés par un cube, ne
  saisissent ni bloc ni cube (`lethality`, `physics`, `game`).
- Tests : 18 (dont `corpses_are_inert`,
  `robot_frames_fit_inside_sheet`).

## Jalons suivants (non planifiés)

- Contenu supplémentaire : nouveaux fichiers de niveau, mécaniques d'armes,
  tuiles décoratives (tilemap complète).
- Améliorations possibles : points de contrôle, sauvegarde du meilleur score,
  sons et musique.