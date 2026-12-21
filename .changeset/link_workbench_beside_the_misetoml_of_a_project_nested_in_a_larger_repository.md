---
default: patch
---

# Link Workbench beside the mise.toml of a project nested in a larger repository

`workbench project link`, which the `postinstall` hook runs after every `mise install`, now writes `.workbench` and Antigravity's copy in the nearest directory whose `mise.toml` pins Workbench. In 3.3.0 it wrote them at the top level of the Git repository, so a project kept in a subdirectory of a larger repository got them in the wrong place.
