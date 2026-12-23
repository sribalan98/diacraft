//! `cargo xtask sizes`: logic files over 600 lines, test files over 1,000 and source folders over 25 `.rs` files, judged against the lists
//! of exceptions.

use std::collections::BTreeMap;
use std::path::Path;

use crate::layout::checks::{Mode, conclude, request};
use crate::layout::ratchet::{Check, Finding};
use crate::layout::repo::{FEWEST_CRATES, Kind, Repo, crate_of, tree_of};
use crate::layout::report::FEWEST_FILES;

/// The most lines of a logic file.
pub const MOST_LOGIC_LINES: usize = 600;
/// The most lines of a test or proof file.
pub const MOST_TEST_LINES: usize = 1_000;
/// The most `.rs` files directly in one folder of the sources.
pub const MOST_FILES_IN_FOLDER: usize = 25;

const USAGE: &str = "usage: cargo xtask sizes [--root DIR] [--deny | --shrink]";

/// Whether `folder` is a folder of a crate's sources.
fn in_sources(folder: &str) -> bool {
    tree_of(folder).is_none()
        && crate_of(&format!("{folder}/x")).is_some_and(|c| folder.strip_prefix(c).is_some_and(|rest| rest == "/src" || rest.starts_with("/src/")))
}

/// What the sizes find: a file over its limit counts its lines, a folder over its limit its files. Generated files are left alone.
pub(crate) fn findings(repo: &Repo) -> Vec<Finding> {
    let mut found = Vec::new();
    let mut folders: BTreeMap<&str, usize> = BTreeMap::new();
    for (path, source) in repo.sources.iter().filter(|(_, s)| !s.generated) {
        let (check, most) = match source.kind {
            Kind::Logic => (Check::LogicSize, MOST_LOGIC_LINES),
            Kind::Test | Kind::Kani | Kind::Testkit => (Check::TestSize, MOST_TEST_LINES),
        };
        let lines = source.text.lines().count();
        if lines > most {
            found.push(Finding { check, path: path.clone(), count: lines, what: format!("{lines} lines, more than {most}") });
        }
        if let Some((folder, _)) = path.rsplit_once('/').filter(|(folder, _)| in_sources(folder)) {
            *folders.entry(folder).or_default() += 1;
        }
    }
    found.extend(folders.into_iter().filter(|(_, count)| *count > MOST_FILES_IN_FOLDER).map(|(folder, count)| Finding {
        check: Check::FolderSize,
        path: folder.to_owned(),
        count,
        what: format!("holds {count} `.rs` files, more than {MOST_FILES_IN_FOLDER}"),
    }));
    found
}

/// `cargo xtask sizes <args>` in the repository at `root`.
pub fn run(root: &Path, args: &[&str]) -> Result<(), String> {
    let (root, mode): (_, Mode) = request(root, args, USAGE)?;
    let repo = Repo::load(&root, FEWEST_FILES, FEWEST_CRATES)?;
    println!("sizes: {} Rust files in {} crates\n", repo.sources.len(), repo.crates.len());
    conclude(&root, &Check::SIZES, &findings(&repo), mode, "sizes")
}

#[cfg(test)]
#[path = "../../../unit-tests/xtask/src/code/sizes/tests.rs"]
mod tests;
