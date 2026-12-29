---
type: Rule
title: Documentation Rules
description: Rules and guidelines for documentation in the mountain_roads project, following the OKF v0.2 specification.
tags: [documentation, guidelines, standards, okf, platformer]
sources: [rules/OKF_SPEC.md]
actor: automation/opencode
generated: true
verified: false
status: current
stale_after: 2027-12-29
---

# Documentation Rules

## Schema

All documentation follows the OKF v0.2 specification (see [OKF_SPEC.md](@/rules/OKF_SPEC)). This document defines project-specific rules for writing and maintaining code documentation.

## Conventions

### Language

Code and in-code documentation (comments, rustdoc) use English as a convention: variable names, function names, etc. The project documents ([PROJECT.md](@/tech/PROJECT), [PLAN.md](@/tech/PLAN)) are written in French. User documentation, under `docs/user/`, must be written in French. Technical reference documents may be written in English or French, quoting a source in its original language when relevant.

### Domain

The project is a mountain-road racing game built with `wsg-lib` (Rust 3D library). The reader has professional algorithmic knowledge but is not necessarily a Rust specialist, and knows the project's domain: arcade-style driving dynamics prioritised over realism, mountain road geometry (spline, corridor, visibility), traffic, collisions and tuning by user feedback. Documentation should describe what is coded and what purpose it serves, referring to [PROJECT.md](@/tech/PROJECT) for the vision and [PLAN.md](@/tech/PLAN) for the technical specification.

### Code Documentation

Every source file and configuration file must be systematically documented following the rules defined in this DOCUMENTATION.md file. Additionally, every directory must contain its own README.md file summarizing and explaining the module's organization at that level: what is the overall responsibility of the files grouped in this directory, which ones they are, and what each one does.

## Examples

### General Rule

Documentation must describe what is coded and what purpose it serves. A LLM reading the code and documentation should be able to verify whether:
- the documentation correctly describes what the code does,
- the code doesn't do something other than what the documentation says.

### One Page per User-Facing Feature

Every feature, control or concept that the **user-player or developer will have to manipulate** must have its own
page in `docs/user/`. "User-facing" means the user drives it, configures it, or has to
reason about its behaviour or its limits — controls and gearbox, HUD, traffic rules,
collisions/damage/respawn, route selection, and tuning parameters.
A concept documented only in a milestone of PLAN.md, a rustdoc comment, a design proposal or an example
header is **not** documented: those are internal artifacts, and they are not discoverable by someone
who does not already know the feature exists.

Each such page must contain:

1. **At least one usage example of the real feature**, concrete enough for the reader to reproduce it: a runnable control sequence, a route RON snippet or a `tuning/default.ron` snippet. Prose descriptions of what a feature does are not a substitute: the point of
   the page is to show how to use it, its parameters and its constraints.
2. **A reference to a runnable example whenever an observable result is possible** — that is,
   whenever the feature changes what the player sees or feels: a launch command, a test route, a tuning value observable in the HUD. If no example exists yet, one must be written and referenced from the page; a page
   with no runnable example and an observable outcome is incomplete, not merely brief.
3. The **limits and costs** a user will hit: speed limits, corridor/visibility constraints, traffic density per level, tuning ranges, and the situations in which the feature does not apply or silently stops working.

A page whose feature has no runnable example and no user page is an undocumented feature,
regardless of how complete its rustdoc is.

### Self-Contained User Pages

User documentation (`docs/user/`, French) is a **self-contained deliverable**: the links in
its body text point to other user pages or to `docs/rules/` only — never to `docs/tech/` (the
internal working directory) or to PLAN.md (internal working material). The frontmatter `sources` field is EXCLUDED from this rule: it
keeps provenance references to technical documents (OKF metadata, not reader-facing links).
What a user page needs is written INTO the page; prose pointers to internal working material
(`PLAN §…`, `draft-NN`, audit IDs) are removed or rewritten. See CONSISTENCY.md rule 14.

### File Headers

Each module or file must include documentation explaining the module's responsibility and how it interacts with other modules in the program, at least those within its own directory. This documentation must detail the main objects (Struct, Enum, Trait) manipulated in the module and the primary functions that carry the module's core logic.

## Internal Steps

### Object and Function Headers

At the header of each object, describe what the object represents and its purpose. At the header of each function, describe what the function does, what inputs it expects, and what it returns. Also describe when or by whom it is typically called. This part of the description should fit within three lines maximum. If the function body exceeds fifteen lines of code, also add its internal steps and how it accomplishes them, in three lines maximum. If the function has points of attention or complex technical resolutions (such as a specific Rust idiom, a `wsg-lib` call or a coordinate conversion between `(s, d, h)` and world space), these are documented after the function header in up to three lines of explanation.

### In the Code Body

If an object or function presents a particularity or specific technical point, then a descriptive comment is inserted directly into the code body or function body. If a point of attention or technical point was described in the function header, then a comment in the code body reminds where this point is located.

## Maintenance

The rules defined in this file are regularly applied across all code documentation to ensure consistency between code evolution and its documentation.
