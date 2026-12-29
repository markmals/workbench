//! A Workbench project inside a larger Git checkout.

use std::fs;
use std::os::unix::fs::symlink;

use crate::fixtures::paths;
use crate::support::{Fixture, declare_workbench_in, plugin_dir, workbench_pin};

fn linked_site() -> Fixture {
    let fixture = Fixture::git();
    declare_workbench_in(&fixture, "site").write("site/src/index.html", "");
    let package = plugin_dir().display().to_string();
    let link = fixture.run_in("site", &["project", "link", "--package", &package]);
    assert_eq!(link.status, 0, "{link:?}");
    fixture
}

#[test]
fn validate_reads_back_the_link_in_an_otherwise_unconfigured_checkout() {
    let fixture = linked_site();
    let outcome = fixture.run_in("site", &["project", "validate"]);
    assert_eq!(outcome.status, 0, "{outcome:?}");
    assert_eq!(outcome.json()["count"], 0);
}

#[test]
fn validate_reports_only_problems_relative_to_the_closest_pin() {
    let fixture = linked_site();
    fixture
        .write("mise.toml", &workbench_pin())
        .write("site/.omp/config.yml", "extensions: []\n");
    let outcome = fixture.run_in("site/src", &["project", "validate"]);
    assert_eq!(outcome.status, 1, "{outcome:?}");
    assert_eq!(outcome.error_code(), "CHECK_FAILED");
    assert_eq!(paths(&outcome.json()["violations"]), [".omp/config.yml"]);
    assert!(outcome.stdout.contains("./.workbench"));
    assert!(!outcome.stdout.contains("project init"));
}

#[test]
fn nested_repairs_stay_in_the_project_even_when_init_would_target_the_outer_pin() {
    let fixture = Fixture::git();
    fixture
        .write("mise.toml", &workbench_pin())
        .write("site/mise.toml", &workbench_pin())
        .write("site/src/index.html", "");
    let init = fixture.run_in("site/src", &["project", "init", "--dry-run"]);
    assert_eq!(
        init.json()["project"],
        fixture.root().canonicalize().unwrap().display().to_string()
    );

    let nested = fixture.run_in("site/src", &["project", "validate"]);
    assert_eq!(nested.error_code(), "CHECK_FAILED");
    assert!(!nested.stdout.contains("project init"), "{}", nested.stdout);
    let report = nested.json();
    let violations = report["violations"].as_array().unwrap();
    for (path, repair) in [
        (".workbench", "workbench project link"),
        (".claude/settings.json", "workbench@workbench"),
        (".omp/config.yml", "./.workbench"),
        (".agents/plugins/workbench", "workbench project link"),
    ] {
        let problem = violations.iter().find(|v| v["path"] == path).unwrap();
        assert!(
            problem["message"].as_str().unwrap().contains(repair),
            "{problem}"
        );
    }

    fixture.write("site/.claude/settings.json", "invalid json");
    let invalid = fixture.run_in("site", &["project", "validate"]);
    assert!(invalid.stdout.contains("not valid JSON"));
    assert!(!invalid.stdout.contains("project init"));

    let outer = fixture.run(&["project", "validate"]);
    assert!(outer.stdout.contains("workbench project init"));
    assert!(outer.stdout.contains("mise install"));
}

#[test]
fn link_refuses_a_parent_that_leaves_the_project_but_stays_in_the_checkout() {
    let fixture = Fixture::git();
    fixture.write("site/mise.toml", &workbench_pin());
    fs::create_dir(fixture.path(".agents")).unwrap();
    symlink("../.agents", fixture.path("site/.agents")).unwrap();

    let package = plugin_dir().display().to_string();
    let outcome = fixture.run_in("site", &["project", "link", "--package", &package]);
    assert_eq!(outcome.error_code(), "PRECONDITION_FAILED");
    let message = outcome.error()["message"].as_str().unwrap().to_owned();
    assert!(message.contains("outside the project"));
    assert!(!message.contains("would not load"));
    assert!(!fixture.path(".agents/plugins").exists());
}

#[test]
fn context_shows_the_sites_setup_and_the_checkouts_beads_workspace() {
    let fixture = linked_site();
    fixture
        .write("site/docs/hugo.toml", "theme = \"site\"\n")
        .write(".beads/config.yaml", "issue-prefix: wb\n")
        .fake_program("bd", "echo '[]'");
    let outcome = fixture.run_in("site/src", &["context", "show"]);
    assert_eq!(outcome.status, 0, "{outcome:?}");
    let context = outcome.json();
    let site = fixture.path("site").canonicalize().unwrap();
    assert_eq!(context["project"], site.display().to_string());
    assert_eq!(context["workbench"]["pin"]["status"], "pinned");
    assert_eq!(context["workbench"]["link"]["state"], "linked");
    assert_eq!(context["harnesses"]["antigravity"]["state"], "declared");
    assert_eq!(context["site"]["config"], "docs/hugo.toml");
    assert_eq!(context["beads"]["workspace"], ".beads");
}

#[test]
fn docs_search_repairs_a_missing_nested_link_without_using_the_outer_package() {
    let fixture = Fixture::git();
    fixture
        .link_package()
        .write("site/mise.toml", &workbench_pin());
    let outcome = fixture.run_in("site", &["docs", "search", "proposal"]);
    assert_eq!(outcome.error_code(), "PRECONDITION_FAILED");
    let suggestions = outcome.error()["suggestions"].to_string();
    assert!(
        suggestions.contains("workbench project link"),
        "{suggestions}"
    );
    assert!(!suggestions.contains("mise install"));
}

#[test]
fn docs_search_reads_the_linked_package_from_below_the_pin() {
    let fixture = linked_site();
    let outcome = fixture.run_in("site/src", &["docs", "search", "write a proposal"]);
    assert_eq!(outcome.status, 0, "{outcome:?}");
    assert_eq!(
        outcome.json()["items"][0]["path"],
        ".workbench/skills/writing-a-proposal/SKILL.md"
    );
}

#[test]
fn no_pin_inside_the_checkout_falls_back_to_its_own_git_root() {
    let fixture = linked_site();
    fixture.git_command(&["init", "--quiet", "site/other"]);
    fixture
        .write("site/other/VISION.md", "# Missing metadata\n")
        .write("site/other/src/mise.toml", "[tools]\n");
    let other = fixture.path("site/other").canonicalize().unwrap();
    let context = fixture
        .run_in("site/other/src", &["context", "show"])
        .json();
    assert_eq!(context["project"], other.display().to_string());
    assert_eq!(context["workbench"]["pin"]["status"], "unpinned");
    let records = fixture.run_in("site/other/src", &["records", "validate"]);
    assert_eq!(records.error_code(), "CHECK_FAILED");
    assert_eq!(paths(&records.json()["violations"]), ["VISION.md"]);
}

#[test]
fn a_pin_inside_workbench_does_not_bypass_the_repository_guard() {
    let fixture = Fixture::git();
    fixture
        .write("Cargo.toml", "[package]\nname = \"workbench\"\n")
        .write("site/mise.toml", &workbench_pin());
    let package = plugin_dir().display().to_string();
    let outcome = fixture.run_in("site", &["project", "link", "--package", &package]);
    assert_eq!(outcome.error_code(), "PRECONDITION_FAILED");
    assert!(
        outcome.error()["suggestions"]
            .to_string()
            .contains("mise run link")
    );
    assert!(!fixture.path("site/.workbench").exists());
}
