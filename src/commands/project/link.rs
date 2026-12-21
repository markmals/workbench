//! `workbench project link`: pointing the project at an installed Workbench package, as the
//! `postinstall` hook does after every `mise install`.

use std::fs;
use std::io;
use std::path::{Path, PathBuf};

use schemars::JsonSchema;
use serde::Serialize;
use serde_json::json;

use super::setup::{
    self, ANTIGRAVITY_CONTENT, ANTIGRAVITY_COPY, ANTIGRAVITY_MANIFEST, PACKAGE_MANIFEST, Pin,
};
use crate::failure::Failure;
use crate::invocation::Invocation;
use crate::process::{Program, RunError};
use crate::response::{RenderText, Response};

const LINK: &str = ".workbench";

/// What `project link` did, or for a dry run, what it would do.
#[derive(Serialize, JsonSchema)]
pub struct LinkReceipt {
    pub status: LinkStatus,
    /// The project root the paths are relative to.
    pub project: String,
    /// The package directory `.workbench` links to.
    pub package: String,
    /// The package's version: `version` in its `.claude-plugin/plugin.json`.
    pub version: Option<String>,
    /// Antigravity's copy of the package, relative to the project root.
    pub copy: String,
    /// The package directories the copy holds; empty when the package ships no Antigravity
    /// manifest, so there is no copy.
    pub copied: Vec<String>,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, JsonSchema)]
#[serde(rename_all = "kebab-case")]
pub enum LinkStatus {
    /// `.workbench` and the copy were written.
    Linked,
    /// `--dry-run`: nothing was written.
    DryRun,
}

impl RenderText for LinkReceipt {
    fn render_text(&self) -> String {
        let version = self.version.as_deref().unwrap_or("of an unknown version");
        let link = match self.status {
            LinkStatus::Linked => format!("Linked {LINK} to {}", self.package),
            LinkStatus::DryRun => format!("Dry run: {LINK} would link to {}", self.package),
        };
        let copy = if self.copied.is_empty() {
            "none, because the package ships no Antigravity manifest".to_string()
        } else {
            self.copied.join(", ")
        };
        format!("{link} (Workbench {version})\n{}: {copy}\n", self.copy)
    }
}

pub fn run(invocation: &Invocation) -> Result<Response, Failure> {
    let repository = invocation.project()?.root;
    if setup::is_workbench_repository(&repository) {
        return Err(Failure::precondition(
            "this is Workbench's own repository, whose links point at its working tree's plugin/",
        )
        .suggest(
            "Run `mise run link`, which links .workbench and .agents/plugins/workbench to plugin/",
        ));
    }
    let root = &project_root(invocation, &repository)?;
    let package = package(invocation, root)?;
    refuse_to_replace(root)?;

    let copied: Vec<String> = if package.join(ANTIGRAVITY_MANIFEST).is_file() {
        ANTIGRAVITY_CONTENT
            .iter()
            .filter(|directory| package.join(directory).is_dir())
            .map(|directory| directory.to_string())
            .collect()
    } else {
        Vec::new()
    };
    let dry_run = invocation.dry_run();
    if !dry_run {
        write(root, &package, &copied).map_err(|error| {
            Failure::precondition(format!(
                "could not link {LINK} or write {ANTIGRAVITY_COPY}: {error}"
            ))
            .suggest("Make the project writable, then rerun `workbench project link`")
        })?;
    }
    let receipt = LinkReceipt {
        status: if dry_run {
            LinkStatus::DryRun
        } else {
            LinkStatus::Linked
        },
        project: root.display().to_string(),
        version: setup::package_version(&package),
        package: package.display().to_string(),
        copy: ANTIGRAVITY_COPY.to_string(),
        copied,
    };
    Ok(Response::new(&receipt))
}

/// The nearest directory from the current one up to the repository's top level whose
/// `mise.toml` pins Workbench, so a project nested in a larger repository, whose hook runs from
/// its own `mise.toml`'s directory, gets its own link; the top level when none pins it.
fn project_root(invocation: &Invocation, repository: &Path) -> Result<PathBuf, Failure> {
    let cwd = invocation.cwd.canonicalize().map_err(|error| {
        Failure::internal(format!(
            "cannot resolve {}: {error}",
            invocation.cwd.display()
        ))
    })?;
    let pinned = cwd
        .ancestors()
        .take_while(|directory| directory.starts_with(repository))
        .find(|directory| matches!(setup::read_pin(directory), Pin::Pinned { .. }));
    Ok(pinned.unwrap_or(repository).to_path_buf())
}

/// The package to link: `--package`, or the directory holding this binary, which in a release
/// is the installed package.
fn package(invocation: &Invocation, root: &Path) -> Result<PathBuf, Failure> {
    if let Some(argument) = invocation.string("package") {
        let invalid = |problem: String| {
            Failure::invalid_argument(format!("--package {argument} {problem}"))
                .with_details(json!({ "package": argument }))
                .suggest(
                    "Pass the directory of an unpacked Workbench release, such as \
                     `\"$(mise where github:markmals/workbench)\"`",
                )
        };
        let package = invocation
            .cwd
            .join(&argument)
            .canonicalize()
            .ok()
            .filter(|directory| directory.join(PACKAGE_MANIFEST).is_file())
            .ok_or_else(|| {
                invalid(format!(
                    "holds no Workbench package: it has no {PACKAGE_MANIFEST}"
                ))
            })?;
        let copy = root.canonicalize().map(|root| root.join(ANTIGRAVITY_COPY));
        if copy.is_ok_and(|copy| package.starts_with(copy)) {
            return Err(invalid(format!(
                "lies inside {ANTIGRAVITY_COPY}, which project link replaces"
            )));
        }
        return Ok(package);
    }
    let binary = std::env::current_exe()
        .and_then(|path| path.canonicalize())
        .map_err(|error| {
            Failure::internal(format!(
                "cannot locate the running workbench binary: {error}"
            ))
        })?;
    let directory = binary
        .parent()
        .ok_or_else(|| Failure::internal("the workbench binary has no parent directory"))?;
    if directory.join(PACKAGE_MANIFEST).is_file() {
        return Ok(directory.to_path_buf());
    }
    Err(Failure::precondition(format!(
        "{} holds no Workbench package, so this workbench is not an installed release",
        directory.display()
    ))
    .with_details(json!({ "binary": binary.display().to_string() }))
    .suggest(
        "Pass the package to link with `--package`, such as `--package \"$(mise where \
         github:markmals/workbench)\"`",
    ))
}

/// Refuses, before anything changes, to replace what is not Workbench's to replace: a
/// `.workbench` that is not a link, a copy whose parent directories lead out of the project, or
/// files Git tracks under the copy.
fn refuse_to_replace(root: &Path) -> Result<(), Failure> {
    for parent in [".agents", ".agents/plugins"] {
        let path = root.join(parent);
        if fs::symlink_metadata(&path).is_ok() && !setup::resolves_inside(root, &path) {
            return Err(Failure::precondition(format!(
                "{parent} resolves outside the project, so project link will not write \
                 {ANTIGRAVITY_COPY} there, and Antigravity would not load it"
            ))
            .suggest(format!(
                "Make {parent} a directory inside the project, then rerun `workbench project \
                 link`"
            )));
        }
    }
    let existing = fs::symlink_metadata(root.join(LINK));
    if existing.is_ok_and(|metadata| !metadata.file_type().is_symlink()) {
        return Err(Failure::precondition(format!(
            "{LINK} exists and is not a symbolic link, so project link will not replace it"
        ))
        .suggest(format!(
            "Move {LINK} out of the way, then rerun `workbench project link`"
        )));
    }
    let tracked = tracked_files(root, ANTIGRAVITY_COPY)?;
    if tracked.is_empty() {
        return Ok(());
    }
    Err(Failure::precondition(format!(
        "Git tracks files under {ANTIGRAVITY_COPY}, which project link replaces with a copy of \
         the package"
    ))
    .with_details(json!({ "tracked": tracked }))
    .suggest(format!(
        "Move them out of {ANTIGRAVITY_COPY} and commit that, then rerun `workbench project link`"
    )))
}

fn tracked_files(root: &Path, relative: &str) -> Result<Vec<String>, Failure> {
    let run = Program::new("git", root)
        .args(["ls-files", "--", relative])
        .run()
        .map_err(|error| match error {
            RunError::Missing => Failure::dependency_missing("git"),
            RunError::TimedOut => Failure::internal("git ls-files timed out"),
            RunError::Spawn(reason) => Failure::internal(format!("cannot run git: {reason}")),
        })?;
    if !run.success() {
        return Err(Failure::internal(format!(
            "git ls-files failed: {}",
            run.stderr.trim()
        )));
    }
    Ok(run.stdout.lines().map(str::to_string).collect())
}

fn write(root: &Path, package: &Path, copied: &[String]) -> io::Result<()> {
    replace_link(&root.join(LINK), package)?;
    let copy = root.join(ANTIGRAVITY_COPY);
    remove(&copy)?;
    for directory in copied {
        copy_tree(&package.join(directory), &copy.join(directory))?;
    }
    Ok(())
}

/// Points the link at `target` in one step, as `ln -sfn` does: a new link renamed over the old.
fn replace_link(link: &Path, target: &Path) -> io::Result<()> {
    let staged = link.with_file_name(format!(".workbench.{}", std::process::id()));
    if fs::symlink_metadata(&staged).is_ok() {
        fs::remove_file(&staged)?;
    }
    std::os::unix::fs::symlink(target, &staged)?;
    fs::rename(&staged, link)
}

/// Removes a file, a link, or a directory tree; a path that does not exist is already removed.
fn remove(path: &Path) -> io::Result<()> {
    match fs::symlink_metadata(path) {
        Err(error) if error.kind() == io::ErrorKind::NotFound => Ok(()),
        Err(error) => Err(error),
        Ok(metadata) if metadata.is_dir() => fs::remove_dir_all(path),
        Ok(_) => fs::remove_file(path),
    }
}

fn copy_tree(from: &Path, to: &Path) -> io::Result<()> {
    fs::create_dir_all(to)?;
    for entry in fs::read_dir(from)? {
        let source = entry?.path();
        let destination = to.join(source.file_name().expect("a directory entry has a name"));
        if source.is_dir() {
            copy_tree(&source, &destination)?;
        } else {
            fs::copy(&source, &destination)?;
        }
    }
    Ok(())
}
