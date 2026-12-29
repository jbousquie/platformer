---
type: Tech
title: Project Vision
description: Vision autoritaire du projet platformer — piliers, boucle de jeu, références.
tags: [vision, project, platformer]
sources: [tech/game-principles.md]
actor: automation/opencode
generated: true
verified: false
status: current
stale_after: 2027-12-29
---

# Project — Vision du jeu

> Document **autoritaire** : en cas de divergence entre le code et ce document,
> le code ou le plan est corrigé dans la même changement (règle 5 de
> [CONSISTENCY.md](../rules/CONSISTENCY.md)).

## En une phrase

Un platformer 2D rétro où le joueur débloque la sortie à coups de clés,
reconfigure le niveau avec des blocs et se défend avec des cubes explosifs —
comme les ennemis.

## Piliers

1. **Progression par clés** : récupérer toutes les clés fait apparaître la
   porte ; l'atteindre mène au niveau suivant.
2. **Géométrie vivante** : les blocs sont déplaçables par le joueur (et
   transportables par les baddies) — le niveau se remodèle en cours de partie.
3. **Armes partagées** : les cubes explosifs bleu/rouge servent aux deux
   camps ; létaux uniquement par collision directe tant qu'ils sont rouges,
   réutilisables une fois retombés bleus.
4. **Lisibilité rétro** : rendu par formes simples et couleurs explicites ;
   chaque état de jeu se lit d'un coup d'œil (bleu = inerte, rouge = armé).

## Boucle de jeu

Intro → Niveau (clés → porte) → Niveau suivant… ; contact baddie ou cube rouge
→ Game Over → la partie redémarre.

## Références

- Règles de jeu détaillées : [game-principles.md](game-principles.md)
- Plan et étapes : [PLAN.md](PLAN.md)
- Architecture du code : [ARCHITECTURE.md](ARCHITECTURE.md)
- Documentation joueur (français) : [../user/README.md](../user/README.md)