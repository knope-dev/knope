---
versioning: patch
knope: patch
---

# Leave crates from a registry alone when updating `Cargo.lock`

If `Cargo.lock` also contains a crate from crates.io (or another registry, or Git) with the same name as a local crate,
only the version of the local crate is updated.
