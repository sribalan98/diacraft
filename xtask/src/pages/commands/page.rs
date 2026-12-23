//! A page of `docs/commands/`: its generated block, and the files that are there.

use std::collections::BTreeSet;
use std::io::Read as _;
use std::path::Path;

use super::results;
use super::table::{INDEX, Table};

/// The folder of the pages.
const FOLDER: &str = "docs/commands";
/// The most bytes of a page.
const MAX_BYTES: u64 = 4 * 1024 * 1024;
/// The line that ends a generated block.
const END: &str = "<!-- end generated -->";
/// The start of a line that opens one.
const BEGIN_PREFIX: &str = "<!-- generated: commands ";
/// How many ids an error names.
const MAX_NAMED: usize = 8;

fn begin(group: &str) -> String {
    format!("{BEGIN_PREFIX}{group} -->")
}

/// The page at `rel`, with LF line ends; `None` when there is none. A link is refused, so that nothing is read or written outside the repository.
pub(super) fn read(root: &Path, rel: &str) -> Result<Option<String>, String> {
    let path = root.join(rel);
    let cannot = |e: std::io::Error| format!("commands: cannot read {rel}: {e}");
    match std::fs::symlink_metadata(&path) {
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => return Ok(None),
        Err(e) => return Err(cannot(e)),
        Ok(meta) if meta.file_type().is_symlink() => return Err(format!("commands: {rel} is a link, which a page is not")),
        Ok(_) => {}
    }
    let mut text = String::new();
    std::fs::File::open(&path).and_then(|f| f.take(MAX_BYTES + 1).read_to_string(&mut text)).map_err(cannot)?;
    if text.len() as u64 > MAX_BYTES {
        return Err(format!("commands: {rel} is more than {MAX_BYTES} bytes"));
    }
    Ok(Some(text.replace("\r\n", "\n")))
}

pub(super) fn write(root: &Path, rel: &str, text: &str) -> Result<(), String> {
    let path = root.join(rel);
    let cannot = |e: std::io::Error| format!("commands: cannot write {rel}: {e}");
    if let Some(folder) = path.parent() {
        std::fs::create_dir_all(folder).map_err(cannot)?;
    }
    std::fs::write(path, text).map_err(cannot)
}

/// The Markdown files of the folder that are no page of the group map.
pub(super) fn strays(root: &Path, tables: &[Table]) -> Result<Vec<String>, String> {
    let pages: BTreeSet<String> = tables.iter().map(Table::path).collect();
    let folder = root.join(FOLDER);
    let entries = match std::fs::read_dir(&folder) {
        Ok(entries) => entries,
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => return Ok(Vec::new()),
        Err(e) => return Err(format!("commands: cannot list {FOLDER}: {e}")),
    };
    let mut strays = Vec::new();
    for entry in entries {
        let name = entry.map_err(|e| format!("commands: cannot list {FOLDER}: {e}"))?.file_name().to_string_lossy().into_owned();
        let rel = format!("{FOLDER}/{name}");
        if name.ends_with(".md") && !pages.contains(&rel) {
            strays.push(format!("{rel}: no page of docs/commands/groups.tsv is this file"));
        }
    }
    strays.sort();
    Ok(strays)
}

/// Where the block of `group` lies in `text`: from the first byte after the opening line to the first byte of the closing line.
fn span(text: &str, group: &str) -> Result<(usize, usize), String> {
    let opening = begin(group);
    let (mut start, mut end, mut at, mut fenced) = (None, None, 0usize, false);
    for line in text.split_inclusive('\n') {
        let bare = line.trim_end_matches('\n');
        let next = at + line.len();
        if bare.starts_with("```") {
            fenced = !fenced;
        } else if !fenced && bare.starts_with(BEGIN_PREFIX) {
            if bare != opening {
                return Err(format!("`{bare}` opens a block of another page"));
            }
            if start.replace(next).is_some() {
                return Err(format!("`{opening}` is there twice"));
            }
        } else if !fenced && bare == END {
            let closes_the_block = start.is_some() && end.replace(at).is_none();
            if !closes_the_block {
                return Err(format!("a `{END}` line that closes nothing"));
            }
        }
        at = next;
    }
    match (start, end) {
        (Some(start), Some(end)) => Ok((start, end)),
        _ => Err(format!("the lines `{opening}` and `{END}` are not both there, in this order")),
    }
}

/// The page `text` with `table` between its markers.
pub(super) fn with_block(text: &str, table: &Table) -> Result<String, String> {
    let (start, end) = span(text, &table.group).map_err(|e| format!("commands: {}: {e}", table.path()))?;
    let before = text.get(..start).unwrap_or_default();
    let after = text.get(end..).unwrap_or_default();
    Ok(format!("{before}{}{after}", table.text))
}

/// A new page: its title and the block.
pub(super) fn fresh(table: &Table) -> String {
    format!("# {}\n\n{}\n{}{END}\n", table.title(), begin(&table.group), table.text)
}

/// What is wrong with the page `text` for `table`: a block that is not what the code makes, or a `Results` table that names an unknown id or misses one.
pub(super) fn compare(text: &str, table: &Table) -> Vec<String> {
    let path = table.path();
    let (start, end) = match span(text, &table.group) {
        Ok(span) => span,
        Err(e) => return vec![format!("{path}: {e}")],
    };
    let block = text.get(start..end).unwrap_or_default();
    let mut problems = Vec::new();
    if block != table.text {
        problems.push(format!("{path}: the block is not what the code makes: {}", difference(block, &table.text)));
    }
    if table.group != INDEX {
        problems.extend(results::problems(text, start..end, &table.ids).into_iter().map(|p| format!("{path}:{p}")));
    }
    problems
}

/// What differs between two blocks, by the ids of their rows.
fn difference(found: &str, wanted: &str) -> String {
    let ids = |text: &str| -> BTreeSet<String> { text.lines().filter_map(results::first_cell_id).collect() };
    let (have, want) = (ids(found), ids(wanted));
    let named = |ids: Vec<&String>| {
        let mut shown: Vec<&str> = ids.iter().take(MAX_NAMED).map(|id| id.as_str()).collect();
        if ids.len() > MAX_NAMED {
            shown.push("…");
        }
        shown.join(", ")
    };
    let missing: Vec<&String> = want.difference(&have).collect();
    let gone: Vec<&String> = have.difference(&want).collect();
    let mut said = Vec::new();
    if !missing.is_empty() {
        said.push(format!("rows missing: {}", named(missing)));
    }
    if !gone.is_empty() {
        said.push(format!("rows the code no longer has: {}", named(gone)));
    }
    if said.is_empty() {
        let changed = found.lines().zip(wanted.lines()).find(|(a, b)| a != b);
        let changed = changed.and_then(|(a, _)| results::first_cell_id(a)).map_or_else(String::new, |id| format!(" (first at `{id}`)"));
        said.push(format!("a row differs{changed}"));
    }
    said.join("; ")
}
