//! The group map: which page of `docs/commands/` each module of the engine's commands is on.

use std::collections::{BTreeMap, BTreeSet};
use std::path::Path;

/// The map's file.
const FILE: &str = "docs/commands/groups.tsv";
/// Its header row.
const HEADER: &str = "module\tpage";
/// The page names that are taken: the window's page, the index's block and the index's file.
const RESERVED: [&str; 3] = ["window", "index", "readme"];
/// The most bytes and rows of the map.
const MAX_BYTES: usize = 64 * 1024;
const MAX_ROWS: usize = 500;

/// The map of `docs/commands/groups.tsv`.
#[derive(Debug)]
pub(super) struct Groups {
    /// The pages, in the order the map first names them.
    pages: Vec<String>,
    by_module: BTreeMap<String, String>,
}

impl Groups {
    pub(super) fn read(root: &Path) -> Result<Groups, String> {
        let text = std::fs::read_to_string(root.join(FILE)).map_err(|e| format!("commands: cannot read {FILE}: {e}"))?;
        Groups::parse(&text)
    }

    /// Reads rows `module<TAB>page` after the header row; blank lines and lines that start with `#` are skipped. A module named twice is an error.
    fn parse(text: &str) -> Result<Groups, String> {
        if text.len() > MAX_BYTES {
            return Err(format!("commands: {FILE} is more than {MAX_BYTES} bytes"));
        }
        let mut rows = text.lines().enumerate().map(|(n, l)| (n + 1, l)).filter(|(_, l)| !l.trim().is_empty() && !l.starts_with('#'));
        match rows.next() {
            Some((_, header)) if header == HEADER => {}
            _ => return Err(format!("commands: {FILE} must start with the header row `module<TAB>page`")),
        }
        let mut groups = Groups { pages: Vec::new(), by_module: BTreeMap::new() };
        for (line, row) in rows {
            groups.add(row).map_err(|e| format!("commands: {FILE}:{line}: {e}"))?;
            if groups.by_module.len() > MAX_ROWS {
                return Err(format!("commands: {FILE} has more than {MAX_ROWS} rows"));
            }
        }
        Ok(groups)
    }

    fn add(&mut self, row: &str) -> Result<(), String> {
        let (module, page) = row.split_once('\t').ok_or("a row is `module<TAB>page`")?;
        if !is_name(module, b'_') || !is_name(page, b'-') {
            return Err(format!("`{module}` and `{page}` must be lower-case names"));
        }
        if RESERVED.contains(&page) {
            return Err(format!("`{page}` is not a page a module can be on"));
        }
        if let Some(first) = self.by_module.insert(module.to_owned(), page.to_owned()) {
            return Err(format!("the module `{module}` is on the page `{first}` and on the page `{page}`"));
        }
        if !self.pages.iter().any(|p| p == page) {
            self.pages.push(page.to_owned());
        }
        Ok(())
    }

    /// Every module of `modules` that the map does not hold, and every row for a module that is not one of them.
    pub(super) fn problems(&self, modules: &BTreeSet<&str>) -> Vec<String> {
        let unlisted = modules.iter().filter(|m| !self.by_module.contains_key(**m));
        let stale = self.by_module.keys().filter(|m| !modules.contains(m.as_str()));
        unlisted
            .map(|m| format!("{FILE}: the module `{m}` of the engine's commands is on no page"))
            .chain(stale.map(|m| format!("{FILE}: `{m}` is no module of the engine's commands")))
            .collect()
    }

    pub(super) fn page_of(&self, module: &str) -> Option<&str> {
        self.by_module.get(module).map(String::as_str)
    }

    pub(super) fn pages(&self) -> &[String] {
        &self.pages
    }
}

/// Lower-case letters, digits and `joiner`, starting with a letter. A page name is also a file name, so nothing else passes.
fn is_name(word: &str, joiner: u8) -> bool {
    word.starts_with(|c: char| c.is_ascii_lowercase()) && word.bytes().all(|b| b.is_ascii_lowercase() || b.is_ascii_digit() || b == joiner)
}
