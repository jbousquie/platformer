---
type: Tech
title: Architecture
description: Architecture du code source — arborescence par responsabilité, flux par frame, conventions.
tags: [architecture, code, platformer]
sources: [tech/PLAN.md, tech/game-principles.md]
actor: automation/opencode
generated: true
verified: false
status: current
stale_after: 2027-12-29
---

# Architecture du projet

## Arborescence (réalisée aux jalons M4 → M10)

```
src/
├── main.rs                 entrée macroquad + déclaration des modules
├── assets/                 (répertoire de données, hors src/) niveaux RON,
│                           sprites/fonts/sounds d'origine (voir assets/README)
├── core/                   état et flux du jeu
│   ├── game.rs             struct Game (état global), boucle, transitions de
│   │                       niveau, respawn, score
│   ├── states.rs           enum GameState { Menu, Playing, GameOver, Victory }
│   ├── controls.rs         ControlScheme : 4 actions re-mappables
│   └── constants.rs        constantes de gameplay d'origine (tailles, vitesses,
│                           couleurs, bornes 50 px, score, vies)
├── world/                  le monde
│   ├── level.rs            construction du runtime Level depuis un LevelDef
│   │                       (algorithme d'origine : plateformes par cellule,
│   │                       bornes, clés, porte, spawns aléatoires) (+ tests)
│   ├── level_defs.rs       format des niveaux + loader RON (+ tests)
│   └── camera.rs           caméra qui suit le joueur, bornée au niveau
├── entities/               les objets du monde
│   ├── player.rs           joueur : état, physique d'entrée, grab/lancer,
│   │                       invincibilité post-respawn
│   ├── baddie.rs           IA des ennemis : déambulation, grabs, élévation
│   ├── block.rs            blocs solides déplaçables
│   ├── cube.rs             cubes explosifs : CubeState::{Idle, Hooked, Thrown}
│   │                       (bleu / jaune / rouge)
│   ├── key.rs              clés collectibles
│   └── door.rs             porte de sortie (apparaît quand plus de clé)
├── systems/                les règles appliquées chaque frame
│   ├── physics.rs          résolutions de collisions d'origine (rectangles :
│   │                       joueur, baddies, cubes, blocs)
│   └── lethality.rs        règles de mort en fonctions pures testables
│                           (+ tests)
├── render/                 le rendu par assets
│   └── assets.rs           chargement des textures `assets/pack/`, grilles
│                           de frames + bboxes de trim ; le sprite joueur est
│                           dessiné 2× plus haut que large dans son rectangle
└── ui/                     l'interface
    ├── gui.rs              HUD (niveau, clés, score, vies, état de la porte)
    ├── menu.rs             menu titre + options (remapping, fullscreen)
    ├── game_over.rs        écran de mort animé (ESC → menu)
    └── victory.rs          écran de victoire
```

## Les niveaux sont des données

Chaque niveau vit dans `assets/levels/NN_nom.ron` et décrit la mesure du
niveau d'origine par ses seuls nombres : `name`, taille en **cellules
écran** (`screen_cols`, `screen_rows` de 1024×768 px) et comptages
(`cube_count`, `block_count`, `baddie_count`). La construction runtime
(`world::level::Level`) applique l'algorithme calibré d'origine :

- 3 plate-formes un-voie **200×20 px par cellule**, aux offsets d'origine
  `(200,120)`, `(500,360)`, `(800,568)` ;
- carte bornée : sol / plafond / murs de **50 px** ;
- **une clé par cellule** (coin haut-droit), porte au centre sur le sol ;
- cubes/blocs/blocs épars en positions aléatoires, les blocs hors zone de
  sécurité du joueur ; baddies répartis en hauteur.

Ajouter un niveau = ajouter un fichier ; le loader lit le répertoire au
démarrage, le tri par nom donne l'ordre de progression.

### Échelle et caméra (calibration)

La caméra d'origine affiche le niveau à **demi-échelle** (zoom `1/rect`,
seuils de scroll `SCREEN_QUARTER_*`, clamps aux bornes du niveau) : c'est
cette projection qui rend les vitesses et distances d'origine jouables. Ne
pas la « corriger » : un zoom `2/rect` doublerait tout ce qui est perçu à
l'écran.

## Organisation des assets

`assets/` contient les données et les art : `levels/` (fichiers RON,
ci-dessus) ; `pack/` **branché** (sheets joueur, tileset, fond — voir
`src/render/assets.rs`) ; `mellow/`, `fonts/`, `sounds/` réservés (pas
encore chargés). Les sprites sont ajustés dans les rectangles physiques
actuels sans déformation ; les rectangles et ratios de gameplay ne
changent pas quand on ajoute un asset.

## Flux par frame

`core/game.rs` (match sur `GameState`) :

- `Menu` → `ui/menu.rs` (navigation, remapping) ;
- `Playing` → `Game::update_playing` (joueur avec `ControlScheme` →
  interactions → collisions tilemap/blocs → monde → baddies → clés/score →
  porte → caméra → léthalités via `systems/lethality`) puis
  `Game::draw_playing` (caméra 2D, tilemap, entités, HUD par-dessus) ;
- `GameOver` / `Victory` → écrans animés (`ui/game_over.rs`, `ui/victory.rs`),
  ENTER rejoue, ESC retourne au menu.

## Évaluation de l'ancienne architecture (« trop pédagogique ? »)

L'arborescence plate d'origine (12 modules au même niveau, `GameState::Level1`
codé en dur, niveau unique hardcodé, `level1.rs` de 317 lignes, `Item`/`Block`/
`Key` dupliqués) était jugée pédagogique mais fonctionnelle. Elle a été
refactorée au jalon M4, premier justifié par le multi-niveaux de M2 :

- `GameState::Level1` → `GameState::Playing` + `Game::level_index` (donnée,
  plus nom de fichier) ;
- niveau unique hardcodé → registre `LEVEL_DEFS` (ajouter un niveau = ajouter
  une entrée de données) ;
- `Item` → `Cube` (nom cohérent avec la doc « explosive cube ») ;
- léthalités extraites de la boucle dans `systems/lethality.rs` en fonctions
  pures (donc testables sans fenêtre) ;
- écrans (intro/game over/victoire) regroupés dans `ui/`.

## Conventions

- Code, comments et rustdoc : **anglais**.
- Doc dans le code : en-tête de module (responsabilité + interactions),
  en-tête d'objet/fonction (≤ 3 lignes), étapes internes si > 15 lignes,
  commentaires en corps pour les points techniques — voir
  [DOCUMENTATION.md](../rules/DOCUMENTATION.md).
- Les règles de jeu vivent dans des fonctions pures (`systems/`) pour rester
  couverts par les tests unitaires (`cargo test`).