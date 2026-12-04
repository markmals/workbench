//! The `scripts/bootstrap` script `project init` creates, run against a fake `mise` and `curl` in a
//! throwaway home directory, never a real installation or the developer's own dotfiles.

use std::fs;
use std::path::Path;
use std::process::{Command, Stdio};

use crate::fixtures::{init, pinned_repository};
use crate::support::{Fixture, which};

const MARKER: &str = "# added by workbench bootstrap";

/// Logs every call with the directory it ran in. `exec` stands in for `workbench project doctor`
/// and exits with `FAKE_DOCTOR_STATUS`; `tasks info setup` fails when `FAKE_NO_SETUP` is set.
const FAKE_MISE: &str = r#"echo "$(pwd -P)|$*" >> "$HOME/mise.log"
case "$1" in
  exec) echo "doctor ran"; exit "${FAKE_DOCTOR_STATUS:-0}" ;;
  tasks) [ -z "${FAKE_NO_SETUP:-}" ] ;;
esac"#;

/// A `curl` whose download is an installer that puts the fake `mise` in `~/.local/bin`.
fn fake_curl() -> String {
    format!(
        "[ \"$*\" = \"-fsSL https://mise.run\" ] || exit 22\ncat <<'INSTALLER'\nmkdir -p \"$HOME/.local/bin\"\ncat > \"$HOME/.local/bin/mise\" <<'MISE'\n#!/bin/sh\n{FAKE_MISE}\nMISE\nchmod +x \"$HOME/.local/bin/mise\"\nINSTALLER"
    )
}

/// A project `project init` set up, with a fake `curl` on the script's PATH and an empty home.
fn project() -> Fixture {
    let fixture = pinned_repository();
    init(&fixture, &[]);
    fixture.fake_program("curl", &fake_curl());
    fs::create_dir_all(fixture.path(".fixture-bin/home")).unwrap();
    fixture
}

/// The same project with `mise` already installed on PATH.
fn project_with_mise() -> Fixture {
    let fixture = project();
    fixture.fake_program("mise", FAKE_MISE);
    fixture
}

struct Run {
    status: i32,
    stdout: String,
    stderr: String,
}

/// Runs `scripts/bootstrap` from `directory` with stdin closed, as an agent's tool call does.
fn bootstrap(fixture: &Fixture, shell: &str, args: &[&str], env: &[(&str, &str)]) -> Run {
    bootstrap_in(fixture, &fixture.path("."), shell, args, env)
}

fn bootstrap_in(
    fixture: &Fixture,
    directory: &Path,
    shell: &str,
    args: &[&str],
    env: &[(&str, &str)],
) -> Run {
    let path = format!("{}:/usr/bin:/bin", fixture.path(".fixture-bin").display());
    let mut command = Command::new(fixture.path("scripts/bootstrap"));
    command
        .args(args)
        .current_dir(directory)
        .stdin(Stdio::null())
        .env("HOME", fixture.path(".fixture-bin/home"))
        .env("SHELL", shell)
        .env("PATH", path)
        .env_remove("MISE_DATA_DIR")
        .env_remove("XDG_DATA_HOME");
    for (key, value) in env {
        command.env(key, value);
    }
    let output = command.output().expect("scripts/bootstrap runs");
    Run {
        status: output.status.code().unwrap_or(-1),
        stdout: String::from_utf8_lossy(&output.stdout).into_owned(),
        stderr: String::from_utf8_lossy(&output.stderr).into_owned(),
    }
}

/// Each `mise` call as `<arguments>`, after checking every call ran at the project root.
fn mise_calls(fixture: &Fixture) -> Vec<String> {
    let root = fixture.root().canonicalize().unwrap().display().to_string();
    fs::read_to_string(fixture.path(".fixture-bin/home/mise.log"))
        .unwrap_or_default()
        .lines()
        .map(|line| {
            let (directory, args) = line.split_once('|').unwrap();
            assert_eq!(directory, root, "mise ran outside the project root: {line}");
            args.to_string()
        })
        .collect()
}

fn home_file(fixture: &Fixture, relative: &str) -> Option<String> {
    fs::read_to_string(fixture.path(&format!(".fixture-bin/home/{relative}"))).ok()
}

fn sets_up_the_project(fixture: &Fixture) -> Vec<String> {
    let mise_toml = fixture.root().canonicalize().unwrap().join("mise.toml");
    vec![
        format!("trust --yes {}", mise_toml.display()),
        "install".to_string(),
        "tasks info setup".to_string(),
        "run setup".to_string(),
        "exec -- workbench project doctor --output text".to_string(),
    ]
}

#[test]
fn bootstrap_installs_mise_when_missing_then_sets_up_the_project_and_runs_doctor() {
    let fixture = project();
    let run = bootstrap(&fixture, "/bin/zsh", &[], &[]);
    assert_eq!(run.status, 0, "{}\n{}", run.stdout, run.stderr);
    assert!(fixture.path(".fixture-bin/home/.local/bin/mise").is_file());
    assert_eq!(mise_calls(&fixture), sets_up_the_project(&fixture));
    assert!(run.stdout.contains("doctor ran"), "{}", run.stdout);
}

#[test]
fn bootstrap_uses_an_installed_mise_and_works_from_any_directory() {
    let fixture = project_with_mise();
    fs::remove_file(fixture.path(".fixture-bin/curl")).unwrap();
    let elsewhere = fixture.path(".fixture-bin/home");
    let run = bootstrap_in(&fixture, &elsewhere, "/bin/zsh", &[], &[]);
    assert_eq!(run.status, 0, "{}\n{}", run.stdout, run.stderr);
    assert!(!fixture.path(".fixture-bin/home/.local/bin/mise").exists());
    assert_eq!(mise_calls(&fixture), sets_up_the_project(&fixture));
}

#[test]
fn bootstrap_skips_setup_when_the_project_has_no_setup_task() {
    let fixture = project_with_mise();
    let run = bootstrap(&fixture, "/bin/zsh", &[], &[("FAKE_NO_SETUP", "1")]);
    assert_eq!(run.status, 0, "{}", run.stderr);
    assert!(!mise_calls(&fixture).contains(&"run setup".to_string()));
}

#[test]
fn bootstrap_exits_with_the_doctor_status() {
    let fixture = project_with_mise();
    let run = bootstrap(&fixture, "/bin/zsh", &[], &[("FAKE_DOCTOR_STATUS", "1")]);
    assert_eq!(run.status, 1, "{}", run.stdout);
    assert!(run.stdout.contains("doctor ran"));
}

#[test]
fn bootstrap_explains_how_to_get_mise_when_curl_is_missing() {
    let fixture = project();
    fs::remove_file(fixture.path(".fixture-bin/curl")).unwrap();
    let tools = fixture.path(".fixture-bin/tools");
    fs::create_dir_all(&tools).unwrap();
    std::os::unix::fs::symlink(which("dirname"), tools.join("dirname")).unwrap();
    let output = Command::new(fixture.path("scripts/bootstrap"))
        .current_dir(fixture.root())
        .stdin(Stdio::null())
        .env("HOME", fixture.path(".fixture-bin/home"))
        .env("PATH", &tools)
        .output()
        .unwrap();
    assert_ne!(output.status.code(), Some(0));
    let stderr = String::from_utf8_lossy(&output.stderr);
    assert!(stderr.contains("https://mise.jdx.dev"), "{stderr}");
}

#[test]
fn bootstrap_never_edits_dotfiles_without_a_terminal_or_consent() {
    let fixture = project_with_mise();
    for shell in ["/bin/zsh", "/bin/bash", "/usr/bin/fish"] {
        let run = bootstrap(&fixture, shell, &[], &[]);
        assert_eq!(run.status, 0, "{}", run.stderr);
        let run = bootstrap(&fixture, shell, &["--no-shell-config"], &[]);
        assert_eq!(run.status, 0, "{}", run.stderr);
    }
    let entries: Vec<String> = fs::read_dir(fixture.path(".fixture-bin/home"))
        .unwrap()
        .map(|entry| entry.unwrap().file_name().to_string_lossy().into_owned())
        .collect();
    assert_eq!(entries, ["mise.log"]);
}

#[test]
fn bootstrap_configures_zsh_for_agent_shells_logins_and_terminals_once() {
    let fixture = project_with_mise();
    for _ in 0..2 {
        let run = bootstrap(&fixture, "/bin/zsh", &["--configure-shell"], &[]);
        assert_eq!(run.status, 0, "{}", run.stderr);
    }
    let zshenv = home_file(&fixture, ".zshenv").unwrap();
    assert_eq!(zshenv.matches(MARKER).count(), 1, "{zshenv}");
    let mise_directory = fixture.path(".fixture-bin").display().to_string();
    assert!(zshenv.contains(&mise_directory), "{zshenv}");
    assert!(zshenv.contains("$HOME/.local/share/mise/shims"), "{zshenv}");
    let zprofile = home_file(&fixture, ".zprofile").unwrap();
    assert_eq!(zprofile.matches(MARKER).count(), 1, "{zprofile}");
    assert!(zprofile.contains("activate zsh --shims"), "{zprofile}");
    let zshrc = home_file(&fixture, ".zshrc").unwrap();
    assert_eq!(zshrc.matches(MARKER).count(), 1, "{zshrc}");
    assert!(zshrc.contains("activate zsh)"), "{zshrc}");
}

#[test]
fn bootstrap_configures_bash_and_fish() {
    let fixture = project_with_mise();
    for _ in 0..2 {
        bootstrap(&fixture, "/bin/bash", &["--configure-shell"], &[]);
        bootstrap(&fixture, "/usr/bin/fish", &["--configure-shell"], &[]);
    }
    let profile = home_file(&fixture, ".profile").unwrap();
    assert!(home_file(&fixture, ".bash_profile").is_none());
    assert_eq!(profile.matches(MARKER).count(), 1, "{profile}");
    assert!(profile.contains("activate bash --shims"), "{profile}");
    let bashrc = home_file(&fixture, ".bashrc").unwrap();
    assert_eq!(bashrc.matches(MARKER).count(), 1, "{bashrc}");
    assert!(bashrc.contains("activate bash)"), "{bashrc}");
    assert!(bashrc.contains("$HOME/.local/share/mise/shims"), "{bashrc}");
    let fish = home_file(&fixture, ".config/fish/config.fish").unwrap();
    assert_eq!(fish.matches(MARKER).count(), 1, "{fish}");
    assert!(fish.contains("fish_add_path"), "{fish}");
    assert!(fish.contains("activate fish --shims"), "{fish}");
}

#[test]
fn bootstrap_adds_bash_login_lines_to_an_existing_bash_profile() {
    let fixture = project_with_mise();
    fixture.write(".fixture-bin/home/.bash_profile", "# mine\n");
    bootstrap(&fixture, "/bin/bash", &["--configure-shell"], &[]);
    let profile = home_file(&fixture, ".bash_profile").unwrap();
    assert!(profile.starts_with("# mine\n"), "{profile}");
    assert!(profile.contains("activate bash --shims"), "{profile}");
    assert!(home_file(&fixture, ".profile").is_none());
}

#[test]
fn bootstrap_leaves_a_profile_that_already_activates_mise() {
    let fixture = project_with_mise();
    let zshrc = "eval \"$(mise activate zsh)\"\n";
    fixture.write(".fixture-bin/home/.zshrc", zshrc);
    bootstrap(&fixture, "/bin/zsh", &["--configure-shell"], &[]);
    assert_eq!(home_file(&fixture, ".zshrc").unwrap(), zshrc);
    assert!(home_file(&fixture, ".zshenv").is_some());
}

#[test]
fn bootstrap_prints_usage_and_rejects_unknown_options() {
    let fixture = project_with_mise();
    let run = bootstrap(&fixture, "/bin/zsh", &["--help"], &[]);
    assert_eq!(run.status, 0);
    assert!(run.stdout.contains("--configure-shell"), "{}", run.stdout);
    assert!(mise_calls(&fixture).is_empty());

    let run = bootstrap(&fixture, "/bin/zsh", &["--frobnicate"], &[]);
    assert_eq!(run.status, 2);
    assert!(run.stderr.contains("--frobnicate"), "{}", run.stderr);
}

#[test]
fn bootstrap_puts_a_newly_installed_mise_on_the_agent_shell_path_through_home() {
    let fixture = project();
    let run = bootstrap(&fixture, "/bin/zsh", &["--configure-shell"], &[]);
    assert_eq!(run.status, 0, "{}", run.stderr);
    let zshenv = home_file(&fixture, ".zshenv").unwrap();
    assert!(
        zshenv.contains("PATH=\"$HOME/.local/bin:$PATH\""),
        "{zshenv}"
    );
    let zprofile = home_file(&fixture, ".zprofile").unwrap();
    assert!(
        zprofile.contains("\"$HOME/.local/bin/mise\" activate zsh --shims"),
        "{zprofile}"
    );
}

#[test]
fn bootstrap_writes_the_shims_directory_of_a_custom_mise_data_directory() {
    let fixture = project_with_mise();
    let data = fixture.path(".fixture-bin/mise-data").display().to_string();
    let run = bootstrap(
        &fixture,
        "/bin/zsh",
        &["--configure-shell"],
        &[("MISE_DATA_DIR", &data)],
    );
    assert_eq!(run.status, 0, "{}", run.stderr);
    let zshenv = home_file(&fixture, ".zshenv").unwrap();
    assert!(zshenv.contains(&format!("{data}/shims")), "{zshenv}");
    assert!(!zshenv.contains(".local/share/mise/shims"), "{zshenv}");
}

#[test]
fn bootstrap_refuses_to_both_configure_and_leave_the_shell() {
    let fixture = project_with_mise();
    let run = bootstrap(
        &fixture,
        "/bin/zsh",
        &["--no-shell-config", "--configure-shell"],
        &[],
    );
    assert_eq!(run.status, 2);
    assert!(home_file(&fixture, ".zshenv").is_none());
    assert!(mise_calls(&fixture).is_empty());
}
