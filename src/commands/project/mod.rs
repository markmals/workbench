//! `workbench project`: a project's use of Workbench.

mod doctor;
mod init;
mod link;
mod omp_config;
mod package_templates;
pub mod setup;
mod validate;
mod vendored;

use schemars::schema_for;

use crate::failure::ErrorCode;
use crate::registry::{
    ArgumentKind, ArgumentSpec, CommandSpec, DRY_RUN, Effect, Example, Requirement, ValueKind,
};

pub static COMMANDS: &[CommandSpec] = &[
    CommandSpec {
        id: "project.validate",
        path: &["project", "validate"],
        summary: "Check the project's Workbench setup: pin, link, harness declarations, Antigravity's copy, names, vendored files",
        description: "Checks the same project as `workbench project link`: the nearest directory \
            from the current one up to the Git top level whose `mise.toml` pins \
            `github:markmals/workbench`, or the Git top level when none does. Reports each problem \
            as a violation with a `path` relative to that root and a `message`: `mise.toml` pinning no \
            `github:markmals/workbench` version (fix: `mise use github:markmals/workbench@<version>`); \
            a `.workbench` link that is missing, dangling, or holds a different version than the pin \
            (the link's version is the `version` in its `.claude-plugin/plugin.json`); a missing, \
            incomplete, or unreadable harness declaration (the `workbench` marketplace and the \
            `workbench@workbench` plugin in `.claude/settings.json`, the `./.workbench` extension in \
            `.omp/config.yml`); Antigravity's copy of the package in `.agents/plugins/workbench/` \
            that is missing, does not resolve inside the project root, holds no \
            `.antigravity-plugin/plugin.json` naming a version, or names a different version than \
            the pin; a project \
            skill `.agents/skills/<name>/` or rule \
            `.agents/rules/<name>.md` that reuses the name of a skill or rule this release ships; and \
            vendored Workbench files the package now supplies: templates in `.agents/templates/` \
            identical to the package's (a different one is an override and passes), the Oh My Pi \
            extensions `check-before-stop`, `format-after-edit`, and `prime-beads`, \
            `.omp/tools/dynamic-workflows/`, the TypeScript tools this CLI replaces and their tests, \
            `.changeset/config.json`, `docs/.vitepress/`, and `fnox.toml`. Templates are compared \
            with `.workbench/templates/`, or with the copies built into workbench from the same \
            release when the link is missing. In a nested project, edit the named declarations \
            there and use the pinned `workbench project link` from that project root to refresh \
            the link and copy. At the Git top level, `workbench project init` adds declarations \
            and reports the `postinstall` hook to use, then `mise install` refreshes the link and \
            copy. Workbench's own repository, whose `.workbench` links \
            to its working tree's `plugin/`, has no pin and skips the pin and link check; there \
            `.agents/plugins/workbench` must be a link to `plugin/` too (fix: `mise run link`). Any \
            violation fails with CHECK_FAILED, and the result still goes to stdout. Never changes \
            anything.",
        arguments: &[],
        effect: Effect::Reads,
        requires: &[Requirement::Git],
        dry_run: false,
        idempotent: true,
        errors: &[
            ErrorCode::CheckFailed,
            ErrorCode::InvalidArgument,
            ErrorCode::PreconditionFailed,
            ErrorCode::DependencyMissing,
        ],
        examples: &[Example {
            summary: "Check the project's Workbench setup",
            args: &["project", "validate"],
        }],
        synonyms: &[
            "check",
            "verify",
            "lint",
            "setup",
            "collision",
            "vendored",
            "link",
            "pin",
            "harness",
        ],
        output_schema: || schema_for!(validate::Validation),
        run: validate::run,
    },
    CommandSpec {
        id: "project.doctor",
        path: &["project", "doctor"],
        summary: "Check whether this machine and its agent shells are ready to work on the project",
        description: "Checks this machine against the same project setup as `workbench project \
            validate`, including in a nested project. Git hooks and Beads still use the Git top \
            level. Reports every check with a stable `id`, a `status` of `ok`, `warn`, or `fail`, \
            a one-line `summary`, the observed `detail`, and a `fix`, in this order. \
            `mise-installed`: `mise` is on `PATH` or at \
            `~/.local/bin/mise`. `agent-shell-path`: runs the shell named by `SHELL` the way a coding \
            agent's non-interactive tool calls do (`zsh -c`, `bash -c`, or `fish -c`) in a clean \
            environment holding only `HOME`, `USER`, `LOGNAME`, `SHELL`, `TMPDIR`, and \
            `PATH=/usr/bin:/bin:/usr/sbin:/sbin`, and passes when that shell finds `mise` and either \
            has mise's shims directory (`$MISE_DATA_DIR/shims`, else `$XDG_DATA_HOME/mise/shims`, \
            else `~/.local/share/mise/shims`) on its `PATH` or finds `workbench`; when it does not, \
            a login shell (`zsh -lc` or `bash -lc`) passing is `warn` and neither passing is `fail`, \
            with the profile lines to add; a `SHELL` that is unset or names another shell probes \
            `sh -c` and is `warn` rather than `fail`. `mise-trusted`: `mise trust --show` reports \
            the project root trusted (`warn`, unchecked, without `mise`; `ok` without `mise.toml`). \
            `package-link`: `.workbench` resolves and holds the version `mise.toml` pins, as \
            `workbench project validate` checks it, with Workbench's own repository exempt. \
            `git-hooks`: when `hk.pkl` exists, a Git hook runs `hk run commit-msg`, either a \
            `hook.<name>.command` whose `hook.<name>.event` is `commit-msg` in Git's \
            configuration, or an executable `commit-msg` script in the hooks directory Git uses, \
            which honors `core.hooksPath`. `beads`: when \
            `.beads/config.yaml` exists, `bd where` finds this machine's initialized replica, \
            without the network. `gh-auth`: `gh auth status` answers within 5 seconds that `gh` is \
            logged in; not logged in or no answer is `warn`, and a missing `gh` is `fail` when \
            `mise.toml` pins it and `warn` otherwise. `harnesses`: `.claude/settings.json` and \
            `.omp/config.yml` declare the package and `.agents/plugins/workbench/` holds \
            Antigravity's copy of it, as `workbench project validate` checks them (`warn` \
            otherwise), with the reminder that Claude Code asks to trust the folder and that \
            `/reload-plugins` loads Workbench into a session that started before `.workbench` \
            existed. Nested setup fixes point to the project's own declarations and \
            `workbench project link` for the link or copy. Fixes name `./scripts/bootstrap` when \
            the project has it. The result also has `ready` (no check failed), the `shell` named by \
            `SHELL`, the `counts` of each status, and `nextSteps`, every distinct fix of a `fail` \
            or `warn` check in check order. Any `fail` fails with CHECK_FAILED, and the result \
            still goes to stdout; `warn` alone exits 0. Never changes anything. Its results depend \
            on the machine, so it belongs in no CI gate.",
        arguments: &[],
        effect: Effect::Reads,
        requires: &[Requirement::Git],
        dry_run: false,
        idempotent: true,
        errors: &[
            ErrorCode::CheckFailed,
            ErrorCode::InvalidArgument,
            ErrorCode::PreconditionFailed,
            ErrorCode::DependencyMissing,
        ],
        examples: &[Example {
            summary: "Check whether this machine is ready to work on the project",
            args: &["project", "doctor"],
        }],
        synonyms: &[
            "doctor",
            "onboard",
            "bootstrap",
            "machine",
            "ready",
            "path",
            "shims",
            "diagnose",
            "setup",
        ],
        output_schema: || schema_for!(doctor::DoctorReport),
        run: doctor::run,
    },
    CommandSpec {
        id: "project.init",
        path: &["project", "init"],
        summary: "Add Workbench to this Git repository without overwriting anything",
        description: "Always targets the Git top level, even from inside a nested project. Adds \
            what Workbench owns, creating each missing item and never overwriting or deleting a \
            file. Runs only where the top-level `mise.toml` pins \
            `github:markmals/workbench` (otherwise PRECONDITION_FAILED; `mise use \
            github:markmals/workbench@<version>` writes the pin). To existing structured files it \
            adds only missing keys and entries: `mise.toml` gets the `postinstall` hook \
            `cd \"{{config_root}}\" && \"$(mise where github:markmals/workbench)/workbench\" project \
            link`, which links `.workbench` and writes Antigravity's copy in \
            `.agents/plugins/workbench/` after every `mise install` (an existing hook that does not \
            run `workbench project link` is left as it is and reported for attention, with this hook \
            to use in its place), pins for hk, gh, and Beads, and the `status`, `validate`, `doctor`, \
            `beads:sync`, `beads:claim`, and `beads:close` tasks; `.gitignore` gets `.workbench` and \
            `.agents/plugins/workbench`; \
            `.claude/settings.json` gets the `workbench` marketplace and the `workbench@workbench` \
            plugin; `.omp/config.yml` gets the `./.workbench` extension. It links `.claude/skills` \
            and `.claude/rules` to `../.agents/skills` and `../.agents/rules` when those directories \
            exist. It creates, when absent: `hk.pkl` (the Scoped Commits check on `commit-msg` and \
            the Beads hook steps and syncs), `.github/workflows/workbench.yml` (commit and \
            change-file checks on every pull request but Knope's release pull request), \
            `scripts/bootstrap`, executable (mode 0755): a POSIX `sh` script that installs mise when \
            it is missing, puts mise's directory and its shims on the agent shell's `PATH` and \
            activates mise for terminals in the user's zsh, bash, or fish startup files only with \
            consent (a yes at a terminal prompt, or `--configure-shell`; never otherwise, never \
            with `--no-shell-config`, and never when both flags are given, which exits 2), trusts \
            `mise.toml`, runs `mise install` and `mise run \
            setup`, and exits with the status of `workbench project doctor`; an `AGENTS.md` stub \
            that says Workbench loads from `.workbench` and tells an agent opened before \
            `.workbench` exists to run `./scripts/bootstrap`, read `.workbench/rules/workbench.md` \
            in the same session, and offer `/reload-plugins`; \
            `VISION.md` from the template \
            (`.agents/templates/VISION.md` when the project overrides it) with today's date in \
            place of `<YYYY-MM-DD>`, so record validation accepts it, the `proposals/`, \
            `policies/`, `decisions/`, and `guides/` READMEs, `.agents/commit-scopes`, and \
            `docs/hugo.toml`. `--site github-pages` or `--site cloudflare` also adds the `hugo` and \
            `github:CloudCannon/pagefind` pins, the `docs:build` and `docs:dev` tasks, \
            `docs/.gitignore` for the build output in `docs/public`, and that host's publishing and \
            preview workflows, `.github/workflows/docs.yml` and `preview.yml`, which pass the base \
            URL through `HUGO_BASEURL`; Cloudflare also gets `docs/wrangler.jsonc`, the Worker that \
            serves the site. The \
            receipt lists what it created, what it added to with the entries added, what it left \
            unchanged, what needs a person's attention (such as an existing `AGENTS.md` that does \
            not say Workbench loads from `.workbench` or does not point to `scripts/bootstrap`), \
            every Workbench file the project still vendors (templates marked \
            `identical`, removable, or `different`, an override), and the project-owned pieces \
            Workbench relies on but does not create: the `setup`, `check`, and `fmt` tasks and a \
            release flow that consumes change files with Knope. `--dry-run` returns the same receipt \
            with status `dry-run` and writes nothing. Exits 0 unless a file could not be written, \
            which fails with PRECONDITION_FAILED while the receipt still reports what was written. \
            Afterwards, `mise install` runs the hook, and `workbench project validate` and \
            `workbench context show` read the setup back.",
        arguments: &[SITE, DRY_RUN],
        effect: Effect::Modifies(
            "project files: Workbench's mise, Git, and harness declarations, hooks, CI workflow, and record scaffolding",
        ),
        requires: &[Requirement::Git],
        dry_run: true,
        idempotent: true,
        errors: &[
            ErrorCode::InvalidArgument,
            ErrorCode::PreconditionFailed,
            ErrorCode::DependencyMissing,
        ],
        examples: &[
            Example {
                summary: "Preview what adopting Workbench would create and add",
                args: &["project", "init", "--dry-run"],
            },
            Example {
                summary: "Preview adoption with a documentation site on GitHub Pages",
                args: &["project", "init", "--site", "github-pages", "--dry-run"],
            },
        ],
        synonyms: &[
            "adopt",
            "setup",
            "install",
            "bootstrap",
            "scaffold",
            "create",
            "new",
            "migrate",
            "start",
        ],
        output_schema: || schema_for!(init::Receipt),
        run: init::run,
    },
    CommandSpec {
        id: "project.link",
        path: &["project", "link"],
        summary: "Link `.workbench` to an installed Workbench package and refresh Antigravity's copy of it",
        description: "Points the project at a Workbench package, as the `postinstall` hook \
            `workbench project init` writes does after every `mise install`: links `.workbench` to \
            the package directory, then replaces `.agents/plugins/workbench/` with a copy of the \
            package's `.antigravity-plugin/`, `rules/`, and `skills/`. Antigravity loads that copy \
            because it refuses plugin paths that resolve outside the repository, as `.workbench` \
            does. The project is the nearest directory, from the current one up to the Git top \
            level, whose `mise.toml` pins `github:markmals/workbench`, or the Git top level when \
            none does; the hook runs in the directory holding its `mise.toml`, so a project nested \
            inside a larger repository gets its own link and copy. The package is `--package`, a \
            path relative to the current directory, or by \
            default the directory holding the running `workbench` binary, which in a release is the \
            installed package itself: the hook runs `\"$(mise where \
            github:markmals/workbench)/workbench\" project link`. A package without \
            `.antigravity-plugin/plugin.json`, a release from before Antigravity support, gets no \
            copy, and an existing `.agents/plugins/workbench/` is removed. Nothing else in \
            `.agents/` is touched. Fails, before changing anything, with INVALID_ARGUMENT when \
            `--package` holds no Workbench package (no `.claude-plugin/plugin.json`) or lies inside \
            `.agents/plugins/workbench/`, which the command replaces, and with \
            PRECONDITION_FAILED when the binary's directory holds no package (a development build; \
            pass `--package`), when `.workbench` exists and is not a symbolic link, when `.agents` \
            or `.agents/plugins` resolves outside the project, when Git tracks \
            a file under `.agents/plugins/workbench/`, or in Workbench's own repository, where \
            `mise run link` links the working tree's `plugin/` instead. The receipt names the \
            package, its version (the `version` in its `.claude-plugin/plugin.json`), and the \
            directories copied. `--dry-run` returns the same receipt with status `dry-run` and \
            writes nothing. Afterwards `workbench project validate` and `workbench context show` \
            read the link and the copy back.",
        arguments: &[PACKAGE, DRY_RUN],
        effect: Effect::Modifies("the `.workbench` link and the `.agents/plugins/workbench/` copy"),
        requires: &[Requirement::Git],
        dry_run: true,
        idempotent: true,
        errors: &[
            ErrorCode::InvalidArgument,
            ErrorCode::PreconditionFailed,
            ErrorCode::DependencyMissing,
        ],
        examples: &[Example {
            summary: "Preview relinking the project to the package `.workbench` points at",
            args: &["project", "link", "--package", ".workbench", "--dry-run"],
        }],
        synonyms: &[
            "relink",
            "postinstall",
            "install",
            "antigravity",
            "agy",
            "copy",
            "plugin",
            "refresh",
            "harness",
        ],
        output_schema: || schema_for!(link::LinkReceipt),
        run: link::run,
    },
];

const PACKAGE: ArgumentSpec = ArgumentSpec {
    name: "package",
    kind: ArgumentKind::Option,
    value: ValueKind::Path,
    required: false,
    default: None,
    multiple: false,
    summary: "The Workbench package to link; defaults to the directory holding this binary",
};

const SITE: ArgumentSpec = ArgumentSpec {
    name: "site",
    kind: ArgumentKind::Option,
    value: ValueKind::Choice(&["github-pages", "cloudflare"]),
    required: false,
    default: None,
    multiple: false,
    summary: "Also set up the documentation site and its publishing and preview workflows on this host",
};
