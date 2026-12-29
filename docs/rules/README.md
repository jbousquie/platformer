---
type: Index
title: Règles du projet
description: Index des règles de documentation et de cohérence.
tags: [index, rules]
actor: automation/opencode
generated: true
verified: false
status: current
stale_after: 2027-12-29
---

# docs/rules — règles

| Document | Rôle |
|---|---|
| [OKF_SPEC.md](OKF_SPEC.md) | Spécification OKF v0.2 : frontmatter, liens `@/`, provenance, cycle de vie |
| [DOCUMENTATION.md](DOCUMENTATION.md) | Comment écrire la documentation : en-têtes de fichiers/objets/fonctions, README par répertoire, une page utilisateur par fonctionnalité |
| [CONSISTENCY.md](CONSISTENCY.md) | Cohérence code ↔ docs : vérification bidirectionnelle, source unique de vérité, nommage, fraîcheur, propreté du build |
| [fragments/](fragments/README.md) | Fragments de la spécification OKF (concepts unitaires) |

Ces règles proviennent du projet *mountain_roads* et sont appliquées
**par adaptation** au platformer : les références spécifiques à ce projet
(`wsg-lib`, fichiers RON de tuning/routes, jalons M0–M8, `docs/drafts/`) ne
s'appliquent pas ici ; les principes généraux (OKF, README par répertoire,
en-têtes, pages utilisateur, cohérence) s'appliquent intégralement.

Convention de liens : les liens `@/...` désignent les documents du bundle
`docs/`, sans extension (ex. `@/tech/PROJECT` → `docs/tech/PROJECT.md`).