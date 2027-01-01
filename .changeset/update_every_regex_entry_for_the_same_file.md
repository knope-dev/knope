---
knope: patch
---

# Update every `regex` entry for the same file

When a file was listed more than once in `versioned_files`, each time with its own `regex`, `PrepareRelease` and `BumpVersion` only updated the matches of the last entry, so the next run failed with inconsistent versions. The patterns of all entries for the same file are now applied together, the same as one entry with several patterns.
