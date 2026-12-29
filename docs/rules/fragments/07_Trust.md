---
type: Section
title: Trust (Generated & Verified)
sources: [rules/OKF_SPEC.md]
generated: true
verified: false
status: current
stale_after: 2027-12-19
---

# Trust (Generated & Verified)

Two boolean flags express the trustworthiness of a document:

- `generated`: set to `true` when the document was created automatically (e.g., by a script or tool).
- `verified`: set to `true` only after a human reviewer has confirmed the content.

Both flags start as `true`/`false` respectively; they must be updated manually when verification occurs.
