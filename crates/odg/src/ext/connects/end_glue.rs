//! What an element of a file glues an end of a line to, and which formula of the end is the glue's.

use diacraft_doc::{Cell, Connect};

use super::FIRST_ROW_PART;

/// The most bytes of a formula that is looked at: the glue's own are half as long.
const MOST_BYTES: usize = 256;

/// What an element of a file glues an end of a line to.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct EndGlue {
    /// The `ID` of the shape.
    shape: u32,
    /// The connection point of the shape, from 0; `None` for the whole of it.
    point: Option<u32>,
}

impl EndGlue {
    /// The glue that `row` says, a row in the reader's form.
    pub(crate) fn of(row: &Connect) -> Self {
        Self { shape: row.to_sheet, point: row.to_part.and_then(|part| part.checked_sub(FIRST_ROW_PART)) }
    }

    /// Whether `formula`, of a cell of the end, is the one the reader gives an end that is glued so: that of the point by its number (`PAR(PNT(Sheet.1!Connections.X1,Sheet.1!Connections.Y1))`). **Any
    /// other formula is the drawing's**, and no element says it: that of another point than the row names, that of a point called by its name, that of the pin of the shape and every formula of an end
    /// that is glued to the whole of a shape, a point's too.
    pub fn gives(self, formula: &str) -> bool {
        let Some(point) = self.point.filter(|_| formula.len() <= MOST_BYTES) else { return false };
        let text = formula.trim().to_ascii_lowercase();
        let places = text.strip_prefix("par(pnt(").and_then(|rest| rest.strip_suffix("))")).and_then(|places| places.split_once(','));
        places.is_some_and(|(x, y)| self.is_place(x, point, "x") && self.is_place(y, point, "y"))
    }

    /// Whether the reader gives the end what `cell` of it says beside its value: the formula of the glue, or none.
    pub(crate) fn gives_cell(self, cell: Option<&Cell>) -> bool {
        cell.and_then(|cell| cell.formula.text()).is_none_or(|formula| self.gives(formula))
    }

    /// Whether `place` is the cell `axis` (`x` or `y`) of the connection point `point` of the shape: `sheet.1!connections.x3` or `sheet.1!connections.row_3.x` for the point 2.
    fn is_place(self, place: &str, point: u32, axis: &str) -> bool {
        let Some((sheet, cell)) = place.trim().split_once("!connections.") else { return false };
        let row = cell.strip_prefix(axis).or_else(|| cell.strip_prefix("row_")?.strip_suffix(axis)?.strip_suffix('.'));
        let is = |digits: Option<&str>, number: u64| {
            digits.is_some_and(|digits| digits.bytes().all(|byte| byte.is_ascii_digit()) && digits.parse() == Ok(number))
        };
        is(sheet.strip_prefix("sheet."), u64::from(self.shape)) && is(row, u64::from(point).saturating_add(1))
    }
}

#[cfg(test)]
#[path = "../../../../../unit-tests/crates/odg/src/ext/connects/end_glue/tests.rs"]
mod tests;
