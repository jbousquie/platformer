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

## Arborescence (réalisée au jalon M4)

```
src/
├── main.rs                 entrée macroquad + déclaration des modules
├── core/                   état et flux du jeu
│   ├── game.rs             struct Game (état global), boucle, transitions de
│   │                       niveau, respawn, score
│   ├── states.rs           enum GameState { Intro, Playing, GameOver, Victory }
│   └── constants.rs        toutes les constantes de gameplay (tailles, vitesses,
│                           couleurs, score, vies)
├── world/                  le monde
│   ├── level.rs            construction du runtime Level depuis un LevelDef
│   │                       (+ tests : collecte → porte armée)
│   ├── level_defs.rs       registre des niveaux (LEVEL_DEFS)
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
│   │                       blocs)
│   └── lethality.rs        règles de mort en fonctions pures testables
│                           (+ tests)
└── ui/                     l'interface
    ├── gui.rs              HUD (niveau, clés, score, vies, état de la porte)
    ├── intro.rs            écran titre
    ├── game_over.rs        écran de mort
    └── victory.rs          écran de victoire
```

## Flux par frame

`core/game.rs` (match sur `GameState`) → `Game::update_playing`
(joueur → interactions → collisions → monde → baddies → clés/score → porte →
caméra → léthalités via `systems/lethality`) → `Game::draw_playing`
(caméra 2D, monde, entités, HUD par-dessus).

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