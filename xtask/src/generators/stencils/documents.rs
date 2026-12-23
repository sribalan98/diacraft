//! The Markdown files that hold a block the generator writes: the page of the stencils and the files that show its count line.

use std::fs;
use std::io::Read as _;
use std::path::Path;

use super::{INDEX, facts, listing, marker, page};

/// The page of the stencils and the name of its block.
const PAGE: (&str, &str) = ("docs/stencils.md", "stencils list");
/// Each other file that shows the count line, and the name of its block.
const COUNT_LINES: &[(&str, &str)] = &[("README.md", "stencils count"), ("ROADMAP.md", "stencils count")];
/// The most bytes of a file that is rewritten.
const MAX_BYTES: u64 = 4 * 1024 * 1024;

/// The fewest stencils and templates a run reads: a run that reads less has checked less.
#[derive(Debug, Clone, Copy)]
pub(super) struct Floors {
    pub stencils: usize,
    pub templates: usize,
}

/// A file with a generated block.
struct Document {
    rel: &'static str,
    held: String,
    wanted: String,
}

impl Floors {
    pub const REPOSITORY: Floors = Floors { stencils: 250, templates: 80 };
}

/// Fails, naming each file, unless every file with a generated block in `root` holds what the committed index and the facts of the run in `run` give.
pub(super) fn check(root: &Path, run: &Path, floors: Floors) -> Result<(), String> {
    let stale: Vec<&str> = documents(root, run, floors)?.iter().filter(|d| d.held != d.wanted).map(|d| d.rel).collect();
    if stale.is_empty() {
        return Ok(());
    }
    Err(format!("{}: not what the stencil index gives.\nTo fix it, run `cargo xtask stencils` and commit the files.", stale.join(", ")))
}

/// Writes each file with a generated block that is not what [`check`] wants, and answers their paths. Nothing is written when one of them cannot be made.
pub(super) fn write(root: &Path, run: &Path, floors: Floors) -> Result<Vec<&'static str>, String> {
    let mut written = Vec::new();
    for document in documents(root, run, floors)?.into_iter().filter(|d| d.held != d.wanted) {
        fs::write(root.join(document.rel), &document.wanted).map_err(|e| format!("writing {}: {e}", document.rel))?;
        written.push(document.rel);
    }
    Ok(written)
}

/// Each file with a generated block, as it is and as it should be.
fn documents(root: &Path, run: &Path, floors: Floors) -> Result<Vec<Document>, String> {
    let listed = listing::read(&root.join(INDEX))?;
    let facts = facts::read(run)?;
    let counts = page::counts(&listed, facts.templates);
    if counts.stencils < floors.stencils || counts.templates < floors.templates {
        return Err(format!(
            "read {} stencils and {} templates, fewer than the {} and {} the tree holds",
            counts.stencils, counts.templates, floors.stencils, floors.templates
        ));
    }
    let count_line = page::count_line(&counts);
    let blocks = std::iter::once((PAGE, page::block(&listed, &facts)?)).chain(COUNT_LINES.iter().map(|at| (*at, count_line.clone())));
    blocks
        .map(|((rel, name), content)| {
            let held = text_of(root, rel)?;
            let wanted = marker::replace(&held, name, &content).map_err(|why| format!("{rel}: {why}"))?;
            Ok(Document { rel, held, wanted })
        })
        .collect()
}

/// The text of `rel` under `root`, with LF line ends. A link and a file past the limit are refused, so that nothing is read or written outside the repository.
fn text_of(root: &Path, rel: &str) -> Result<String, String> {
    let path = root.join(rel);
    let cannot = |e: std::io::Error| format!("reading {rel}: {e}");
    if !fs::symlink_metadata(&path).map_err(cannot)?.is_file() {
        return Err(format!("{rel}: not a regular file"));
    }
    let mut text = String::new();
    fs::File::open(&path).and_then(|file| file.take(MAX_BYTES.saturating_add(1)).read_to_string(&mut text)).map_err(cannot)?;
    if u64::try_from(text.len()).unwrap_or(u64::MAX) > MAX_BYTES {
        return Err(format!("{rel}: more than {MAX_BYTES} bytes"));
    }
    Ok(text.replace("\r\n", "\n"))
}

#[cfg(test)]
#[path = "../../../../unit-tests/xtask/src/generators/stencils/documents/tests.rs"]
mod tests;
