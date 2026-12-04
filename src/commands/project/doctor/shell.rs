//! Whether the shells a coding agent runs commands in can find mise and the tools it shims. Agent
//! tool calls run a non-interactive shell that reads no interactive startup file, often with
//! little more than the system `PATH`, so the check runs exactly such a shell.

use std::path::{Path, PathBuf};
use std::time::Duration;

use super::report::DoctorCheck;
use super::{Machine, non_empty_env};
use crate::process::Program;

const ID: &str = "agent-shell-path";

/// The `PATH` an agent's shell starts from when it inherits nothing from a terminal.
const BASELINE_PATH: &str = "/usr/bin:/bin:/usr/sbin:/sbin";

/// What the clean environment keeps from this one, besides the baseline `PATH`.
const KEPT: &[&str] = &["HOME", "USER", "LOGNAME", "SHELL", "TMPDIR"];

const POSIX_PROBE: &str = r#"printf 'mise=%s\n' "$(command -v mise)"; printf 'workbench=%s\n' "$(command -v workbench)"; printf 'path=%s\n' "$PATH""#;
const FISH_PROBE: &str = "set -l m (command -v mise); set -l w (command -v workbench); printf 'mise=%s\\n' \"$m\"; printf 'workbench=%s\\n' \"$w\"; printf 'path=%s\\n' (string join : $PATH)";

#[derive(Clone, Copy, PartialEq, Eq)]
enum Kind {
    Zsh,
    Bash,
    Fish,
    /// A shell Workbench does not configure, or none named; probed as `sh`.
    Other,
}

/// The directories an agent shell needs on `PATH`, as a startup file writes them: through
/// `$HOME` when they lie inside it.
struct Directories {
    /// The directory holding `mise`, or `~/.local/bin`, where its installer puts it.
    mise: String,
    shims: String,
}

impl Directories {
    fn new(home: Option<&Path>, mise: Option<&Path>, shims: Option<&Path>) -> Directories {
        let written = |path: &Path| match home.and_then(|home| path.strip_prefix(home).ok()) {
            Some(relative) => format!("$HOME/{}", relative.display()),
            None => path.display().to_string(),
        };
        let mise = mise
            .and_then(Path::parent)
            .map(written)
            .unwrap_or_else(|| "$HOME/.local/bin".to_string());
        let shims = shims
            .map(written)
            .unwrap_or_else(|| "$HOME/.local/share/mise/shims".to_string());
        Directories { mise, shims }
    }
}

/// The shell `SHELL` names, and the `agent-shell-path` check. `mise` is where this machine has
/// it, for the lines a fix gives.
pub fn check(machine: &Machine, mise: Option<&Path>) -> (Option<String>, DoctorCheck) {
    let program = non_empty_env("SHELL");
    let name = program
        .as_deref()
        .map(|path| path.rsplit('/').next().unwrap_or(path).to_string());
    let kind = match name.as_deref() {
        Some("zsh") => Kind::Zsh,
        Some("bash") => Kind::Bash,
        Some("fish") => Kind::Fish,
        _ => Kind::Other,
    };
    let shims = shims_directory(machine.home.as_deref());
    let directories = Directories::new(machine.home.as_deref(), mise, shims.as_deref());
    let check = match (kind, program) {
        (Kind::Other, _) | (_, None) => {
            other_shell(machine, name.as_deref(), shims.as_deref(), &directories)
        }
        (kind, Some(program)) => {
            configured_shell(machine, kind, &program, shims.as_deref(), &directories)
        }
    };
    (name, check)
}

fn configured_shell(
    machine: &Machine,
    kind: Kind,
    program: &str,
    shims: Option<&Path>,
    directories: &Directories,
) -> DoctorCheck {
    let name = shell_name(kind);
    let plain = Probe::run(machine, program, "-c", kind, shims);
    if plain.passes {
        return DoctorCheck::ok(
            ID,
            format!("Non-interactive {name} finds mise and its shims"),
        )
        .detail(plain.describe(name, "-c"));
    }
    let mut evidence = plain.describe(name, "-c");
    if kind != Kind::Fish {
        let login = Probe::run(machine, program, "-lc", kind, shims);
        evidence.push('\n');
        evidence.push_str(&login.describe(name, "-lc"));
        if login.passes {
            let summary = format!(
                "Only a login {name} finds mise; a coding agent's non-login `{name} -c` does not"
            );
            return DoctorCheck::warn(ID, summary, Some(fix(machine, kind, true, directories)))
                .detail(evidence);
        }
    }
    DoctorCheck::fail(
        ID,
        format!("A coding agent's {name} cannot find mise and its shims"),
        fix(machine, kind, false, directories),
    )
    .detail(evidence)
}

fn other_shell(
    machine: &Machine,
    name: Option<&str>,
    shims: Option<&Path>,
    directories: &Directories,
) -> DoctorCheck {
    let probe = Probe::run(machine, "sh", "-c", Kind::Other, shims);
    let evidence = probe.describe("sh", "-c");
    if probe.passes {
        return DoctorCheck::ok(ID, "Non-interactive sh finds mise and its shims").detail(evidence);
    }
    let named = match name {
        Some(name) => format!("SHELL names {name}, which Workbench does not configure"),
        None => "SHELL is not set".to_string(),
    };
    DoctorCheck::warn(
        ID,
        format!("{named}, and a non-interactive sh cannot find mise and its shims"),
        Some(format!(
            "Make sure the shell your coding agent runs commands in has {} and {} on PATH, or \
             have it prefix commands with `mise exec --`",
            directories.mise, directories.shims
        )),
    )
    .detail(evidence)
}

fn fix(machine: &Machine, kind: Kind, login_works: bool, directories: &Directories) -> String {
    if kind == Kind::Bash && login_works {
        return "Start your coding agent from a terminal so it inherits mise's PATH, or have it \
                prefix commands with `mise exec --`; a non-login `bash -c` reads no startup file"
            .to_string();
    }
    let Directories { mise, shims } = directories;
    let (file, lines) = match kind {
        Kind::Zsh => ("~/.zshenv", format!("export PATH=\"{mise}:{shims}:$PATH\"")),
        Kind::Bash => (
            "~/.bash_profile (or ~/.profile)",
            format!("export PATH=\"{mise}:{shims}:$PATH\""),
        ),
        _ => (
            "~/.config/fish/config.fish",
            format!("fish_add_path \"{mise}\" \"{shims}\""),
        ),
    };
    let add = format!("this to {file}, then restart your coding agent:\n  {lines}");
    if machine.bootstrap {
        format!("Run `./scripts/bootstrap --configure-shell`, or add {add}")
    } else {
        format!("Add {add}")
    }
}

fn shell_name(kind: Kind) -> &'static str {
    match kind {
        Kind::Zsh => "zsh",
        Kind::Bash => "bash",
        Kind::Fish => "fish",
        Kind::Other => "sh",
    }
}

/// mise's shims directory: `$MISE_DATA_DIR/shims`, `$XDG_DATA_HOME/mise/shims`, or
/// `~/.local/share/mise/shims`.
fn shims_directory(home: Option<&Path>) -> Option<PathBuf> {
    if let Some(data) = non_empty_env("MISE_DATA_DIR") {
        return Some(PathBuf::from(data).join("shims"));
    }
    if let Some(data) = non_empty_env("XDG_DATA_HOME") {
        return Some(PathBuf::from(data).join("mise/shims"));
    }
    home.map(|home| home.join(".local/share/mise/shims"))
}

/// What one shell found.
struct Probe {
    mise: Option<String>,
    workbench: Option<String>,
    path: Option<String>,
    /// Why the shell gave no answer, when it did not.
    failure: Option<String>,
    passes: bool,
}

impl Probe {
    fn run(
        machine: &Machine,
        program: &str,
        flag: &str,
        kind: Kind,
        shims: Option<&Path>,
    ) -> Probe {
        let script = if kind == Kind::Fish {
            FISH_PROBE
        } else {
            POSIX_PROBE
        };
        let mut command = Program::new(program, machine.root)
            .args([flag, script])
            .clear_env()
            .env("PATH", BASELINE_PATH)
            .timeout(Duration::from_secs(10));
        for name in KEPT {
            if let Ok(value) = std::env::var(name) {
                command = command.env(*name, value);
            }
        }
        let (stdout, failure) = match command.run() {
            Ok(run) => (run.stdout, None),
            Err(error) => (String::new(), Some(format!("{error:?}"))),
        };
        let answer = |key: &str| {
            let prefix = format!("{key}=");
            stdout
                .lines()
                .filter_map(|line| line.strip_prefix(&prefix))
                .next_back()
                .filter(|value| !value.is_empty())
                .map(str::to_string)
        };
        let (mise, workbench, path) = (answer("mise"), answer("workbench"), answer("path"));
        let shims_on_path = shims.is_some_and(|shims| {
            path.as_deref()
                .is_some_and(|path| path.split(':').any(|entry| same_directory(entry, shims)))
        });
        Probe {
            passes: mise.is_some() && (shims_on_path || workbench.is_some()),
            mise,
            workbench,
            path,
            failure,
        }
    }

    fn describe(&self, name: &str, flag: &str) -> String {
        if let Some(failure) = &self.failure {
            return format!("`{name} {flag}` did not run: {failure}");
        }
        let found = |value: &Option<String>| value.clone().unwrap_or_else(|| "not found".into());
        format!(
            "`{name} {flag}`: mise {}, workbench {}, PATH={}",
            found(&self.mise),
            found(&self.workbench),
            self.path.as_deref().unwrap_or("")
        )
    }
}

fn same_directory(entry: &str, directory: &Path) -> bool {
    Path::new(entry.trim_end_matches('/')) == directory
}
