//! Alt text: the two texts a shape, a page and a master carry for people who cannot see the drawing.
//!
//! A sheet's **title** is the `Value` cell of the `User` row `visAltText`, and its **description** that of `visAltDescription`; no other row is alt
//! text. The texts are cells, so the formats, undo and the ShapeSheet window see them as any `User` row. **A text is found, not copied**: the sheet's
//! own row unless it is deleted (`Del`), else its master shape's, through the resolver, and never a master's page sheet or a
//! style. A text is the cell's value as it is, with no trimming: a number is its text, and an error or no value is the empty text.

mod text;

pub use text::{Text, is_blank};

use std::sync::Arc;

use crate::sheet::cell::{Cell, FormulaSlot};
use crate::sheet::name::CellName;
use crate::sheet::resolve::{Located, Resolver, Source};
use crate::sheet::sheet_ref::{Owner, SheetRef};
use crate::sheet::value::Value;
use crate::sheet::{CellAddr, Row, RowKey};
use diacraft_formula::Expr;

/// The name of the `User` row that holds the title.
pub const TITLE_ROW: &str = "visAltText";
/// The name of the `User` row that holds the description.
pub const DESCRIPTION_ROW: &str = "visAltDescription";
/// The section the two rows are in.
pub const SECTION: &str = "User";
/// The cell of each row that holds the text.
pub const VALUE_CELL: &str = "Value";
/// The cell of each row that holds the prompt, always empty in the files that have the rows.
pub const PROMPT_CELL: &str = "Prompt";
/// The unit the files give the `Value` cell (504 of 521 title rows).
pub const STRING_UNIT: &str = "STR";

/// Where a text is found.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Where {
    /// Nowhere: the sheet has no row and nothing to inherit, or only a style holds a cell of that name.
    Nowhere,
    /// In the sheet's own row.
    Own,
    /// In the row of the master shape of the master with this `ID`.
    Master(u32),
}

/// The title and the description of a sheet.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct AltText<'a> {
    pub title: Text<'a>,
    pub description: Text<'a>,
}

impl AltText<'_> {
    /// Whether the sheet has alt text: its title or its description holds a character that is not white space.
    pub fn has_text(&self) -> bool {
        self.title.has_text() || self.description.has_text()
    }
}

/// The address of a row's `Value` cell.
pub fn value_addr(row: &str) -> CellAddr {
    CellAddr::in_row(SECTION, None, RowKey::name(row), VALUE_CELL)
}

/// A row of the form the files hold and a format that says the text another way reads it back as: the `Value` cell a string constant of unit `STR`, and an empty `Prompt` beside
/// it, and no other cell, attribute or data.
pub fn standard_row(name: &str, text: &str) -> Row {
    let mut row = Row { name: Some(Arc::from(name)), ..Row::default() };
    row.cells.insert(CellName::new(VALUE_CELL), Cell::constant(Value::from_text(text)).with_unit(STRING_UNIT));
    row.cells.insert(CellName::new(PROMPT_CELL), Cell::constant(Value::from_text("")));
    row
}

/// The text of a row that is exactly [`standard_row`] of the name it holds and that text, `None` for a row that is anything more or other: a formula, no unit, an error, a cell of another name,
/// another attribute. A format that holds the texts natively writes such a row as its markup and reads the markup back as this row, so only another row needs its own place in the file.
pub fn standard_text(row: &Row) -> Option<&str> {
    let name = row.name.as_deref()?;
    let text = row.cells.get(VALUE_CELL)?.value.as_ref()?.text();
    (*row == standard_row(name, text)).then_some(text)
}

fn nothing<'a>() -> Text<'a> {
    Text { text: "", from: Where::Nowhere, formula: None, guarded: false }
}

/// The formula a cell's text is shown as: none for a string constant, one written as a string literal or one that is only a marker, the formula's text for the others.
fn formula_text(cell: &Cell) -> Option<&str> {
    match &cell.formula {
        FormulaSlot::Local(f) if matches!(&f.ast, Ok(Expr::Str(_))) => None,
        FormulaSlot::Local(f) => Some(&f.source),
        FormulaSlot::Absent | FormulaSlot::Inherit | FormulaSlot::NoFormula => None,
    }
}

/// One text: the row `row` of `sheet`.
fn one<'a>(res: &Resolver<'a>, sheet: &SheetRef, row: &str) -> Text<'a> {
    let Some(found) = res.resolve(sheet, &value_addr(row)) else {
        // The sheet is not there, or the row (or the section) is deleted here: nothing is inherited past a deletion.
        return nothing();
    };
    let from = match &found.value.source {
        Source::Local => Where::Own,
        Source::Master(at) => match at.owner {
            Owner::Master(id) => Where::Master(id),
            Owner::Page(_) => Where::Nowhere,
        },
        Source::Style { .. } | Source::Default => Where::Nowhere,
    };
    let guarded = found.formula.cell.is_some_and(Cell::is_guarded);
    let formula = match &found.formula {
        Located { source: Source::Local | Source::Master(_), cell: Some(cell) } => formula_text(cell),
        Located { .. } => None,
    };
    if from == Where::Nowhere {
        return Text { guarded, formula, ..nothing() };
    }
    let text = match found.value.cell {
        // An error value counts as empty: the cell's `V` is the last good value, which is not what a reader of the sheet gets now.
        Some(cell) if cell.error.is_some() => "",
        Some(cell) => cell.value.as_ref().map_or("", |v| v.text()),
        None => "",
    };
    Text { text, from, formula, guarded }
}

/// The title and the description of `sheet`, found as R13 says: the sheet's own row, else its master shape's, else nothing. A sheet that is not in
/// the document has none.
///
/// It resolves two cells through the resolver the caller holds, so a walk of a page's shapes that asks with one resolver builds the maps of masters
/// once, and it borrows the texts from the document.
pub fn read<'a>(res: &Resolver<'a>, sheet: &SheetRef) -> AltText<'a> {
    AltText { title: one(res, sheet, TITLE_ROW), description: one(res, sheet, DESCRIPTION_ROW) }
}

/// [`read`] for a caller that asks about one sheet: it makes its own resolver.
pub fn read_in<'a>(doc: &'a crate::Document, sheet: &SheetRef) -> AltText<'a> {
    read(&Resolver::new(doc), sheet)
}

#[cfg(test)]
#[path = "../../../../unit-tests/crates/doc/src/data/alt_text/tests.rs"]
mod tests;
