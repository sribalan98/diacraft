//! What the pages of `docs/commands/` must hold, worked out from the source.

use std::collections::{BTreeMap, BTreeSet};
use std::path::Path;

use super::defs::Defs;
use super::floors::Floors;
use super::groups::Groups;
use super::row::Row;
use super::source_file::SourceFile;
use super::table::{INDEX, Table};
use super::{engine_rows, render, sources, window_rows};

/// The window's page.
const WINDOW: &str = "window";

/// The blocks of all pages.
#[derive(Debug)]
pub(super) struct Plan {
    pub(super) tables: Vec<Table>,
    engine: usize,
    window: usize,
}

impl Plan {
    /// Reads the source and the group map of `root`. Fails on a source below its floor, on an id that appears twice and on a module the map does not place.
    pub(super) fn of(root: &Path, floors: Floors) -> Result<Plan, String> {
        let files = sources::engine(root)?;
        let defs = Defs::collect(&files);
        let engine = engine_rows::rows(&files, &defs)?;
        at_least(engine.len(), floors.engine, "engine")?;
        let window = window_rows::rows(&sources::window(root)?, &defs)?;
        at_least(window.len(), floors.window, "window")?;
        unique(engine.iter().chain(&window))?;
        let groups = Groups::read(root)?;
        placed(&groups, &files)?;
        let mut tables = vec![index(engine.len(), window.len())];
        for page in groups.pages() {
            let rows: Vec<&Row> = engine.iter().filter(|r| groups.page_of(&r.module) == Some(page.as_str())).collect();
            tables.push(table(page, rows, true));
        }
        tables.push(table(WINDOW, window.iter().collect(), false));
        Ok(Plan { tables, engine: engine.len(), window: window.len() })
    }

    /// What was read, in words.
    pub(super) fn counted(&self) -> String {
        format!("{} engine commands, {} window commands, {} pages", self.engine, self.window, self.tables.len())
    }
}

fn at_least(found: usize, floor: usize, what: &str) -> Result<(), String> {
    if found < floor {
        return Err(format!(
            "commands: the scan found only {found} {what} commands (at least {floor} are expected): a command table moved or changed its shape, so update the scan or the floor in xtask/src/pages/commands"
        ));
    }
    Ok(())
}

fn unique<'a>(rows: impl Iterator<Item = &'a Row>) -> Result<(), String> {
    let mut seen: BTreeMap<&str, usize> = BTreeMap::new();
    for row in rows {
        *seen.entry(row.id.as_str()).or_default() += 1;
    }
    let twice: Vec<&str> = seen.iter().filter(|(_, n)| **n > 1).map(|(id, _)| *id).collect();
    if twice.is_empty() { Ok(()) } else { Err(format!("commands: an id appears twice: {}", twice.join(", "))) }
}

/// Fails unless the map places every module of the engine's command files on one page and names no other.
fn placed(groups: &Groups, files: &[SourceFile]) -> Result<(), String> {
    let modules: BTreeSet<&str> = files.iter().map(|f| f.module.as_str()).collect();
    let problems = groups.problems(&modules);
    if problems.is_empty() { Ok(()) } else { Err(format!("commands: {}", problems.join("\ncommands: "))) }
}

fn table(group: &str, mut rows: Vec<&Row>, with_kind: bool) -> Table {
    rows.sort_by(|a, b| a.id.cmp(&b.id));
    let ids: BTreeSet<String> = rows.iter().map(|r| r.id.clone()).collect();
    Table { group: group.to_owned(), text: render::table(&rows, with_kind), ids }
}

fn index(engine: usize, window: usize) -> Table {
    let text = format!("{engine} engine commands and {window} window commands.\n");
    Table { group: INDEX.to_owned(), text, ids: BTreeSet::new() }
}
