---
default: minor
---

# Load Workbench in Antigravity

Antigravity (`agy`) now loads Workbench in a Workbench project: the process contract always on, the code quality, commit discipline, enforcement hierarchy, and verification rules on demand, and every Workbench skill.

Antigravity refuses plugin paths that resolve outside the repository, so it cannot load `.workbench`, which links into mise's install directory. The `postinstall` hook `workbench project init` writes now runs the new `workbench project link` from the installed package after every `mise install`. That command links `.workbench` as before and copies the package's Antigravity manifest, rules, and skills into `.agents/plugins/workbench/`, which `.gitignore` ignores. `workbench project validate`, `workbench project doctor`, and `workbench context show` check the copy beside the Claude Code and Oh My Pi declarations.

To upgrade a project: bump the pin, then run `workbench project init`. It reports the `postinstall` hook to use in place of the one that only links `.workbench` and adds `.agents/plugins/workbench` to `.gitignore`. Replace the hook in `mise.toml`, then run `mise install`. Until then, `workbench project validate`, and so `mise run check`, reports the missing copy.

The package also ships `.antigravity-plugin/plugin.json`, and each rule declares an Antigravity `trigger`, so `agy plugin validate --strict .workbench` passes.
