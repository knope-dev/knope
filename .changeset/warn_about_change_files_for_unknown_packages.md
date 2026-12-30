---
knope: patch
---

# Warn about change files for packages that aren't configured

`PrepareRelease` now prints a warning when a change file mentions a package that isn't in the config (for example, because of a typo or a renamed package), instead of silently ignoring it.
