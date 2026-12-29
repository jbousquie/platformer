---
type: User
title: Contrôles
description: Les touches de jeu et leur comportement en partie.
tags: [user, controls, keyboard]
sources: [tech/game-principles.md]
actor: automation/opencode
generated: true
verified: false
status: current
stale_after: 2027-12-29
---

# Contrôles

## Touches

| Action | Touche |
|---|---|
| Aller à gauche | `←` |
| Aller à droite | `→` |
| Sauter | `↑` |
| Attraper / lâcher / lancer | `Espace` |
| Démarrer / rejouer | `Entrée` |

## Exemple d'utilisation

Lancez le jeu, puis :

```bash
cargo run
```

1. Sur l'écran titre, appuyez sur `Entrée` → le niveau démarre.
2. Maintenez `→` pour courir à droite, appuyez brièvement sur `↑` pour sauter
   par-dessus un cube.
3. Placez-vous contre un bloc, appuyez sur `Espace` : le bloc est accroché à
   côté de vous ; marchez jusqu'au mur, réappuyez sur `Espace` : le bloc est
   posé au sol.

## Limites

- Le saut ne fonctionne **que lorsqu'on est au sol** ; pas de double saut.
- `Espace` attrape en priorité un **cube explosif** ; s'il n'y en a pas à
  portée, il attrape un **bloc**. On ne transporte qu'un seul objet à la fois.
- On ne peut pas attraper un bloc **sur lequel on se tient**.
- Pas de manette, pas de remapping des touches.
- La vitesse est identique vers la gauche et vers la droite ; pas d'accélération.