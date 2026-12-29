---
type: User
title: Cubes explosifs
description: Ramasser, lancer et réutiliser les cubes explosifs bleus/rouges.
tags: [user, cubes, weapons, lethality]
sources: [tech/game-principles.md]
actor: automation/opencode
generated: true
verified: false
status: current
stale_after: 2027-12-29
---

# Cubes explosifs

## Ce que c'est

De petits cubes **bleus** posés au sol. Ce sont des armes : le joueur **et les
baddies** peuvent les ramasser et les lancer.

## États et couleurs

| Couleur | État | Sens |
|---|---|---|
| Bleu | au repos | **Désarmé** : inoffensif, rechargeable |
| Jaune | porté | **Armé** (pris en charge), inoffensif tant qu'il n'est pas lancé |
| Rouge | en vol / lancé | **Armé et létal** : tue au contact |

- Un cube **s'arme quand un personnage le récupère** (joueur ou baddy).
- Sa léthalité se limite à la **collision directe** : pas d'explosion, pas de
  zone de dégâts, pas de délai.
- Quand le cube **redevient bleu** (posé au sol), il est **désarmé** et peut
  être récupéré et réutilisé autant de fois que voulu.

## Comment l'utiliser

- `Espace` près d'un cube bleu : l'accrocher (il devient jaune).
- `Espace` de nouveau : le **lancer** dans la direction du regard, en biais
  vers le haut.
- Un cube rouge touche un baddie → **les deux disparaissent** (le cube est
  consommé).
- Un cube rouge touche le joueur (le vôtre comme celui d'un baddy) →
  **Game Over** (voir [Mort et Game Over](game-over.md)).

## Exemple d'utilisation : éliminer un baddy au cube

```bash
cargo run
```

1. Repérez un cube bleu au sol, approchez-le-vous et appuyez sur `Espace`
   (le cube devient jaune).
2. Faites face au baddy et réappuyez sur `Espace` : le cube part en rouge.
3. S'il touche le baddy, celui-ci disparaît.
4. Allez récupérez le cube s'il est retombé **bleu** : il est réutilisable.

## Limites

- Le cube rebondit en vol (perte d'énergie à chaque rebond) puis s'arrête :
  il faut viser directement.
- Un cube rouge qui touche le joueur tue le joueur, **même s'il vous appartient**.
- Les baddies ramassent les cubes au sol (60 % de chance au contact) et vous
  lancent dessus : ne laissez jamais un cube bleu à leur portée sans raison.