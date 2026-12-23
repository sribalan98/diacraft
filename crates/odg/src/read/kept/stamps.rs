//! The stamps of the text rows a read makes, and the held style of a paragraph or a run ([`TextStamps`]).
//!
//! **Cost**: a text longer than [`SHORT_TEXT`] bytes is one shared value however many rows show it, and a stamp hashes all of it. So what
//! a row that holds one gives is made once for all the rows of the same cells, which [`cells_key`] tells without reading the long text, and
//! the read is charged the bytes then. A row of short texts is made each time: it costs what its cells cost.

use std::collections::HashMap;
use std::collections::hash_map::Entry;
use std::fmt::Write as _;
use std::sync::Arc;

use diacraft_doc::{Cell, FormulaSlot, HeldStyleValue, OdfTextStyle, Passthrough, Row, Stamp, TextGroup, stamp_text_group, stamp_text_row};

use crate::error::OdgError;
use crate::read::styling::styles::{Kind, StyleSet};
use crate::read::values::cells::{SHORT_TEXT, long_text_bytes};
use crate::read::{ITEM_BYTES, ITEMS_PER_CELL, Reader, cost};

use super::spelled::once;

/// The items the place of a thing made of a row takes in its table, half empty, with its key's own allocation.
const ROW_PLACE: usize = 3;

/// What a thing made of a row is.
#[derive(Clone, Copy, PartialEq, Eq, Hash)]
pub(super) enum Of {
    /// The stamp of the whole row.
    Row,
    /// The stamp of one group of it.
    Group(TextGroup),
    /// The held values of a run of the text style at this index.
    Run(usize),
    /// The held values of a paragraph of the style at this index, if it names one.
    Paragraph(Option<usize>),
}

/// What was made of the rows that hold a long text, each once.
#[derive(Default)]
pub(crate) struct TextStamps {
    stamps: HashMap<(Of, String), Stamp>,
    values: HashMap<(Of, String), Vec<HeldStyleValue>>,
    /// The cells whose long texts the keys name by where they are held.
    held: Vec<Cell>,
}

impl TextStamps {
    /// The stamp of the whole row ([`stamp_text_row`]).
    pub(super) fn row(&mut self, r: &mut Reader, row: &Row) -> Result<Stamp, OdgError> {
        self.stamp(r, row, None, || stamp_text_row(row))
    }

    /// The stamp of one group of the row ([`stamp_text_group`]).
    pub(super) fn group(&mut self, r: &mut Reader, row: &Row, group: TextGroup) -> Result<Stamp, OdgError> {
        self.stamp(r, row, Some(group), || stamp_text_group(row, group))
    }

    fn stamp(&mut self, r: &mut Reader, row: &Row, group: Option<TextGroup>, make: impl FnOnce() -> Stamp) -> Result<Stamp, OdgError> {
        let bytes = long_bytes(row, group);
        if bytes == 0 {
            return Ok(make());
        }
        let key = match group {
            Some(group) => cells_key(group.cells().iter().filter_map(|name| row.cells.get(*name).map(|cell| (*name, cell)))),
            None => cells_key(row.cells.iter().map(|(name, cell)| (name.as_str(), cell))),
        };
        let Some(key) = key else {
            charge(r, bytes)?;
            return Ok(make());
        };
        match self.stamps.entry((group.map_or(Of::Row, Of::Group), key)) {
            Entry::Occupied(found) => Ok(*found.get()),
            Entry::Vacant(slot) => {
                charge(r, bytes)?;
                hold(r, &mut self.held, slot.key().1.len(), Some(row));
                Ok(*slot.insert(make()))
            }
        }
    }

    /// The values that `make` makes `of` the row `row` (`None` for no row) and of the style at `at`: once for all the rows of one set of
    /// cells when the row or the style holds a long text.
    pub(super) fn values(
        &mut self,
        r: &mut Reader,
        (set, at): (&StyleSet, Option<usize>),
        of: Of,
        row: Option<&Row>,
        make: impl FnOnce() -> Vec<HeldStyleValue>,
    ) -> Result<Vec<HeldStyleValue>, OdgError> {
        let bytes = row.map_or(0, |row| long_bytes(row, None)).saturating_add(long_stated_bytes(set, at));
        if bytes == 0 {
            return Ok(make());
        }
        // No row and a row of no cell are not one: the second has a stamp.
        let key = match row {
            Some(row) => cells_key(row.cells.iter().map(|(name, cell)| (name.as_str(), cell))).map(|key| format!("r{key}")),
            None => Some(String::new()),
        };
        let Some(key) = key else {
            charge(r, bytes)?;
            return Ok(make());
        };
        match self.values.entry((of, key)) {
            Entry::Occupied(found) => Ok(found.get().clone()),
            Entry::Vacant(slot) => {
                charge(r, bytes)?;
                hold(r, &mut self.held, slot.key().1.len(), row);
                let made = make();
                let (items, bytes) = once(&made);
                r.holds_for_later(made.len().saturating_add(items).saturating_add(cost::text(bytes).div_ceil(ITEM_BYTES)));
                Ok(slot.insert(made).clone())
            }
        }
    }

    /// The held style of a paragraph or a run: the name it named (`None` is held too), the stamp of its row, and the values its automatic style gives, each stamped by its group of the
    /// row, and `spelled`, the values of what the style stated that the cells say otherwise ([`super::spelled`]). A `row` that the sheet does not hold (a row with no cell of
    /// its own is no row) stamps as an empty one. Charged by the caller.
    pub(super) fn style(
        &mut self,
        r: &mut Reader,
        (set, style): (&StyleSet, Option<usize>),
        name: Option<Arc<str>>,
        row: &Row,
        spelled: Vec<HeldStyleValue>,
    ) -> Result<OdfTextStyle, OdgError> {
        let templates = style.and_then(|at| set.get(at)).map_or(&[][..], |s| s.text_templates.as_slice());
        let mut held = Vec::with_capacity(templates.len().saturating_add(spelled.len()));
        for t in templates {
            let stamp = Some(self.group(r, row, t.group)?);
            held.push(HeldStyleValue { group: t.group, stamp, attrs: t.attrs.clone(), kept: Passthrough::new() });
        }
        held.extend(spelled);
        Ok(OdfTextStyle { name, stamp: Some(self.row(r, row)?), held })
    }
}

/// The bytes of the long texts that a stamp of `group` of `row` hashes: every cell's for the stamp of the whole row.
fn long_bytes(row: &Row, group: Option<TextGroup>) -> usize {
    match group {
        Some(group) => group.cells().iter().filter_map(|name| row.cells.get(*name)).map(long_text_bytes).sum(),
        None => row.cells.values().map(long_text_bytes).sum(),
    }
}

/// The bytes of the long texts that the style at `at` states of its text, which the values made of it read and copy.
fn long_stated_bytes(set: &StyleSet, at: Option<usize>) -> usize {
    let stated = at.and_then(|at| set.get(at)).into_iter().flat_map(|style| style.props(Kind::Text));
    stated.map(|(_, prop)| prop.text.len()).filter(|&length| length > SHORT_TEXT).sum()
}

/// A key that two sets of cells share exactly when each name, formula, value and unit in them is the same: a text longer than [`SHORT_TEXT`]
/// is named by where it is held, and is not read, so the key is good only while the cells are held. `None` when a cell keeps more than those.
pub(crate) fn cells_key<'a>(cells: impl IntoIterator<Item = (&'a str, &'a Cell)>) -> Option<String> {
    fn text(key: &mut String, tag: char, text: &str) {
        // A write to a `String` does not fail.
        let _ =
            if text.len() > SHORT_TEXT { write!(key, "{tag}@{:p}:{}", text.as_ptr(), text.len()) } else { write!(key, "{tag}{}:{text}", text.len()) };
    }
    let mut key = String::new();
    for (name, cell) in cells {
        if !cell.raw.is_empty() || cell.extra.is_some() {
            return None;
        }
        text(&mut key, 'n', name);
        match &cell.formula {
            FormulaSlot::Absent => key.push('a'),
            FormulaSlot::Local(formula) => text(&mut key, 'f', &formula.source),
            FormulaSlot::Inherit => key.push('i'),
            FormulaSlot::NoFormula => key.push('o'),
        }
        match &cell.value {
            Some(value) => text(&mut key, 'v', value.text()),
            None => key.push('-'),
        }
        if let Some(unit) = &cell.unit {
            text(&mut key, 'u', unit);
        }
    }
    Some(key)
}

/// The items that a thing made once of a row with long texts holds for the rest of a read: its place in a table, its key of `key` bytes, and the `cells` whose long texts the key names by where
/// they are held.
pub(crate) fn row_items(key: usize, cells: usize) -> usize {
    ROW_PLACE.saturating_add(cost::text(key).div_ceil(ITEM_BYTES)).saturating_add(cells.saturating_mul(ITEMS_PER_CELL))
}

/// Keeps the cells of `row` that hold a long text, so that no other text takes the place of one a key of `key` bytes names, and says what they and the entry hold for the shapes after this one.
fn hold(r: &mut Reader, held: &mut Vec<Cell>, key: usize, row: Option<&Row>) {
    let before = held.len();
    let cells = row.into_iter().flat_map(|row| row.cells.values());
    held.extend(cells.filter(|cell| long_text_bytes(cell) > 0).cloned());
    r.holds_for_later(row_items(key, held.len().saturating_sub(before)));
}

/// Charges `bytes` of long texts that are about to be hashed or copied, and counts them ([`crate::ReadWork::stamped_bytes`]).
pub(crate) fn charge(r: &mut Reader, bytes: usize) -> Result<(), OdgError> {
    r.take_bytes(bytes)?;
    r.report.work.stamped_bytes = r.report.work.stamped_bytes.saturating_add(bytes as u64);
    Ok(())
}

#[cfg(test)]
#[path = "../../../../../unit-tests/crates/odg/src/read/kept/stamps/tests.rs"]
mod tests;
