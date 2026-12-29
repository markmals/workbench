//! A Workbench project can occupy just part of its Git checkout.

use std::path::{Path, PathBuf};

use serde_json::json;

use crate::commands::project::setup::{self, Pin};
use crate::failure::Failure;
use crate::process::{Program, RunError};

pub struct Project {
    pub repository: PathBuf,
    nested: Option<PathBuf>,
}

impl Project {
    pub fn discover(cwd: &Path) -> Result<Project, Failure> {
        let repository = Self::repository_root(cwd)?;
        let cwd = cwd.canonicalize().map_err(|error| {
            Failure::internal(format!("cannot resolve {}: {error}", cwd.display()))
        })?;
        // At the Git top level a pin and the fallback select the same directory.
        let nested = cwd
            .ancestors()
            .take_while(|directory| directory.starts_with(&repository) && *directory != repository)
            .find(|directory| matches!(setup::read_pin(directory), Pin::Pinned { .. }))
            .map(Path::to_path_buf);
        Ok(Project { repository, nested })
    }

    pub fn root(&self) -> &Path {
        self.nested.as_deref().unwrap_or(&self.repository)
    }

    pub fn is_nested(&self) -> bool {
        self.nested.is_some()
    }

    pub fn repository_root(cwd: &Path) -> Result<PathBuf, Failure> {
        let run = Program::new("git", cwd)
            .args(["rev-parse", "--show-toplevel"])
            .run()
            .map_err(|error| match error {
                RunError::Missing => Failure::dependency_missing("git"),
                RunError::TimedOut => Failure::internal("git rev-parse timed out"),
                RunError::Spawn(reason) => Failure::internal(format!("cannot run git: {reason}")),
            })?;
        if !run.success() {
            return Err(Failure::precondition(format!(
                "{} is not inside a Git repository",
                cwd.display()
            ))
            .with_details(json!({ "directory": cwd.display().to_string() }))
            .suggest("Run workbench from inside the project's Git checkout"));
        }
        Ok(PathBuf::from(run.stdout.trim_end()))
    }

    /// The package link: `.workbench` at the project root.
    pub fn workbench_link(&self) -> PathBuf {
        self.root().join(".workbench")
    }

    pub(crate) fn link_fix(&self) -> &'static str {
        if self.is_nested() {
            "Run `workbench project link` from the nested project root using its pinned release."
        } else {
            "Run `mise install` to link the pinned release."
        }
    }

    /// The installed package the link points at, or a failure naming the fix.
    pub fn package_root(&self) -> Result<PathBuf, Failure> {
        let link = self.workbench_link();
        match link.canonicalize() {
            Ok(target) if target.is_dir() => Ok(target),
            _ => Err(Failure::precondition(
                "the Workbench package link .workbench is missing or dangling",
            )
            .with_details(json!({ "link": link.display().to_string() }))
            .suggest(self.link_fix())),
        }
    }
}
