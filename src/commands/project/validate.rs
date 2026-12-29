//! `workbench project validate`: problems in how the project uses Workbench.

use schemars::JsonSchema;
use serde::Serialize;

use super::setup::{self, Declaration, DeclarationState, Link, LinkState, PIN_TOOL, Pin};
use super::vendored::{self, TemplateMatch, VendoredFile};
use crate::failure::{ErrorCode, Failure};
use crate::invocation::Invocation;
use crate::project::Project;
use crate::response::{RenderText, Response};

/// The project's Workbench setup problems.
#[derive(Serialize, JsonSchema)]
pub struct Validation {
    /// Every violation, in the order the checks found them.
    pub violations: Vec<Violation>,
    /// How many violations there are; zero means the setup is valid.
    pub count: usize,
}

/// One problem in one file.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, JsonSchema)]
pub struct Violation {
    /// The file or directory, relative to the project root.
    pub path: String,
    pub message: String,
}

impl RenderText for Validation {
    fn render_text(&self) -> String {
        let mut text = String::new();
        for violation in &self.violations {
            text.push_str(&format!("{}: {}\n", violation.path, violation.message));
        }
        let plural = if self.count == 1 { "" } else { "s" };
        text.push_str(&format!("{} violation{plural}\n", self.count));
        text
    }
}

pub fn run(invocation: &Invocation) -> Result<Response, Failure> {
    let project = invocation.project()?;
    let root = project.root();
    let link = setup::read_link(root);

    let mut violations = pin_and_link(&project, &link);
    violations.extend(harness_declarations(&project));
    violations.extend(antigravity_copy(&project, &link));
    violations.extend(
        vendored::find(root, &link)
            .into_iter()
            .filter_map(vendored_violation),
    );

    let validation = Validation {
        count: violations.len(),
        violations,
    };
    let response = Response::new(&validation);
    if validation.count == 0 {
        return Ok(response);
    }
    let plural = if validation.count == 1 { "" } else { "s" };
    Ok(response.failing(
        Failure::new(
            ErrorCode::CheckFailed,
            format!(
                "the project's Workbench setup has {} violation{plural}",
                validation.count
            ),
        )
        .suggest("Fix each violation on stdout, then rerun `workbench project validate`"),
    ))
}

/// The pin and the link, except in Workbench's own repository, which links its working tree.
fn pin_and_link(project: &Project, link: &Link) -> Vec<Violation> {
    if link.working_tree {
        return Vec::new();
    }
    let mut violations = Vec::new();
    let pin = setup::read_pin(project.root());
    match &pin {
        Pin::Pinned { .. } => {}
        Pin::Unpinned => violations.push(violation(
            "mise.toml",
            format!(
                "pins no `{PIN_TOOL}` release, so this project has no Workbench to load; run \
                 `mise use {PIN_TOOL}@{}`",
                env!("CARGO_PKG_VERSION")
            ),
        )),
        Pin::Unreadable { reason } => violations.push(violation("mise.toml", reason.clone())),
    }
    let restore = project.link_fix();
    match (link.state, &pin) {
        (LinkState::Missing, _) => {
            violations.push(violation(".workbench", format!("is missing. {restore}")));
        }
        (LinkState::Dangling, _) => violations.push(violation(
            ".workbench",
            format!(
                "is dangling: it points at {}, which does not exist. {restore}",
                link.target.as_deref().unwrap_or("nothing")
            ),
        )),
        (LinkState::Linked, Pin::Pinned { version }) if link.version.as_ref() != Some(version) => {
            violations.push(violation(
                ".workbench",
                format!(
                    "links Workbench {} but mise.toml pins {version}. {restore}",
                    link.version.as_deref().unwrap_or("of an unknown version"),
                ),
            ))
        }
        (LinkState::Linked, _) => {}
    }
    violations
}

fn harness_declarations(project: &Project) -> impl Iterator<Item = Violation> {
    let root = project.root();
    [
        (setup::claude_declaration(root), setup::NESTED_CLAUDE_FIX),
        (setup::omp_declaration(root), setup::NESTED_OMP_FIX),
    ]
    .into_iter()
    .filter_map(|(declaration, nested_fix)| {
        let fix = if project.is_nested() {
            nested_fix
        } else if declaration.state == DeclarationState::Unreadable {
            "Fix the file, then run `workbench project init`."
        } else {
            "Run `workbench project init` to add the declaration."
        };
        declaration_violation(declaration, fix)
    })
}

fn declaration_violation(declaration: Declaration, fix: &str) -> Option<Violation> {
    if declaration.state == DeclarationState::Declared {
        return None;
    }
    let problem = declaration.detail.as_deref().unwrap_or("is missing");
    Some(violation(&declaration.path, format!("{problem}. {fix}")))
}

fn antigravity_copy(project: &Project, link: &Link) -> Option<Violation> {
    let fix = if link.working_tree {
        "Run `mise run link`, which links Antigravity's copy to `plugin/`."
    } else if project.is_nested() {
        project.link_fix()
    } else {
        "Run `mise install` to refresh Antigravity's copy. If the `postinstall` hook predates \
         `workbench project link`, `workbench project init` reports the hook to use."
    };
    declaration_violation(setup::antigravity_declaration(project.root()), fix)
}

/// Every vendored file but a template override. Skills and rules carry the collision message.
fn vendored_violation(file: VendoredFile) -> Option<Violation> {
    if file.template == Some(TemplateMatch::Different) {
        return None;
    }
    Some(Violation {
        path: file.path,
        message: file.message,
    })
}

fn violation(path: &str, message: impl Into<String>) -> Violation {
    Violation {
        path: path.to_string(),
        message: message.into(),
    }
}
