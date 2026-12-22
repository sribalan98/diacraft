//! The check for the two mirrored trees, `unit-tests/` and `kani-tests/`: each file in them is at the mirror of a source file that
//! declares it, and no test or proof file stays among the sources.

use crate::layout::ratchet::{Check, Finding};
use crate::layout::reach;
use crate::layout::repo::{Kind, Repo, crate_of, tree_of};

/// Whether `path` is a source of the crate, not of a test tree nor of a `tests` folder of its own.
fn among_sources(path: &str) -> bool {
    tree_of(path).is_none() && crate_of(path).is_some_and(|folder| !path.strip_prefix(folder).is_some_and(|rest| rest.starts_with("/tests/")))
}

/// The test and proof files left among the sources.
fn left_among_sources(repo: &Repo) -> impl Iterator<Item = (String, String)> {
    repo.sources.iter().filter(|(path, _)| among_sources(path)).filter_map(|(path, source)| {
        let tree = match source.kind {
            Kind::Test => "unit-tests/",
            Kind::Kani => "kani-tests/",
            Kind::Logic | Kind::Testkit => return None,
        };
        Some((path.clone(), format!("belongs under {tree}, at the mirror path of the source file that declares it")))
    })
}

/// Whether `path` is in a mirrored tree.
fn mirrored(path: &str) -> bool {
    matches!(tree_of(path), Some("unit-tests/" | "kani-tests/"))
}

/// The source files that declare the files of the mirrored trees, each with the file it loads.
fn entries(repo: &Repo) -> Vec<(&str, &str, bool)> {
    repo.sources
        .iter()
        .filter(|(path, source)| tree_of(path).is_none() && matches!(source.kind, Kind::Logic | Kind::Testkit))
        .flat_map(|(path, _)| {
            repo.loaded(path, Repo::is_root(path))
                .into_iter()
                .filter(|(module, target, _)| module.gate.is_some() && mirrored(target))
                .map(move |(_, target, _)| (target, path.as_str(), true))
        })
        .collect()
}

/// The source file that a path of a mirrored tree mirrors: the one of its nearest folder that has one.
fn mirrored_source<'a>(repo: &'a Repo, path: &str) -> Option<&'a str> {
    let mut rest = path.get(tree_of(path)?.len()..)?;
    while let Some((folder, _)) = rest.rsplit_once('/') {
        if let Some((found, _)) = repo.sources.get_key_value(&format!("{folder}.rs")) {
            return Some(found);
        }
        rest = folder;
    }
    None
}

/// Whether `path` is a crate's shared test helpers, which mirror no source file.
fn is_test_support(path: &str) -> bool {
    let Some((tree, folder)) = tree_of(path).zip(crate_of(path)) else { return false };
    let rest = path.strip_prefix(&format!("{tree}{folder}/")).unwrap_or_default();
    tree == "unit-tests/" && (rest == "test_support.rs" || rest.starts_with("test_support/"))
}

/// Why the file `path` of a mirrored tree is wrong, when `owner` declares it (the source file that the chain of declarations starts at).
fn misplaced(repo: &Repo, path: &str, owner: Option<&str>) -> Option<String> {
    let Some(owner) = owner else {
        return Some("no source file declares it, so nothing compiles it".to_owned());
    };
    let name = path.rsplit('/').next().unwrap_or(path);
    let folder = path.rsplit_once('/').map_or("", |(folder, _)| folder);
    let sibling = folder.get(tree_of(path).map_or(0, str::len)..).map(|rest| format!("{rest}/{name}")).unwrap_or_default();
    if name != "tests.rs" && repo.sources.get(&sibling).is_some_and(|s| s.kind == Kind::Logic) {
        return Some(format!("takes the name of the module {sibling}, whose folder it would share"));
    }
    if is_test_support(path) {
        return None;
    }
    match mirrored_source(repo, path) {
        Some(source) if source == owner => None,
        Some(source) => Some(format!("sits in the mirror folder of {source}, but {owner} declares it")),
        None => Some(format!("sits outside the mirror folder of {owner}, which declares it")),
    }
}

pub(crate) fn check(repo: &Repo) -> Vec<Finding> {
    let finding = |(path, what)| Finding { check: Check::Mirror, path, count: 1, what };
    let reached = reach::from(repo, entries(repo));
    let in_trees = repo.files.iter().filter(|path| mirrored(path));
    let tree_findings = in_trees.filter_map(|path| {
        let why = if repo.sources.contains_key(path) {
            misplaced(repo, path, reached.get(path.as_str()).copied())
        } else if is_test_support(path) || mirrored_source(repo, path).is_some() {
            None
        } else {
            Some("no source file is behind its folder".to_owned())
        };
        Some((path.clone(), why?))
    });
    left_among_sources(repo).chain(tree_findings).map(finding).collect()
}

#[cfg(test)]
#[path = "../../../unit-tests/xtask/src/layout/mirror/tests.rs"]
mod tests;
