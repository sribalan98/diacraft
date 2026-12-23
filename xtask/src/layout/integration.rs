//! The check for the integration tests of each crate: in `integration-tests/<crate>/it/`, grouped in folders of at most
//! [`MOST_IN_FOLDER`] files, declared by the manifest, every file compiled.

use std::collections::BTreeMap;
use std::path::Path;

use crate::layout::items::MOST_BYTES;
use crate::layout::ratchet::{Check, Finding};
use crate::layout::reach;
use crate::layout::repo::{Repo, crate_of};

/// The most `.rs` files a folder of the integration tests holds directly.
pub(crate) const MOST_IN_FOLDER: usize = 25;

/// The integration tree.
const TREE: &str = "integration-tests/";

/// What a finding of this check says about `path`.
fn finding(path: &str, what: String) -> Finding {
    Finding { check: Check::Integration, path: path.to_owned(), count: 1, what }
}

/// The `[[test]]` path that names the binary root of `folder`'s integration tests from its manifest.
fn binary_path(folder: &str) -> String {
    format!("{}{TREE}{folder}/it/main.rs", "../".repeat(folder.matches('/').count() + 1))
}

/// What is wrong in the manifest of the crate in `folder`.
fn manifest(root: &Path, folder: &str) -> Vec<String> {
    let file = root.join(folder).join("Cargo.toml");
    let text = match std::fs::metadata(&file) {
        Ok(meta) if meta.len() <= MOST_BYTES as u64 => std::fs::read_to_string(&file),
        Ok(_) => return vec!["is larger than a manifest".to_owned()],
        Err(e) => Err(e),
    };
    let table = match text.map_err(|e| e.to_string()).and_then(|t| t.parse::<toml::Table>().map_err(|e| e.to_string())) {
        Ok(table) => table,
        Err(e) => return vec![format!("cannot be read: {e}")],
    };
    let mut wrong = Vec::new();
    let autotests = table.get("package").and_then(|p| p.get("autotests")).and_then(toml::Value::as_bool);
    if autotests != Some(false) {
        wrong.push("needs `autotests = false` in [package]".to_owned());
    }
    let wanted = binary_path(folder);
    let tests = table.get("test").and_then(toml::Value::as_array);
    let declared = tests.into_iter().flatten().any(|test| {
        test.get("name").and_then(toml::Value::as_str) == Some("it") && test.get("path").and_then(toml::Value::as_str) == Some(wanted.as_str())
    });
    if !declared {
        wrong.push(format!("needs `[[test]]` with `name = \"it\"` and `path = \"{wanted}\"`"));
    }
    wrong
}

/// What is wrong with the files of the crate in `folder` that are under its part of the tree.
fn tree(repo: &Repo, folder: &str, files: &[&str]) -> Vec<Finding> {
    let prefix = format!("{TREE}{folder}/");
    let main = format!("{prefix}it/main.rs");
    let mut findings = Vec::new();
    let mut in_it: Vec<&str> = Vec::new();
    for &path in files {
        let rest = path.strip_prefix(&prefix).unwrap_or(path);
        if rest.starts_with("it/") {
            if path.ends_with(".rs") {
                in_it.push(path);
            }
        } else if !rest.starts_with("proptest-regressions/") {
            findings.push(finding(path, format!("belongs under {prefix}it/ or {prefix}proptest-regressions/")));
        }
    }
    if !in_it.is_empty() && !repo.sources.contains_key(&main) {
        findings.push(finding(&main, "is missing: the crate's integration tests are one binary".to_owned()));
        return findings;
    }
    let reached = reach::from(repo, [(main.as_str(), main.as_str(), true)]);
    for &path in in_it.iter().filter(|path| !reached.contains_key(**path)) {
        findings.push(finding(path, "is declared by no module, so it is never compiled".to_owned()));
    }
    let mut folders: BTreeMap<&str, usize> = BTreeMap::new();
    for path in &in_it {
        if let Some((holder, _)) = path.rsplit_once('/') {
            *folders.entry(holder).or_default() += 1;
        }
    }
    for (holder, count) in folders.into_iter().filter(|(_, count)| *count > MOST_IN_FOLDER) {
        findings.push(finding(holder, format!("holds {count} files, more than {MOST_IN_FOLDER}: group them by area")));
    }
    findings
}

/// The findings of the integration tests in the repository at `root`.
pub(crate) fn check(root: &Path, repo: &Repo) -> Vec<Finding> {
    let mut old: BTreeMap<&str, Vec<&str>> = BTreeMap::new();
    let mut moved: BTreeMap<&str, Vec<&str>> = BTreeMap::new();
    let mut findings = Vec::new();
    for path in &repo.files {
        if let Some(tree_path) = path.strip_prefix(TREE) {
            match crate_of(tree_path).filter(|folder| repo.crates.contains(*folder)) {
                Some(folder) => moved.entry(folder).or_default().push(path),
                None => findings.push(finding(path, "mirrors no crate of the workspace".to_owned())),
            }
        } else if let Some(folder) = crate_of(path).filter(|folder| repo.crates.contains(*folder))
            && path.ends_with(".rs")
            && repo.sources.contains_key(path)
            && path.strip_prefix(folder).is_some_and(|rest| rest.starts_with("/tests/"))
        {
            old.entry(folder).or_default().push(path);
        }
    }
    for (folder, files) in &old {
        findings.extend(files.iter().map(|path| finding(path, format!("belongs under {TREE}{folder}/it/"))));
    }
    for folder in &repo.crates {
        let (folder, in_tree) = (folder.as_str(), moved.get(folder.as_str()));
        if in_tree.is_none() && !old.contains_key(folder) {
            continue;
        }
        let manifest_path = format!("{folder}/Cargo.toml");
        findings.extend(manifest(root, folder).into_iter().map(|what| finding(&manifest_path, what)));
        if let Some(files) = in_tree {
            findings.extend(tree(repo, folder, files));
        }
    }
    findings
}

#[cfg(test)]
#[path = "../../../unit-tests/xtask/src/layout/integration/tests.rs"]
mod tests;
