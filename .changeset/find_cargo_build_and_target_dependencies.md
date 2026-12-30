---
versioning: patch
knope: patch
---

# Find Cargo dependencies in `[build-dependencies]` and `[target.<cfg>.*]` tables

A crate that another crate lists only in `[build-dependencies]`, or in a `[target.<cfg>.dependencies]`,
`[target.<cfg>.dev-dependencies]` or `[target.<cfg>.build-dependencies]` table, is now found as a dependency.
Its version in those tables is updated like the version in `[dependencies]` and `[dev-dependencies]`.
