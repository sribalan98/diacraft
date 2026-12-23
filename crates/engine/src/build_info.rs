//! What the build says of itself: the build line and the year of the commit it was made from.
//!
//! The engine does not find these out. **Each application takes them at build time, in a `build.rs` of its own** (`apps/diacraft/build_info.rs`), and
//! hands them over once at its start ([`set`]), so nothing here runs git or reads the clock and the engine is not rebuilt when a commit changes. They
//! are for people: the window's About panel and start-up splash and the answer of `app.version`. Until an application sets them, the line reads
//! `unknown` and the year [`LAST_RESORT_YEAR`]. `docs/architecture.md`, "The start-up splash and the build line", says how the line follows the
//! version.

use std::sync::OnceLock;

use crate::text::shown;

/// What the build line reads when no application has said: a tree built with no `.git` and no `DIACRAFT_BUILD_GIT`.
const UNKNOWN_GIT: &str = "unknown";

/// The year of last resort, when there is no commit date, no `DIACRAFT_BUILD_YEAR` and no `SOURCE_DATE_EPOCH`: the year of the first public work.
pub const LAST_RESORT_YEAR: &str = "2026";

/// The most characters of either text. A line such as `v0.1.0-766-g106427ea-dirty` is 26 and `0.2.0-dev+aab1664d.dirty` is 24; the build script refuses anything longer than 48.
const MAX_CHARS: usize = 64;

static BUILD: OnceLock<BuildInfo> = OnceLock::new();

/// The build line and the year of the build.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct BuildInfo {
    /// The build line, made at build time from `git describe --tags --always --dirty` and the workspace version (`0.2.0` for a build of its tag, `0.2.0-dev+aab1664d` before the tag
    /// exists, `0.2.0+12.aab1664d` twelve commits after it), or the text of `DIACRAFT_BUILD_GIT`, or `unknown`. The field keeps its first name, and so does the `git` of `app.version`.
    pub git: String,
    /// The year the build's commit was made, as four digits.
    pub year: String,
}

impl BuildInfo {
    /// A build whose line is `git`, made in `year`, escaped and cut short: they arrive from outside the engine, and one of them goes into a window and a JSON answer. A text that
    /// is empty once trimmed reads as the default.
    pub fn new(git: &str, year: &str) -> BuildInfo {
        let (git, year) = (git.trim(), year.trim());
        BuildInfo {
            git: if git.is_empty() { UNKNOWN_GIT.to_owned() } else { shown(git, MAX_CHARS) },
            year: if year.is_empty() { LAST_RESORT_YEAR.to_owned() } else { shown(year, MAX_CHARS) },
        }
    }
}

impl Default for BuildInfo {
    fn default() -> BuildInfo {
        BuildInfo { git: UNKNOWN_GIT.to_owned(), year: LAST_RESORT_YEAR.to_owned() }
    }
}

/// Tells the engine what this build is. **The first call wins**: the build does not change while the process runs. → whether this call set it.
pub fn set(info: BuildInfo) -> bool {
    BUILD.set(info).is_ok()
}

/// What the application said ([`set`]), or [`BuildInfo::default`] if it said nothing.
pub fn get() -> BuildInfo {
    BUILD.get().cloned().unwrap_or_default()
}

#[cfg(test)]
#[path = "../../../unit-tests/crates/engine/src/build_info/tests.rs"]
mod tests;
