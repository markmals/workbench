---
default: minor
---

# Onboard collaborators with scripts/bootstrap and workbench project doctor

A collaborator can now go from a fresh clone to a working setup with one command. `workbench project init` writes `scripts/bootstrap`, which installs mise when it is missing, offers to configure the shell so terminals and coding agents find mise, runs `mise install` and `mise run setup`, and finishes with the new `workbench project doctor`. The doctor (`mise run doctor`) checks this machine: mise, the shells coding agents run commands in, trust, the `.workbench` link, Git hooks, Beads, `gh` login, and harness declarations, and names the fix for each problem. The `AGENTS.md` that `project init` writes now tells an agent opened before `.workbench` exists to run the bootstrap and keep working in the same session, and `project init` points out an existing `AGENTS.md` without those steps. New guide: Joining a Workbench Project.
