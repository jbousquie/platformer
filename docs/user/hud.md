---
type: User
title: HUD
description: Les informations affichées en haut de l'écran pendant la partie.
tags: [user, hud, interface]
sources: [tech/game-principles.md]
actor: automation/opencode
generated: true
verified: false
status: current
stale_after: 2027-12-29
---

# HUD

## Ce qui est affiché

En haut de l'écran, pendant la partie :

| Élément | Exemple | Signification |
|---|---|---|
| Niveau | `1. Meadow` | Nom du niveau en cours (6 niveaux) |
| Keys | `Keys: 2/4` | Clés collectées / clés totales du niveau |
| Score | `Score: 350` | Score réel : clé +100, baddie +50, niveau +500 |
| Lives | `Lives: 2` | Vies restantes (3 au départ) |
| Door | `Door: locked` / `Door: open` | Porte verrouillée tant qu'il reste des clés ; **verte** quand elle est ouverte |

## Exemple d'utilisation

```bash
cargo run
```

1. Démarrez la partie (`Entrée`).
2. Collectez une clé : le compteur passe de « Keys: 0/4 » à « Keys: 1/4 » et
   le score prend +100 (voir [Clés et porte](keys-and-door.md)).
3. Éliminez un baddie au cube : « Score » prend +50.
4.Terminez le niveau : +500 et passage au niveau suivant.

## Limites

- Le HUD ne montre pas la santé, la vitesse ou la direction du regard.
- Il n'affiche aucun message d'événement (baddy éliminé, respawn…).
- Il est superposé au niveau sans caméra : il reste figé quelle que soit la
  position du joueur dans le niveau.