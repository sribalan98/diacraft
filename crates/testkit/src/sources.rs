//! The Rust sources of a module, for the tests that hold what the code says.
//!
//! A module is named by its path without `.rs`: its file and the folder beside it. A file split into parts keeps every part in the scan, and a module that moved away leaves fewer
//! files than the floor, which fails the test.

use std::path::{Path, PathBuf};

/// The `.rs` files of `module` and their texts, in path order: the file `module.rs`, if there is one, and every file under the folder `module/`. `module` may be a folder with no
/// file beside it, such as a crate's `src`. Test files are left out: `tests.rs`, `*_tests.rs`, `kani_proofs.rs` and anything under a `tests` folder.
///
/// Panics on fewer than `at_least` files (and on none, whatever `at_least` says), so a scan never passes by reading less than it should.
pub fn module_sources(module: &Path, at_least: usize) -> Vec<(PathBuf, String)> {
    let mut paths = Vec::new();
    let file = module.with_extension("rs");
    if file.is_file() {
        paths.push(file);
    }
    let mut folders = vec![module.to_path_buf()];
    while let Some(folder) = folders.pop() {
        for path in entries(&folder) {
            let name = path.file_name().and_then(|n| n.to_str()).unwrap_or_default();
            if path.is_dir() {
                if name != "tests" {
                    folders.push(path);
                }
            } else if name.ends_with(".rs") && name != "tests.rs" && name != "kani_proofs.rs" && !name.ends_with("_tests.rs") {
                paths.push(path);
            }
        }
    }
    paths.sort();
    let found = paths.len();
    assert!(found >= at_least.max(1), "{}: {found} Rust files, fewer than {at_least}: did the module move?", module.display());
    paths
        .into_iter()
        .map(|path| {
            let text = std::fs::read_to_string(&path);
            assert!(text.is_ok(), "{}: {:?}", path.display(), text.as_ref().err());
            (path, text.unwrap_or_default())
        })
        .collect()
}

/// The texts of [`module_sources`], joined by new lines.
pub fn module_text(module: &Path, at_least: usize) -> String {
    module_sources(module, at_least).into_iter().map(|(_, text)| text).collect::<Vec<_>>().join("\n")
}

/// The files and folders of `folder`, or none when it is no folder.
fn entries(folder: &Path) -> Vec<PathBuf> {
    if !folder.is_dir() {
        return Vec::new();
    }
    let listed = std::fs::read_dir(folder).and_then(|entries| entries.map(|entry| entry.map(|e| e.path())).collect::<std::io::Result<Vec<_>>>());
    assert!(listed.is_ok(), "{}: {:?}", folder.display(), listed.as_ref().err());
    listed.unwrap_or_default()
}

#[cfg(test)]
#[path = "../../../unit-tests/crates/testkit/src/sources/tests.rs"]
mod tests;
