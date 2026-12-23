//! The field rows a VSDX file is given (`docs/commands/clipboard.md` "Field rows in a VSDX save"):
//! a save to a VSDX type gives a field row of an
//! `.odg`, or of a file of DiaCraft's own that lacks them, the `Type`, the `Format` and the unit, which a program that reads the file needs (an empty
//! `Format` shows nothing, and a text or a date with no `U` is a number it cannot read).
//!
//! Only what is empty or missing is given, and a row that inherits takes its `Type` and its `Format` from its master's row. In a drawing whose units
//! are not DiaCraft's to state (`diacraft_doc::units_are_ours_to_state`: the package of another program) no row is given anything. It is the copy the
//! writer is given that changes, never the drawing the person has (a save that adopts the model the file reads as, `super::adopts_by_working_file`,
//! gives the drawing the rows).

use std::sync::Arc;

use diacraft_doc::{Cell, CellName, Document, FormulaSlot, Reading, Row, Shape, Value};

use super::hold::rewrite_shapes;
use crate::draw::fields::{Kind, default_format, prop_kind};
use crate::draw::shapedata::date_text;

/// The `FIELDPICTURE` code of the picture of a time that shows no date (`h:mm tt`).
const TIME_PICTURE: u32 = 35;

/// The times a drawing holds, as the dates a field of the date and time reads as when its own text does not say one: `YYYY-MM-DDThh:mm:ss`.
struct Times {
    own: Option<String>,
}

impl Times {
    /// The modification time of the drawing, else its creation time, in the form a date cell holds.
    fn of(doc: &Document) -> Times {
        let canon = |text: &Option<Arc<str>>| {
            let serial = diacraft_calc::iso_to_serial(text.as_deref()?)?;
            diacraft_calc::serial_to_iso(serial)
        };
        Times { own: canon(&doc.props.modified).or_else(|| canon(&doc.props.created)) }
    }
}

/// The kind a formula that gives a field's value says it is, for a row that holds no `Type` of its own: the page number and the page count (and an object's `ID`) are numbers, the dates a document
/// holds and `NOW()` are dates, and any other is a text.
fn kind_of_formula(source: &str) -> Kind {
    match source.trim().to_ascii_uppercase().as_str() {
        "PAGENUMBER()" | "PAGECOUNT()" | "ID()" => Kind::Number,
        "NOW()" | "DOCCREATION()" | "DOCLASTEDIT()" | "DOCLASTSAVE()" | "DOCLASTPRINT()" => Kind::Date,
        _ => Kind::Text,
    }
}

/// Whether the text a date field shows is a time and no date (`3:28 PM`, `15:28:03`): it has a clock and no mark of a day.
fn time_only(shown: &str) -> bool {
    let shown = shown.trim();
    shown.contains(':') && !shown.contains(['/', '-', '.', ',']) && date_text(shown).is_none()
}

/// The date a field's text says, as `YYYY-MM-DDThh:mm:ss`: the text read as a date of the forms DiaCraft reads (`draw::shapedata`),
/// or, for a time or a date in another language, the drawing's own time (its modification time, then its creation time: a saved `NOW()` is the moment
/// of the save), so that the rows are the same whenever the save is made. `None` for a drawing that holds neither: the row keeps its text.
fn date_of(shown: &str, times: &Times) -> Option<String> {
    let read = date_text(shown).and_then(|iso| diacraft_calc::iso_to_serial(&iso)).and_then(diacraft_calc::serial_to_iso);
    read.or_else(|| times.own.clone())
}

/// Whether the cell is a constant that holds no text: no formula and no value or a value of white space (a picture of one's own that is empty).
fn is_blank_constant(cell: &Cell) -> bool {
    matches!(cell.formula, FormulaSlot::Absent) && cell.value.as_ref().is_none_or(|v| v.text().trim().is_empty())
}

/// The number the cell `name` of the row holds.
fn number_of(row: &Row, name: &str) -> Option<f64> {
    row.cells.get(name).and_then(|c| c.value.as_ref()).and_then(Value::number)
}

/// The row given what it lacks. → the row, when it changed. `inherits`: the shape takes rows from a master's shape, whose row gives the `Type` and
/// the `Format`, so the row is given only the unit of a text its cell caches.
fn fitted_row(row: &Row, inherits: bool, times: &Times) -> Option<Row> {
    if row.del {
        return None;
    }
    let mut out = row.clone();
    let mut changed = false;
    let value = row.cells.get("Value");
    let formula = value.filter(|c| c.owns_formula()).and_then(|c| c.formula.text());
    // The kind: the row's own `Type`, else the formula's.
    let type_given = number_of(row, "Type");
    let kind = match type_given {
        Some(_) => prop_kind(type_given),
        None => formula.map_or(Kind::Text, kind_of_formula),
    };
    let shown = value.and_then(|c| c.value.as_ref()).map_or("", Value::text);
    // The `Type`, where nothing else gives it.
    if type_given.is_none() && !inherits && !row.cells.contains_key("Type") {
        let type_cell = Cell::constant(Value::from_text(&kind.type_cell().to_string()));
        changed |= out.put_cell(&CellName::new("Type"), type_cell).is_ok();
    }
    // The picture of the field's kind where there is none: an empty one of the row's own, or none where no master gives one.
    let picture = || {
        if kind == Kind::Date && time_only(shown) { diacraft_calc::field_picture(TIME_PICTURE) } else { default_format(kind).to_owned() }
    };
    match row.cells.get("Format") {
        Some(cell) if is_blank_constant(cell) => {
            let made = Cell::constant(Value::from_text(&picture())).with_unit("STR");
            changed |= out.put_cell(&CellName::new("Format"), made).is_ok();
        }
        None if !inherits => {
            let made = Cell::constant(Value::from_text(&picture())).with_unit("STR");
            changed |= out.put_cell(&CellName::new("Format"), made).is_ok();
        }
        _ => {}
    }
    // The value: a date says it is one, a text says it is a string.
    if let Some(cell) = out.cells.get_mut("Value") {
        let has_unit = cell.unit.as_deref().is_some_and(|u| !u.trim().is_empty());
        if kind == Kind::Date && !has_unit && cell.value.as_ref().is_some_and(|v| v.reading() == Reading::Text) {
            if let Some(iso) = date_of(shown, times) {
                cell.value = Some(Value::from_text(&iso));
                cell.unit = Some(Arc::from("DATE"));
                changed = true;
            }
        } else if kind == Kind::Text && type_given.is_none() && !inherits && !has_unit && cell.value.is_some() {
            // A row of the `.odg` reader that shows a text (a file name): a string whatever it reads as, an empty one too.
            cell.unit = Some(Arc::from("STR"));
            changed = true;
        } else {
            changed |= cell.fit_string_unit(Some("Field"), "Value");
        }
    }
    changed.then_some(out)
}

/// The shape with the rows of its `Field` section given what they lack. → the copy, when a row changed.
fn fitted(shape: &Shape, times: &Times) -> Option<Shape> {
    let inherits = shape.master.is_some() || shape.master_shape.is_some();
    let at = shape.sheet.sections.iter().position(|s| s.name.as_str() == "Field")?;
    let section = shape.sheet.sections.get(at)?;
    let made: Vec<(usize, Row)> = section.rows.iter().enumerate().filter_map(|(i, row)| fitted_row(row, inherits, times).map(|r| (i, r))).collect();
    if made.is_empty() {
        return None;
    }
    let mut own = Shape::clone(shape);
    let sheet = Arc::make_mut(&mut own.sheet);
    let section = Arc::make_mut(sheet.sections.get_mut(at)?);
    for (i, row) in made {
        *section.rows.get_mut(i)? = Arc::new(row);
    }
    Some(own)
}

/// The drawing with every field row of a page or a master given what a VSDX file needs of it, and how many shapes were; `None` when none is (and then the count is 0). **Only in a drawing whose
/// units are DiaCraft's to state**: another program's rows are its own and are left whole, with no `Type`, `Format` or unit given them. The copy shares everything it does not change.
pub(crate) fn fit(doc: &Document, steps: &mut u64) -> Result<(u64, Option<Document>), &'static str> {
    if !diacraft_doc::units_are_ours_to_state(doc) {
        return Ok((0, None));
    }
    let times = Times::of(doc);
    let mut count = 0u64;
    let mut change = |shape: &Shape| {
        let own = fitted(shape, &times);
        // (The count is of the shapes whose rows changed: a shape of a few rows is one.)
        count = count.saturating_add(u64::from(own.is_some()));
        own
    };
    let with = rewrite_shapes(doc, true, &mut change, steps)?;
    Ok((count, with))
}

#[cfg(test)]
#[path = "../../../../../unit-tests/crates/engine/src/io/across/fields/tests.rs"]
mod tests;
