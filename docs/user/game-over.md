---
type: User
title: Mort et Game Over
description: Ce qui tue le joueur, les vies, le respawn et le redémarrage.
tags: [user, game-over, death, lives]
sources: [tech/game-principles.md]
actor: automation/opencode
generated: true
verified: false
status: current
stale_after: 2027-12-29
---

# Mort et Game Over

## Ce qui tue

| Cause | Détail |
|---|---|
| Contact avec un baddy | Le simple chevauchement des silhouettes suffit |
| Cube explosif rouge | Au contact du joueur, qu'il soit lancé par vous ou par un baddy |

Un cube **bleu** (repos) ou **jaune** (porté) est inoffensif. Les blocs sont
inoffensifs.

## Vies et respawn

- Le joueur démarre avec **3 vies** (affichées au HUD).
- Une mort coûte **une vie** : le joueur réapparaît au point d'apparition
  (en bas à gauche) et est **invincible 2 secondes** — son sprite clignote.
- Ce que vous portiez (cube ou bloc) est lâché là où vous êtes mort.
- Attention : un baddy peut stationner près du point d'apparition ; après
  l'invincibilité, vous pouvez enchaîner les morts.

## Game Over

- Quand la **dernière vie** est perdue : écran « GAME OVER » **animé** — une
  explosion de pixels au lieu de la mort, l'écran tremble, puis le titre
  « slam » arrive avec le score final.
- Appuyez sur `Entrée` : **toute la partie redémarre** — niveau 1, score et
  vies remis à zéro.
- Appuyez sur `Échap` : retour au **menu titre** (la partie est abandonnée).
- Terminer le **6e niveau** affiche « YOU WIN! » avec le score final ;
  `Entrée` relance une partie complète, `Échap` retourne au menu.

## Exemple d'utilisation

```bash
cargo run
```

1. Marchez volontairement vers un baddy sans cube : au contact, une vie est
   perdue (« Lives: 2 ») et vous repartez au point d'apparition, clignotant.
2. Répétez jusqu'à « Lives: 0 » : l'écran « GAME OVER » apparaît.
3. Appuyez sur `Entrée` : une nouvelle partie démarre directement en niveau 1,
   avec « Keys: 0/4 », « Score: 0 », « Lives: 3 ».

## Limites

- Pas de point de contrôle intermédiaire : le respawn se fait toujours au
  point d'apparition du niveau.
- L'animation de mort (explosion de pixels) se joue une fois, à l'écran de
  Game Over ; pendant la partie, une mort simple est instantanée (respawn).