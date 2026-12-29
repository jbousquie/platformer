---
type: User
title: Baddies
description: Comportement des ennemis et façons de les éliminer.
tags: [user, baddies, enemies]
sources: [tech/game-principles.md]
actor: automation/opencode
generated: true
verified: false
status: current
stale_after: 2027-12-29
---

# Baddies

## Ce que c'est

Des cubes bleu clair qui parcourent le niveau. **Tout contact avec eux vous
tue** : Game Over (voir [Mort et Game Over](game-over.md)).

## Comportement

- Ils déambulent d'un côté puis de l'autre, sautent de temps en temps,
  font demi-tour aux murs et **ne tombent pas volontairement** des
  plate-formes (ils inspectent le bord avant de continuer).
- Ils peuvent **attraper un bloc** qu'ils heurtent (~5 % de chance) et le
  transporter quelques secondes (~3 à 10 s), puis le lâcher.
- Ils **ramassent les cubes explosifs** au sol (~60 % de chance) et vous
  lancent dessus s'ils vous font face (~1 à 8 s de maintien) — voir
  [Cubes explosifs](explosive-cubes.md).
- Périodiquement, ils **s'élèvent** en ondulant vers le plafond ; en montant
  ils peuvent lâcher ce qu'ils portent.

## Comment les éliminer

Seule méthode : **un cube explosif rouge en vol**. S'il les touche, le baddy
et le cube disparaissent.

## Exemple d'utilisation

```bash
cargo run
```

1. Attirez l'attention d'un baddy sans le toucher : placez-vous sur sa
   trajectoire puis reculez.
2. Attrapez un cube bleu (`Espace`), faites face au baddy et lancez (`Espace`).
3. Le cube rouge le touche → il disparaît ; le niveau est sécurisé sur cet axe.

## Limites

- Les baddies ne sont **pas** tués par les blocs, ni par leurs propres cubes.
- Un cube rouge vous touchant **vous** tue, même lancé par vous-même :
  visez depuis l'horizontale et attention aux rebonds.
- Ils traversent les cubes bleus comme si de rien n'était.