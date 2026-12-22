//! The source files of the engine's command tables: every logic `.rs` file under `crates/engine/src/cmd`, at any depth.
//!
//! The scans of the source (the help check, the labels and keys of the help pages and the command tables of `docs/commands/`) read the tables here. Test code is
//! not read. A walk that reads less than it should must not pass: a link, a folder too deep, too many files and a file too large are errors, and so are fewer
//! commands than [`FLOOR`].

use std::io::Read as _;
use std::path::{Path, PathBuf};

use crate::release::brands;

/// The folder of the engine's commands.
pub(crate) const FOLDER: &str = "crates/engine/src/cmd";
/// The fewest engine commands a scan accepts, just under the real count of the less thorough of the two readers: a lower count means the walk or a table's shape
/// changed, and every command it no longer reads would pass its links.
pub(crate) const FLOOR: usize = 395;
/// The deepest folder under [`FOLDER`] that is read.
const MAX_DEPTH: usize = 8;
/// The most files of [`FOLDER`].
const MAX_FILES: usize = 2_000;
/// The most bytes of one file.
const MAX_FILE_BYTES: u64 = 4 * 1024 * 1024;
/// The folders of the repository's test trees, which hold no command table.
const TEST_TREES: [&str; 3] = ["unit-tests", "integration-tests", "kani-tests"];

/// The text of every logic file of the engine's commands under `root`, in the order of their paths.
pub(crate) fn sources(root: &Path) -> Result<Vec<String>, String> {
    files(root)?.iter().map(|path| read(path)).collect()
}

/// Fails where a scan found fewer engine commands than [`FLOOR`].
pub(crate) fn require_floor(found: usize) -> Result<(), String> {
    if found < FLOOR {
        return Err(format!(
            "the scan of {FOLDER} found only {found} engine commands (at least {FLOOR} are expected): a command table moved or changed its shape, so update the walk or the floor in xtask/src/pages/help/engine_commands.rs"
        ));
    }
    Ok(())
}

/// The logic files under [`FOLDER`], sorted.
pub(crate) fn files(root: &Path) -> Result<Vec<PathBuf>, String> {
    let mut found = Vec::new();
    let mut count = 0usize;
    let mut folders = vec![(root.join(FOLDER), 0usize)];
    while let Some((folder, depth)) = folders.pop() {
        let cannot_list = |e: std::io::Error| format!("cannot list {}: {e}", folder.display());
        for entry in std::fs::read_dir(&folder).map_err(cannot_list)? {
            let entry = entry.map_err(cannot_list)?;
            let path = entry.path();
            let kind = entry.file_type().map_err(cannot_list)?;
            let rel = path.strip_prefix(root).unwrap_or(&path).to_string_lossy().replace('\\', "/");
            if kind.is_symlink() {
                return Err(format!("{rel} is a link, which the engine's commands do not hold"));
            }
            if kind.is_dir() {
                if depth >= MAX_DEPTH {
                    return Err(format!("{rel} is more than {MAX_DEPTH} folders deep under {FOLDER}"));
                }
                folders.push((path, depth + 1));
                continue;
            }
            count += 1;
            if count > MAX_FILES {
                return Err(format!("{FOLDER} holds more than {MAX_FILES} files"));
            }
            if path.extension().is_some_and(|x| x == "rs") && !is_test_code(&rel) {
                found.push(path);
            }
        }
    }
    found.sort();
    Ok(found)
}

/// Whether the file at `rel` is test code, by its place or name.
fn is_test_code(rel: &str) -> bool {
    brands::is_test_path(rel) || rel.split('/').any(|part| TEST_TREES.contains(&part))
}

pub(crate) fn read(path: &Path) -> Result<String, String> {
    let mut text = String::new();
    std::fs::File::open(path)
        .and_then(|f| f.take(MAX_FILE_BYTES + 1).read_to_string(&mut text))
        .map_err(|e| format!("cannot read {}: {e}", path.display()))?;
    if text.len() as u64 > MAX_FILE_BYTES {
        return Err(format!("{} is more than {MAX_FILE_BYTES} bytes", path.display()));
    }
    Ok(text)
}
