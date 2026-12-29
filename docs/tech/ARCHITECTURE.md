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

## Arborescence (réalisée aux jalons M4 → M7)

```
src/
├── main.rs                 entrée macroquad + déclaration des modules
├── assets/levels/          (répertoire de données, hors src/) fichiers de
│                           niveaux RON, un par niveau, triés par nom
├── core/                   état et flux du jeu
│   ├── game.rs             struct Game (état global), boucle, transitions de
│   │                       niveau, respawn, score
│   ├── states.rs           enum GameState { Menu, Playing, GameOver, Victory }
│   ├── controls.rs         ControlScheme : 4 actions re-mappables
│   └── constants.rs        toutes les constantes de gameplay (tailles, vitesses,
│                           couleurs, score, vies, TILE_SIZE)
├── world/                  le monde
│   ├── level.rs            construction du runtime Level depuis un LevelDef
│   │                       (+ tests : grille, spawn, porte armée)
│   ├── level_defs.rs       format des niveaux + loader RON (+ tests)
│   ├── tilemap.rs          grille de tuiles : collision AABB + rendu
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
│   ├── physics.rs          résolutions de collisions (joueur, baddies, cubes,
│   │                       blocs) contre la tilemap et les entités
│   └── lethality.rs        règles de mort en fonctions pures testables
│                           (+ tests)
├── render/                 le rendu 16 bits
│   ├── palette.rs          palette maîtresse fixe : un caractère de pixel =
│   │                       une couleur (le '.' est transparent)
│   └── sprites.rs          spritesheet procédural : pixel art ASCII packé
│                           dans une seule texture (filtrage Nearest)
└── ui/                     l'interface
    ├── gui.rs              HUD (niveau, clés, score, vies, état de la porte)
    ├── menu.rs             menu titre + options (remapping, fullscreen)
    ├── game_over.rs        écran de mort animé (ESC → menu)
    └── victory.rs          écran de victoire
```

## Les niveaux sont des données

Chaque niveau vit dans `assets/levels/NN_nom.ron` et décrit :

- une **tilemap** : une chaîne de caractères par rangée (`.` vide, `#` sol
  solide, `=` plate-forme un-voie, `B` bloc mobile → entité) ;
- des **spawns d'entités** : `Key`, `Cube`, `Block`, `Baddie` avec leur
  cellule de tuile ;
- la cellule d'**apparition du joueur** (recalée sur la première cellule
  praticable de la colonne) et la cellule de la **porte**.

Ajouter un niveau = ajouter un fichier ; le loader
(`world::level_defs::load_levels`) lit le répertoire au démarrage et le tri
par nom donne l'ordre de progression. La même logique de niveau (`Level`,
physique, léthalités) s'applique à tous : seule la donnée change.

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