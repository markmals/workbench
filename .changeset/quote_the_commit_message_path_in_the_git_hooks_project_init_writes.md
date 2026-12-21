---
default: patch
---

# Quote the commit message path in the Git hooks project init writes

The `hk.pkl` that `workbench project init` creates now quotes the commit message file in its `commit-msg` and `prepare-commit-msg` steps and the remote URL in its `pre-push` step. Commits failed when the path to the Git directory held a space or a shell character such as `&`. `project init` never rewrites an existing `hk.pkl`, so a project that already has one should copy those three `check` lines from Workbench's template.
