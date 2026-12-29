---
type: User
title: Blocs
description: Déplacer des blocs pour modifier la géométrie du niveau.
tags: [user, blocks, geometry]
sources: [tech/game-principles.md]
actor: automation/opencode
generated: true
verified: false
status: current
stale_after: 2027-12-29
---

# Blocs

## Ce que c'est

Des cubes orange (jaune quand vous les portez), **solides** : on peut s'y poser
par-dessus, et les cubes explosifs rebondissent dessus. Ils servent à
**modifier la géométrie du niveau** : construire un escalier, un pont, un mur.

## Comment les déplacer

- `Espace` près d'un bloc : l'accrocher (il vient se coller sur le côté du
  joueur, dans sa direction de regard).
- `Espace` de nouveau : le **poser** au sol (il tombe sous l'effet de la
  gravité). Les blocs **ne se lancent pas**.
- Un bloc posé retombe et s'arrête sur n'importe quelle surface : sol,
  plate-forme, autre bloc.

## Exemple d'utilisation : construire un escalier

```bash
cargo run
```

1. Trouvez un bloc près d'une plate-forme trop haute.
2. `Espace` pour l'accrocher, marchez sous la plate-forme, `Espace` pour le
   poser et qu'il repose au sol.
3. Accrochez-le de nouveau et déplacez-le pour l'empiler contre le premier.
4. Montez sur les blocs empilés, puis sautez sur la plate-forme.

## Limites

- Un seul bloc à la fois ; impossible de lancer un bloc.
- Impossible d'attraper un bloc **sur lequel vous vous tenez**.
- En portant un bloc, votre silhouette s'élargit : impossible de passer dans
  les passages étroits.
- Les **baddies peuvent aussi attraper vos blocs** et les transporter
  brièvement (~3 à 10 s) : surveillez-les.