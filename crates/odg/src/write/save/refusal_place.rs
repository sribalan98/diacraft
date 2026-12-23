//! Where a refusal of the writer is: the seven refusals that say what cannot be saved and no more, and here the page, the shape and the cell they are about.

use super::write_error::WriteError;
use diacraft_doc::{Cell, FormulaSlot, Section, Sheet};

/// An outline with a row that the path of an `.odg` does not hold.
pub(crate) const OUTLINE_ROWS: &str = "an outline whose rows are not the plain lines and curves an .odg path holds (a shape's Geometry section)";

/// An outline of a path with a section that is not drawn.
pub(crate) const NO_LINE: &str = "a shape's Geometry section that has no line or is not shown";

/// An outline of a custom shape with a section that is not filled, stroked or shown.
pub(crate) const HIDDEN: &str = "a shape's Geometry section that is not filled, not stroked or not shown";

/// A new shape that is a picture with members.
pub(crate) const PICTURE_GROUP: &str = "a new shape that is both a picture and a group";

/// A cell of a text's rows that holds a formula and no value.
pub(crate) const RUN_FORMULA: &str = "a cell of a run or a paragraph of a shape's text that holds a formula";

/// A fill pattern that no attribute of a style says.
pub(crate) const HATCH: &str = "a FillPattern cell of 2 or more (a hatch), of a shape or a style sheet";

/// A style cell that holds a formula.
pub(crate) const STYLE_FORMULA: &str = "a cell of a shape or a style sheet that holds a formula";

/// The longest name of a cell that a message shows.
const MOST_NAME: usize = 64;

/// The refusals that name no place of their own.
const PLACELESS: [&str; 7] = [OUTLINE_ROWS, NO_LINE, HIDDEN, PICTURE_GROUP, RUN_FORMULA, HATCH, STYLE_FORMULA];

impl WriteError {
    /// This refusal with the page (its place in the file, from 0), the shape and, where there is one, the cell of `sheet` it is about, when it is one of
    /// those that name none; any other error as it is.
    pub(crate) fn on_shape(self, page: usize, shape: u32, sheet: &Sheet) -> WriteError {
        match self {
            WriteError::Unsupported(what) if PLACELESS.contains(&what) => {
                WriteError::UnsupportedOnShape { what, page, shape, cell: cell_of(what, sheet) }
            }
            other => other,
        }
    }
}

/// The cell of `sheet` that the refusal `what` is about, by the name a formula gives it. `None` where no single cell is the cause.
fn cell_of(what: &str, sheet: &Sheet) -> Option<String> {
    match what {
        NO_LINE => flagged(sheet, &["NoLine", "NoShow"]),
        HIDDEN => flagged(sheet, &["NoFill", "NoLine", "NoShow"]),
        HATCH => Some("FillPattern".to_owned()),
        RUN_FORMULA => formula_without_value(sheet),
        _ => None,
    }
}

/// The first of the flags `flags` that is set on a `Geometry` section of `sheet`.
fn flagged(sheet: &Sheet, flags: &[&str]) -> Option<String> {
    sheet.sections.iter().filter(|s| s.name.as_str() == "Geometry").enumerate().find_map(|(at, section)| {
        let flag = flags.iter().find(|f| is_one(section, f))?;
        Some(format!("Geometry{}.{flag}", number_of(section.ix, at)))
    })
}

fn is_one(section: &Section, flag: &str) -> bool {
    section.cells.get(flag).and_then(|c| c.value.as_ref()?.number()) == Some(1.0)
}

/// The first cell of a `Character` or `Paragraph` row of `sheet` that holds a formula and no value.
fn formula_without_value(sheet: &Sheet) -> Option<String> {
    let bare = |c: &Cell| matches!(c.formula, FormulaSlot::Local(_) | FormulaSlot::Inherit) && c.value.is_none();
    sheet.sections.iter().find_map(|section| {
        let spelled = match section.name.as_str() {
            "Character" => "Char",
            "Paragraph" => "Para",
            _ => return None,
        };
        section.rows.iter().enumerate().find_map(|(at, row)| {
            let (name, _) = row.cells.iter().find(|(name, cell)| is_plain(name.as_str()) && bare(cell))?;
            Some(format!("{spelled}.{}[{}]", name.as_str(), number_of(row.ix, at)))
        })
    })
}

/// Whether a name is one a message can show: the name is the file's, and a message holds none of the drawing's content.
fn is_plain(name: &str) -> bool {
    name.len() <= MOST_NAME && name.bytes().all(|b| b.is_ascii_alphanumeric())
}

/// The number a reference gives a section or a row, from 1: its `IX`, or its place when it states none.
fn number_of(ix: Option<u32>, at: usize) -> u64 {
    ix.map_or(at as u64, u64::from).saturating_add(1)
}

#[cfg(test)]
#[path = "../../../../../unit-tests/crates/odg/src/write/save/refusal_place/tests.rs"]
mod tests;
