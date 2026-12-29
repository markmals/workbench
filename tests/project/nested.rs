//! A Workbench project inside a larger Git checkout.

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
