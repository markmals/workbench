//! `workbench project link`: the `.workbench` link and Antigravity's copy of the package.

use std::fs;
use std::path::PathBuf;

use serde_json::{Value, json};
use tempfile::TempDir;

use crate::fixtures::snapshot;
use crate::support::{
    ANTIGRAVITY_CONTENT, ANTIGRAVITY_COPY, Fixture, assert_matches_output_schema, copy_directory,
    declare_workbench, package_version, plugin_dir, workbench_pin,
};

/// A Workbench project as `project init` leaves it, before `mise install` has run.
fn initialized_project() -> Fixture {
    let fixture = Fixture::git();
    declare_workbench(&fixture);
    fixture.commit_all("chore: adopt workbench");
    fixture
}

/// Runs `project link` with `args`, expecting success, and returns its receipt.
fn link(fixture: &Fixture, args: &[&str]) -> Value {
    link_in(fixture, ".", args)
}

fn link_in(fixture: &Fixture, directory: &str, args: &[&str]) -> Value {
    let mut command = vec!["project", "link"];
    command.extend_from_slice(args);
    let outcome = fixture.run_in(directory, &command);
    assert_eq!(outcome.status, 0, "{}\n{}", outcome.stdout, outcome.stderr);
    let receipt = outcome.json();
    assert_matches_output_schema(&["project", "link"], &receipt);
    receipt
}

fn plugin() -> String {
    plugin_dir().display().to_string()
}

fn canonical_plugin() -> PathBuf {
    plugin_dir().canonicalize().unwrap()
}

/// An unpacked release elsewhere on disk: the package's files from `content`, and nothing else.
fn release(content: &[&str]) -> TempDir {
    let package = tempfile::tempdir().unwrap();
    for directory in content {
        copy_directory(
            &plugin_dir().join(directory),
            &package.path().join(directory),
        );
    }
    package
}

#[test]
fn link_points_workbench_at_the_package_and_copies_what_antigravity_loads() {
    let fixture = initialized_project();
    let receipt = link(&fixture, &["--package", &plugin()]);

    assert_eq!(
        receipt,
        json!({
            "status": "linked",
            "project": fixture.root().canonicalize().unwrap().display().to_string(),
            "package": canonical_plugin().display().to_string(),
            "version": package_version(),
            "copy": ANTIGRAVITY_COPY,
            "copied": ANTIGRAVITY_CONTENT,
        })
    );
    assert_eq!(
        fs::read_link(fixture.path(".workbench")).unwrap(),
        canonical_plugin()
    );
    for file in [
        ".antigravity-plugin/plugin.json",
        "rules/workbench.md",
        "skills/writing-a-proposal/SKILL.md",
    ] {
        assert_eq!(
            fixture.read(&format!("{ANTIGRAVITY_COPY}/{file}")),
            fs::read_to_string(plugin_dir().join(file)).unwrap(),
            "{file}"
        );
    }
    for absent in [".claude-plugin", "templates", "site", "output-styles"] {
        assert!(
            !fixture.path(ANTIGRAVITY_COPY).join(absent).exists(),
            "the copy holds {absent}"
        );
    }

    let validation = fixture.run(&["project", "validate"]);
    assert_eq!(validation.status, 0, "{}", validation.stdout);
}

#[test]
fn link_in_a_project_nested_in_a_larger_repository_writes_beside_its_mise_toml() {
    let fixture = Fixture::git();
    fixture
        .write("mise.toml", &workbench_pin())
        .write("templates/app/mise.toml", &workbench_pin())
        .write("templates/app/src/main.rs", "");
    fixture.commit_all("chore: nest a project");

    let receipt = link_in(&fixture, "templates/app/src", &["--package", &plugin()]);

    let nested = fixture.path("templates/app").canonicalize().unwrap();
    assert_eq!(receipt["project"], nested.display().to_string());
    assert_eq!(
        fs::read_link(nested.join(".workbench")).unwrap(),
        canonical_plugin()
    );
    assert!(
        nested
            .join(ANTIGRAVITY_COPY)
            .join(".antigravity-plugin/plugin.json")
            .is_file()
    );
    for outside in [".workbench", ".agents", "templates/app/src/.workbench"] {
        assert!(
            fs::symlink_metadata(fixture.path(outside)).is_err(),
            "project link wrote {outside}"
        );
    }
}

#[test]
fn link_from_a_subdirectory_writes_at_the_project_root() {
    let fixture = initialized_project();
    fixture.write("src/main.rs", "");

    let receipt = link_in(&fixture, "src", &["--package", &plugin()]);

    let root = fixture.root().canonicalize().unwrap();
    assert_eq!(receipt["project"], root.display().to_string());
    assert!(root.join(ANTIGRAVITY_COPY).is_dir());
    assert!(fs::symlink_metadata(fixture.path("src/.workbench")).is_err());
}

#[test]
fn link_replaces_the_link_and_a_stale_copy_and_leaves_the_rest_of_agents_alone() {
    let fixture = initialized_project();
    std::os::unix::fs::symlink("/elsewhere/workbench", fixture.path(".workbench")).unwrap();
    fixture
        .write(&format!("{ANTIGRAVITY_COPY}/rules/retired.md"), "# Gone\n")
        .write(".agents/skills/ours/SKILL.md", "---\nname: ours\n---\n")
        .write(
            ".agents/plugins/other/plugin.json",
            "{ \"name\": \"other\" }\n",
        );

    link(&fixture, &["--package", &plugin()]);

    assert_eq!(
        fs::read_link(fixture.path(".workbench")).unwrap(),
        canonical_plugin()
    );
    assert!(
        !fixture
            .path(ANTIGRAVITY_COPY)
            .join("rules/retired.md")
            .exists()
    );
    assert!(
        fixture
            .path(ANTIGRAVITY_COPY)
            .join("rules/workbench.md")
            .is_file()
    );
    assert!(fixture.path(".agents/skills/ours/SKILL.md").is_file());
    assert!(fixture.path(".agents/plugins/other/plugin.json").is_file());
}

#[test]
fn link_is_idempotent() {
    let fixture = initialized_project();
    let first = link(&fixture, &["--package", &plugin()]);
    let after_first = snapshot(&fixture);
    let second = link(&fixture, &["--package", &plugin()]);
    assert_eq!(first, second);
    assert_eq!(snapshot(&fixture), after_first);
}

#[test]
fn link_dry_run_returns_the_same_receipt_and_writes_nothing() {
    let fixture = initialized_project();
    fixture.write(&format!("{ANTIGRAVITY_COPY}/rules/retired.md"), "# Stale\n");
    let before = snapshot(&fixture);

    let mut preview = link(&fixture, &["--package", &plugin(), "--dry-run"]);
    assert_eq!(snapshot(&fixture), before, "a dry run wrote to the project");
    assert_eq!(preview["status"], "dry-run");

    let mut receipt = link(&fixture, &["--package", &plugin()]);
    preview.as_object_mut().unwrap().remove("status");
    receipt.as_object_mut().unwrap().remove("status");
    assert_eq!(preview, receipt);
}

#[test]
fn link_to_a_release_without_an_antigravity_manifest_removes_the_copy() {
    let fixture = initialized_project();
    fixture.write(&format!("{ANTIGRAVITY_COPY}/rules/workbench.md"), "# Old\n");
    let package = release(&[".claude-plugin", "rules", "skills"]);

    let receipt = link(
        &fixture,
        &["--package", &package.path().display().to_string()],
    );

    assert_eq!(receipt["copied"], json!([]));
    assert!(fs::symlink_metadata(fixture.path(ANTIGRAVITY_COPY)).is_err());
    assert_eq!(
        fs::read_link(fixture.path(".workbench")).unwrap(),
        package.path().canonicalize().unwrap()
    );
}

#[test]
fn link_defaults_to_the_package_that_holds_the_binary() {
    let fixture = initialized_project();
    let package = release(&[".claude-plugin", ".antigravity-plugin", "rules", "skills"]);
    let binary = package.path().join("workbench");
    fs::copy(env!("CARGO_BIN_EXE_workbench"), &binary).unwrap();

    let outcome = fixture.run_binary(&binary, ".", &["project", "link"]);

    assert_eq!(outcome.status, 0, "{}", outcome.stderr);
    let package_root = package.path().canonicalize().unwrap();
    assert_eq!(
        outcome.json()["package"],
        package_root.display().to_string()
    );
    assert_eq!(
        fs::read_link(fixture.path(".workbench")).unwrap(),
        package_root
    );
    assert!(
        fixture
            .path(ANTIGRAVITY_COPY)
            .join(".antigravity-plugin/plugin.json")
            .is_file()
    );
}

/// Runs `project link` with `args`, expecting it to fail with `code` and change nothing.
fn refused(fixture: &Fixture, args: &[&str], code: &str) -> Value {
    let before = snapshot(fixture);
    let mut command = vec!["project", "link"];
    command.extend_from_slice(args);
    let outcome = fixture.run(&command);
    assert_eq!(outcome.error_code(), code, "{}", outcome.stderr);
    assert_eq!(
        snapshot(fixture),
        before,
        "a refused link changed the project"
    );
    outcome.error()
}

#[test]
fn link_from_a_development_build_asks_for_the_package() {
    let error = refused(&initialized_project(), &[], "PRECONDITION_FAILED");
    assert!(
        error["suggestions"].to_string().contains("--package"),
        "{error}"
    );
}

#[test]
fn link_rejects_a_package_argument_that_holds_no_package() {
    let empty = tempfile::tempdir().unwrap();
    let path = empty.path().display().to_string();
    let error = refused(
        &initialized_project(),
        &["--package", &path],
        "INVALID_ARGUMENT",
    );
    assert!(
        error["message"].to_string().contains(".claude-plugin"),
        "{error}"
    );
}

#[test]
fn link_refuses_a_workbench_that_is_not_a_link() {
    let fixture = initialized_project();
    fixture.write(".workbench/notes.md", "# Ours\n");
    let error = refused(&fixture, &["--package", &plugin()], "PRECONDITION_FAILED");
    assert!(
        error["message"].to_string().contains(".workbench"),
        "{error}"
    );
}

#[test]
fn link_refuses_to_delete_tracked_files_in_the_copy() {
    let fixture = initialized_project();
    let tracked = format!("{ANTIGRAVITY_COPY}/plugin.json");
    fixture.write(&tracked, "{ \"name\": \"ours\" }\n");
    fixture.git_command(&["add", "--force", &tracked]);
    fixture.git_command(&["commit", "--quiet", "--message", "chore: commit a plugin"]);

    let error = refused(&fixture, &["--package", &plugin()], "PRECONDITION_FAILED");
    assert!(
        error["message"].to_string().contains(ANTIGRAVITY_COPY),
        "{error}"
    );
}

#[test]
fn link_refuses_an_agents_directory_that_leaves_the_repository() {
    let fixture = initialized_project();
    let shared = tempfile::tempdir().unwrap();
    fs::create_dir_all(shared.path().join("plugins/workbench")).unwrap();
    fs::write(
        shared.path().join("plugins/workbench/keep.md"),
        "# Theirs\n",
    )
    .unwrap();
    std::os::unix::fs::symlink(shared.path(), fixture.path(".agents")).unwrap();

    let error = refused(&fixture, &["--package", &plugin()], "PRECONDITION_FAILED");

    assert!(error["message"].to_string().contains(".agents"), "{error}");
    assert!(shared.path().join("plugins/workbench/keep.md").is_file());
}

#[test]
fn link_rejects_a_package_inside_the_copy_it_replaces() {
    let fixture = initialized_project();
    for directory in [".claude-plugin", ".antigravity-plugin", "rules", "skills"] {
        copy_directory(
            &plugin_dir().join(directory),
            &fixture.path(ANTIGRAVITY_COPY).join(directory),
        );
    }
    let error = refused(
        &fixture,
        &["--package", ANTIGRAVITY_COPY],
        "INVALID_ARGUMENT",
    );
    assert!(
        error["message"].to_string().contains(ANTIGRAVITY_COPY),
        "{error}"
    );
}

#[test]
fn link_refuses_workbench_s_own_repository() {
    let fixture = Fixture::git();
    fixture
        .write(
            "Cargo.toml",
            "[package]\nname = \"workbench\"\nversion = \"9.9.9\"\n",
        )
        .write(
            "plugin/.claude-plugin/plugin.json",
            "{ \"name\": \"workbench\", \"version\": \"9.9.9\" }\n",
        );
    let error = refused(&fixture, &["--package", "plugin"], "PRECONDITION_FAILED");
    assert!(
        error["suggestions"].to_string().contains("mise run link"),
        "{error}"
    );
}

#[test]
fn link_renders_its_receipt_as_text() {
    let fixture = initialized_project();
    let outcome = fixture.run(&[
        "project",
        "link",
        "--package",
        &plugin(),
        "--output",
        "text",
    ]);
    assert_eq!(outcome.status, 0, "{}", outcome.stderr);
    assert!(
        outcome
            .stdout
            .contains(&canonical_plugin().display().to_string())
    );
    assert!(
        outcome.stdout.contains(ANTIGRAVITY_COPY),
        "{}",
        outcome.stdout
    );
    assert!(fixture.path(ANTIGRAVITY_COPY).is_dir());
}
