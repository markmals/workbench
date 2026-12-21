---
id: proposal.0010
title: Load Workbench in Antigravity
authors: [markmals, claude-opus-5-5]
status: draft
pull-request: https://github.com/markmals/workbench/pull/22
issues: []
supersedes: []
---

# Load Workbench in Antigravity

## Summary

Antigravity (`agy`) cannot load the Workbench package: the package has no Antigravity manifest, its rules carry no `trigger`, and Antigravity refuses `.workbench` because the link resolves outside the repository. Ship the manifest and triggers, and give each project a gitignored in-repository copy Antigravity loads.

## Motivation

A session working in `magic-passport`, which pins Workbench 3.0.1, ran `agy plugin validate` on `.workbench` and got:

```text
✗ plugin.json: no plugin.json found at the plugin root or in .antigravity-plugin or .gemini-plugin. This looks like a Claude Code plugin: plugin install converts it, but it doesn't load as is
```

Mark uses Antigravity alongside Claude Code and Oh My Pi, and proposal 0008 was co-written in it. Today an Antigravity session in a Workbench project gets only the fallback every undeclared harness gets: Antigravity applies the root `AGENTS.md` as an always-on rule, and the stub `workbench project init` writes there tells the agent to read `.workbench/rules/workbench.md` itself. The contract arrives only if the agent follows that instruction. The twelve skills never appear in Antigravity's skill list, and the four rules other than the contract are never offered.

Adding the manifest alone does not fix this. Antigravity refuses to load any workspace plugin whose path resolves outside the repository, and a project's `.workbench` always does: it links into mise's install directory.

## Domain grounding

### Established context

From Antigravity's [plugin documentation](https://antigravity.google/docs/plugins), its [plugin authoring guide](https://antigravity.google/docs/build-plugins), and the customization reference bundled with agy 1.6.1 (`agy-customizations/docs/plugins.md`, `rules.md`, `json_configs.md`):

- A plugin is a directory with a manifest at `plugin.json` or `.antigravity-plugin/plugin.json`. The second location is for multi-provider repositories that also ship `.claude-plugin/plugin.json`, and it takes precedence over a root `plugin.json`. The manifest's optional fields include `version`, `description`, `author`, and `repository`; unknown top-level fields are discarded silently.
- A plugin's skills live in `skills/<name>/SKILL.md`. Its rules live in `rules/`: `rules/AGENTS.md` is always on, and any other `rules/<name>.md` needs a `trigger` in its frontmatter: `always_on`, `model_decision` (loaded when its `description` matches the task), `glob`, or `manual`.
- Each rule file is capped at 24,000 bytes and truncated on a line boundary beyond that. Always-on rules share a 20,000-token budget; rules over it are demoted to file-path pointers.
- Antigravity discovers workspace plugins in `.agents/plugins/<name>/` and in the paths an `.agents/plugins.json` lists under `entries`. The documentation says an entry may be a repository-relative, absolute, or `~/` path.
- Antigravity applies every `AGENTS.md` from the working directory up to the repository root as an always-on rule.

Observed with agy 1.6.1 on macOS, by validating copies of `plugin/` and by querying Antigravity's language server (`GetAllPlugins`) for throwaway repositories:

- With `.antigravity-plugin/plugin.json` added (the same name, version, description, author, and repository as `.claude-plugin/plugin.json`) and a `trigger` on each rule, `agy plugin validate --strict` passes: 12 skills, 5 rules, and one note that the plugin has no logo. `version` and `description` raise no warning. Without the triggers it fails with five errors: "no valid trigger in the frontmatter, so the rule never applies."
- Loaded that way, the contract reports `ALWAYS_ON` and the other four rules `MODEL_DECISION`.
- A real directory in `.agents/plugins/<name>/` loads. A symlink there loads when its target is inside the repository. `.agents/plugins.json` loads a dot-prefixed directory through `{ "entries": [{ "path": ".", "include_only": [".workbench"] }] }`, and a plugin directory named directly as an entry's `path`, when the directory is inside the repository.
- Every path that resolves outside the repository is refused, contrary to the documentation. A symlink out of the repository is skipped silently, whether it sits in `.agents/plugins/` or is matched by `include_only`. An entry naming such a symlink, an absolute path, or a `~/` path is logged as `path "…" escapes workspace root "<repository>"` and skipped. A project's `.workbench` links to `~/.local/share/mise/installs/github-markmals-workbench/<version>`, so no declaration inside the project can load it.

### Relevant constraints and principles

- [`VISION.md`](../VISION.md) makes Workbench "not tied to one coding harness": the process ships as harness-neutral Markdown, each harness loads it through a small committed declaration, and Workbench ships no configuration for a harness nobody verifies. Antigravity is installed and verified here.
- Oh My Pi reads `alwaysApply` and `description` from rule frontmatter and ignores keys its rule parser does not know; `trigger` is not one of them. Claude Code reads `.claude-plugin/` and the `output-styles/` contract, and ignores `rules/`.
- The rules stay five separate files. The contract is 13,974 bytes, under the per-file cap; only the contract is always on, at roughly 3,500 tokens of the 20,000-token budget.
- The rules and skills assume nothing Claude-specific that would break Antigravity: they name no Claude tool, no `CLAUDE_PLUGIN_ROOT`, and no hook, and they delegate "with the harness's own delegation." Antigravity ignores `.claude-plugin/` and `output-styles/` without a warning. The missing `trigger` is the only incompatibility.

### Quality bar

After `mise install`, an Antigravity session in a Workbench project has the contract always on, the four other rules on demand, and the twelve skills, all at the version the project pins, with nothing installed machine-wide. `agy plugin validate --strict .workbench` passes. Claude Code and Oh My Pi load exactly what they load today.

### Remaining uncertainty

- Whether refusing paths outside the repository is intended and lasting. Antigravity's own configuration reference says absolute and `~/` entries work, so a later release may allow them.
- Whether the Antigravity desktop app applies the same rule. Only the CLI's language server was observed, and the app is assumed to share it.
- Whether a session that started before the copy existed picks it up without starting over. The plugin skill bundled with agy says a new plugin directory is discovered from the agent's next turn; that was not exercised here.

## Existing baseline

Claude Code and Oh My Pi load the package through `.workbench` directly: `.claude/settings.json` declares a directory marketplace at `./.workbench`, and `.omp/config.yml` lists `./.workbench` under `extensions:`. Both harnesses follow the link out of the repository, which is the property Antigravity lacks. `workbench project init` writes both declarations; `workbench project validate`, the `harnesses` check of `workbench project doctor`, and `workbench context show` read them back through [`src/commands/project/setup.rs`](../src/commands/project/setup.rs). Preserve that shape: one place reads each harness's setup, and every command reports it the same way.

mise's `postinstall` hook writes the link on every `mise install`, whether or not anything new installed: `ln -sfn "$(mise where github:markmals/workbench)" "{{config_root}}/.workbench"`. That is the moment a per-checkout artifact can follow a version bump, and it already runs in CI before `mise run check`.

The `AGENTS.md` fallback stays as it is for Codex, Cursor, Copilot, and any harness without a declaration.

In Workbench's own repository `.workbench` links to `plugin/`, inside the repository, so Antigravity can load the working tree's package there through a link.

## Proposed solution

Make the package an Antigravity plugin, and on every `mise install` write a copy of the parts Antigravity loads into the project, where Antigravity finds it without configuration. The `.workbench` link stays the source for Claude Code, Oh My Pi, the templates, and the CLI.

```text
mise install
  → .workbench                  links ~/.local/share/mise/installs/github-markmals-workbench/<version>
  → .agents/plugins/workbench/  copy of .antigravity-plugin/, rules/, skills/ (gitignored)
agy, in the project
  → the contract always on, four rules on demand, twelve skills
```

## Detailed design

### The package

- `plugin/.antigravity-plugin/plugin.json` (new): `name` `workbench`, `version` the release version, and the `description`, `author`, and `repository` of [`plugin/.claude-plugin/plugin.json`](../plugin/.claude-plugin/plugin.json). No `logo`.
- [`plugin/rules/workbench.md`](../plugin/rules/workbench.md): add `trigger: always_on` beside `alwaysApply: true`. [`code-quality.md`](../plugin/rules/code-quality.md), [`commit-discipline.md`](../plugin/rules/commit-discipline.md), [`enforcement-hierarchy.md`](../plugin/rules/enforcement-hierarchy.md), and [`verification.md`](../plugin/rules/verification.md): add `trigger: model_decision`. No rule body changes, so [`plugin/output-styles/workbench.md`](../plugin/output-styles/workbench.md) stays as it is.
- [`knope.toml`](../knope.toml): add the new manifest to `versioned_files`. [`.github/workflows/build-archives.yml`](../.github/workflows/build-archives.yml): stamp a prerelease version into both manifests. `mise run package` already copies dot-directories from `plugin/`.
- [`tests/package.rs`](../tests/package.rs): the manifest test also requires Antigravity's manifest to name `workbench` at the crate version, and the rule test requires the contract's `always_on` trigger and every other rule's `model_decision` trigger.

### The copy

- A new command, `workbench project link`, with its registry entry in [`src/commands/project/mod.rs`](../src/commands/project/mod.rs) as the specification. Run in a project, it links `.workbench` to the package directory that holds the running `workbench` binary, then replaces `.agents/plugins/workbench/` with a copy of that package's `.antigravity-plugin/`, `rules/`, and `skills/`. It writes nothing else in `.agents/`. The CLI and the content it copies are then always the same release.
  - It is idempotent and supports `--dry-run`. Its receipt names the package it linked and the directories it copied.
  - When the binary's directory holds no package (no `.claude-plugin/plugin.json`), it fails with PRECONDITION_FAILED. When Git tracks anything under `.agents/plugins/workbench/`, it fails with PRECONDITION_FAILED before deleting anything. In Workbench's own repository it fails with PRECONDITION_FAILED, because `mise run link` owns the links there.
- `workbench project init` ([`src/commands/project/init/mise.rs`](../src/commands/project/init/mise.rs), [`plan.rs`](../src/commands/project/init/plan.rs)):
  - The `postinstall` hook it writes becomes `cd "{{config_root}}" && "$(mise where github:markmals/workbench)/workbench" project link`.
  - It never rewrites an existing hook. A hook that does not run `workbench project link` is reported for attention, with the hook to use in its place.
  - It adds `.agents/plugins/workbench` to `.gitignore`.
- `.agents/plugins/workbench` joins the harness setup [`src/commands/project/setup.rs`](../src/commands/project/setup.rs) reads, as Antigravity's `Declaration`: declared when `.agents/plugins/workbench/.antigravity-plugin/plugin.json` names the pinned version, missing when the directory is absent, and incomplete, with the version it holds, when it names another. In Workbench's own repository it is declared when `.agents/plugins/workbench` resolves to `plugin/`.
- `workbench project validate` reports an undeclared Antigravity copy as a violation, with the fix: run `workbench project init` to check the hook, then `mise install`. Whether this should fail the gate is the second open question below.
- `workbench project doctor`'s `harnesses` check includes Antigravity: its `ok` summary names the three harnesses, and an undeclared copy is `warn` with the same fix.
- `workbench context show` reports Antigravity beside Claude Code and Oh My Pi under `harnesses`.

### Workbench's own repository

- [`mise.toml`](../mise.toml) `link` task: also link `.agents/plugins/workbench` to `../../plugin`. That target is inside the repository, which Antigravity follows.
- [`.gitignore`](../.gitignore): add `.agents/plugins/workbench`.

### Documentation

- [`README.md`](../README.md): the harness support section names Antigravity and how it loads; the layout table lists `plugin/.antigravity-plugin/`.
- [`AGENTS.md`](../AGENTS.md): the layout table lists the new manifest.
- [`guides/getting-started.md`](../guides/getting-started.md), [`guides/joining-a-project.md`](../guides/joining-a-project.md), [`guides/adopting-workbench.md`](../guides/adopting-workbench.md), and [`guides/record-validation.md`](../guides/record-validation.md): Antigravity loads Workbench from the copy `mise install` refreshes, never edit the copy, and the `harnesses` check and validation now cover it.
- The `AGENTS.md` stub [`src/commands/project/templates/AGENTS.md`](../src/commands/project/templates/AGENTS.md): step 4 says what an Antigravity session that started before the copy existed should do.
- [`PROCESS.md`](../PROCESS.md): add Antigravity to the harnesses the process is meant for.
- [`plugin/reference/cli.md`](../plugin/reference/cli.md): regenerated with `mise run cli:reference`.

## Compatibility

Claude Code and Oh My Pi load the same content as before; the only change they see is a `trigger` key in rule frontmatter, which neither reads.

A project that upgrades its pin keeps its old `postinstall` hook, which links `.workbench` but writes no copy. Until the project replaces the hook and runs `mise install` again, the copy is missing: `workbench project init` reports the hook to use, and `workbench project validate` reports the missing copy. If the second open question settles on a violation, `mise run check` fails on upgrade until the hook is replaced, the same path a project takes today when it lacks a harness declaration.

A project that already commits something at `.agents/plugins/workbench/` keeps it: `workbench project link` refuses to delete tracked files.

## Implications on adoption

A new project needs nothing extra: `workbench project init` writes the hook and the `.gitignore` entry. An existing project replaces one hook line and runs `mise install`. The copy is about 200 KB per checkout. Reversing it means restoring the old hook, deleting the `.gitignore` line, and deleting `.agents/plugins/workbench/`.

## Scope

- The Antigravity manifest, the rule triggers, their version stamping, and their tests.
- `workbench project link`, and the `init`, `validate`, `doctor`, and `context show` changes above, with integration tests in the fixture projects under [`tests/support/`](../tests/support/).
- Workbench's own `link` task and `.gitignore`.
- The documentation changes above.

### Out of scope

- A machine-wide `agy plugin install`: it would load the contract into every Antigravity session on the machine, Workbench project or not.
- Running `agy plugin validate` in CI. agy is a 300 MB download; the package tests check the two properties validation depends on.
- A logo, `displayName`, `suggestedPrompts`, or publication to the Antigravity Marketplace.
- Merging the rules into `rules/AGENTS.md`, which would make every rule always on.
- Antigravity hooks and MCP servers. Workbench has shipped no harness hooks since proposal 0006, and no MCP servers.
- Plugin support for Codex, Cursor, or Copilot.

## Preview

- **Repository shape:** a CLI, a harness plugin, and a documentation site.
- **Artifact:** a `3.x.0-rc.<n>` prerelease dispatched from this branch with `prerelease.yml`, plus this pull request's documentation preview. Publishing the prerelease needs the owner's confirmation, because the repository is public.
- **Reason:** the copy is written by a real `mise install` of a real release archive and read by a real Antigravity session; unit tests reach neither.
- **Exercise:**
  1. In a disposable fixture project, pin the prerelease, run `workbench project init`, then `mise install`. See `.workbench` and `.agents/plugins/workbench/`, and run `agy plugin validate --strict .workbench`.
  2. Open `agy` in the fixture and ask which rules and skills it has: the contract always on, four rules on demand, twelve skills.
  3. Open Claude Code and Oh My Pi in the fixture and see them load Workbench as before.
  4. Run `mise run validate` and `workbench project doctor`, then delete `.agents/plugins/workbench/` and run both again.
  5. Bump the pin to the next release candidate, run `mise install`, and see the copy's version follow.
  6. Read the changed guides on the documentation preview.
- **Cleanup:** delete the fixture. After acceptance, delete the prerelease and its tag, with the owner's confirmation.

## Policies and decisions checked

- `policies/` and `decisions/` hold no records: None.
- The vision's harness non-goal says each harness loads the package "through a small committed declaration." For Antigravity, the committed parts are the `postinstall` hook and the `.gitignore` entry; what Antigravity reads is a generated copy. If this proposal is accepted, that sentence would need revising when the vision is updated.

## Future directions

- If Antigravity starts honoring workspace entries outside the repository, as its configuration reference describes, a committed `.agents/plugins.json` naming `.workbench` could replace the copy and match the other harnesses.
- `agy plugin validate --strict` could join CI if agy becomes cheap to install there.

## Alternatives considered

- **A committed `.agents/plugins.json` naming `.workbench`.** agy 1.6.1 refuses it in every project but Workbench's own, because the link resolves outside the repository.
- **Package only.** Ship the manifest and triggers, and leave projects on the `AGENTS.md` fallback or a manual `agy plugin install`. It is the smallest change and leaves the reported problem unsolved for every project.
- **A copy in place of the `.workbench` link, for every harness.** One mechanism, with a committed `.agents/plugins.json` for Antigravity. It rewrites the link every command, check, and guide relies on, and copies the 3.3 MB binary or filters it anyway: a large change to every harness for the sake of one.
- **A machine-wide install from `scripts/bootstrap`.** Loads Workbench into every Antigravity session on the machine, at whichever version was installed last; projects that pin different versions overwrite each other.
- **A root `plugin.json`.** Antigravity reads it too, but `.antigravity-plugin/` sits beside `.claude-plugin/` and is the location Antigravity documents for multi-provider plugins.
- **The copy written by the hook in shell.** POSIX `sh` has no brace expansion, so copying three directories with cleanup takes a long one-line command repeated in every project's `mise.toml`, where no test runs it. A command keeps it in one tested place.

## Open questions

- [NEEDS CLARIFICATION: Should projects load Workbench in Antigravity through the gitignored copy in `.agents/plugins/workbench/` (recommended), or through one of the alternatives: package only, a copy in place of the link for every harness, or a machine-wide install?]
- [NEEDS CLARIFICATION: Should a missing or stale Antigravity copy fail `workbench project validate`, and so `mise run check`, like a missing Claude Code or Oh My Pi declaration (recommended, for one rule across harnesses), or only warn in `workbench project doctor`, so projects that never use Antigravity can upgrade without editing their hook?]
