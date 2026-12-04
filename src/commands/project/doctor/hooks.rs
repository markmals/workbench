//! Whether Git runs hk's `commit-msg` hook in this checkout. hk installs a `hook.<name>.command`
//! for the `commit-msg` event in Git's configuration (Git 2.54 and later), which Git runs
//! whatever `core.hooksPath` says, or else an executable script in the hooks directory, which is
//! where `core.hooksPath` points.

use std::collections::BTreeMap;
use std::fs;
use std::os::unix::fs::PermissionsExt;
use std::path::Path;

use super::report::DoctorCheck;
use crate::process::Program;

const ID: &str = "git-hooks";

pub fn git_hooks(root: &Path) -> DoctorCheck {
    if !root.join("hk.pkl").is_file() {
        return DoctorCheck::ok(ID, "hk is not configured in this repository");
    }
    let configured = git(root, &["config", "--get-regexp", r"^hook\."])
        .is_some_and(|entries| configured_commit_msg_runs_hk(&entries));
    if configured {
        return DoctorCheck::ok(ID, "hk runs the commit-msg hook")
            .detail("A `hook.<name>.command` for the commit-msg event runs hk");
    }
    let hook = git(root, &["rev-parse", "--git-path", "hooks/commit-msg"])
        .map(|path| root.join(path.trim()))
        .unwrap_or_else(|| root.join(".git/hooks/commit-msg"));
    if script_runs_hk(&hook) {
        return DoctorCheck::ok(ID, "hk runs the commit-msg hook")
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
        "No `hook.<name>.command` for commit-msg runs hk, and {} is not an executable script \
         that does",
        hook.display()
    );
    if let Some(path) = hooks_path {
        detail.push_str(&format!("; core.hooksPath points Git at {path}"));
    }
    DoctorCheck::fail(
        ID,
        "No Git hook runs hk, so commit messages go unchecked",
        fix,
    )
    .detail(detail)
}

/// Whether `git config --get-regexp '^hook\.'` output configures a hook for the `commit-msg`
/// event whose command runs hk. Each line is `hook.<name>.<key> <value>`, and a hook may list
/// several events.
fn configured_commit_msg_runs_hk(entries: &str) -> bool {
    let mut hooks: BTreeMap<&str, (bool, bool)> = BTreeMap::new();
    for line in entries.lines() {
        let Some((key, value)) = line.split_once(' ') else {
            continue;
        };
        let Some((name, field)) = key
            .strip_prefix("hook.")
            .and_then(|rest| rest.rsplit_once('.'))
        else {
            continue;
        };
        let (on_commit_msg, runs_hk) = hooks.entry(name).or_default();
        match field {
            "event" => *on_commit_msg |= value.trim() == "commit-msg",
            "command" => *runs_hk |= value.contains("hk run commit-msg"),
            _ => {}
        }
    }
    hooks
        .values()
        .any(|&(on_commit_msg, runs_hk)| on_commit_msg && runs_hk)
}

/// Whether `hook` is an executable script that runs hk; Git skips a hook it cannot execute.
fn script_runs_hk(hook: &Path) -> bool {
    let executable = hook
        .metadata()
        .is_ok_and(|metadata| metadata.is_file() && metadata.permissions().mode() & 0o111 != 0);
    executable && fs::read_to_string(hook).is_ok_and(|script| script.contains("hk run commit-msg"))
}

/// Git's output for `args`, or `None` when it fails or finds nothing.
fn git(root: &Path, args: &[&str]) -> Option<String> {
    let run = Program::new("git", root)
        .args(args.iter().copied())
        .run()
        .ok()?;
    run.success().then_some(run.stdout)
}
