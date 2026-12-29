---
id: guide.record-validation
title: Record Validation and Workflow Status
---

# Record Validation and Workflow Status

`workbench records validate` checks the current record metadata. `workbench workflow status` identifies the active proposal and the next actor. This page is their current public contract for what they detect and report; the [CLI reference](../plugin/reference/cli.md) states their arguments, result shapes, and error codes, and the [process](../PROCESS.md) defines the surrounding workflow. `mise run validate` and `mise run status` run the same commands with text output for humans.

## Which project gets checked?

Both validators use the same root as `workbench project link`. Starting in the current directory, Workbench looks up to and including the Git top level for the first `mise.toml` that pins `github:markmals/workbench`. If it finds no pin, it uses the Git top level.

For example, if both `mise.toml` and `site/mise.toml` pin Workbench, running either validator from `site/src/` checks only `site/`. A violation at `guides/start.md` refers to `site/guides/start.md`. Use `workbench context show` to see the selected root.

`project doctor` checks that project's setup, `docs search` uses its `.workbench` link, and `workflow status` selects from its `proposals/`. The branch, pull request, Git hooks, and Beads workspace belong to the enclosing checkout.

## Validate the record

Run `workbench records validate` from the project or a directory below it. Its result lists every violation with the file's project-relative `path` and a `message`, and their `count`. With no violations it exits zero. With any, it still writes the result to stdout, reports `CHECK_FAILED` on stderr, and exits 1. `mise run validate` runs it, and `workbench project validate`, with `--output text`.

The validator reads `VISION.md` and Markdown files directly inside `proposals/`, `policies/`, `decisions/`, and `guides/`. Directory READMEs are indexes, not records. Empty or absent optional record directories are allowed. Nested Markdown records are rejected. Symlinked regular files are checked; symlinked directories are not traversed.

| Record   | Required frontmatter                                                                 | Allowed status                                                                                                                                  |
| -------- | ------------------------------------------------------------------------------------ | ----------------------------------------------------------------------------------------------------------------------------------------------- |
| Vision   | `title`, `updated` as `YYYY-MM-DD`                                                   | None                                                                                                                                            |
| Proposal | `id`, `title`, non-empty `authors` list, `status`, `pull-request`, `supersedes` list | `draft`, `awaiting-implementation`, `active-review`, `returned-for-revisions`, `accepted`, `implemented`, `rejected`, `withdrawn`, `superseded` |
| Policy   | `id`, `title`, `status`                                                              | `draft`, `active`                                                                                                                               |
| Decision | `id`, `title`, `status`                                                              | `proposed`, `accepted`                                                                                                                          |
| Guide    | `id`, `title`                                                                        | None                                                                                                                                            |

Proposal, policy, and decision filenames use `<NNNN>-<slug>.md`, with IDs such as `policy.0001`. Guides use kebab-case filenames and IDs such as `guide.record-validation`. IDs must match their filenames and be unique. Frontmatter supports scalar values and inline lists; duplicate keys and malformed lists are errors. Proposal `issues`, when present, is an inline list.

Policies and decisions may carry `established-by: proposal.<NNNN>` as historical provenance. It must be a scalar reference to an existing proposal. It remains optional when a record changes in place. A current policy or decision cannot contain `supersedes` or use `status: superseded`; the error explains how to revise or retire it instead. These fields still describe historical relationships between proposals. A replacement proposal names its predecessor in `supersedes`, that predecessor is marked `superseded`, and the relationship must not form a cycle.

Guides use ordinary links to their current sources. The obsolete `describes` field is rejected with migration guidance. The validator checks metadata references; the documentation build checks local Markdown links. Run the full `mise run check` before publishing a retirement, because metadata validation alone cannot detect a broken prose link.

An unresolved clarification marker in proposal prose blocks `awaiting-implementation`, `active-review`, `accepted`, `implemented`, and `superseded`. Draft, returned, rejected, and withdrawn proposals may contain unresolved questions. Inline code and fenced examples of the marker are ignored.

## Revise and retire a policy

A current policy can start with:

```yaml
---
id: policy.0001
title: Preserve User Focus
status: active
---
```

Revise its rule and applicable checks in the same change, keeping its logical identity. No replacement policy or supersession entry is needed. When the policy ceases to apply, repair its current links and remove the file. Preserve any historical link that still matters by pointing it at the Git revision that contains the old policy. See [Keeping the Record](./keeping-the-record.md) for the human decision and migration procedure.

## Validate the project's Workbench setup

`workbench project init` always writes at the Git top level. For a nested project, edit the reported declarations in that project. To refresh its link and Antigravity copy, run `workbench project link` from the nested root with the pinned release.

`workbench project validate` checks how the project uses Workbench rather than its records. Each problem is a violation with a `path` and a `message`, reported the same way as record violations, with `CHECK_FAILED` and exit status 1:

- `mise.toml` pins no `github:markmals/workbench` version, or `.workbench` is missing, dangling, or points at a different Workbench version than the pin. The link's version is the `version` in its `.claude-plugin/plugin.json`. At the Git top level, fix a missing pin with `mise use github:markmals/workbench@<version>` and the link with `mise install`. Workbench's own repository, whose `.workbench` links to its working tree's `plugin/`, has no pin and is exempt from this check.
- A harness declaration is missing or unreadable: the `.claude/settings.json` marketplace and enabled plugin, or the `./.workbench` entry in `.omp/config.yml`.
- Antigravity's copy in `.agents/plugins/workbench/` is missing, fails to resolve inside the project root, lacks a version in `.antigravity-plugin/plugin.json`, or names a different version than the pin. A symlink to another project's copy in the same checkout fails this check. At the Git top level, `workbench project init` reports the `postinstall` hook to use and `mise install` refreshes the copy. In Workbench's own repository the copy is a link to `plugin/` that `mise run link` makes.
- A project skill `.agents/skills/<name>/` or rule `.agents/rules/<name>.md` reuses the name of a skill or rule this release of Workbench ships. The message names the file and says to remove or rename it.
- The project still vendors a Workbench file the package now supplies:
  - a template in `.agents/templates/` identical to the package's template of the same name (a different one is an override, and allowed). Templates are compared with `.workbench/templates/`, or with the copies built into `workbench` from the same release when the link is missing;
  - the Oh My Pi extensions `.omp/extensions/check-before-stop.ts`, `format-after-edit.ts`, and `prime-beads.ts`, and the workflow tool in `.omp/tools/dynamic-workflows/`;
  - the TypeScript tools the CLI replaces, with their tests: `tools/validate.ts`, `status.ts`, `check-scoped-commit.ts`, `check-pr-commits.ts`, `require-changeset.ts`, `tag-release.ts`, `project-version.ts`, `bd.ts`, `fake-bd.ts`, and `beads*.ts`;
  - `.changeset/config.json`, `docs/.vitepress/`, and `fnox.toml`.

`workbench context show` reports the same setup without judging it: the project root, branch, `origin`, and pull request; the pin, the running `workbench` version, and where `.workbench` points; the harness declarations and Antigravity's copy; the Beads workspace, its remote, and the claimant; and the documentation site's configuration.

## Check this machine

`workbench project validate` judges the repository, so it gives the same answer on every machine and CI runs it. `workbench project doctor` judges the machine it runs on: whether this collaborator's tools, the shells their coding agent runs commands in, and their checkout can work on the project. `mise run doctor` runs it with `--output text`, and `scripts/bootstrap` runs it last. Its answer depends on the machine, so it belongs in no CI gate. It never changes anything.

It runs these checks, in this order. Each reports a `status` of `ok`, `warn`, or `fail`, a one-line `summary`, the `detail` it observed, and a `fix`. A fix names `./scripts/bootstrap` only when the project has it.

| Check              | Passes when                                                                                                                                                                                                                                                                                                                           | Otherwise                                                                                                                                                                                                                           |
| ------------------ | ------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------- | ----------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------- |
| `mise-installed`   | `mise` is on `PATH` or at `~/.local/bin/mise`.                                                                                                                                                                                                                                                                                        | `fail`: run `./scripts/bootstrap`, or install mise from [mise.jdx.dev](https://mise.jdx.dev).                                                                                                                                       |
| `agent-shell-path` | The shell named by `SHELL`, run as `zsh -c`, `bash -c`, or `fish -c` in a clean environment whose `PATH` is `/usr/bin:/bin:/usr/sbin:/sbin`, finds `mise` and either has mise's shims directory on its `PATH` or finds `workbench`.                                                                                                   | `warn` when only a login shell (`zsh -lc` or `bash -lc`) passes; `fail` when neither does, with the lines to add to the shell's profile. A `SHELL` that is unset or names another shell probes `sh -c` and warns rather than fails. |
| `mise-trusted`     | `mise trust --show` reports the project root trusted, or there is no `mise.toml`.                                                                                                                                                                                                                                                     | `fail`: run `mise trust --yes`. Without `mise` it is `warn`, unchecked.                                                                                                                                                             |
| `package-link`     | `.workbench` resolves to the version `mise.toml` pins. Workbench's own repository, linked to its working tree, is exempt, as in `project validate`.                                                                                                                                                                                   | `fail`: [repair the project's pin or link](#validate-the-projects-workbench-setup).                                                                                                                                                 |
| `git-hooks`        | There is no `hk.pkl`, or a Git hook runs `hk run commit-msg`: a `hook.<name>.command` registered for the `commit-msg` event in Git's configuration, or an executable `commit-msg` script in the hooks directory Git uses, which follows `core.hooksPath`.                                                                             | `fail`: run `mise run setup`. When `core.hooksPath` sends Git elsewhere, the fix says to unset it first.                                                                                                                            |
| `beads`            | There is no `.beads/config.yaml`, or `bd where` finds this machine's initialized replica. It does not use the network.                                                                                                                                                                                                                | `fail`: run `mise run setup`, after `mise install` when `bd` itself is missing.                                                                                                                                                     |
| `gh-auth`          | `gh auth status` answers within 5 seconds that `gh` is logged in.                                                                                                                                                                                                                                                                     | `warn`: run `gh auth login`. A missing `gh` is `fail` when `mise.toml` pins it (run `mise install`) and `warn` otherwise.                                                                                                           |
| `harnesses`        | `.claude/settings.json` and `.omp/config.yml` declare the package, and `.agents/plugins/workbench/` holds Antigravity's copy, as `project validate` checks them. Its detail reminds you that Claude Code asks to trust the folder and that `/reload-plugins` loads Workbench into a session that started before `.workbench` existed. | `warn`: [repair the nested project](#validate-the-projects-workbench-setup) or, at the Git top level, run `workbench project init`, then `mise install`.                                                                            |

The result also has `ready`, true when no check failed; `shell`, the shell `SHELL` names; the `counts` of each status; and `nextSteps`, every distinct fix of a `fail` or `warn` check in check order. With no failure it exits zero, warnings included. With any, it still writes the result to stdout, reports `CHECK_FAILED` on stderr, and exits 1.

## Find the next actor

Run `workbench workflow status` with no arguments. It reads the branch, pull request, and active proposal, then reports the phase, situation, next action, and whether the agent or human acts next, with the facts it derived them from. `mise run status` prints the same report as text.

An approved proposal routes to updating current specifications, then failing tests, guides, implementation, and review. The human still owns approval to implement and acceptance of the result. `implemented` records accepted implementation before merge; it does not prove integration or release. A closed, unmerged PR with accepted work requires human reconciliation rather than being treated as delivered.

Missing or unavailable GitHub state is reported as unknown rather than assumed to mean that no pull request exists. Ambiguous proposal selection, unresolved questions, unpushed commits, and disagreement between PR draft state and proposal review state appear as notices. See [Running a Feature](./running-a-feature.md) for the phase-by-phase process.

### Beads in the status report

Before reporting, `workbench workflow status` runs one Beads sync with the project's remote, the same one `workbench beads sync` runs, limited to 20 seconds. `--no-sync` skips the sync. After the phase report it adds a Beads section: the sync outcome, ready work from `bd ready`, the items in progress and who holds them from `bd list --status in_progress`, and the project's memories from `bd prime --memories-only`. The ready work, items in progress, and memories are this machine's replica after the sync.

| Outcome       | Meaning                                                                                                                                                                                                                                                                                             | Reported with                                                                                                                                      |
| ------------- | --------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------- | -------------------------------------------------------------------------------------------------------------------------------------------------- |
| `synced`      | This replica pulled every change on the remote and published its own.                                                                                                                                                                                                                               | One line.                                                                                                                                          |
| `skipped`     | `--no-sync` was passed; nothing was pulled or pushed.                                                                                                                                                                                                                                               | One line.                                                                                                                                          |
| `failed`      | The sync did not finish: the remote was unreachable, authentication failed, push retries ran out, or 20 seconds passed. It also fails, without pulling or pushing, when the Beads remote is not the same repository as the checkout's `origin`, or the checkout has no `origin` to compare it with. | The reason, and that the rest of the section shows this machine's state.                                                                           |
| `conflict`    | Beads halted on a conflict it cannot settle; nothing was pushed.                                                                                                                                                                                                                                    | The conflicted tables Beads names, and the items that differ between this replica and the remote.                                                  |
| `blocked`     | A dirty working set stops Beads from publishing; nothing was pushed.                                                                                                                                                                                                                                | Beads' explanation.                                                                                                                                |
| `unavailable` | `bd` is not installed, there is no Beads workspace, its database is not initialized, or reading it after the sync failed.                                                                                                                                                                           | The reason and a pointer to `mise run setup`, in place of the whole section. When a read failed, the reason names it and keeps the sync's outcome. |

Beads outcomes never change the exit status of `workbench workflow status`, and a sync that cannot reach the remote never stops work: claims and closes still happen on this machine and say they are unpublished. Its result's `beads` field holds either `sync` (`outcome` and `detail`), `ready` (each item's `id`, `title`, and `priority`), `inProgress` (each item's `id`, `title`, and `assignee`), and `memories` (text); or `unavailable` (the reason). A sync that did not end `synced` or `skipped` also names its cause with the `code` that `workbench beads sync` would fail with, and whether retrying can succeed (`retryable`): an unreachable remote or network is `UNAVAILABLE` and retryable, a time limit `TIMEOUT` and retryable, rejected credentials `UNAUTHENTICATED`, a halted merge `CONFLICT`, and a refused remote or a blocked working set `PRECONDITION_FAILED`. The same `sync` object appears in the receipts of `workbench beads claim` and `workbench beads close`. The `tracking-work` skill says how an agent responds to each outcome.

## What these commands do not establish

The checks cannot decide whether a specification states the right behavior, a test asserts enough, or a policy is still needed. Review those claims against the current requirements and human-approved intent. Gherkin bindings, native schemas, API examples, and platform checks use the project's own tools. Workbench introduces no universal specification registry or mandatory Gherkin runner.
