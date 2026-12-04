//! A scripted `mise` for tests: it reports the project as trusted, or as `FAKE_MISE_TRUST` says.

use super::Fixture;

/// The fake's script. It uses only shell builtins, so it runs on any `PATH`.
pub const SCRIPT: &str = r#"case "$1" in
  --version) echo "2026.12.2 fake" ;;
  trust) [ "$2" = --show ] && echo "$(pwd -P): ${FAKE_MISE_TRUST:-trusted}" ;;
  *) echo "fake mise: no reply scripted for: $*" >&2; exit 1 ;;
esac"#;

/// Installs the fake as `mise` on the fixture's PATH.
pub fn install_fake_mise(fixture: &Fixture) {
    fixture.fake_program("mise", SCRIPT);
}
