//! `cargo xtask commands`: the command tables of `docs/commands/`, written from the source of the command registry.
//!
//! `--write` writes the table of each page between its two marker lines, and the count line of the index. `--check` fails when a page is not what the code makes.
//! The engine's rows are read from the `cmd!` tables and the window's rows from `UI_COMMANDS`, both as text, so nothing of the engine or the window is built.
//! `docs/commands/groups.tsv` puts each module of the engine's commands on one page.

mod defs;
mod engine_rows;
mod expr;
mod floors;
mod groups;
mod kind;
mod macro_def;
mod page;
mod plan;
mod render;
mod results;
mod row;
mod source_file;
mod sources;
mod table;
mod window_rows;

pub use floors::Floors;

use std::path::Path;

use plan::Plan;
use table::Table;

const USAGE: &str = "usage: cargo xtask commands --write | cargo xtask commands --check";

/// Runs `cargo xtask commands <rest>` in the repository `root`.
pub fn run(root: &Path, rest: &[&str]) -> Result<(), String> {
    let said = match rest {
        ["--check"] => check(root, Floors::REPOSITORY)?,
        ["--write"] => write(root, Floors::REPOSITORY)?,
        _ => return Err(USAGE.into()),
    };
    println!("{said}");
    Ok(())
}

/// Fails, naming each problem, unless every page of `docs/commands/` is what the code of `root` makes it. Returns the line that says what was checked.
pub fn check(root: &Path, floors: Floors) -> Result<String, String> {
    let plan = Plan::of(root, floors)?;
    let mut problems = page::strays(root, &plan.tables)?;
    for table in &plan.tables {
        match page::read(root, &table.path())? {
            Some(text) => problems.extend(page::compare(&text, table)),
            None => problems.push(format!("{}: the page is missing", table.path())),
        }
    }
    if problems.is_empty() {
        return Ok(format!("commands: ok ({})", plan.counted()));
    }
    Err(failure(&problems))
}

/// Writes the table of each page of `docs/commands/` that is not what the code of `root` makes it, and creates the pages that are missing. Nothing is written when
/// the source, the group map or a page's markers cannot be read. A hand-written `Results` table is checked and never written.
pub fn write(root: &Path, floors: Floors) -> Result<String, String> {
    let plan = Plan::of(root, floors)?;
    let strays = page::strays(root, &plan.tables)?;
    if !strays.is_empty() {
        return Err(failure(&strays));
    }
    let mut updates: Vec<(&Table, String)> = Vec::new();
    let mut problems = Vec::new();
    for table in &plan.tables {
        let old = page::read(root, &table.path())?;
        let new = match &old {
            Some(text) => page::with_block(text, table)?,
            None => page::fresh(table),
        };
        problems.extend(page::compare(&new, table));
        if old.as_ref() != Some(&new) {
            updates.push((table, new));
        }
    }
    for (table, text) in &updates {
        page::write(root, &table.path(), text)?;
    }
    if !problems.is_empty() {
        return Err(failure(&problems));
    }
    Ok(format!("commands --write: {} page(s) written ({})", updates.len(), plan.counted()))
}

fn failure(problems: &[String]) -> String {
    format!(
        "commands: {} problem(s) with the command pages (`cargo xtask commands --write` writes the generated tables):\n  {}",
        problems.len(),
        problems.join("\n  ")
    )
}
