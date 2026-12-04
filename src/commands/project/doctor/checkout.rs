//! What this checkout needs on this machine: the package link, the Git hooks, and the harness
//! declarations that load the package.

use std::fs;
use std::path::Path;

use super::report::DoctorCheck;
use crate::commands::project::setup::{self, DeclarationState, LinkState, PIN_TOOL, Pin};
use crate::process::Program;

const LINK: &str = "package-link";
const HOOKS: &str = "git-hooks";
const HARNESSES: &str = "harnesses";

const RELOAD_REMINDER: &str = "Claude Code asks you to trust this folder the first time you \
    open it, and loads Workbench once you do. A session that started before `.workbench` \
    existed loads it with `/reload-plugins` in Claude Code or Oh My Pi (`/restart` in Oh My Pi \
    if that is not enough), without starting over.";

pub fn package_link(root: &Path) -> DoctorCheck {
    let link = setup::read_link(root);
    if link.working_tree {
        return DoctorCheck::ok(LINK, ".workbench links this working tree's plugin/");
    }
    let install = "Run `mise install`, which links .workbench to the pinned release";
    let version = match setup::read_pin(root) {
        Pin::Pinned { version } => version,
        Pin::Unpinned => {
            return DoctorCheck::fail(
                LINK,
                "mise.toml pins no Workbench release",
                format!("Run `mise use {PIN_TOOL}@<version>`"),
            );
        }
        Pin::Unreadable { reason } => {
            return DoctorCheck::fail(LINK, "mise.toml cannot be read", "Fix mise.toml")
                .detail(reason);
        }
    };
    match link.state {
        LinkState::Missing => DoctorCheck::fail(LINK, ".workbench is missing", install)
            .detail("Harnesses load no Workbench content without it"),
        LinkState::Dangling => {
            DoctorCheck::fail(LINK, ".workbench is dangling", install).detail(format!(
                "It points at {}, which does not exist",
                link.target.as_deref().unwrap_or("nothing")
            ))
        }
        LinkState::Linked if link.version.as_deref() == Some(version.as_str()) => DoctorCheck::ok(
            LINK,
            format!(".workbench links Workbench {version}, the pinned release"),
        ),
        LinkState::Linked => DoctorCheck::fail(
            LINK,
            ".workbench links a different Workbench than mise.toml pins",
            install,
        )
        .detail(format!(
            "It links {} and mise.toml pins {version}",
            link.version.as_deref().unwrap_or("an unknown version")
        )),
    }
}

pub fn git_hooks(root: &Path) -> DoctorCheck {
    if !root.join("hk.pkl").is_file() {
        return DoctorCheck::ok(HOOKS, "hk is not configured in this repository");
    }
    let configured = git(root, &["config", "--get-regexp", r"^hook\..*\.command$"])
        .is_some_and(|commands| commands.lines().any(runs_hk_commit_msg));
    if configured {
        return DoctorCheck::ok(HOOKS, "hk runs the commit-msg hook")
            .detail("hk's hook is configured as a `hook.<name>.command` in Git's configuration");
    }
    let hook = git(root, &["rev-parse", "--git-path", "hooks/commit-msg"])
        .map(|path| root.join(path.trim()))
        .unwrap_or_else(|| root.join(".git/hooks/commit-msg"));
    if fs::read_to_string(&hook).is_ok_and(|script| runs_hk_commit_msg(&script)) {
        return DoctorCheck::ok(HOOKS, "hk runs the commit-msg hook")
            .detail(format!("{} runs hk", hook.display()));
    }
    let hooks_path = git(root, &["config", "--get", "core.hooksPath"])
        .map(|path| path.trim().to_string())
        .filter(|path| !path.is_empty());
    let fix = match &hooks_path {
        Some(_) => {
            "Run `git config --unset core.hooksPath`, then `mise run setup`, which installs \
                    hk's hooks"
        }
        None => "Run `mise run setup`, which installs hk's hooks with `hk install --mise`",
    };
    let mut detail = format!(
        "No `hook.<name>.command` runs hk, and Git's commit-msg hook {} does not",
        hook.display()
    );
    if let Some(path) = hooks_path {
        detail.push_str(&format!("; core.hooksPath points Git at {path}"));
    }
    DoctorCheck::fail(
        HOOKS,
        "No Git hook runs hk, so commit messages go unchecked",
        fix,
    )
    .detail(detail)
}

fn runs_hk_commit_msg(text: &str) -> bool {
    text.contains("hk run commit-msg")
}

/// Git's output for `args`, or `None` when it fails or finds nothing.
fn git(root: &Path, args: &[&str]) -> Option<String> {
    let run = Program::new("git", root)
        .args(args.iter().copied())
        .run()
        .ok()?;
    run.success().then_some(run.stdout)
}

pub fn harnesses(root: &Path) -> DoctorCheck {
    let undeclared: Vec<String> = [
        setup::claude_declaration(root),
        setup::omp_declaration(root),
    ]
    .into_iter()
    .filter(|declaration| declaration.state != DeclarationState::Declared)
    .map(|declaration| match declaration.detail {
        Some(detail) => format!("{}: {detail}", declaration.path),
        None => format!("{}: missing", declaration.path),
    })
    .collect();
    if undeclared.is_empty() {
        return DoctorCheck::ok(
            HARNESSES,
            "Claude Code and Oh My Pi load Workbench from .workbench",
        )
        .detail(RELOAD_REMINDER);
    }
    DoctorCheck::warn(
        HARNESSES,
        "A harness declaration does not load Workbench",
        Some("Run `workbench project init`, which adds the declarations".to_string()),
    )
    .detail(format!("{}\n{RELOAD_REMINDER}", undeclared.join("\n")))
}
