//! One column of the dialog.

use diacraft_engine::doc::data_sets::{Column, MAX_COLUMN_WIDTH, MIN_COLUMN_WIDTH};

use super::super::types_units::Typing;

/// One column of the dialog.
pub(super) struct Line {
    /// The column as the drawing held it when the dialog opened, which OK compares the draft with.
    pub(super) was: Column,
    /// The place it had then.
    pub(super) place: usize,
    pub(super) name: String,
    pub(super) visible: bool,
    /// The width as typed.
    pub(super) width: String,
    /// What Types and Units shows of the column when it is first opened, and what its OK gave.
    pub(super) shown: Typing,
    pub(super) typing: Option<Typing>,
}

impl Line {
    pub(super) fn of(column: &Column, place: usize, drawing_language: &str, first_currency: &str) -> Line {
        Line {
            was: column.clone(),
            place,
            name: column.display_name.to_string(),
            visible: column.visible,
            width: column.width.to_string(),
            shown: Typing::of(column, drawing_language, first_currency),
            typing: None,
        }
    }

    pub(super) fn renamed(&self) -> bool {
        self.name != *self.was.display_name
    }

    /// Whether the width box holds another text than the column's width: a width a file gave, in range or not, is left as it is.
    pub(super) fn width_changed(&self) -> bool {
        self.width.trim() != self.was.width.to_string()
    }

    /// The width typed, when it is one a column takes. A thousands comma is taken.
    pub(super) fn width_typed(&self) -> Option<u32> {
        let digits: String = self.width.trim().chars().filter(|c| *c != ',').collect();
        digits.parse().ok().filter(|w| (MIN_COLUMN_WIDTH..=MAX_COLUMN_WIDTH).contains(w))
    }
}
