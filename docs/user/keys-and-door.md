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

- Ce sont de petits carrés vert clair posés dans le niveau ; leur nombre et
  leur position sont définis par le fichier du niveau (4 à 6 par niveau).
- La collecte est automatique : il suffit de **toucher** la clé avec le joueur
  (+100 points).
- Le HUD affiche le compteur « Keys: x/y » (voir [HUD](hud.md)).
- Une clé collectée disparaît définitivement.

## La porte

- Elle n'apparaît que quand le compteur de clés est complet ; le HUD passe de
  « Door: locked » à « Door: open » (vert).
- C'est un carré violet posé au sol, vers la fin du niveau (position définie
  par le fichier du niveau).
- L'atteindre termine le niveau (+500 points) et donne accès au suivant.
- Le jeu compte **6 niveaux** ; terminer le dernier affiche l'écran de
  victoire.

## Exemple d'utilisation

```bash
cargo run
```

1. Menu → `Play`, puis explorez le niveau : traversez les clés pour les
   collecter (« Keys: 1/4 »…).
2. Enchaînez les zones en sautant sur les plate-formes ; le compteur du HUD
   indique combien il en reste.
3. Quand le HUD affiche « Keys: x/x » et « Door: open », la porte violette est
   apparue : rejoignez-la pour finir le niveau.

## Limites

- Les clés sont **fixes** : impossible de les porter ou de les lancer.
- Elles ne disparaissent qu'au contact du joueur ; un cube lancé les traverse.
- La porte est loin du point d'apparition : prévoyez votre trajet après la
  dernière clé.