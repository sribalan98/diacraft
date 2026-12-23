//! The outline of a sheet (`docs/commands/sheet.md` "Lines"): the sections it shows in the window's order, and for each the keys
//! of its rows and the number of its lines, with **no cell worked out or resolved**.
//!
//! **Lines.** A section is a **header** line, for a Geometry section its five own cells as **cell** lines, a line of column **titles** (a section of
//! rows), a **row** line a row, and a last **note** line when it is too long to list. A display group is a header line and one cell line a cell.
//! Lines are numbered from 0 through the sections, and [`line_at`] finds a line's section by a binary search of their first lines. **Budgets.** At
//! most [`MAX_OUTLINE_LINES`](super::MAX_OUTLINE_LINES) lines are listed: a section past that lists the rows that fit and a note line, and one after
//! lists none and says how many it holds. A row key held is 24 bytes at most, and the walk visits each row of each sheet once ([`Counts`],
//! `Resolver::effective_row_keys`). The sections are those the window shows (`show.rs`) in the window's order (`DISPLAY_ORDER`, its
//! spec), then any other the sheet holds, by name, then **Other Cells**.

mod options;
mod planned;
mod section_info;
mod view_error;

pub use options::Options;
pub use section_info::{SectionInfo, Slot};
pub use view_error::ViewError;

use self::planned::Planned;

use std::collections::HashSet;

use diacraft_doc::{DISPLAY_ORDER, DisplaySection, Resolver, RowKey, SectionKey, SectionKind, SheetKind, SheetRef, display_group, section_spelling};
use diacraft_sort::SharedSort as _;

use super::show::{Facts, group_shown};

/// The most columns a section of rows gets beyond the cells the table lists for it.
const MAX_EXTRA_COLUMNS: usize = 256;

/// The work an outline or a read of lines did, as counts: a test holds a cost to these, never to a time.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Counts {
    /// Sections looked at.
    pub sections: u64,
    /// Rows merged: one for each row of each section the outline lists, the rows of a section being merged once.
    pub rows: u64,
    /// Cells looked up through the resolver to tell which sections show (at most 18 for a shape, none for another sheet).
    pub probes: u64,
    /// Cells resolved to be shown: the cells of the lines read.
    pub cells: u64,
}

/// The outline of a sheet.
#[derive(Clone, Debug)]
pub struct Outline {
    pub sections: Vec<SectionInfo>,
    /// The first line of each section: strictly rising.
    pub firsts: Vec<u64>,
    pub total_lines: u64,
    pub counts: Counts,
}

/// What the walk of the sections of one sheet works with.
#[derive(Clone, Copy)]
struct Scope<'r, 'd> {
    res: &'r Resolver<'d>,
    sheet: &'r SheetRef,
    kind: SheetKind,
    max_lines: u64,
}

impl Outline {
    /// The outline of `sheet` in the document `res` reads. `Err` when the sheet is not there, or a section asked for is not shown.
    pub fn build(res: &Resolver<'_>, sheet: &SheetRef, options: &Options) -> Result<Outline, ViewError> {
        let local = res.sheet(sheet).ok_or(ViewError::NoSheet)?;
        let kind = SheetKind::of(sheet);
        let mut counts = Counts::default();
        let facts = Facts::of(res, sheet, local, &mut counts);

        // The sections of rows the sheet holds, by the table's entry that names them; a section the table does not list, or one named like a display group, is an extension.
        let names = res.effective_section_names(sheet).ok_or(ViewError::NoSheet)?;
        let mut by_entry: Vec<Vec<SectionKey>> = vec![Vec::new(); DISPLAY_ORDER.len()];
        let mut extension: Vec<SectionKey> = Vec::new();
        for name in &names {
            let keys = res.effective_sections(sheet, name.as_str()).unwrap_or_default();
            let entry =
                DISPLAY_ORDER.iter().position(|d| d.kind == SectionKind::Rows && (d.label == name.as_str() || d.element == Some(name.as_str())));
            match entry.and_then(|i| by_entry.get_mut(i)) {
                Some(list) => list.extend(keys),
                None => extension.extend(keys),
            }
        }
        extension.shared_sort_by(|a, b| a.name.cmp(&b.name).then(a.ix.cmp(&b.ix)));

        let mut planned: Vec<Planned> = Vec::new();
        for (d, keys) in DISPLAY_ORDER.iter().zip(by_entry) {
            match d.kind {
                SectionKind::Cells => {
                    if group_shown(d.label, &facts, options.all) {
                        planned.push(Planned::Group(d));
                    }
                }
                SectionKind::Rows => planned.extend(keys.into_iter().map(|key| Planned::Rows { display: Some(d), key })),
            }
        }
        planned.extend(extension.into_iter().map(|key| Planned::Rows { display: None, key }));
        let others: Vec<String> = local.cells.keys().filter(|n| display_group(n.as_str()).is_none()).map(|n| n.as_str().to_owned()).collect();
        if !others.is_empty() {
            planned.push(Planned::Other(others));
        }
        counts.sections = counts.sections.saturating_add(planned.len() as u64);

        if let Some(only) = &options.only {
            let wanted: HashSet<String> = only.iter().map(|n| norm(n)).collect();
            let named: Vec<(String, String)> = planned.iter().map(Planned::names).collect();
            // Each section's two names, normalised once.
            let normed: Vec<(String, String)> = named.iter().map(|(name, label)| (norm(name), norm(label))).collect();
            let found: HashSet<&str> = normed.iter().flat_map(|(name, label)| [name.as_str(), label.as_str()]).collect();
            for given in only {
                let w = norm(given);
                if !found.contains(w.as_str()) {
                    let hidden =
                        DISPLAY_ORDER.iter().any(|d| d.kind == SectionKind::Cells && norm(d.label) == w && group_shown(d.label, &facts, true));
                    return Err(ViewError::NoSection { name: given.clone(), hidden, shown: named.into_iter().map(|(_, label)| label).collect() });
                }
            }
            let mut keep = normed.iter().map(|(name, label)| wanted.contains(name) || wanted.contains(label));
            planned.retain(|_| keep.next().unwrap_or(false));
        }

        let scope = Scope { res, sheet, kind, max_lines: options.max_lines };
        let mut sections: Vec<SectionInfo> = Vec::new();
        let mut next_line = 0_u64;
        for plan in planned {
            let info = match plan {
                Planned::Group(d) => group_info(d, &facts, kind, next_line),
                Planned::Other(cells) => other_info(cells, next_line),
                Planned::Rows { display, key } => match rows_info(&scope, display, key, next_line, &mut counts) {
                    Some(info) => info,
                    None => continue,
                },
            };
            next_line = next_line.saturating_add(info.lines);
            sections.push(info);
        }
        let firsts = sections.iter().map(|s| s.first_line).collect();
        Ok(Outline { sections, firsts, total_lines: next_line, counts })
    }

    /// The section that holds `line` and the place in it.
    pub fn at(&self, line: u64) -> Option<(usize, u64)> {
        line_at(&self.firsts, self.total_lines, line)
    }

    /// The section with this name or label.
    pub fn section(&self, name: &str) -> Option<&SectionInfo> {
        let n = norm(name);
        self.sections.iter().find(|s| norm(&s.name) == n || norm(&s.label) == n)
    }
}

/// The section that holds `line` and its place in the section, by a binary search of the sections' first lines. `firsts` rise strictly, each section holds at least its header,
/// and `total` is the number of lines of all. `None` past the last line.
pub fn line_at(firsts: &[u64], total: u64, line: u64) -> Option<(usize, u64)> {
    if line >= total {
        return None;
    }
    let at = firsts.partition_point(|first| *first <= line).checked_sub(1)?;
    let first = *firsts.get(at)?;
    Some((at, line.checked_sub(first)?))
}

/// What the window titles a section of rows: Geometry by its number, the two gradients as the window's images spell them.
pub(crate) fn label_of(display: Option<&DisplaySection>, key: &SectionKey) -> String {
    let element = key.name.as_str();
    if element == "Geometry" {
        return match key.ix.and_then(|ix| ix.checked_add(1)) {
            Some(n) => format!("Geometry {n}"),
            None => "Geometry".to_owned(),
        };
    }
    match element {
        "LineGradient" => "Line Gradient Stops".to_owned(),
        "FillGradient" => "Fill Gradient Stops".to_owned(),
        _ => display.map_or_else(|| element.to_owned(), |d| d.label.to_owned()),
    }
}

/// What an answer calls a section of rows: the spelling a reference uses.
pub(crate) fn name_of(display: Option<&DisplaySection>, key: &SectionKey) -> String {
    let element = key.name.as_str();
    if element == "Geometry" {
        return match key.ix.and_then(|ix| ix.checked_add(1)) {
            Some(n) => format!("Geometry{n}"),
            None => "Geometry".to_owned(),
        };
    }
    section_spelling(element).map_or_else(|| display.map_or_else(|| element.to_owned(), |d| d.label.to_owned()), str::to_owned)
}

/// A name as it is compared when a section is asked for: no spaces, in lower case.
fn norm(name: &str) -> String {
    name.chars().filter(|c| !c.is_whitespace()).flat_map(char::to_lowercase).collect()
}

fn group_info(d: &'static DisplaySection, facts: &Facts, kind: SheetKind, first_line: u64) -> SectionInfo {
    let cells: Vec<String> = d.cells.iter().map(|c| (*c).to_owned()).collect();
    // Text Transform and Layer Membership are inserted and deleted whole: a group that is shown only because `all` asked has nothing to delete.
    let held = match d.label {
        "Text Transform" => facts.text_transform,
        "Layer Membership" => facts.layer_member,
        _ => true,
    };
    SectionInfo {
        name: d.label.to_owned(),
        label: d.label.to_owned(),
        ix: None,
        display: Some(d),
        key: None,
        lines: 1 + cells.len() as u64,
        cells,
        rows: Vec::new(),
        rows_total: 0,
        unlisted: 0,
        columns: Vec::new(),
        flags: Vec::new(),
        first_line,
        can_add_rows: false,
        can_delete: held && d.rules.can_delete_on(kind),
    }
}

fn other_info(cells: Vec<String>, first_line: u64) -> SectionInfo {
    SectionInfo {
        name: "Other Cells".to_owned(),
        label: "Other Cells".to_owned(),
        ix: None,
        display: None,
        key: None,
        lines: 1 + cells.len() as u64,
        cells,
        rows: Vec::new(),
        rows_total: 0,
        unlisted: 0,
        columns: Vec::new(),
        flags: Vec::new(),
        first_line,
        can_add_rows: false,
        can_delete: false,
    }
}

/// A section of rows, or `None` when the sheet holds none of its rows and none of its own cells (every row is deleted).
fn rows_info(
    scope: &Scope<'_, '_>,
    display: Option<&'static DisplaySection>,
    key: SectionKey,
    first_line: u64,
    counts: &mut Counts,
) -> Option<SectionInfo> {
    let Scope { res, sheet, kind, max_lines } = *scope;
    let geometry = key.name.as_str() == "Geometry";
    // Geometry's five own cells come first in the table's list; the rest are the columns.
    let flag_count = if geometry { 5 } else { 0 };
    let listed_cells: &[&'static str] = display.map_or(&[], |d| d.cells);
    let flags: Vec<&'static str> = listed_cells.iter().take(flag_count).copied().collect();
    let overhead = 2 + flags.len() as u64;

    let (rows, rows_total, unlisted, extra) = if first_line.saturating_add(overhead) > max_lines {
        // The budget is spent: the section is named and counted, with no merge.
        let held = res.rows_held(sheet, &key).unwrap_or(0);
        (Vec::new(), held, held, Vec::new())
    } else {
        let merged = res.effective_row_keys(sheet, &key).unwrap_or_default();
        counts.rows = counts.rows.saturating_add(merged.len() as u64);
        let columns: HashSet<&str> = listed_cells.iter().skip(flag_count).copied().collect();
        let mut extra: Vec<String> = Vec::new();
        let mut seen: HashSet<String> = HashSet::new();
        for row in &merged {
            for cell in &row.cells {
                let name = cell.as_str();
                if !columns.contains(name) && extra.len() < MAX_EXTRA_COLUMNS && !seen.contains(name) {
                    seen.insert(name.to_owned());
                    extra.push(name.to_owned());
                }
            }
        }
        extra.sort();
        let total = merged.len();
        let room = usize::try_from(max_lines.saturating_sub(first_line).saturating_sub(overhead)).unwrap_or(usize::MAX);
        // A section too long for the budget keeps a line for its note.
        let listed = if total <= room { total } else { room.saturating_sub(1) };
        let keys: Vec<RowKey> = merged.into_iter().take(listed).map(|row| row.key).collect();
        (keys, total, total - listed, extra)
    };
    if rows_total == 0 && !has_own_cells(res, sheet, &key) {
        return None;
    }
    let mut columns: Vec<String> = listed_cells.iter().skip(flag_count).map(|c| (*c).to_owned()).collect();
    columns.extend(extra);
    let rules = display.map(|d| d.rules);
    let lines = overhead.saturating_add(rows.len() as u64).saturating_add(u64::from(unlisted > 0));
    Some(SectionInfo {
        name: name_of(display, &key),
        label: label_of(display, &key),
        ix: key.ix,
        display,
        cells: Vec::new(),
        rows,
        rows_total,
        unlisted,
        columns,
        flags,
        first_line,
        lines,
        can_add_rows: rules.is_some_and(|r| r.rows_addable),
        can_delete: rules.is_some_and(|r| r.can_delete_on(kind)),
        key: Some(key),
    })
}

/// Whether some sheet the section is looked for on holds a cell of the section itself (Geometry's `NoFill`).
fn has_own_cells(res: &Resolver<'_>, sheet: &SheetRef, key: &SectionKey) -> bool {
    res.section_layers(sheet, key).is_some_and(|layers| layers.iter().any(|s| !s.cells.is_empty()))
}

#[cfg(test)]
#[path = "../../../../unit-tests/crates/engine/src/sheetview/outline/tests.rs"]
mod tests;
