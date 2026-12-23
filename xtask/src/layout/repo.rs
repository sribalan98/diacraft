//! The files of the repository as the layout checks see them: each Rust source with its text, kind and module declarations, and every
//! other file by name.

use std::collections::{BTreeMap, BTreeSet};
use std::path::Path;

use crate::code::kani::find::{Module, parse, targets_from};
use crate::layout::items::MOST_BYTES;
use crate::layout::report::{is_fuzz, is_generated};
use crate::layout::{gate::Gate, marks};
use crate::release::brands::{TEST_TREES, is_test_path};

/// The fewest crates a read of this repository holds: fewer means that the list of files is wrong.
pub(crate) const FEWEST_CRATES: usize = 40;

/// What a source file is.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum Kind {
    /// Code that ships, build scripts and examples.
    Logic,
    Test,
    /// A file that only `cargo kani` compiles.
    Kani,
    /// A file of a crate that only tests use (`testkit`).
    Testkit,
}

/// One Rust source.
#[derive(Debug)]
pub(crate) struct Source {
    pub(crate) text: String,
    pub(crate) kind: Kind,
    pub(crate) generated: bool,
    pub(crate) modules: Vec<Module>,
}

/// The repository's files.
pub(crate) struct Repo {
    /// Every file, from the root, with `/` separators.
    pub(crate) files: BTreeSet<String>,
    /// The Rust sources, but those under a folder named `fuzz`.
    pub(crate) sources: BTreeMap<String, Source>,
    /// The folders of the crates, such as `crates/calc`, `apps/diacraft` and `xtask`.
    pub(crate) crates: BTreeSet<String>,
}

impl Repo {
    /// Reads the files `paths` under `root`. A source that cannot be read is an error.
    pub(crate) fn read(root: &Path, paths: &[String]) -> Result<Repo, String> {
        let files: BTreeSet<String> = paths.iter().cloned().collect();
        let mut repo = Repo { files: BTreeSet::new(), sources: BTreeMap::new(), crates: BTreeSet::new() };
        for path in &files {
            if let Some(folder) = manifest_of(path) {
                repo.crates.insert(folder.to_owned());
            }
            if path.ends_with(".rs") && !is_fuzz(path) {
                repo.sources.insert(path.clone(), read_source(root, path)?);
            }
        }
        repo.files = files;
        repo.spread_kinds();
        Ok(repo)
    }

    /// The repository at `root`: the files git tracks and those it does not ignore. Too few sources or crates is an error.
    pub(crate) fn load(root: &Path, fewest_sources: usize, fewest_crates: usize) -> Result<Repo, String> {
        let repo = Repo::read(root, &crate::repo_files(root)?)?;
        let (sources, crates) = (repo.sources.len(), repo.crates.len());
        if sources < fewest_sources || crates < fewest_crates {
            return Err(format!(
                "read {sources} Rust files and {crates} crates, fewer than the {fewest_sources} files and {fewest_crates} crates this repository has"
            ));
        }
        Ok(repo)
    }

    /// The files the modules of `file` load, with whether a `#[path]` names them: a module of `file` without a path is beside `file` when
    /// `beside` says so.
    pub(crate) fn loaded(&self, file: &str, beside: bool) -> Vec<(&Module, &str, bool)> {
        let Some(source) = self.sources.get(file) else { return Vec::new() };
        source
            .modules
            .iter()
            .filter(|module| !module.inline)
            .filter_map(|module| {
                let targets = targets_from(file, module, beside)?;
                let (found, _) = targets.iter().find_map(|t| self.sources.get_key_value(t))?;
                Some((module, found.as_str(), module.path.is_some()))
            })
            .collect()
    }

    /// Whether `file` keeps its modules beside it by its name: a crate root (`lib.rs`, `main.rs`, a build script, an example or a binary of
    /// `src/bin`) or a `mod.rs`.
    pub(crate) fn is_root(file: &str) -> bool {
        let below = crate_of(file).and_then(|folder| file.strip_prefix(folder)).unwrap_or_default();
        let example = below.strip_prefix("/examples/").is_some_and(|name| !name.contains('/'));
        matches!(file.rsplit('/').next(), Some("lib.rs" | "main.rs" | "mod.rs")) || file.contains("/src/bin/") || below == "/build.rs" || example
    }

    /// The files that a build that ships compiles: those the logic roots load by declarations that no test or proof build gates.
    fn shipped(&self) -> BTreeSet<String> {
        let mut todo: Vec<(&str, bool)> =
            self.sources.iter().filter(|(path, s)| s.kind == Kind::Logic && Repo::is_root(path)).map(|(path, _)| (path.as_str(), true)).collect();
        let mut found = BTreeSet::new();
        while let Some((file, beside)) = todo.pop() {
            if found.insert(file.to_owned()) {
                let next = self.loaded(file, beside).into_iter().filter(|(module, _, _)| module.gate.is_none());
                todo.extend(next.map(|(_, target, by_path)| (target, by_path || Repo::is_root(target))));
            }
        }
        found
    }

    /// Makes the files that only a test or proof module loads, and the files those load, of that kind.
    fn spread_kinds(&mut self) {
        let by_path: BTreeSet<String> = self
            .sources
            .keys()
            .flat_map(|file| self.loaded(file, Repo::is_root(file)))
            .filter(|(_, _, by_path)| *by_path)
            .map(|(_, target, _)| target.to_owned())
            .collect();
        let shipped = self.shipped();
        let mut todo: Vec<String> = self.sources.keys().cloned().collect();
        while let Some(file) = todo.pop() {
            let Some(parent) = self.sources.get(&file).map(|s| s.kind) else { continue };
            let beside = Repo::is_root(&file) || by_path.contains(&file);
            let children: Vec<(String, Kind)> = self
                .loaded(&file, beside)
                .into_iter()
                .filter_map(|(module, target, _)| {
                    let kind = match (module.gate, parent) {
                        (Some(Gate::Kani), _) | (_, Kind::Kani) => Kind::Kani,
                        (Some(Gate::Test), _) | (_, Kind::Test) => Kind::Test,
                        _ => return None,
                    };
                    Some((target.to_owned(), kind))
                })
                .collect();
            for (child, kind) in children {
                if let Some(source) = self.sources.get_mut(&child).filter(|s| s.kind == Kind::Logic && !shipped.contains(&child)) {
                    source.kind = kind;
                    todo.push(child);
                }
            }
        }
    }
}

/// The folder of the crate that `path` belongs to, or that a file of a test tree mirrors.
pub(crate) fn crate_of(path: &str) -> Option<&str> {
    let path = TEST_TREES.iter().find_map(|tree| path.strip_prefix(tree)).unwrap_or(path);
    if path.starts_with("xtask/") {
        return path.get(..5);
    }
    let after = path.strip_prefix("crates/").or_else(|| path.strip_prefix("apps/"))?;
    let name = after.find('/')?;
    path.get(..path.len() - after.len() + name)
}

/// The test tree that holds `path`, such as `unit-tests/`.
pub(crate) fn tree_of(path: &str) -> Option<&'static str> {
    TEST_TREES.iter().find(|tree| path.starts_with(*tree)).copied()
}

/// The `#[path]` that names `target` from the file `source`: one `../` for each folder of the source, then the target.
pub(crate) fn relative_to(source: &str, target: &str) -> String {
    format!("{}{target}", "../".repeat(source.matches('/').count()))
}

/// Whether `path` is a crate's manifest, and the crate's folder.
fn manifest_of(path: &str) -> Option<&str> {
    let folder = path.strip_suffix("/Cargo.toml")?;
    let parts: Vec<&str> = folder.split('/').collect();
    matches!(parts.as_slice(), ["crates" | "apps", _] | ["xtask"]).then_some(folder)
}

/// The kind of a source by its place and name.
fn kind_by_path(path: &str) -> Kind {
    match tree_of(path) {
        Some("kani-tests/") => Kind::Kani,
        Some(_) => Kind::Test,
        None if crate_of(path).is_some_and(|c| c.starts_with("crates/testkit")) => Kind::Testkit,
        None if path.rsplit('/').next() == Some(crate::code::kani::HARNESS_FILE) => Kind::Kani,
        None if is_test_path(path) => Kind::Test,
        None => Kind::Logic,
    }
}

/// One source read from `root`.
fn read_source(root: &Path, path: &str) -> Result<Source, String> {
    let file = root.join(path);
    let size = std::fs::metadata(&file).map_err(|e| format!("{path}: cannot read: {e}"))?.len();
    if size > MOST_BYTES as u64 {
        return Err(format!("{path}: is {size} bytes, more than the checks read"));
    }
    let bytes = std::fs::read(&file).map_err(|e| format!("{path}: cannot read: {e}"))?;
    let text = String::from_utf8(bytes).map_err(|_| format!("{path}: is not valid UTF-8"))?;
    let modules = if text.contains("mod") { parse(&text).modules } else { Vec::new() };
    let mut kind = kind_by_path(path);
    // A file whose own inner attribute keeps it for a test or proof build.
    if kind == Kind::Logic && text.contains("#![cfg(") {
        kind = match marks::of(&text).map_err(|why| format!("{path}: {why}"))?.file {
            Some(Gate::Kani) => Kind::Kani,
            Some(Gate::Test) => Kind::Test,
            None => kind,
        };
    }
    let generated = is_generated(&text);
    Ok(Source { text, kind, generated, modules })
}

#[cfg(test)]
#[path = "../../../unit-tests/xtask/src/layout/repo/tests.rs"]
mod tests;
