---
type: User
title: Clés et porte
description: Objectif du niveau — récupérer les clés, puis atteindre la porte.
tags: [user, keys, door, progression]
sources: [tech/game-principles.md]
actor: automation/opencode
generated: true
verified: false
status: current
stale_after: 2027-12-29
---

# Clés et porte

## Objectif du niveau

1. Récupérer **toutes les clés** du niveau.
2. Atteindre la **porte**, qui **apparaît une fois les clés récupérées**, pour
   passer au niveau suivant.

## Les clés

- Ce sont de petits carrés vert clair posés dans le niveau ; **une clé par
  écran** de la carte (niveau 1 : 4 clés, une par quadrant).
- La collecte est automatique : il suffit de **toucher** la clé avec le joueur
  (+100 points).
- Le HUD affiche le compteur « Keys: x/y » (voir [HUD](hud.md)).
- Une clé collectée disparaît définitivement.

## La porte

- Elle n'apparaît que quand le compteur de clés est complet ; le HUD passe de
  « Door: locked » à « Door: open » (vert).
- C'est un carré violet posé au sol, au centre de la carte.
- L'atteindre termine le niveau (+500 points) et donne accès au suivant.
- Le jeu compte **3 niveaux** ; terminer le dernier affiche l'écran de
  victoire.

## Exemple d'utilisation

```bash
cargo run
```

1. Démarrez (`Entrée`), puis allez en haut à droite du premier écran : la clé
   y est posée ; traversez-la pour la collecter (« Keys: 1/4 »).
2. Enchaînez les autres quadrants en sautant sur les plate-formes.
3. Quand le HUD affiche « Keys: 4/4 » et « Door: open », la porte violette est
   apparue au centre de la carte : rejoignez-la pour finir le niveau.

## Limites

- Les clés sont **fixes** : impossible de les porter ou de les lancer.
- Elles ne disparaissent qu'au contact du joueur ; un cube lancé les traverse.
- La porte est au centre de la carte : prévoyez votre trajet après la dernière
  clé.