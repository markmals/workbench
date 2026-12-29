//! `workbench project doctor`: whether this machine and its agent shells can work on the project.

use std::fs;

use serde_json::{Value, json};

use crate::fixtures::complete_setup;
use crate::support::fake_bd::{self, FakeBd};
use crate::support::fake_gh::{install_fake_gh, install_unauthenticated_gh};
use crate::support::fake_mise::{self, install_fake_mise};
use crate::support::{Fixture, assert_matches_output_schema, which};

const CHECKS: [&str; 8] = [
    "mise-installed",
    "agent-shell-path",
    "mise-trusted",
    "package-link",
    "git-hooks",
    "beads",
    "gh-auth",
    "harnesses",
];

/// Stands in for zsh's startup files, so the tests do not need zsh installed: every zsh reads
/// `~/.zshenv`, and a login zsh (`-lc`) also reads `~/.zprofile`.
const STAND_IN_ZSH: &str = r#"login=no
[ "$1" = -lc ] && login=yes
[ -f "$HOME/.zshenv" ] && . "$HOME/.zshenv"
[ "$login" = yes ] && [ -f "$HOME/.zprofile" ] && . "$HOME/.zprofile"
eval "$2""#;

const SHIMS_ON_PATH: &str =
    "export PATH=\"$HOME/.local/bin:$HOME/.local/share/mise/shims:$PATH\"\n";

/// A complete project on a machine set up as `scripts/bootstrap --configure-shell` leaves it:
/// `mise` at `~/.local/bin/mise` and on `PATH`, the agent shell a zsh whose `~/.zshenv` puts
/// mise and its shims on `PATH`, and `gh` logged in. The `PATH` `workbench` sees holds only
/// the fixture's programs and the system directories.
fn ready_machine() -> Fixture {
    let mut fixture = complete_setup();
    install_fake_mise(&fixture);
    install_fake_gh(&fixture, "main", "main", &json!([]));
    fixture
        .executable(".fixture-bin/home/.local/bin/mise", fake_mise::SCRIPT)
        .executable(".fixture-bin/shells/zsh", STAND_IN_ZSH)
        .write(".fixture-bin/home/.zshenv", SHIMS_ON_PATH);
    fs::create_dir_all(fixture.path(".fixture-bin/home/.local/share/mise/shims")).unwrap();
    let home = fixture.path(".fixture-bin/home").display().to_string();
    let bin = fixture.path(".fixture-bin").display().to_string();
    let zsh = fixture
        .path(".fixture-bin/shells/zsh")
        .display()
        .to_string();
    fixture
        .set_env("HOME", &home)
        .set_env("MISE_DATA_DIR", &format!("{home}/.local/share/mise"))
        .set_env("SHELL", &zsh)
        .set_env("PATH", &format!("{bin}:/usr/bin:/bin"));
    fixture
}

/// Runs `project doctor` and returns its report, checking it against the schema and checking
/// that it exits 0 when ready and with CHECK_FAILED when not.
fn doctor(fixture: &Fixture) -> Value {
    let outcome = fixture.run(&["project", "doctor"]);
    let report = outcome.json();
    assert_matches_output_schema(&["project", "doctor"], &report);
    if report["ready"] == true {
        assert_eq!(outcome.status, 0, "{}", outcome.stderr);
    } else {
        assert_eq!(outcome.status, 1, "{}", outcome.stderr);
        assert_eq!(outcome.error_code(), "CHECK_FAILED");
    }
    report
}

fn check<'a>(report: &'a Value, id: &str) -> &'a Value {
    report["checks"]
        .as_array()
        .unwrap()
        .iter()
        .find(|check| check["id"] == id)
        .unwrap_or_else(|| panic!("no {id} check in {report}"))
}

fn status<'a>(report: &'a Value, id: &str) -> &'a str {
    check(report, id)["status"].as_str().unwrap()
}

fn fix(report: &Value, id: &str) -> String {
    check(report, id)["fix"]
        .as_str()
        .unwrap_or_default()
        .to_string()
}

#[test]
fn doctor_passes_a_ready_machine_with_every_check_in_order() {
    let report = doctor(&ready_machine());
    let ids: Vec<&str> = report["checks"]
        .as_array()
        .unwrap()
        .iter()
        .map(|check| check["id"].as_str().unwrap())
        .collect();
    assert_eq!(ids, CHECKS);
    for id in CHECKS {
        assert_eq!(status(&report, id), "ok", "{id}: {}", check(&report, id));
    }
    assert_eq!(report["ready"], true);
    assert_eq!(report["shell"], "zsh");
    assert_eq!(report["counts"], json!({ "ok": 8, "warn": 0, "fail": 0 }));
    assert_eq!(report["nextSteps"], json!([]));
    let reminder = check(&report, "harnesses")["detail"].to_string();
    assert!(reminder.contains("/reload-plugins"), "{reminder}");
}

#[test]
fn doctor_checks_the_nested_setup_but_the_checkouts_hooks_and_beads() {
    let fixture = ready_machine();
    fixture
        .write("site/mise.toml", &crate::support::workbench_pin())
        .write("hk.pkl", "")
        .write(".beads/config.yaml", "issue-prefix: wb\n");
    FakeBd::new()
        .on("where", fake_bd::no_workspace())
        .install(&fixture);

    let outcome = fixture.run_in("site", &["project", "doctor"]);
    let report = outcome.json();
    assert_eq!(status(&report, "package-link"), "fail");
    assert_eq!(status(&report, "harnesses"), "warn");
    assert_eq!(status(&report, "git-hooks"), "fail");
    assert_eq!(status(&report, "beads"), "fail");
    assert_eq!(outcome.error_code(), "CHECK_FAILED");
    assert!(fix(&report, "package-link").contains("workbench project link"));
    assert!(fix(&report, "harnesses").contains("workbench project link"));
    assert!(fix(&report, "harnesses").contains("./.workbench"));
    assert!(!outcome.stdout.contains("project init"));
}

#[test]
fn nested_harnesses_reject_a_link_to_the_outer_copy_without_guessing_what_loads() {
    use crate::support::{ANTIGRAVITY_COPY, declare_workbench_in};
    use std::os::unix::fs::symlink;

    let fixture = ready_machine();
    declare_workbench_in(&fixture, "site");
    symlink(fixture.path(".workbench"), fixture.path("site/.workbench")).unwrap();
    fs::create_dir_all(fixture.path("site/.agents/plugins")).unwrap();
    let copy = fixture.path("site").join(ANTIGRAVITY_COPY);
    symlink(fixture.path(ANTIGRAVITY_COPY), &copy).unwrap();

    let context = fixture.run_in("site", &["context", "show"]).json();
    let declaration = &context["harnesses"]["antigravity"];
    assert_eq!(declaration["state"], "incomplete");
    let detail = declaration["detail"].as_str().unwrap();
    assert!(detail.contains("inside the project root"), "{detail}");
    assert!(!detail.contains("repository"));

    let validation = fixture.run_in("site", &["project", "validate"]);
    assert_eq!(validation.error_code(), "CHECK_FAILED");
    assert_eq!(
        crate::fixtures::paths(&validation.json()["violations"]),
        [ANTIGRAVITY_COPY]
    );
    assert!(validation.stdout.contains(detail));
    assert!(validation.stdout.contains("workbench project link"));
    assert!(!validation.stdout.contains("project init"));
    assert!(!validation.stdout.contains("does not load"));

    let report = fixture.run_in("site", &["project", "doctor"]).json();
    assert_eq!(status(&report, "harnesses"), "warn");
    assert!(
        check(&report, "harnesses")["detail"]
            .as_str()
            .unwrap()
            .contains(detail)
    );
    assert!(
        !check(&report, "harnesses")["summary"]
            .as_str()
            .unwrap()
            .contains("does not load")
    );
    assert!(fix(&report, "harnesses").contains("workbench project link"));
    assert!(!fix(&report, "harnesses").contains("project init"));
    assert!(copy.is_symlink());
}

#[test]
fn doctor_fails_without_mise_and_points_to_the_bootstrap() {
    let fixture = ready_machine();
    fs::remove_file(fixture.path(".fixture-bin/mise")).unwrap();
    fs::remove_file(fixture.path(".fixture-bin/home/.local/bin/mise")).unwrap();
    fixture.executable("scripts/bootstrap", "exit 0");
    let report = doctor(&fixture);
    assert_eq!(status(&report, "mise-installed"), "fail");
    assert!(fix(&report, "mise-installed").contains("./scripts/bootstrap"));
    assert_eq!(status(&report, "mise-trusted"), "warn");
    assert_eq!(report["ready"], false);
    let steps = report["nextSteps"].to_string();
    assert!(steps.contains("./scripts/bootstrap"), "{steps}");
}

#[test]
fn doctor_finds_mise_in_local_bin_when_it_is_not_on_path() {
    let fixture = ready_machine();
    fs::remove_file(fixture.path(".fixture-bin/mise")).unwrap();
    let report = doctor(&fixture);
    assert_eq!(status(&report, "mise-installed"), "ok");
    let detail = check(&report, "mise-installed")["detail"].to_string();
    assert!(detail.contains(".local/bin/mise"), "{detail}");
    assert_eq!(status(&report, "mise-trusted"), "ok");
}

#[test]
fn doctor_warns_when_only_a_login_shell_finds_mise() {
    let fixture = ready_machine();
    fs::remove_file(fixture.path(".fixture-bin/home/.zshenv")).unwrap();
    fixture.write(".fixture-bin/home/.zprofile", SHIMS_ON_PATH);
    let report = doctor(&fixture);
    assert_eq!(status(&report, "agent-shell-path"), "warn");
    assert!(fix(&report, "agent-shell-path").contains(".zshenv"));
    assert_eq!(report["ready"], true);
}

#[test]
fn doctor_fails_when_no_agent_shell_finds_mise_and_shows_the_lines_to_add() {
    let fixture = ready_machine();
    fs::remove_file(fixture.path(".fixture-bin/home/.zshenv")).unwrap();
    let report = doctor(&fixture);
    assert_eq!(status(&report, "agent-shell-path"), "fail");
    let fix_text = fix(&report, "agent-shell-path");
    assert!(fix_text.contains(".zshenv"), "{fix_text}");
    assert!(
        fix_text.contains("$HOME/.local/share/mise/shims"),
        "{fix_text}"
    );
    let mise_directory = fixture.path(".fixture-bin").display().to_string();
    assert!(fix_text.contains(&mise_directory), "{fix_text}");
    assert!(!fix_text.contains("scripts/bootstrap"), "{fix_text}");

    fixture.executable("scripts/bootstrap", "exit 0");
    let report = doctor(&fixture);
    assert!(fix(&report, "agent-shell-path").contains("./scripts/bootstrap --configure-shell"));
}

#[test]
fn doctor_accepts_workbench_on_the_agent_shell_path_in_place_of_the_shims() {
    let fixture = ready_machine();
    fixture
        .executable(".fixture-bin/home/tools/workbench", "exit 0")
        .write(
            ".fixture-bin/home/.zshenv",
            "export PATH=\"$HOME/.local/bin:$HOME/tools:$PATH\"\n",
        );
    assert_eq!(status(&doctor(&fixture), "agent-shell-path"), "ok");

    fs::remove_file(fixture.path(".fixture-bin/home/tools/workbench")).unwrap();
    assert_eq!(status(&doctor(&fixture), "agent-shell-path"), "fail");
}

#[test]
fn doctor_warns_when_bash_finds_mise_only_as_a_login_shell() {
    let mut fixture = ready_machine();
    fixture.set_env("SHELL", "/bin/bash");
    fixture.write(".fixture-bin/home/.bash_profile", SHIMS_ON_PATH);
    let report = doctor(&fixture);
    assert_eq!(report["shell"], "bash");
    assert_eq!(status(&report, "agent-shell-path"), "warn");
}

#[test]
fn doctor_only_warns_about_a_shell_it_does_not_configure() {
    let mut fixture = ready_machine();
    fixture.set_env("SHELL", "/bin/ksh");
    let report = doctor(&fixture);
    assert_eq!(report["shell"], "ksh");
    assert_eq!(status(&report, "agent-shell-path"), "warn");

    fixture.set_env("SHELL", "");
    let report = doctor(&fixture);
    assert_eq!(report["shell"], Value::Null);
    assert_eq!(status(&report, "agent-shell-path"), "warn");
}

#[test]
fn doctor_fails_an_untrusted_mise_toml() {
    let mut fixture = ready_machine();
    fixture.set_env("FAKE_MISE_TRUST", "untrusted");
    let report = doctor(&fixture);
    assert_eq!(status(&report, "mise-trusted"), "fail");
    assert!(fix(&report, "mise-trusted").contains("mise trust --yes"));
}

#[test]
fn doctor_fails_a_missing_package_link() {
    let fixture = ready_machine();
    fs::remove_file(fixture.path(".workbench")).unwrap();
    let report = doctor(&fixture);
    assert_eq!(status(&report, "package-link"), "fail");
    assert!(fix(&report, "package-link").contains("mise install"));
}

#[test]
fn doctor_finds_hk_hooks_in_git_config_or_the_hooks_directory() {
    let fixture = ready_machine();
    fixture.write("hk.pkl", "hooks {}\n");
    let report = doctor(&fixture);
    assert_eq!(status(&report, "git-hooks"), "fail");
    assert!(fix(&report, "git-hooks").contains("mise run setup"));

    fixture.git_command(&[
        "config",
        "hook.misfiled.command",
        "mise x -- hk run commit-msg --from-hook",
    ]);
    fixture.git_command(&["config", "hook.misfiled.event", "pre-commit"]);
    assert_eq!(status(&doctor(&fixture), "git-hooks"), "fail");

    fixture.git_command(&[
        "config",
        "hook.hk-commit-msg.command",
        "mise x -- hk run commit-msg --from-hook",
    ]);
    fixture.git_command(&["config", "hook.hk-commit-msg.event", "commit-msg"]);
    assert_eq!(status(&doctor(&fixture), "git-hooks"), "ok");
}

#[test]
fn doctor_follows_core_hooks_path_to_the_hook_git_runs() {
    let fixture = ready_machine();
    fixture.write("hk.pkl", "hooks {}\n");
    let hook = "#!/bin/sh\nmise x -- hk run commit-msg \"$@\"\n";
    fixture.write(".git/hooks/commit-msg", hook);
    assert_eq!(status(&doctor(&fixture), "git-hooks"), "fail");

    fixture.executable(
        ".git/hooks/commit-msg",
        "mise x -- hk run commit-msg \"$@\"",
    );
    assert_eq!(status(&doctor(&fixture), "git-hooks"), "ok");

    fixture.git_command(&["config", "core.hooksPath", ".beads/hooks"]);
    let report = doctor(&fixture);
    assert_eq!(status(&report, "git-hooks"), "fail");
    assert!(fix(&report, "git-hooks").contains("core.hooksPath"));
}

#[test]
fn doctor_checks_the_beads_replica_only_where_beads_is_configured() {
    let fixture = ready_machine();
    fixture.write(".beads/config.yaml", "# Beads\n");
    FakeBd::new()
        .on(
            "where",
            fake_bd::Reply::json(json!({ "path": "/project/.beads" })),
        )
        .install(&fixture);
    let report = doctor(&fixture);
    assert_eq!(status(&report, "beads"), "fail");
    assert!(fix(&report, "beads").contains("mise run setup"));

    FakeBd::new()
        .on("where", fake_bd::available())
        .install(&fixture);
    assert_eq!(status(&doctor(&fixture), "beads"), "ok");

    fs::remove_file(fixture.path(".fixture-bin/bd")).unwrap();
    let report = doctor(&fixture);
    assert_eq!(status(&report, "beads"), "fail");
    assert!(fix(&report, "beads").contains("mise install"));
}

#[test]
fn doctor_warns_when_gh_is_not_logged_in_and_still_exits_zero() {
    let fixture = ready_machine();
    install_unauthenticated_gh(&fixture);
    let report = doctor(&fixture);
    assert_eq!(status(&report, "gh-auth"), "warn");
    assert_eq!(report["ready"], true);
    assert_eq!(report["nextSteps"], json!([fix(&report, "gh-auth")]));
    assert!(fix(&report, "gh-auth").contains("gh auth login"));
}

#[test]
fn doctor_fails_a_missing_gh_only_when_mise_toml_pins_it() {
    let mut fixture = ready_machine();
    fs::remove_file(fixture.path(".fixture-bin/gh")).unwrap();
    let git = which("git");
    fixture.fake_program("git", &format!("exec {} \"$@\"", git.display()));
    let bin = fixture.path(".fixture-bin").display().to_string();
    fixture.set_env("PATH", &bin);
    assert_eq!(status(&doctor(&fixture), "gh-auth"), "warn");

    let mise = fixture.read("mise.toml");
    fixture.write("mise.toml", &format!("{mise}gh = \"2.103.2\"\n"));
    let report = doctor(&fixture);
    assert_eq!(status(&report, "gh-auth"), "fail");
    assert!(fix(&report, "gh-auth").contains("mise install"));
}

#[test]
fn doctor_warns_about_a_missing_harness_declaration() {
    let fixture = ready_machine();
    fs::remove_file(fixture.path(".omp/config.yml")).unwrap();
    let report = doctor(&fixture);
    assert_eq!(status(&report, "harnesses"), "warn");
    assert!(fix(&report, "harnesses").contains("workbench project init"));
}

#[test]
fn doctor_warns_about_a_missing_antigravity_copy() {
    let fixture = ready_machine();
    fs::remove_dir_all(fixture.path(".agents/plugins/workbench")).unwrap();
    let report = doctor(&fixture);
    assert_eq!(status(&report, "harnesses"), "warn");
    let detail = check(&report, "harnesses")["detail"].to_string();
    assert!(detail.contains(".agents/plugins/workbench"), "{detail}");
    assert!(fix(&report, "harnesses").contains("mise install"));
}

#[test]
fn doctor_renders_checks_and_next_steps_as_text() {
    let fixture = ready_machine();
    install_unauthenticated_gh(&fixture);
    let outcome = fixture.run(&["project", "doctor", "--output", "text"]);
    assert_eq!(outcome.status, 0, "{}", outcome.stderr);
    let text = outcome.stdout;
    for id in CHECKS {
        assert!(text.contains(id), "{id} missing from:\n{text}");
    }
    assert!(text.contains("warn"), "{text}");
    let steps = text.split("Next steps").nth(1).expect("a Next steps block");
    assert!(steps.contains("gh auth login"), "{text}");
}
