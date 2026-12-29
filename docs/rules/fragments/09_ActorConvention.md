---
type: Section
title: Actor Convention
sources: [rules/OKF_SPEC.md]
generated: true
verified: false
status: current
stale_after: 2027-12-19
---

# Actor Convention

The `actor` front‑matter field records the identity that created or maintains a concept. It follows the pattern `<type>/<name>` where `<type>` is `person`, `organization`, or `automation`.

## Example

```yaml
actor: person/jdoe
```

Using a structured actor name enables automated attribution and accountability.
