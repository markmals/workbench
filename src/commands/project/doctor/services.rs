//! The services the process relies on from this machine: its Beads replica and a logged-in `gh`.

use std::fs;
use std::path::Path;
use std::time::Duration;

use super::report::DoctorCheck;
use crate::commands::beads::workspace::check_workspace;
use crate::process::{Program, RunError};

const BEADS: &str = "beads";
const GH: &str = "gh-auth";

pub fn beads(root: &Path) -> DoctorCheck {
    if !root.join(".beads/config.yaml").is_file() {
        return DoctorCheck::ok(BEADS, "Beads is not configured in this repository");
    }
    match check_workspace(root) {
        Ok(()) => DoctorCheck::ok(BEADS, "This machine's Beads replica is initialized"),
        Err(unavailable) if unavailable.missing_bd => DoctorCheck::fail(
            BEADS,
            "bd is not installed",
            "Run `mise install`, then `mise run setup`",
        )
        .detail(unavailable.reason),
        Err(unavailable) => DoctorCheck::fail(
            BEADS,
            "This machine's Beads replica is not ready",
            "Run `mise run setup`, which restores this machine's Beads replica",
        )
        .detail(unavailable.reason),
    }
}

pub fn gh_auth(root: &Path) -> DoctorCheck {
    let login = Some("Run `gh auth login`".to_string());
    let status = Program::new("gh", root)
        .args(["auth", "status"])
        .env("GH_PROMPT_DISABLED", "1")
        .timeout(Duration::from_secs(5))
        .run();
    match status {
        Ok(run) if run.success() => DoctorCheck::ok(GH, "gh is logged in"),
        Ok(run) => DoctorCheck::warn(GH, "gh is not logged in", login)
            .detail(first_line(&run.stderr, &run.stdout)),
        Err(RunError::Missing) if pins_gh(root) => {
            DoctorCheck::fail(GH, "gh is not installed", "Run `mise install`")
                .detail("mise.toml pins gh, but it is not on PATH")
        }
        Err(RunError::Missing) => DoctorCheck::warn(
            GH,
            "gh is not installed, so Workbench cannot read pull requests",
            Some(
                "Install the GitHub CLI from https://cli.github.com, then run `gh auth login`"
                    .into(),
            ),
        ),
        Err(RunError::TimedOut) => {
            DoctorCheck::warn(GH, "gh did not answer within 5 seconds", login)
        }
        Err(RunError::Spawn(reason)) => {
            DoctorCheck::warn(GH, "gh could not be run", login).detail(reason)
        }
    }
}

fn first_line(stderr: &str, stdout: &str) -> String {
    stderr
        .lines()
        .chain(stdout.lines())
        .map(str::trim)
        .find(|line| !line.is_empty())
        .unwrap_or("`gh auth status` failed")
        .to_string()
}

/// Whether `mise.toml` pins `gh`, so mise is expected to install it.
fn pins_gh(root: &Path) -> bool {
    fs::read_to_string(root.join("mise.toml"))
        .ok()
        .and_then(|source| source.parse::<toml::Table>().ok())
        .is_some_and(|mise| {
            mise.get("tools")
                .and_then(|tools| tools.as_table())
                .is_some_and(|tools| tools.contains_key("gh"))
        })
}
