//! What this checkout needs on this machine: the package link and the harness declarations that
//! load the package.

use super::report::DoctorCheck;
use crate::commands::project::setup::{self, DeclarationState, LinkState, PIN_TOOL, Pin};
use crate::project::Project;

const LINK: &str = "package-link";
const HARNESSES: &str = "harnesses";

const RELOAD_REMINDER: &str = "Claude Code asks you to trust this folder the first time you \
    open it, and loads Workbench once you do. A session that started before `.workbench` \
    existed loads it with `/reload-plugins` in Claude Code or Oh My Pi (`/restart` in Oh My Pi \
    if that is not enough), without starting over; in Antigravity, start a new session.";

pub fn package_link(project: &Project) -> DoctorCheck {
    let root = project.root();
    let link = setup::read_link(root);
    if link.working_tree {
        return DoctorCheck::ok(LINK, ".workbench links this working tree's plugin/");
    }
    let install = project.link_fix();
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

pub fn harnesses(project: &Project) -> DoctorCheck {
    let root = project.root();
    let mut undeclared = Vec::new();
    let mut repairs = Vec::new();
    for (declaration, repair) in [
        (setup::claude_declaration(root), setup::NESTED_CLAUDE_FIX),
        (setup::omp_declaration(root), setup::NESTED_OMP_FIX),
        (setup::antigravity_declaration(root), project.link_fix()),
    ] {
        if declaration.state == DeclarationState::Declared {
            continue;
        }
        let detail = declaration.detail.as_deref().unwrap_or("missing");
        undeclared.push(format!("{}: {detail}", declaration.path));
        if project.is_nested() {
            repairs.push(repair);
        }
    }
    if undeclared.is_empty() {
        return DoctorCheck::ok(
            HARNESSES,
            "Claude Code, Oh My Pi, and Antigravity load Workbench",
        )
        .detail(RELOAD_REMINDER);
    }
    let fix = if project.is_nested() {
        repairs.join(" ")
    } else if setup::read_link(root).working_tree {
        "Run `mise run link`, which links .agents/plugins/workbench to plugin/".into()
    } else {
        "Run `workbench project init`, which adds the declarations and reports the `postinstall` \
         hook to use, then `mise install`"
            .into()
    };
    DoctorCheck::warn(
        HARNESSES,
        "Check the harness declarations and Antigravity's copy",
        Some(fix),
    )
    .detail(format!("{}\n{RELOAD_REMINDER}", undeclared.join("\n")))
}
