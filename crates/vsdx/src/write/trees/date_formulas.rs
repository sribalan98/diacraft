//! The `DATETIME` formula a `.vsdx` save writes beside the value of a Shape Data date.
//!
//! A `Property` row whose `Value` is a date constant (the value `YYYY-MM-DDThh:mm:ss`, the unit `DATE` and no formula) is written with `F="DATETIME(<days>)"`, the days from 1899-12-30 and a
//! fraction for the time of day. **A cell the save does not write stays as it was read**: a save into a file puts the formula only on a cell that is new or that differs from the one the file
//! was read with, and a cell that holds a formula of its own, `No Formula` or `Inh` keeps it.

use std::collections::{HashMap, HashSet};
use std::sync::Arc;

use diacraft_doc::{Cell, FormulaSlot, Section, Sheet, Value};
use diacraft_opc::xml::{El, Node};
use diacraft_sheetxml::patch::set_attr;
use jiff::civil::{Date, DateTime};

/// The day the serial 0 is: 30 December 1899.
const EPOCH: Date = Date::constant(1899, 12, 30);

/// The seconds in a day.
const DAY: f64 = 86_400.0;

/// The formula text of an ISO date and time: `DATETIME(46085)` for 4 March 2026, `DATETIME(46085.5)` for noon that day. A date before the epoch counts its time of day away from zero, as a
/// serial below the epoch reads: 6:00 on 29 December 1899 is -1.25. `None` for a text that is no such date.
#[expect(clippy::cast_precision_loss, reason = "jiff's civil dates lie in years -9999 to 9999, so the day and second counts are below 2^53")]
pub(in crate::write) fn formula_of(iso: &str) -> Option<String> {
    let text = iso.trim();
    let at: DateTime = text.strip_suffix('Z').unwrap_or(text).parse().ok()?;
    let days = at.date().duration_since(EPOCH).as_secs() / 86_400;
    let second_of_day = i64::from(at.hour()) * 3600 + i64::from(at.minute()) * 60 + i64::from(at.second());
    let time = (second_of_day as f64 + f64::from(at.subsec_nanosecond()) / 1e9) / DAY;
    let serial = if days < 0 { days as f64 - time } else { days as f64 + time };
    Value::from_number(serial).map(|number| format!("DATETIME({})", number.text()))
}

/// Whether the formula of a `Value` cell is the one a save writes beside its date: the cell holds a date, and its formula is [`formula_of`] that date.
pub(crate) fn is_written_formula(cell: &Cell) -> bool {
    let FormulaSlot::Local(formula) = &cell.formula else { return false };
    cell.unit.as_deref().is_some_and(|unit| unit.trim().eq_ignore_ascii_case("DATE"))
        && cell.value.as_ref().and_then(|value| formula_of(value.text())).is_some_and(|written| *written == *formula.source)
}

/// Whether a `Value` cell is a date constant: a value with the unit `DATE` and no formula, not even a marker.
fn is_date_constant(cell: &Cell) -> bool {
    matches!(cell.formula, FormulaSlot::Absent)
        && cell.value.is_some()
        && cell.unit.as_deref().is_some_and(|unit| unit.trim().eq_ignore_ascii_case("DATE"))
}

fn property_section(sheet: &Sheet) -> Option<&Arc<Section>> {
    sheet.sections.iter().find(|section| section.name.as_str() == "Property" && !section.del)
}

/// The names of the `Property` rows of `now` whose date constant the save writes: all of them for a sheet written whole (`base` is `None`), and those a row of `base` did not hold the same of
/// for a sheet patched.
fn written_rows(base: Option<&Sheet>, now: &Sheet) -> HashSet<Arc<str>> {
    let Some(section) = property_section(now) else { return HashSet::new() };
    let dates = section.rows.iter().filter_map(|row| {
        let (name, cell) = (row.name.as_ref()?, row.cells.get("Value")?);
        is_date_constant(cell).then_some((name, cell))
    });
    let Some(before) = base else { return dates.map(|(name, _)| Arc::clone(name)).collect() };
    let mut dates = dates.peekable();
    if dates.peek().is_none() {
        return HashSet::new();
    }
    let was: HashMap<&str, &Cell> = property_section(before)
        .into_iter()
        .flat_map(|section| section.rows.iter())
        .filter_map(|row| Some((row.name.as_deref()?, row.cells.get("Value")?)))
        .collect();
    dates
        .filter(|(name, cell)| {
            let name: &str = name;
            was.get(name) != Some(cell)
        })
        .map(|(name, _)| Arc::clone(name))
        .collect()
}

/// The cell element called `Value` of a row element.
fn value_cell(row: &mut El) -> Option<&mut El> {
    row.children.iter_mut().find_map(|node| match node {
        Node::El(cell) if cell.local() == "Cell" && cell.attr("N") == Some("Value") => Some(cell),
        _ => None,
    })
}

/// Puts the formula on the `Value` cell of each `Property` row of `children` (the children of a shape's element) that `written_rows` names. A cell that has an `F` already keeps it.
pub(in crate::write) fn add(children: &mut [Node], base: Option<&Sheet>, now: &Sheet) {
    let written = written_rows(base, now);
    if written.is_empty() {
        return;
    }
    for section in children.iter_mut().filter_map(|node| match node {
        Node::El(section) if section.local() == "Section" && section.attr("N") == Some("Property") => Some(section),
        _ => None,
    }) {
        for row in section.children.iter_mut().filter_map(|node| match node {
            Node::El(row) if row.local() == "Row" && row.attr("N").is_some_and(|name| written.contains(name)) => Some(row),
            _ => None,
        }) {
            let Some(cell) = value_cell(row) else { continue };
            let is_date = cell.attr("U").is_some_and(|unit| unit.trim().eq_ignore_ascii_case("DATE"));
            if let Some(formula) = cell.attr("V").filter(|_| is_date && cell.attr("F").is_none()).and_then(formula_of) {
                set_attr(cell, "F", &formula);
            }
        }
    }
}

#[cfg(test)]
#[path = "../../../../../unit-tests/crates/vsdx/src/write/trees/date_formulas/tests.rs"]
mod tests;
