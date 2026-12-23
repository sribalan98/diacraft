//! The files that a set of module files compile: each entry, and every file its `mod` lines load.

use std::collections::{BTreeMap, VecDeque};

use crate::layout::repo::Repo;

/// The files reached from `entries` (each a file, the file that declares it and whether it keeps its modules beside it), with the declarer of
/// the entry each was reached from.
pub(crate) fn from<'a>(repo: &'a Repo, entries: impl IntoIterator<Item = (&'a str, &'a str, bool)>) -> BTreeMap<&'a str, &'a str> {
    let mut reached: BTreeMap<&str, &str> = BTreeMap::new();
    let mut todo: VecDeque<(&str, &str, bool)> = entries.into_iter().collect();
    while let Some((file, owner, beside)) = todo.pop_front() {
        if reached.contains_key(file) {
            continue;
        }
        reached.insert(file, owner);
        todo.extend(repo.loaded(file, beside || Repo::is_root(file)).into_iter().map(|(_, target, by_path)| (target, owner, by_path)));
    }
    reached
}
