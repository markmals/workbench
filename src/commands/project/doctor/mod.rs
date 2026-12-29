//! `workbench project doctor`: whether this machine, and the shells coding agents run commands
//! in, can work on the project. `project validate` judges the repository; this judges the machine.

mod checkout;
mod hooks;
mod mise;
mod report;
mod services;
mod shell;

use std::path::{Path, PathBuf};

use crate::failure::{ErrorCode, Failure};
use crate::invocation::Invocation;
use crate::response::Response;
use report::DoctorCheck;
pub use report::DoctorReport;

/// What every check may need to know about where it runs.
pub struct Machine<'a> {
    pub root: &'a Path,
    /// `HOME`, when it is set and not empty.
    pub home: Option<PathBuf>,
    /// Whether the project has `scripts/bootstrap`, so fixes can name it.
    pub bootstrap: bool,
}

pub fn run(invocation: &Invocation) -> Result<Response, Failure> {
    let project = invocation.project()?;
    let root = project.root();
    let machine = Machine {
        root,
        home: non_empty_env("HOME").map(PathBuf::from),
        bootstrap: root.join("scripts/bootstrap").is_file(),
    };
    let mise = mise::locate(machine.home.as_deref());
    let (shell, agent_shell) = shell::check(&machine, mise.as_deref());
    let checks: Vec<DoctorCheck> = vec![
        mise::installed(&machine, mise.as_deref()),
        agent_shell,
        mise::trusted(&machine, mise.as_deref()),
        checkout::package_link(&project),
        hooks::git_hooks(&project.repository),
        services::beads(&project.repository),
        services::gh_auth(root),
        checkout::harnesses(&project),
    ];
    let report = DoctorReport::new(shell, checks);
    let response = Response::new(&report);
    if report.ready {
        return Ok(response);
    }
    let failed = report.counts.fail;
    let plural = if failed == 1 { "" } else { "s" };
    Ok(response.failing(
        Failure::new(
            ErrorCode::CheckFailed,
            format!("{failed} machine check{plural} failed"),
        )
        .suggest("Follow `nextSteps` on stdout, then rerun `workbench project doctor`"),
    ))
}

/// An environment variable's value, treating an empty one as unset.
fn non_empty_env(name: &str) -> Option<String> {
    std::env::var(name).ok().filter(|value| !value.is_empty())
}
