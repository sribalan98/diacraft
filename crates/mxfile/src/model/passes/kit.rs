//! The cells of the model, made: numbers as the text of a value, lengths in inches, angles, text, rows and sections, and the formulas of the outlines, each parsed once
//! and shared by every cell that holds the same text.
//!
//! **Numbers are written as the shortest text that reads back as them, after they are rounded to nine places**, the precision DiaCraft writes shares in: `0.30000000000000004` is no
//! value of a drawing. A length is the px of the file divided by 100 (a division, so that a hundredth of an ulp is not put in every length). Nothing here is ever not a number:
//! a value that is not finite is written as 0, and the reader checks what it computes before it gets here.

use std::collections::HashMap;
use std::sync::Arc;

use diacraft_doc::{Cell, FormulaSlot, Row, Section, Value, round9};

use super::cost::Tally;
use crate::error::DrawioError;

/// The most distinct formulas that are kept to be shared: the formulas of a drawing are few (`Width*0.5`, `Width*0.25`), and a hostile one must not grow the table without end.
const MOST_FORMS: usize = 65_536;

/// The longest formula that is kept to be shared, in bytes.
const MOST_FORM_BYTES: usize = 256;

/// What a node of a parsed formula holds, in bytes, as the model keeps it: the enum of the tree, its allocation and its place in a list.
const FORMULA_NODE_BYTES: usize = 96;

/// The formulas of the model, each parsed once and shared by every cell that holds the same text (a page of a thousand rectangles holds `Width*0.5` once).
pub(in crate::model) struct Forms<'a> {
    parsed: &'a mut HashMap<String, FormulaSlot>,
    tally: &'a mut Tally,
}

impl<'a> Forms<'a> {
    pub(in crate::model) fn new(parsed: &'a mut HashMap<String, FormulaSlot>, tally: &'a mut Tally) -> Self {
        Self { parsed, tally }
    }

    /// The formula `source` as a slot, parsed on the first request and shared after it.
    fn slot(&mut self, source: &str) -> Result<FormulaSlot, DrawioError> {
        if let Some(found) = self.parsed.get(source) {
            return Ok(found.clone());
        }
        let kept = self.parsed.len() < MOST_FORMS && source.len() <= MOST_FORM_BYTES;
        let (mut admitted, available) = reserve_formula(*self.tally, source.len(), kept)?;
        let mut left = available;
        let made = FormulaSlot::read(source, &mut left);
        // Generated formulas are short and cannot reach the parser's own node cap. A node refusal here is the model's budget.
        if matches!(&made, FormulaSlot::Local(f) if matches!(&f.ast, Err(e) if e.kind.name() == "too_many_nodes")) {
            return Err(DrawioError::too_much_memory(admitted.max()));
        }
        admitted.charge((available - left).saturating_mul(FORMULA_NODE_BYTES))?;
        if kept {
            self.parsed.try_reserve(1).map_err(|_| DrawioError::out_of_memory())?;
            self.parsed.insert(source.to_owned(), made.clone());
        }
        *self.tally = admitted;
        Ok(made)
    }

    /// A formula with the value it gives, shown in `unit` (or in none).
    pub(in crate::model) fn formula(&mut self, source: &str, n: f64, unit: Option<&str>) -> Result<Cell, DrawioError> {
        let mut cell = Cell { formula: self.slot(source)?, value: Some(Value::number9(n)), ..Cell::default() };
        if let Some(unit) = unit {
            cell.unit = Some(Arc::from(unit));
        }
        Ok(cell)
    }

    /// A length formula with its value in inches.
    pub(in crate::model) fn length(&mut self, source: &str, inches: f64) -> Result<Cell, DrawioError> {
        self.formula(source, inches, Some("IN"))
    }

    /// A formula whose value is the text `shown`, cached as the evaluator caches a text: the text, with the unit `STR`.
    pub(in crate::model) fn text_formula(&mut self, source: &str, shown: &str) -> Result<Cell, DrawioError> {
        Ok(Cell { formula: self.slot(source)?, value: Some(Value::from_text(shown)), unit: Some(Arc::from("STR")), ..Cell::default() })
    }
}

impl Forms<'_> {
    /// A share `s` of `of` (`Width` or `Height`) of a size of `size` inches, as a cell: `Width*0.25` with its value, `Width` for 1 and the constant 0 for 0. A share outside 0 to 1 is held to
    /// it: the outlines of the table are inside their box.
    pub(in crate::model) fn share(&mut self, of: &str, s: f64, size: f64) -> Result<Cell, DrawioError> {
        let s = round9(if s.is_finite() { s.clamp(0.0, 1.0) } else { 0.0 });
        if s == 0.0 {
            Ok(Cell::inches(0.0))
        } else if s == 1.0 {
            self.length(of, size)
        } else {
            let source = format!("{of}*{}", share_text(s));
            self.length(&source, s * size)
        }
    }
}

/// Reserves the formula source and, for a shared formula, the cache key. Only whole nodes in the remaining room may be parsed.
pub(in crate::model) fn reserve_formula(mut tally: Tally, source_bytes: usize, shared: bool) -> Result<(Tally, usize), DrawioError> {
    tally.charge(source_bytes.saturating_mul(if shared { 2 } else { 1 }))?;
    let room = (tally.max() - tally.bytes()) / FORMULA_NODE_BYTES as u64;
    Ok((tally, usize::try_from(room).unwrap_or(usize::MAX)))
}

/// The text of a share of `Width` or `Height`: rounded to nine places, as the engine writes shares of its own shapes.
fn share_text(s: f64) -> String {
    Value::number9(s).text().to_owned()
}

/// A row keyed by name, as the rows of `User` are.
pub(in crate::model) fn named_row(name: &str, cells: Vec<(&str, Cell)>) -> Arc<Row> {
    let mut row = Row { name: Some(Arc::from(name)), ..Row::default() };
    for (cell_name, cell) in cells {
        row.cells.put(cell_name, cell);
    }
    Arc::new(row)
}

/// The `User` row `name` with `text` as its `Value`, in the section `User` of `sheet`, which the sheet gets when it has none.
pub(in crate::model) fn user_row(sheet: &mut diacraft_doc::Sheet, name: &str, text_value: &str) {
    let row = named_row(name, vec![("Value", Cell::text_constant(text_value))]);
    match sheet.sections.iter_mut().find(|s| s.name.as_str() == "User" && s.ix.is_none()) {
        Some(section) => Arc::make_mut(section).rows.push(row),
        None => {
            let mut section = Section::new("User", None);
            section.rows.push(row);
            sheet.sections.push(Arc::new(section));
        }
    }
}

#[cfg(test)]
#[path = "../../../../../unit-tests/crates/mxfile/src/model/passes/kit/tests.rs"]
mod tests;
