//! The check for one object per file: a struct, enum, union or trait with its own `impl` block in the file is an object, and a
//! handwritten logic file holds at most one.

use std::collections::BTreeSet;

use crate::layout::items::{Kind as ItemKind, Scan, scan_lenient};
use crate::layout::ratchet::{Check, Finding};
use crate::layout::repo::{Kind, Repo};

/// How the handwritten logic files divide by their number of objects.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub(crate) struct Spread {
    pub(crate) none: usize,
    pub(crate) one: usize,
    pub(crate) two: usize,
    pub(crate) three_to_five: usize,
    pub(crate) six_or_more: usize,
}

/// The objects of a file, in the order of their types.
fn objects(scan: &Scan) -> Vec<&str> {
    let items = || scan.items.iter().filter(|i| !i.test);
    let implemented: BTreeSet<&str> = items().filter(|i| i.kind == ItemKind::Impl).filter_map(|i| i.self_type.as_deref()).collect();
    let mut seen = BTreeSet::new();
    items().filter(|i| i.kind == ItemKind::Type).map(|i| i.name.as_str()).filter(|name| implemented.contains(name) && seen.insert(*name)).collect()
}

/// The findings, and how the files divide.
pub(crate) fn check(repo: &Repo) -> (Vec<Finding>, Spread) {
    let (mut findings, mut spread) = (Vec::new(), Spread::default());
    for (path, source) in repo.sources.iter().filter(|(_, s)| s.kind == Kind::Logic && !s.generated) {
        let scan = match scan_lenient(&source.text) {
            Ok(scan) => scan,
            Err(refusal) => {
                let what = format!("cannot read the items: {refusal}");
                findings.push(Finding { check: Check::Objects, path: path.clone(), count: 1, what });
                continue;
            }
        };
        let names = objects(&scan);
        match names.len() {
            0 => spread.none += 1,
            1 => spread.one += 1,
            2 => spread.two += 1,
            3..=5 => spread.three_to_five += 1,
            _ => spread.six_or_more += 1,
        }
        if names.len() >= 2 {
            let what = format!("holds {} objects: {}", names.len(), names.join(", "));
            findings.push(Finding { check: Check::Objects, path: path.clone(), count: names.len(), what });
        }
    }
    (findings, spread)
}

#[cfg(test)]
#[path = "../../../unit-tests/xtask/src/layout/objects/tests.rs"]
mod tests;
