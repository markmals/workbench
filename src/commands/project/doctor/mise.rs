//! Whether mise is installed and trusts the project's `mise.toml`.

use std::env;
use std::os::unix::fs::PermissionsExt;
use std::path::{Path, PathBuf};
use std::time::Duration;

use super::Machine;
use super::report::DoctorCheck;
use crate::process::Program;

const INSTALLED: &str = "mise-installed";
const TRUSTED: &str = "mise-trusted";

/// `mise` on `PATH`, else at `~/.local/bin/mise`, where mise's installer puts it.
pub fn locate(home: Option<&Path>) -> Option<PathBuf> {
    on_path("mise").or_else(|| {
        home.map(|home| home.join(".local/bin/mise"))
            .filter(|path| is_executable(path))
    })
}

/// The first executable `program` in the directories of `PATH`.
pub fn on_path(program: &str) -> Option<PathBuf> {
    let path = env::var_os("PATH")?;
    env::split_paths(&path)
        .map(|directory| directory.join(program))
        .find(|candidate| is_executable(candidate))
}

fn is_executable(path: &Path) -> bool {
    path.metadata()
        .is_ok_and(|metadata| metadata.is_file() && metadata.permissions().mode() & 0o111 != 0)
}

pub fn installed(machine: &Machine, mise: Option<&Path>) -> DoctorCheck {
    if let Some(mise) = mise {
        return DoctorCheck::ok(INSTALLED, "mise is installed").detail(mise.display().to_string());
    }
    let fix = if machine.bootstrap {
        "Run `./scripts/bootstrap`, which installs mise and sets up this project"
    } else {
        "Install mise from https://mise.jdx.dev, then run `mise install` and `mise run setup`"
    };
    DoctorCheck::fail(INSTALLED, "mise is not installed", fix)
        .detail("`mise` is neither on PATH nor at ~/.local/bin/mise")
}

pub fn trusted(machine: &Machine, mise: Option<&Path>) -> DoctorCheck {
    if !machine.root.join("mise.toml").is_file() {
        return DoctorCheck::ok(TRUSTED, "There is no mise.toml to trust");
    }
    let Some(mise) = mise else {
        return DoctorCheck::warn(TRUSTED, "Not checked, because mise is not installed", None);
    };
    let fix = "Run `mise trust --yes` in the project root".to_string();
    let mise = mise.display().to_string();
    let shown = Program::new(&mise, machine.root)
        .args(["trust", "--show"])
        .timeout(Duration::from_secs(10))
        .run();
    let Ok(run) = shown.as_ref() else {
        return DoctorCheck::warn(
            TRUSTED,
            "mise did not say whether it trusts mise.toml",
            Some(fix),
        )
        .detail(format!("`mise trust --show` did not finish: {shown:?}"));
    };
    match trust_of(&run.stdout, machine.root, machine.home.as_deref()) {
        Some(true) => DoctorCheck::ok(TRUSTED, "mise.toml is trusted"),
        Some(false) => DoctorCheck::fail(TRUSTED, "mise.toml is not trusted", fix).detail(
            "Until it is trusted, mise refuses the project's hooks, environment, and tasks",
        ),
        None => DoctorCheck::warn(
            TRUSTED,
            "mise did not say whether it trusts mise.toml",
            Some(fix),
        )
        .detail(format!(
            "`mise trust --show` printed:\n{}{}",
            run.stdout, run.stderr
        )),
    }
}

/// Whether `mise trust --show` reports `root` trusted. It prints one `<directory>: trusted` or
/// `<directory>: untrusted` line per configuration directory, abbreviating the home directory
/// to `~`.
fn trust_of(shown: &str, root: &Path, home: Option<&Path>) -> Option<bool> {
    let root = root.canonicalize().ok()?;
    shown.lines().find_map(|line| {
        let (directory, state) = line.rsplit_once(": ")?;
        let directory = match (directory.strip_prefix("~/"), home) {
            (Some(relative), Some(home)) => home.join(relative),
            _ => PathBuf::from(directory),
        };
        if directory.canonicalize().ok()? != root {
            return None;
        }
        match state.trim() {
            "trusted" => Some(true),
            "untrusted" => Some(false),
            _ => None,
        }
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn reads_the_project_root_s_line_and_expands_the_home_directory() {
        let home = tempfile::tempdir().unwrap();
        let root = home.path().join("project");
        std::fs::create_dir(&root).unwrap();
        let shown = "~/other: untrusted\n~/project: trusted\n";
        assert_eq!(trust_of(shown, &root, Some(home.path())), Some(true));
        let shown = format!("{}: untrusted\n", root.display());
        assert_eq!(trust_of(&shown, &root, None), Some(false));
        assert_eq!(
            trust_of("~/other: trusted\n", &root, Some(home.path())),
            None
        );
    }
}
