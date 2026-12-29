---
type: Rule
title: Consistency Rules
description: Consistency rules to maintain across the whole mountain_roads project — between code and documentation, between documentation parts, and between code parts.
tags: [consistency, rules, documentation, code, verification, platformer]
sources: [rules/OKF_SPEC.md, rules/DOCUMENTATION.md, tech/PROJECT.md, tech/PLAN.md]
actor: automation/opencode
generated: true
verified: false
status: current
stale_after: 2027-12-29
---

# Consistency Rules

This document defines the consistency rules that must hold **at every stage of the
project**: between code and documentation, between documentation parts, and between
code parts. It complements:

- [OKF_SPEC.md](@/rules/OKF_SPEC) — the OKF v0.2 format every document must follow
- [DOCUMENTATION.md](@/rules/DOCUMENTATION) — how to write documentation (headers, READMEs,
  user pages)
- [PROJECT.md](@/tech/PROJECT) — the authoritative vision of the game
- [PLAN.md](@/tech/PLAN) — the implementation plan and technical specifications

These rules are verified at each implementation step (see the checklist at the end).

## Core Rules

### 1. File and Module Headers

Every module, every file must be documented in its header (see
[DOCUMENTATION.md](@/rules/DOCUMENTATION) §File Headers): responsibility, interactions with
other modules, main objects and functions. Applies to `.rs` files, HTML templates,
and configuration files (RON route and tuning files).

### 2. One README per Directory

Every directory must contain a `README.md` describing what the directory contains: the
overall responsibility of the files grouped there, which files they are, and what each
one does. No exception — including `docs/` subdirectories and `docs/rules/fragments/`.

### 3. Feature Documentation Pair

Every feature or group of features must have its own documentation, in two parts:

- **Technical documentation** (`docs/tech/`) — the implementation summary (bilan) written
  after the draft guided the implementation
- **User documentation** (`docs/user/`, in French) — when the feature is user-facing
  (controls, HUD, route, traffic, tuning, observable limits), per
  [DOCUMENTATION.md](@/rules/DOCUMENTATION) §One Page per User-Facing Feature

The lifecycle is: `docs/drafts/draft-NN-*` (plan) → implementation → technical summary
+ user page (bilan). A draft is not the documentation of the feature; it is its blueprint.

### 4. Bidirectional Verification (at every step)

For any given feature, at every step, verify all three implications:

1. **Feature exists ⇒ it is documented.** No undocumented feature, however small.
   A feature that is stubbed (`todo!()`, 501) is documented as *not yet implemented*,
   with a reference to its draft and PLAN.md section.
2. **Documentation exists ⇒ its feature is implemented.** No documentation of
   vaporware: either the feature is implemented, or the document states its planned
   status explicitly (and is not presented as available).
3. **Mutual conformance.** The documentation describes what the feature does, and the
   feature does what the documentation describes. Verified by reading both sides, and
   by the tests that encode the documented behavior (rule 9).

## Additional Consistency Rules

### 5. Single Source of Truth, Explicit Divergences

[PROJECT.md](@/tech/PROJECT) is the authoritative project vision. When the implementation
diverges from the plan in [PLAN.md](@/tech/PLAN) (dependency choice, API, structure), the
plan is updated **in the same change**, with the divergence noted (e.g., a `wsg-lib`
API change, a dropped dependency, a route format adjustment). Never leave the plan
silently stale. If a gameplay choice contradicts PROJECT.md, update PROJECT.md or
revert the choice.

### 6. Milestone Lifecycle

Each PLAN.md milestone (M0 to M8) maps to one phase. When a milestone is implemented:

- its acceptance criteria become tests (rule 9);
- the technical summary (rule 3) is written and references the milestone;
- the milestone status in PLAN.md is updated.

### 7. Naming Consistency

Identifiers are identical everywhere — code, PLAN.md, routes, tuning files, technical
docs, user docs: tuning keys (`shift_up_rpm`, `shift_delay`, `k_air`), route RON fields
(`visibility`, `control_points`, `segments`, `bridges`), module and file names
(`sim::vehicle`, `sim::gearbox`, `world::road`, `render::camera`), vehicle state fields
(`s`, `d`, `yaw_rel`, `h`), HUD labels and keyboard/gamepad actions. A rename is one
coordinated change spanning all of them.

### 8. Cross-Link and Index Integrity

All OKF links (`@/...`) must resolve to an existing document. Every directory README
(and `index.md` where present) must list the documents it contains. A newly created
document is linked from its parent README or index in the same change.

### 9. Tests Mirror Acceptance Criteria

The acceptance criteria of a milestone or feature in PLAN.md are encoded as tests:
unit tests for pure `sim` primitives (splines, gearbox, collisions in `(s, d)`,
respawn, traffic), integration tests or headless "ghost run" flows for the whole game.
When behavior changes, code + tests + technical doc + user doc are updated in the same
change — never one alone.

### 10. Configuration Consistency

The tuning keys of `tuning/default.ron` must match: the `Params` struct in
`src/tuning/`, the tuning documentation, and the tuning panel in the HUD. Adding or
renaming a key is one coordinated change across all of them. No gameplay constant may
bypass `tuning/default.ron`. The same discipline applies to route RON files and their
serde structures in `src/world/route_def.rs`.

### 11. wsg-lib API Verification

Every `wsg-lib` capability used in the code must be traceable to the actual crate
documentation, the user guide or the examples for the pinned `wsg-lib` version; never
invent an API. The code references the relevant API or plan section in comments, and
`cargo check` verifies the usage.

### 12. Freshness Stamps

When a document is modified, its frontmatter is updated (`generated`/`verified`
timestamps, `stale_after`). A document past its `stale_after` date must be re-verified
or explicitly marked stale.

### 13. Build Cleanliness

Every change keeps `cargo check` and `cargo test` free of errors and warnings.
Warnings are fixed, or explicitly justified in a comment (e.g., a temporary
`#![allow(dead_code)]` during the skeleton phase, with the removal condition stated).

### 14. Self-Contained User Documentation

`docs/user/` (French) is a **self-contained deliverable**: the links in its
BODY text (what the reader sees and follows) point to other `docs/user/`
pages or to `docs/rules/` only. The body must contain NO links and no "see X"
pointers to `docs/tech/` — the internal working directory (plans, drafts,
audits) where a reader following such a pointer lands on working material
they cannot act on. Links to PLAN.md are also excluded from user-page bodies.

Scope: the rule applies to **body links only**. The OKF frontmatter `sources`
field intentionally KEEPS provenance references to `docs/tech/` (machine-
readable metadata, not reader-facing links — it records which technical
document a user page derives from, so maintenance stays traceable).

- User page content must stand alone: a claim sourced from a technical document
  is written INTO the page.
- Prose references to internal working material (`PLAN §…`, `draft-NN`,
  audit IDs) are removed or rewritten.
- A user-facing concept that exists only in `docs/tech/` gets its user page
  written (rule 3) instead of being linked.

## Verification Checklist (at every step)

- [ ] Every modified file has an up-to-date header (rule 1)
- [ ] Every directory has a README.md; new directories got one (rule 2)
- [ ] Feature ↔ documentation verified in both directions (rule 4)
- [ ] Technical summary + user page exist for completed features (rule 3)
- [ ] PLAN.md updated if the implementation diverged; PROJECT.md consistent (rule 5)
- [ ] Milestone status updated; acceptance criteria ↔ tests aligned (rules 6, 9)
- [ ] Identifiers consistent across code and docs (rule 7)
- [ ] Links resolve; parent README/index lists the new document (rule 8)
- [ ] `wsg-lib` usages traceable to real APIs (rule 11)
- [ ] `tuning/default.ron` ↔ `Params` struct ↔ docs aligned (rule 10)
- [ ] Frontmatter stamps updated (rule 12)
- [ ] User pages: no body links/pointers to `docs/tech` or PLAN.md (rule 14)
- [ ] `cargo check` and `cargo test` clean (rule 13)

## Maintenance

These rules are applied continuously; a change that breaks one of them is incomplete.
The checklist above is the minimum verification gate for each implementation step.
