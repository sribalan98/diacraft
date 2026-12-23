//! One field of a set: a `CustProp` element.

use super::{CUST_PROP, MAX_FIELD_CELLS, SetCell, ShapeDataSetsError, attrs_with, element, other_attrs, qualified, read_children};
use crate::parts::package::Kept;
use crate::sheet::raw::RawElement;
use std::sync::Arc;

/// The cells of a field, in the order a new field is written in. The cell that is `Verify` on a shape is `Ask` here.
pub const SET_CELLS: [&str; 10] = ["Label", "Prompt", "Type", "Format", "Value", "SortKey", "Invisible", "Ask", "LangID", "Calendar"];

const ROW_NAME: &str = "rowname";

/// One field of a set: a `CustProp` element.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct SetField {
    /// `rowname`: the name of the `Property` row the field makes on a shape.
    pub row: Arc<str>,
    /// The cells, in the order they were read or made.
    pub cells: Vec<SetCell>,
    /// The other attributes and the text and comments inside.
    pub kept: Kept,
}

impl SetField {
    /// A field of row `row` with the ten cells in their order, each holding what `value` gives for its name.
    pub fn new(row: &str, mut value: impl FnMut(&str) -> String) -> SetField {
        let cells = SET_CELLS
            .iter()
            .map(|name| SetCell { name: Arc::from(*name), result: Some(Arc::from(value(name).as_str())), ..SetCell::default() })
            .collect();
        SetField { row: Arc::from(row), cells, kept: Kept::default() }
    }

    /// The text of cell `name`, empty when the field has no such cell or the cell has no `result`.
    pub fn cell(&self, name: &str) -> &str {
        self.cells.iter().find(|c| &*c.name == name).and_then(|c| c.result.as_deref()).unwrap_or_default()
    }

    /// Writes the text of cell `name`: the first cell so named, else a new one after the others. The text a cell already has is no change.
    pub fn put(&mut self, name: &str, value: &str) {
        match self.cells.iter_mut().find(|c| &*c.name == name) {
            Some(cell) => {
                if cell.result.as_deref().unwrap_or_default() != value {
                    cell.result = Some(Arc::from(value));
                }
            }
            None => self.cells.push(SetCell { name: Arc::from(name), result: Some(Arc::from(value)), ..SetCell::default() }),
        }
    }
}

impl SetField {
    pub(super) fn read(el: &RawElement, prefix: &str) -> Result<SetField, ShapeDataSetsError> {
        let mut cells = Vec::new();
        let kept = read_children(el, |child| {
            if cells.len() >= MAX_FIELD_CELLS {
                return Err(ShapeDataSetsError::TooManyCells);
            }
            cells.push(SetCell::read(child, prefix)?);
            Ok(true)
        })?;
        Ok(SetField { row: Arc::from(el.attrs.get(ROW_NAME).unwrap_or_default()), cells, kept: Kept { raw: other_attrs(el, &[ROW_NAME]), kept } })
    }

    pub(super) fn write(&self, prefix: &str) -> RawElement {
        let cells = self.cells.iter().map(|c| c.write(prefix)).collect();
        element(&qualified(prefix, CUST_PROP), attrs_with(&[(ROW_NAME, &self.row)], &self.kept.raw), cells, &self.kept.kept)
    }
}
