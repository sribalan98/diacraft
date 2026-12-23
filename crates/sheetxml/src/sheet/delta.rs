//! What a writer that writes only what differs needs: the cells, sections and rows of a sheet that a reader would not rebuild by itself.
//!
//! A format with its own way to say most of a shape (a drawing in `.odg` says position, size, colours and text in OpenDocument's markup) writes
//! only the cells that markup cannot say; the cells a reader rebuilds from the markup are its **defaults**. [`cells_delta`] compares the cells of
//! one container with the defaults: which to write, and which of the reader's own are gone and are to be said gone. [`sheet_delta`] does the
//! same for a whole sheet, each section and each row of a section compared by key ([`SectionKey`], [`RowKey`]) and by value. Everything the model
//! keeps of a cell, a row or a section is compared, kept attributes and unknown nodes included, and two things are the same when the model says
//! they are equal: a caller that wants "equal within a tolerance" or "equal but for the unit" makes its defaults equal in those respects.

mod cell_delta;
mod section_delta;

pub use cell_delta::CellDelta;
pub use section_delta::SectionDelta;

use std::collections::{HashMap, HashSet};

use diacraft_doc::{Cells, Row, RowKey, Section, SectionKey, Sheet};

/// What a sheet holds that a reader would not rebuild.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct SheetDelta<'a> {
    /// The sheet's own cells.
    pub cells: CellDelta<'a>,
    /// The sections that are new or differ, in the model's order; one that is the same is not among them.
    pub sections: Vec<SectionDelta<'a>>,
    /// The keys of sections the reader would rebuild and the model lacks.
    pub removed_sections: Vec<SectionKey>,
}

impl SheetDelta<'_> {
    /// Whether the model holds exactly the cells, rows and sections the reader would rebuild.
    #[must_use]
    pub fn is_empty(&self) -> bool {
        self.cells.is_empty() && self.sections.is_empty() && self.removed_sections.is_empty()
    }
}

/// The cells of `now` that differ from `defaults`, and the names of the cells of `defaults` that `now` has not. Cells are compared as the model
/// compares them (every field, `raw` and content included), so a cell is written whenever anything of it would not come back.
///
/// The cost is one lookup for each cell of either, so it is bounded by the model's cap on the cells of one place.
#[must_use]
pub fn cells_delta<'a>(now: &'a Cells, defaults: &Cells) -> CellDelta<'a> {
    let changed = now.iter().filter(|(name, cell)| defaults.get(*name) != Some(*cell)).collect();
    let removed = defaults.keys().filter(|name| !now.contains_key(*name)).cloned().collect();
    CellDelta { changed, removed }
}

/// The key of a section, with how many sections of that key came before it: a sheet with two sections of one key (a file may have them) is
/// compared first with first and second with second.
fn section_slots(sections: &[std::sync::Arc<Section>]) -> Vec<(SectionKey, usize)> {
    let mut seen: HashMap<SectionKey, usize> = HashMap::new();
    sections
        .iter()
        .map(|s| {
            let key = SectionKey { name: s.name.clone(), ix: s.ix };
            let n = seen.entry(key.clone()).or_insert(0);
            let slot = (key, *n);
            *n += 1;
            slot
        })
        .collect()
}

/// The row of `section` for each key, the first of a key.
fn rows_by_key<'a>(section: &'a Section) -> HashMap<RowKey, &'a Row> {
    let mut by_key: HashMap<RowKey, &'a Row> = HashMap::new();
    for row in section.rows.iter() {
        if let Some(key) = row.key(section.name.as_str()) {
            by_key.entry(key).or_insert(row);
        }
    }
    by_key
}

/// How `now` stands against `rebuilt`, a section the reader has under the same key.
fn section_delta<'a>(now: &'a Section, rebuilt: &Section) -> SectionDelta<'a> {
    let name = now.name.as_str();
    let held = rows_by_key(rebuilt);
    let mut present: HashSet<RowKey> = HashSet::new();
    let mut rows: Vec<&'a Row> = Vec::new();
    let mut order_now: Vec<RowKey> = Vec::new();
    for row in now.rows.iter() {
        match row.key(name) {
            Some(key) => {
                present.insert(key.clone());
                if held.get(&key).copied() != Some(&**row) {
                    rows.push(&**row);
                }
                order_now.push(key);
            }
            None => rows.push(&**row),
        }
    }
    let removed_rows: Vec<RowKey> = rebuilt
        .rows
        .iter()
        .filter_map(|r| r.key(rebuilt.name.as_str()))
        .filter(|k| !present.contains(k))
        .collect::<HashSet<_>>()
        .into_iter()
        .collect();
    // The keys both hold, in the order each has them.
    let order_held: Vec<RowKey> = rebuilt.rows.iter().filter_map(|r| r.key(name)).filter(|k| present.contains(k)).collect();
    let shared_now: Vec<&RowKey> = order_now.iter().filter(|k| held.contains_key(*k)).collect();
    let reordered = shared_now.len() != order_held.len() || shared_now.iter().zip(&order_held).any(|(a, b)| *a != b);
    let mut removed_rows = removed_rows;
    removed_rows.sort();
    SectionDelta {
        section: now,
        new: false,
        cells: cells_delta(&now.cells, &rebuilt.cells),
        attributes: now.ix != rebuilt.ix || now.del != rebuilt.del || now.raw != rebuilt.raw || now.passthrough != rebuilt.passthrough,
        rows,
        removed_rows,
        reordered,
    }
}

/// What `now` holds that a reader would not rebuild from its own native markup, `defaults` being the sheet the reader would rebuild: the
/// cells, and for each section the model has and the reader would not rebuild as it is, what differs (a section the reader would not have at
/// all is [`SectionDelta::new`], to be written whole), and the sections the reader would rebuild that the model has not.
///
/// Sections are matched by [`SectionKey`] (and, for two of one key, by their order), rows by [`RowKey`]. The cost is a lookup for each cell,
/// row and section of either, so it is bounded by the model's caps.
#[must_use]
pub fn sheet_delta<'a>(now: &'a Sheet, defaults: &Sheet) -> SheetDelta<'a> {
    let cells = cells_delta(&now.cells, &defaults.cells);
    let held: HashMap<(SectionKey, usize), &Section> =
        section_slots(&defaults.sections).into_iter().zip(defaults.sections.iter()).map(|(slot, s)| (slot, &**s)).collect();
    let mut sections: Vec<SectionDelta<'a>> = Vec::new();
    let mut present: HashSet<(SectionKey, usize)> = HashSet::new();
    for (slot, section) in section_slots(&now.sections).into_iter().zip(now.sections.iter()) {
        present.insert(slot.clone());
        let delta = match held.get(&slot) {
            None => SectionDelta {
                section,
                new: true,
                cells: CellDelta::default(),
                attributes: false,
                rows: Vec::new(),
                removed_rows: Vec::new(),
                reordered: false,
            },
            Some(rebuilt) if **section == **rebuilt => continue,
            Some(rebuilt) => section_delta(section, rebuilt),
        };
        if !delta.is_empty() {
            sections.push(delta);
        }
    }
    let mut removed_sections: Vec<SectionKey> =
        section_slots(&defaults.sections).into_iter().filter(|slot| !present.contains(slot)).map(|(key, _)| key).collect();
    removed_sections.dedup();
    SheetDelta { cells, sections, removed_sections }
}
