//! The unit of a text a cell holds: `STR`.
//!
//! **A text in `V` carries `U="STR"`.** A program that takes the `U` to say what `V` is reads a text with no unit as a number it cannot read: the
//! Shape Data of a position then shows `0 0` for a name and a title. The unit belongs to the cell that holds the value, so **a cell an instance holds of
//! its own (`F="Inh"` and a cached result) says it too**. By the catalogue ([`cell_info`]), a cell of a text kind ([`ValueKind::Text`]) holds a text
//! whatever it reads as (`0001` is a sort key), the empty one too, and a cell of any value (`vAny`) holds one when its `V` reads as one: a number, an
//! empty value and a colour (`#RRGGBB`) need no unit. A cell that says a unit is never changed, and a cell with no value is not a text. A save into a
//! file gives the unit only to a text the file does not hold, and a writer from the model only in a drawing whose units are DiaCraft's to state
//! ([`units_are_ours_to_state`]).

use std::sync::Arc;

use crate::catalogue::cell_info;
use crate::data::alt_text::STRING_UNIT;
use crate::parts::document::Document;
use crate::parts::shape::{MAX_SHAPE_DEPTH, Shape};
use crate::sheet::cell::Cell;
use crate::sheet::root_text::came_from_a_vsdx_package;
use crate::sheet::value::{Reading, ValueKind};
use crate::sheet::{Row, Sheet};

/// The sections whose `vAny` cells hold what a person typed: a text in them is a string.
const ANY_VALUE_SECTIONS: [&str; 4] = ["Property", "User", "Field", "Scratch"];

/// The cell that is `vAny` and is not a value: `EditMode` of a field row (kept as the file has it).
const NOT_A_VALUE: &str = "EditMode";

/// The sections whose `Value` cell has no `Type` beside it in its row to say it holds a text: the unit alone says so.
const UNTYPED_VALUE_SECTIONS: [&str; 2] = ["User", "Field"];

/// The cell of those rows that holds the value.
const VALUE_CELL: &str = "Value";

impl Cell {
    /// Whether this cell, `name` directly under a sheet when `section` is `None` and inside a row of the section `section` otherwise, holds a text and says no unit, where a text
    /// carries `STR` (see the `string_unit` module).
    #[must_use]
    pub fn lacks_string_unit(&self, section: Option<&str>, name: &str) -> bool {
        if self.unit.as_deref().is_some_and(|u| !u.trim().is_empty()) {
            return false;
        }
        let Some(value) = &self.value else { return false };
        match cell_info(section, name).kind {
            ValueKind::Text => !matches!(value.reading(), Reading::Themed | Reading::Infinite { .. }),
            ValueKind::Days => {
                section.is_some_and(|s| ANY_VALUE_SECTIONS.contains(&s))
                    && name != NOT_A_VALUE
                    && value.reading() == Reading::Text
                    && !is_colour(value.text())
            }
            _ => false,
        }
    }

    /// Whether this cell is **the `Value` of a `User` or a `Field` row** that [lacks](Cell::lacks_string_unit) `STR`: the cells whose unit alone
    /// tells the application that the value is a text. A text of a text kind and the `Value` of a `Property` row are not these, and neither is the
    /// `Value` of a row whose own `Type` says it is no string (`row`, the row the cell is in, when the caller has it: a date field's cached value is
    /// a date's).
    ///
    /// These are the cells that **pass through** a writer as they are held, and that a pass gives the unit to
    /// (`Sheet::fit_untyped_string_units_beyond`). The application warns of such a cell once for each ("an element in this file contains data that is
    /// invalid or inappropriate for the expected type of data"), since no `Type` cell in its row says it is a string. A text the files hold in the
    /// `Value` of a `User` or `Field` row says `STR` ("A top-level string result holds `U` `STR` in
    /// `Field.Value`, `Prop.Value` and `User.Value`"). A `Property` row's `Value` is typed by its row's `Type` (104,655 string rows of the sample
    /// files say no unit), and the cells of a text kind carry none in the files of the program that opens
    /// them (`Prop.Format`, `User.Prompt`, `Hyperlink.SubAddress`), so a file that came from another program is not changed in them. **A
    /// `Field` row whose `Type` cell says the value is no string** (a date, a number, a duration, a currency, a list item: `Type` other than 0) is
    /// typed by it, as a `Property` row is: the field rows of the files hold `U` `DATE` and a date as text,
    /// so its cached value is its type's to say and is left as it is.
    #[must_use]
    pub fn lacks_untyped_string_unit(&self, section: Option<&str>, name: &str, row: Option<&Row>) -> bool {
        name == VALUE_CELL
            && section.is_some_and(|s| UNTYPED_VALUE_SECTIONS.contains(&s))
            && !row.is_some_and(row_is_typed_not_a_string)
            && self.lacks_string_unit(section, name)
    }

    /// Gives the cell `STR` when it [lacks](Cell::lacks_string_unit) it. → whether it did.
    pub fn fit_string_unit(&mut self, section: Option<&str>, name: &str) -> bool {
        let lacks = self.lacks_string_unit(section, name);
        if lacks {
            self.unit = Some(Arc::from(STRING_UNIT));
        }
        lacks
    }
}

impl Sheet {
    /// Whether any cell of the sheet is the `Value` of a `User` or `Field` row that [lacks](Cell::lacks_untyped_string_unit) `STR` (the read-only
    /// pass of [`Sheet::fit_untyped_string_units_beyond`] with nothing held).
    #[must_use]
    pub fn lacks_untyped_string_units(&self) -> bool {
        sheet_lacks_with(self, lacks_untyped)
    }

    /// Gives every cell of the sheet that [lacks](Cell::lacks_string_unit) `STR`: the cells under the sheet and under its sections, and those of the rows. → whether any cell was given it.
    /// A section and a row that need nothing stay the very allocations they were (a model shares what an edit did not change).
    pub fn fit_string_units(&mut self) -> bool {
        self.fit_with(lacks_any)
    }

    /// Gives `see` the section and the text of each cell that is the `Value` of a `User` or `Field` row and [lacks](Cell::lacks_untyped_string_unit) `STR`.
    pub fn each_unitless_text<'a>(&'a self, mut see: impl FnMut(&'a str, &'a str)) {
        for section in &self.sections {
            let key = section.name.as_str();
            let under = section.cells.iter().map(|(name, cell)| (name, cell, None));
            let in_rows = section.rows.iter().flat_map(|row| row.cells.iter().map(move |(name, cell)| (name, cell, Some(&**row))));
            for (name, cell, row) in under.chain(in_rows) {
                if cell.lacks_untyped_string_unit(Some(key), name.as_str(), row)
                    && let Some(value) = &cell.value
                {
                    see(key, value.text());
                }
            }
        }
    }

    /// [`Sheet::lacks_untyped_string_units`], leaving out the texts `held` says (by section and text) are to stay as they are.
    #[must_use]
    pub fn lacks_untyped_string_units_beyond(&self, held: impl Fn(&str, &str) -> bool) -> bool {
        sheet_lacks_with(self, |cell, section, name, row| lacks_untyped(cell, section, name, row) && !is_held(cell, section, &held))
    }

    /// Gives `STR` to every cell of the sheet that is the `Value` of a `User` or `Field` row and [lacks](Cell::lacks_untyped_string_unit) it, leaving
    /// out the texts `held` says (by section and text) are to stay as they are. → whether any cell was given the unit.
    pub fn fit_untyped_string_units_beyond(&mut self, held: impl Fn(&str, &str) -> bool) -> bool {
        self.fit_with(|cell, section, name, row| lacks_untyped(cell, section, name, row) && !is_held(cell, section, &held))
    }

    fn fit_with(&mut self, lacks: impl Fn(&Cell, Option<&str>, &str, Option<&Row>) -> bool) -> bool {
        let mut any = false;
        for (name, cell) in &mut self.cells {
            if lacks(cell, None, name.as_str(), None) {
                any |= cell.fit_string_unit(None, name.as_str());
            }
        }
        for section in &mut self.sections {
            let key = section.name.as_str();
            let needs = section.cells.iter().any(|(name, cell)| lacks(cell, Some(key), name.as_str(), None))
                || section.rows.iter().any(|row| row.cells.iter().any(|(name, cell)| lacks(cell, Some(key), name.as_str(), Some(row))));
            if !needs {
                continue;
            }
            let section = Arc::make_mut(section);
            let key = section.name.as_str().to_owned();
            for (name, cell) in &mut section.cells {
                if lacks(cell, Some(&key), name.as_str(), None) {
                    any |= cell.fit_string_unit(Some(&key), name.as_str());
                }
            }
            for row in section.rows.iter_mut() {
                // The cells that lack it are found before the row is copied, since the test reads the row (its `Type`) and the copy is what changes.
                let lacking: Vec<_> =
                    row.cells.iter().filter(|(name, cell)| lacks(cell, Some(&key), name.as_str(), Some(row))).map(|(name, _)| name.clone()).collect();
                if lacking.is_empty() {
                    continue;
                }
                let own = Arc::make_mut(row);
                for name in lacking {
                    if let Some(cell) = own.cells.get_mut(&name) {
                        any |= cell.fit_string_unit(Some(&key), name.as_str());
                    }
                }
            }
        }
        any
    }
}

impl Shape {
    /// [`Sheet::fit_string_units`] for the shape and every member of it, to [`MAX_SHAPE_DEPTH`] levels. → whether any cell was given the unit. A shape and a member that need nothing stay
    /// the very allocations they were.
    pub fn fit_string_units(&mut self) -> bool {
        self.fit_string_units_at(0)
    }

    fn fit_string_units_at(&mut self, depth: usize) -> bool {
        let mut any = false;
        if sheet_lacks_with(&self.sheet, lacks_any) {
            any |= Arc::make_mut(&mut self.sheet).fit_string_units();
        }
        if depth >= MAX_SHAPE_DEPTH {
            return any;
        }
        for at in 0..self.children.len() {
            if self.children.get(at).is_some_and(|member| shape_lacks(member, depth + 1))
                && let Some(member) = self.children.get_mut(at)
            {
                any |= Arc::make_mut(member).fit_string_units_at(depth + 1);
            }
        }
        any
    }
}

// What says whether a cell lacks the unit is given its section (`None` under a sheet), its name and the row it is in (`None` when it is in none): [`Cell::lacks_string_unit`] for every cell of a
// text, [`Cell::lacks_untyped_string_unit`] for the cells a unit alone tells the application how to read.
fn lacks_any(cell: &Cell, section: Option<&str>, name: &str, _row: Option<&Row>) -> bool {
    cell.lacks_string_unit(section, name)
}

fn lacks_untyped(cell: &Cell, section: Option<&str>, name: &str, row: Option<&Row>) -> bool {
    cell.lacks_untyped_string_unit(section, name, row)
}

/// Whether the row's own `Type` cell says its value is no string: a number other than 0 (`Type` 0 is a string; a row with none, or one whose `Type` is no number, says nothing).
fn row_is_typed_not_a_string(row: &Row) -> bool {
    row.cells.get("Type").and_then(|cell| cell.value.as_ref()).and_then(|value| value.number()).is_some_and(|n| n != 0.0)
}

/// Whether the units of the text a VSDX file holds are **DiaCraft's to state** when `doc` is written from the model: the drawing came from no VSDX package (a new one, one read
/// from an `.odg`, one read from a `.diacraft` file that holds no VSDX package: [`came_from_a_vsdx_package`]), or came from one whose extended properties name DiaCraft (`VsdxHeld::names_diacraft`:
/// a file DiaCraft wrote or has saved, or a template of DiaCraft's own). **A drawing that came from the package of another program holds that program's cells**, which a writer says as they were read on
/// every save from the model, as a save into the file does: the text of its `User` and `Field` rows that says no unit is no cell to be given one. A package that names no program is another program's.
#[must_use]
pub fn units_are_ours_to_state(doc: &Document) -> bool {
    !came_from_a_vsdx_package(doc) || doc.vsdx.as_deref().is_some_and(|held| held.names_diacraft())
}

/// Whether `text` is a colour in the form a cell holds one: `#` and six hexadecimal digits.
fn is_colour(text: &str) -> bool {
    text.strip_prefix('#').is_some_and(|hex| hex.len() == 6 && hex.bytes().all(|b| b.is_ascii_hexdigit()))
}

/// Whether the shape or a member of it holds a cell that lacks the unit (a read-only pass, so that a shape that needs nothing is not copied).
fn shape_lacks(shape: &Shape, depth: usize) -> bool {
    sheet_lacks_with(&shape.sheet, lacks_any) || (depth < MAX_SHAPE_DEPTH && shape.children.iter().any(|member| shape_lacks(member, depth + 1)))
}

/// Whether `held` says the text of `cell`, in the section `section`, is to stay as it is.
fn is_held(cell: &Cell, section: Option<&str>, held: &impl Fn(&str, &str) -> bool) -> bool {
    section.zip(cell.value.as_ref()).is_some_and(|(section, value)| held(section, value.text()))
}

/// Whether the sheet holds a cell that `lacks` says lacks the unit, under it, under a section or in a row.
fn sheet_lacks_with(sheet: &Sheet, lacks: impl Fn(&Cell, Option<&str>, &str, Option<&Row>) -> bool) -> bool {
    sheet.cells.iter().any(|(name, cell)| lacks(cell, None, name.as_str(), None))
        || sheet.sections.iter().any(|section| {
            let key = section.name.as_str();
            section.cells.iter().any(|(name, cell)| lacks(cell, Some(key), name.as_str(), None))
                || section.rows.iter().any(|row| row.cells.iter().any(|(name, cell)| lacks(cell, Some(key), name.as_str(), Some(row))))
        })
}

#[cfg(test)]
#[path = "../../../../unit-tests/crates/doc/src/sheet/string_unit/tests.rs"]
mod tests;
