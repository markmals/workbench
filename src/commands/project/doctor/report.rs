//! The report `project doctor` returns, and its text rendering.

use schemars::JsonSchema;
use serde::Serialize;

use crate::response::RenderText;

/// Whether this machine and its agent shells can work on the project.
#[derive(Serialize, JsonSchema)]
#[serde(rename_all = "camelCase")]
pub struct DoctorReport {
    /// True when no check failed; warnings do not count.
    pub ready: bool,
    /// The shell `SHELL` names, such as `zsh`; null when `SHELL` is unset or empty.
    pub shell: Option<String>,
    pub counts: Counts,
    /// Every check, in the order it ran.
    pub checks: Vec<DoctorCheck>,
    /// Every distinct fix of a `fail` or `warn` check, in check order.
    pub next_steps: Vec<String>,
}

/// How many checks ended in each status.
#[derive(Default, Serialize, JsonSchema)]
pub struct Counts {
    pub ok: usize,
    pub warn: usize,
    pub fail: usize,
}

/// One check of the machine.
#[derive(Serialize, JsonSchema)]
pub struct DoctorCheck {
    /// Stable identifier: `mise-installed`, `agent-shell-path`, `mise-trusted`, `package-link`,
    /// `git-hooks`, `beads`, `gh-auth`, or `harnesses`.
    pub id: String,
    pub status: Status,
    /// One line saying what the check found.
    pub summary: String,
    /// What the check observed: paths, a subshell's answers, versions.
    pub detail: Option<String>,
    /// The command or lines that resolve a `warn` or `fail`; null when there is nothing to do.
    pub fix: Option<String>,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, JsonSchema)]
#[serde(rename_all = "kebab-case")]
pub enum Status {
    Ok,
    Warn,
    Fail,
}

impl Status {
    fn label(self) -> &'static str {
        match self {
            Status::Ok => "ok",
            Status::Warn => "warn",
            Status::Fail => "fail",
        }
    }
}

impl DoctorCheck {
    pub fn ok(id: &str, summary: impl Into<String>) -> DoctorCheck {
        DoctorCheck::new(id, Status::Ok, summary, None)
    }

    pub fn warn(id: &str, summary: impl Into<String>, fix: Option<String>) -> DoctorCheck {
        DoctorCheck::new(id, Status::Warn, summary, fix)
    }

    pub fn fail(id: &str, summary: impl Into<String>, fix: impl Into<String>) -> DoctorCheck {
        DoctorCheck::new(id, Status::Fail, summary, Some(fix.into()))
    }

    fn new(id: &str, status: Status, summary: impl Into<String>, fix: Option<String>) -> Self {
        DoctorCheck {
            id: id.to_string(),
            status,
            summary: summary.into(),
            detail: None,
            fix,
        }
    }

    pub fn detail(mut self, detail: impl Into<String>) -> DoctorCheck {
        self.detail = Some(detail.into());
        self
    }
}

impl DoctorReport {
    pub fn new(shell: Option<String>, checks: Vec<DoctorCheck>) -> DoctorReport {
        let mut counts = Counts::default();
        let mut next_steps: Vec<String> = Vec::new();
        for check in &checks {
            match check.status {
                Status::Ok => counts.ok += 1,
                Status::Warn => counts.warn += 1,
                Status::Fail => counts.fail += 1,
            }
            if let Some(fix) = &check.fix
                && check.status != Status::Ok
                && !next_steps.contains(fix)
            {
                next_steps.push(fix.clone());
            }
        }
        DoctorReport {
            ready: counts.fail == 0,
            shell,
            counts,
            checks,
            next_steps,
        }
    }
}

impl RenderText for DoctorReport {
    fn render_text(&self) -> String {
        let width = self
            .checks
            .iter()
            .map(|check| check.id.len())
            .max()
            .unwrap_or(0);
        let mut text = String::new();
        for check in &self.checks {
            let label = check.status.label();
            text.push_str(&format!(
                "{label:<4}  {:<width$}  {}\n",
                check.id, check.summary
            ));
            if check.status == Status::Ok {
                continue;
            }
            if let Some(detail) = &check.detail {
                push_indented(&mut text, detail);
            }
            if let Some(fix) = &check.fix {
                push_indented(&mut text, &format!("fix: {fix}"));
            }
        }
        if !self.next_steps.is_empty() {
            text.push_str("\nNext steps:\n");
            for (number, step) in self.next_steps.iter().enumerate() {
                let mut lines = step.lines();
                text.push_str(&format!(
                    "  {}. {}\n",
                    number + 1,
                    lines.next().unwrap_or("")
                ));
                for line in lines {
                    text.push_str(&format!("     {line}\n"));
                }
            }
        }
        let Counts { ok, warn, fail } = self.counts;
        let verdict = if self.ready { "Ready" } else { "Not ready" };
        text.push_str(&format!("\n{verdict}: {ok} ok, {warn} warn, {fail} fail\n"));
        text
    }
}

fn push_indented(text: &mut String, block: &str) {
    for line in block.lines() {
        text.push_str(&format!("        {line}\n"));
    }
}
