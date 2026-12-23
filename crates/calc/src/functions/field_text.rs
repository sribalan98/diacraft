//! The text a field shows: the result of the `Value` cell of a `Field` row, put through the row's
//! `Format` picture, which `FORMAT` reads too.
//!
//! [`field_text`] gives it, with the project rules for what the specs leave open, and a field whose value is a colour shows the
//! number that names it ([`colour_as_number`]).
//!
//! **A text a shape inherits from its master** shows, in each field, the shape's own
//! `Field` row of that `IX`, not the characters stored in the master's `fld`. [`inherited_parts`] is **the one reader of such a text** (project rule
//!): the renderer, the engine's text readers (the editors, Find, copy as text, `text.update_fields`) and the text measure read it, and it reads what
//! was saved, as a viewer does.

use std::borrow::Cow;
use std::collections::HashMap;
use std::sync::Arc;

use diacraft_color::{FIXED_PALETTE, Rgba};
use diacraft_doc::{CellAddr, Document, Resolver, RowKey, ShapeRef, SheetRef, Source, Text, TextPart};
use diacraft_units::{Quantity, Unit};
use jiff::SignedDuration;
use jiff::civil::DateTime;

use crate::eval::values::store::{datetime_to_serial, decode, serial_to_iso};
use crate::eval::values::strnum::format_number;
use crate::eval::values::value::Value;
use crate::eval::{Clock, EvalCtx};
use crate::functions::picture::{self, Cast, Locale, May, Subject};
use crate::rules::{MAX_TEXT_BYTES, UNITS_PER_STEP};

/// The most distinct fields of one inherited text that [`inherited_parts`] works out for a shape (as many as a shape holds, the engine's `MAX_FIELDS`): a field past them
/// shows the master's characters.
pub(crate) const MAX_INHERITED_FIELDS: usize = 1_024;

/// The `Type` of a date field.
const DATE_TYPE: f64 = 5.0;

/// What a reader of cells works out for a cell it asks of: the cell's value when the reader works it out on its shape in place of reading it as saved
/// (`Evaluator::needs_working_out`), and `None` when it reads the cell as saved. The text a field shows is read through one (`saved_field_text_with`).
pub type Worker<'w> = &'w mut dyn FnMut(&SheetRef, &CellAddr) -> Option<Value>;

/// The text `value` shows through the picture `picture` (a `Field` row's `Format`), in the marks of the language `language` (`en-US` when `None`); `None` when it is no text this can say.
/// The specs say only that `Format` turns the value into text, so these are project rules. An empty picture leaves a text as it is and a number as plain digits
/// (the form). A date or a duration with no picture is `None`, and the caller keeps the text the field shows, since no document says what
/// the default picture of a date is. A length whose cell names no unit shows in inches. An error, a colour, a point or an unsupported
/// function's value has no text.
pub fn field_text(value: &Value, picture: &str, language: Option<&str>) -> Option<String> {
    field_text_if(value, picture, language, &mut |_| true)
}

/// [`field_text`] for a reader that takes a text of `most` bytes: `None` for a longer one, which is not built. A reader of many fields gives each what is left of one text.
pub fn field_text_within(value: &Value, picture: &str, language: Option<&str>, most: usize) -> Option<String> {
    field_text_if(value, picture, language, &mut |bytes| bytes <= most)
}

/// [`field_text`] that asks `may`, with the size of the text, before it builds it.
fn field_text_if(value: &Value, picture: &str, language: Option<&str>, may: May<'_>) -> Option<String> {
    let subject = match value {
        Value::Text(text) => Subject::Text(text.to_string()),
        Value::Number(q) if q.unit == Unit::Date => Subject::Date(q.stored),
        // A length in the drawing's default unit (a cell that no `U` says the unit of) shows in inches, which is what the drawing unit is (ours).
        Value::Number(q) if q.unit == Unit::DrawingDefault => Subject::Number(Quantity::new(q.stored, Unit::Inch)),
        Value::Number(q) => Subject::Number(*q),
        Value::Currency { amount, .. } => Subject::Number(Quantity::new(*amount, Unit::Unitless)),
        _ => return None,
    };
    let picture = picture.trim();
    if picture.is_empty() {
        let shown = match subject {
            Subject::Text(text) => text,
            Subject::Number(q) => format_number(q.stored),
            Subject::Date(_) => return None,
        };
        return may(shown.len()).then_some(shown);
    }
    let marks = language.map_or(Locale::EN_US, Locale::of_tag);
    picture::format(&subject, picture, Cast::NONE, marks, may).ok()
}

/// The value a field shows, for a row whose `Type` is `type_cell`: **a `Type` 5 (date) row whose value is a plain number with no unit is a date serial** (days since 1899-12-30),
/// and any other value is itself.
pub(crate) fn as_field_value(value: Value, type_cell: Option<f64>) -> Value {
    match value {
        Value::Number(q) if type_cell == Some(DATE_TYPE) && q.unit == Unit::Unitless => Value::date(q.stored),
        other => other,
    }
}

/// A field whose value is a colour shows the number that names the colour in the drawing: 0 to 23 for the fixed palette,
/// else the `IX` of the entry of the `Colors` list that holds it (the first, where more than one does). Any other value is itself, and so is a colour
/// that no number names, which has no text.
pub fn colour_as_number(doc: &Document, value: Value) -> Value {
    let Value::Color(rgb) = value else { return value };
    let same = |c: Rgba| (c.r, c.g, c.b) == (rgb.r, rgb.g, rgb.b);
    let fixed = FIXED_PALETTE.iter().position(|c| same(*c)).and_then(|n| u32::try_from(n).ok());
    // An entry of the list below 24 names nothing: those numbers are the fixed palette's.
    let held = || doc.colors.iter().find(|e| e.ix > 23 && Rgba::from_hex(&e.rgb).is_some_and(same)).map(|e| e.ix);
    fixed.or_else(held).map_or(Value::Color(rgb), |n| Value::num(f64::from(n)))
}

/// The address of cell `cell` of the `Field` row `ix`.
fn field_addr(ix: u32, cell: &str) -> CellAddr {
    CellAddr::in_row("Field", None, RowKey::Ix(ix), cell)
}

/// A cell's saved value, found by inheritance, as its `V` and `U` hold it, and whether the sheet asked holds it; `None` for a cell with no value saved on the way to it, and for
/// one whose last evaluation failed (`E`).
fn saved<'a>(res: &Resolver<'a>, sheet: &SheetRef, addr: &CellAddr) -> Option<(&'a str, Option<&'a str>, bool)> {
    let found = res.resolve(sheet, addr)?;
    let cell = found.value.cell?;
    if cell.error.is_some() {
        return None;
    }
    let held = cell.value.as_ref()?;
    Some((held.text(), cell.unit.as_deref(), found.value.source == Source::Local))
}

/// The text the field `ix` of a text that the shape `at` inherits from its master shows, in the marks of `language`: the shape's `Field` row of that `IX`, its
/// `Value` as saved through its `Format` ([`field_text`], `as_field_value`). `None` when the shape holds no cell of the row (the master's characters are its displayed form),
/// when no value is saved, and when the value has no text: the caller shows the master's characters.
pub fn saved_field_text(res: &Resolver<'_>, at: &ShapeRef, ix: u32, language: Option<&str>) -> Option<String> {
    saved_field_text_with(res, at, ix, language, &mut |_| true, &mut |_, _| None)
}

/// [`saved_field_text`] for a reader that takes a text of `most` bytes ([`field_text_within`]).
pub fn saved_field_text_within(res: &Resolver<'_>, at: &ShapeRef, ix: u32, language: Option<&str>, most: usize) -> Option<String> {
    saved_field_text_with(res, at, ix, language, &mut |bytes| bytes <= most, &mut |_, _| None)
}

/// [`saved_field_text`] for a reader that **works the cells out that follow a call that answers for the shape**: where `worked` gives the
/// value of the row's `Value` cell, that value is the shape's own answer, as a value the shape holds is, and not the master's cache.
pub(crate) fn saved_field_text_with(
    res: &Resolver<'_>,
    at: &ShapeRef,
    ix: u32,
    language: Option<&str>,
    may: May<'_>,
    worked: Worker<'_>,
) -> Option<String> {
    let sheet = SheetRef::Shape(at.clone());
    let value_addr = field_addr(ix, "Value");
    let (value, own_value) = match worked(&sheet, &value_addr) {
        Some(answer) => (answer, true),
        None => {
            let (value, unit, own_value) = saved(res, &sheet, &value_addr)?;
            (decode(value, unit, None), own_value)
        }
    };
    let format = saved(res, &sheet, &field_addr(ix, "Format"));
    let kind = saved(res, &sheet, &field_addr(ix, "Type"));
    if !(own_value || format.is_some_and(|f| f.2) || kind.is_some_and(|k| k.2)) {
        return None;
    }
    // The picture is the text `Format` holds: one that looks like a number (`0.0`) is a picture, and no number.
    let picture = format.map_or("", |f| f.0);
    let type_cell = kind.and_then(|k| crate::eval::values::strnum::parse_decimal(k.0));
    let held = colour_as_number(res.document(), as_field_value(value, type_cell));
    field_text_if(&held, picture, language, may)
}

/// **The parts of a master's text as the shape `at` that inherits them shows them**: each field shows the shape's own row ([`saved_field_text`]), and the
/// master's stored characters where that gives none. The language is the drawing's. Borrowed when no field shows other characters; at most `MAX_INHERITED_FIELDS` distinct
/// fields are worked out, each once however often the text names it. It reads what was saved, as a viewer does: the row's `Value` found by inheritance (the
/// instance's own row merged over the master's) through the row's `Format`, a `Type` 5 row's plain number as a date serial. A row the shape does not
/// hold is the master's, and the master's stored characters stand, as they do for a value that has no text.
///
/// The whole text takes at most `MAX_TEXT_BYTES`: a field that would take it past that is not built, and shows the master's characters (a few pictures can
/// grow a value many times over, and a text holds a thousand fields).
pub fn inherited_parts<'p>(res: &Resolver<'_>, at: &ShapeRef, parts: &'p [TextPart]) -> Cow<'p, [TextPart]> {
    inherited_parts_with(res, at, parts, MAX_TEXT_BYTES, &mut |_| true, &mut |_, _| None)
}

/// [`inherited_parts`] for a reader that takes at most `most` bytes for the whole text, that `pay`s for the bytes of each field before they are built (`false`
/// where it cannot), and that works out the cells a field's value follows ([`saved_field_text_with`]).
pub(crate) fn inherited_parts_with<'p>(
    res: &Resolver<'_>,
    at: &ShapeRef,
    parts: &'p [TextPart],
    most: usize,
    pay: May<'_>,
    worked: Worker<'_>,
) -> Cow<'p, [TextPart]> {
    if !parts.iter().any(|p| matches!(p, TextPart::Fld { .. })) {
        return Cow::Borrowed(parts);
    }
    let language = res.document().props.language.clone();
    let mut done: HashMap<u32, Option<Arc<str>>> = HashMap::new();
    let mut out: Option<Vec<TextPart>> = None;
    // The bytes of the whole text not yet taken.
    let mut left = most;
    for (n, part) in parts.iter().enumerate() {
        let (ix, text) = match part {
            TextPart::Fld { ix, text } => (ix, text),
            TextPart::Chars(s) => {
                left = left.saturating_sub(s.len());
                continue;
            }
            _ => continue,
        };
        let shown = match done.get(ix) {
            Some(known) => known.clone(),
            None if done.len() < MAX_INHERITED_FIELDS && left > 0 => {
                let may = &mut |bytes: usize| bytes <= left && pay(bytes);
                let made = saved_field_text_with(res, at, *ix, language.as_deref(), may, &mut *worked).map(Arc::<str>::from);
                done.insert(*ix, made.clone());
                made
            }
            None => None,
        };
        // A field named again is built once and takes its bytes each time.
        let shown = shown.filter(|s| s.len() <= left);
        left = left.saturating_sub(shown.as_deref().unwrap_or(text).len());
        let Some(shown) = shown.filter(|s| s.as_ref() != text.as_ref()) else { continue };
        let parts_out = out.get_or_insert_with(|| parts.to_vec());
        if let Some(TextPart::Fld { text: slot, .. }) = parts_out.get_mut(n) {
            *slot = shown;
        }
    }
    out.map_or(Cow::Borrowed(parts), Cow::Owned)
}

/// [`inherited_parts`] for the whole `Text` of a master that the shape `at` shows: the master's own `Text` when no field shows other characters, and otherwise one made for the shape,
/// with the master's ODF data.
pub fn inherited_text(res: &Resolver<'_>, at: &ShapeRef, master: &Arc<Text>) -> Arc<Text> {
    inherited_text_built(res, at, master, MAX_TEXT_BYTES, &mut |_| true, &mut |_, _| None)
}

/// [`inherited_text`] for a text measure: the bytes of each field are charged to `ctx` before they are built, 64 to a step. With no steps left a field is not built, and the charge of the
/// characters ends the measure.
pub(crate) fn inherited_text_charged(res: &Resolver<'_>, ctx: &mut EvalCtx, at: &ShapeRef, master: &Arc<Text>) -> Arc<Text> {
    let pay = &mut |bytes: usize| ctx.take_steps((bytes / UNITS_PER_STEP) as u64 + 1);
    inherited_text_built(res, at, master, MAX_TEXT_BYTES, pay, &mut |_, _| None)
}

/// [`inherited_text`] for a reader that takes at most `most` bytes for the whole text, through a reader that works out the cells a field's value follows
/// (`saved_field_text_with`).
pub fn inherited_text_with(res: &Resolver<'_>, at: &ShapeRef, master: &Arc<Text>, most: usize, worked: Worker<'_>) -> Arc<Text> {
    inherited_text_built(res, at, master, most, &mut |_| true, worked)
}

/// [`inherited_text_with`] for a reader that also `pay`s for the bytes of each field before they are built.
pub(crate) fn inherited_text_built(
    res: &Resolver<'_>,
    at: &ShapeRef,
    master: &Arc<Text>,
    most: usize,
    pay: May<'_>,
    worked: Worker<'_>,
) -> Arc<Text> {
    match inherited_parts_with(res, at, &master.parts, most, pay, worked) {
        Cow::Borrowed(_) => Arc::clone(master),
        Cow::Owned(parts) => Arc::new(Text { parts, ext: master.ext.clone() }),
    }
}

/// What `FIELDPICTURE(code)` gives: the text a `Format` cell holds for a field picture code. Empty for a code that names none.
pub fn field_picture(code: u32) -> String {
    picture::field_picture(code)
}

/// The date and time of `unix_seconds` (since 1970, UTC) on the UTC calendar; `None` past the years the calendar holds.
fn utc_datetime(unix_seconds: i64) -> Option<DateTime> {
    let at = jiff::Timestamp::from_second(unix_seconds).ok()?;
    Some(jiff::tz::TimeZone::UTC.to_datetime(at))
}

/// The clock of a wall time given as seconds since 1970 (UTC) and the machine's offset from UTC in seconds: what `NOW()` reads. `now` is `None` past the years the calendar holds.
pub fn clock_at(unix_seconds: i64, utc_offset_seconds: i32) -> Clock {
    let now = utc_datetime(unix_seconds).and_then(|dt| dt.checked_add(SignedDuration::from_secs(i64::from(utc_offset_seconds))).ok());
    Clock { now, utc_offset_seconds }
}

/// `unix_seconds` as the `YYYY-MM-DDThh:mm:ssZ` text the core properties hold their dates in (`created`, `modified`, `lastPrinted`); `None` past the years the calendar holds.
pub fn utc_iso(unix_seconds: i64) -> Option<String> {
    let iso = serial_to_iso(datetime_to_serial(utc_datetime(unix_seconds)?))?;
    Some(format!("{iso}Z"))
}

#[cfg(test)]
#[path = "../../../../unit-tests/crates/calc/src/functions/field_text/tests.rs"]
mod tests;
