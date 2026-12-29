---
type: User
title: Contrôles
description: Les touches de jeu, le menu et le remapping des touches.
tags: [user, controls, keyboard, menu]
sources: [tech/game-principles.md]
actor: automation/opencode
generated: true
verified: false
status: current
stale_after: 2027-12-29
---

# Contrôles

## Touches par défaut

| Action | Touche |
|---|---|
| Aller à gauche | `←` |
| Aller à droite | `→` |
| Sauter | `↑` |
| Attraper / lâcher / lancer | `Espace` |

## Pendant un niveau

| Action | Touche / manette |
|---|---|
| Retour au menu (la partie en cours est abandonnée) | `Échap` ou manette `B` / `Select` |

## Le menu

Le jeu démarre sur un **menu titre** :

| Entrée | Effet |
|---|---|
| `Play` | Démarre une partie (niveau 1) |
| `Options` | Paramètres : touches, plein écran |
| `Quit` | Quitte le jeu |

Navigation : `↑` / `↓` pour se déplacer, `Entrée` pour valider, `Échap`
pour reculer (ou quitter depuis le menu principal).

## Changer les touches (Options)

1. Menu → `Options`.
2. Sélectionnez une action (« Move left », « Move right », « Jump »,
   « Interact »), validez avec `Entrée`.
3. Appuyez sur la touche désirée (`Échap` annule).
4. « Restore default controls » remet les touches d'origine ;
   « Fullscreen » alterne le plein écran.

Les choix sont conservés pendant la session (pas de sauvegarde sur disque).

## Exemple d'utilisation

```bash
cargo run
```

1. Menu → `Play` : le niveau 1 démarre.
2. Maintenez `→` pour courir à droite, appuyez brièvement sur `↑` pour sauter
   par-dessus un cube.
3. Placez-vous contre un bloc, appuyez sur `Espace` : le bloc est accroché à
   côté de vous ; marchez jusqu'au mur, réappuyez sur `Espace` : le bloc est
   posé au sol.

## Limites

- Le saut ne fonctionne **que lorsqu'on est au sol** ; pas de double saut.
- `Espace` (ou sa touche re-mappée) attrape en priorité un **cube explosif** ;
  s'il n'y en a pas à portée, il attrape un **bloc**. On ne transporte qu'un
  seul objet à la fois.
- On ne peut pas attraper un bloc **sur lequel on se tient**.
- Manette : seul le bouton « back » (`B` / `Select`) est câblé (équivalent
  `Échap`) ; le remapping ne couvre que les quatre actions de jeu au clavier.
- La vitesse est identique vers la gauche et vers la droite ; pas d'accélération.