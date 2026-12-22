//! The Shape Data of a shape: Data, Show/Hide, Shape Data Window and the Define Shape Data dialog.
//! The rules are in `docs/commands/data.md` "Shape Data".
//!
//! A field is a `Property` row (`Prop.<name>`) with `Label`, `Prompt`, `Type`, `Format`, `Value`, `SortKey`, `Invisible`, `Verify` (the Ask on drop
//! box), `LangID` and `Calendar`; a shape takes its master's rows, and a value is a cell write (`settle_cells`).
//!
//! A shape of more than [`MAX_ROWS`] rows is refused before any is read, and one of more than [`MAX_FIELDS`] fields as a whole. The text a call reads
//! is charged to [`MAX_READ_BYTES`] and cut at [`MAX_TEXT_CHARS`] or [`MAX_VALUE_CHARS`]; a list has at most [`MAX_ITEMS`] items.

mod field;
mod kind;
mod linked_value;
mod listed;
mod plan;
mod queue;

pub use field::Field;
pub use kind::{Kind, type_number};
pub use listed::Listed;
pub use plan::{MAX_LANG_CHARS, MAX_NAME_CHARS, is_language_tag};

use std::collections::HashSet;
use std::sync::Arc;

use diacraft_calc::{Value as Calc, decode, encode, field_text, format_number, iso_to_serial, parse_decimal, read_quantity};
use diacraft_doc::{
    Cell, CellAddr, CellEdit, CellName, CellWrite, Document, FormulaSlot, Owner, Resolver, RowKey, SectionKey, Shape, ShapeRef, SheetRef, Value,
    WriteOrigin, WriteOutcome,
};
use diacraft_sort::SharedSort as _;
use diacraft_units::{Measure, Quantity, Unit, parse_unit};
pub(crate) use kind::whole;
pub(crate) use linked_value::LinkedValue;
use plan::Plan;
pub(crate) use plan::{free_name, is_hidden, name_of, writable};
use queue::Queue;

use crate::draw::worked::{RowView, Worked};
use crate::draw::{Problem, require_shape, require_shape_indexed};

/// The most fields one shape holds, listed or defined.
pub const MAX_FIELDS: usize = 512;
/// The most rows of a `Property` section a call reads: past it the call is refused, in words, and nothing is read.
pub const MAX_ROWS: usize = 4_096;
/// The longest a label, a prompt, a name or a sort key is, in characters.
pub const MAX_TEXT_CHARS: usize = 4_096;
/// The longest a value or a format (a list's items) is, in characters.
pub const MAX_VALUE_CHARS: usize = 32_768;
/// The most items a list holds.
pub const MAX_ITEMS: usize = 1_024;
/// The most bytes of text one call reads from a shape's fields.
pub const MAX_READ_BYTES: usize = 8 * 1024 * 1024;
/// The most values one `shapedata.set` takes.
pub const MAX_VALUES: usize = MAX_FIELDS;

/// The calendars, by the `Calendar` cell's number: MS-VSDX's table, which follows (Learn lists 0 to 9 and calls 3 the Taiwan Calendar and 7 the Saka Era).
pub const CALENDARS: [&str; 14] = [
    "Western",
    "Arabic Hijri",
    "Hebrew Lunar",
    "Chinese National",
    "Japanese Emperor",
    "Thai Buddhist",
    "Korean Danki",
    "Japanese Saka Era",
    "Transliterated English",
    "Transliterated French",
    "Gregorian US English",
    "Gregorian Middle East French",
    "Gregorian Arabic",
    "Um-al-Qura",
];

/// The name the Calendar box gives number 0, which MS-VSDX's table calls Western.
const GREGORIAN: &str = "Gregorian";

/// What a language must be, in the words of a refusal.
const LANG_WORDS: &str = "is not a language tag such as en-US: letters and digits apart at hyphens, the first part 2 to 8 letters and each other at most 8, at most 64 characters";
/// What a calendar must be, in the words of a refusal.
pub(crate) const CALENDAR_WORDS: &str = "a whole number from 0 to 13, as shapedata.types lists them (0 is Western)";

// ----------------------------------------------------------------------------------------------------------------------------------------------- reading what is typed

/// A value as a cell holds it: `V`, and `U` when the kind has one.
#[derive(Clone, Debug, PartialEq, Eq)]
struct Stored {
    v: String,
    u: Option<String>,
}

// ----------------------------------------------------------------------------------------------------------------------------------------------- what a call is given

/// What a field is given in a list: the cells it names. A field that names a `row` is that row and the cells it leaves out stay; a field with no `row` is a new row.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct FieldSpec {
    pub row: Option<String>,
    pub name: Option<String>,
    pub label: Option<String>,
    pub kind: Option<Kind>,
    pub format: Option<String>,
    pub value: Option<String>,
    pub prompt: Option<String>,
    pub sort_key: Option<String>,
    pub invisible: Option<bool>,
    pub ask: Option<bool>,
    /// A language tag ([`is_language_tag`]).
    pub lang_id: Option<String>,
    /// A calendar's number, 0 to 13 ([`CALENDARS`]).
    pub calendar: Option<u32>,
}

/// What a call made of the shape's fields, for the command's answer.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Applied {
    /// Whether anything changed.
    pub changed: bool,
    /// How many values were set (for `shapedata.set`).
    pub values: usize,
    /// What a change of type left as it was, in words.
    pub notes: Vec<String>,
}

/// What a field is to be after the call: the cells it will hold.
struct Final {
    field: Field,
    is_new: bool,
    /// The value the call writes, `None` to leave the cell as it is.
    value: Option<Stored>,
    /// Whether the call gave the value, and did not only read the one the field had again as a new type.
    given: bool,
}

/// A field as a list of fields makes it: the field, whether it is new, and the value the list writes into it as a cell holds it (`V` and `U`), `None` to leave the value as it was.
pub(crate) struct PlannedField {
    pub field: Field,
    pub is_new: bool,
    pub value: Option<(String, Option<String>)>,
}

// ----------------------------------------------------------------------------------------------------------------------------------------------- the fields linking writes

/// A row of a shape's `Property` section as linking sees it (`draw::data_linking`): what tells it apart and what a write of its value has to mind.
#[derive(Clone, Debug)]
pub(crate) struct SeenRow {
    pub name: String,
    pub label: String,
    /// The formula of the `Value` cell, when it has one.
    pub formula: Option<String>,
    /// Whether the `DataLinked` cell is on.
    pub linked: bool,
    pub invisible: bool,
    pub kind: Kind,
    /// What the field shows.
    pub shown: String,
}

/// A field linking makes: the row `row` with the cells it writes.
#[derive(Debug)]
pub(crate) struct NewField {
    pub row: String,
    pub label: String,
    pub kind: Kind,
    pub value: LinkedValue,
    pub calendar: u32,
}

/// What linking writes to one field of a shape.
#[derive(Debug)]
pub(crate) enum LinkWrite {
    /// A field linking makes.
    Make(NewField),
    /// A field the shape has takes the value of the column and is marked as linked. `formula` is its `Value` cell's: a guarded one keeps its value and `SETATREF` writes the cell it
    /// names.
    Fill { row: String, value: LinkedValue, formula: Option<String> },
    /// The heading of the column changed.
    Label { row: String, label: String },
    /// The type of the column changed.
    Type { row: String, kind: Kind },
}

/// The cells one write changes: what to write and where.
type Write = (SheetRef, CellWrite);

/// The units to put on the `Value` cells of a shape after a batch of writes, as `(row, unit)`.
type Units = Vec<(String, Option<String>)>;

impl Stored {
    fn of(v: impl Into<String>, u: Option<&str>) -> Stored {
        Stored { v: v.into(), u: u.map(str::to_owned) }
    }

    /// A field with no value: an empty text, a string's with `STR`, and a date's the plain 0 with no unit.
    fn clear(kind: Kind) -> Stored {
        match kind {
            Kind::Date => Stored::of("0", None),
            Kind::String | Kind::FixedList | Kind::VariableList => Stored::of("", Some("STR")),
            Kind::Number | Kind::Boolean | Kind::Duration | Kind::Currency => Stored::of("", None),
        }
    }

    fn encoded(value: &Calc, text: &str, what: &str) -> Result<Stored, String> {
        encode(value).map(|e| Stored { v: e.v, u: e.u }).ok_or_else(|| format!("{} is not {what}", q(text)))
    }
}

/// The name of calendar `code`, `None` for a number the table does not list.
pub fn calendar_name(code: u32) -> Option<&'static str> {
    CALENDARS.get(usize::try_from(code).ok()?).copied()
}

/// Whether a value is a date never set: a plain 0 with no unit. The serial 0 with `DATE` is a date that is set.
fn is_unset_date(kind: Kind, text: &str, unit: Option<&str>) -> bool {
    kind == Kind::Date && unit.is_none_or(|u| u.trim().is_empty()) && parse_decimal(text.trim()) == Some(0.0)
}

/// The calendars a date field's Calendar box offers (a project rule until the list of another language is read: the flip is that list): Gregorian, which writes
/// 0, for every language, and the calendar the field holds when it is another of the table (1 to 13), so that OK keeps it. A number past the table has no name to show, and the
/// field keeps it all the same. The whole table stays [`CALENDARS`].
pub fn offered_calendars(held: Option<u32>) -> Vec<(u32, &'static str)> {
    let mut offered = vec![(0, GREGORIAN)];
    if let Some(code) = held.filter(|code| *code != 0)
        && let Some(name) = calendar_name(code)
    {
        offered.push((code, name));
    }
    offered
}

/// `text` quoted for a refusal.
fn q(text: &str) -> String {
    format!("\"{}\"", crate::error::shown(text))
}

fn key() -> SectionKey {
    SectionKey::new("Property", None)
}

/// The items of a list's `Format`: apart at the semicolons, the empty ones left out, at most [`MAX_ITEMS`].
pub fn items_of(format: &str) -> Vec<String> {
    format.split(';').filter(|i| !i.is_empty()).take(MAX_ITEMS).map(str::to_owned).collect()
}

fn too_many_rows(n: usize) -> Problem {
    Problem::failed(format!("the shape's Property section has {n} rows, and at most {MAX_ROWS} are read"))
}

/// Cuts `text` at `most` characters, charging the bytes kept to `spent` first; the whole call is refused past [`MAX_READ_BYTES`].
fn take(text: &str, most: usize, spent: &mut usize) -> Result<String, Problem> {
    let end = text.char_indices().nth(most).map_or(text.len(), |(at, _)| at);
    *spent = spent.saturating_add(end);
    if *spent > MAX_READ_BYTES {
        return Err(Problem::failed(format!("the shape's shape data holds more text than is read at once: at most {MAX_READ_BYTES} bytes")));
    }
    Ok(text.get(..end).unwrap_or_default().to_owned())
}

/// The text of cell `name`, read as the picture reads it: a cell that holds a formula and no saved value is what the formula works out to. A cell the row lacks is empty.
fn text_of(row: &RowView<'_, '_>, name: &str, most: usize, spent: &mut usize) -> Result<String, Problem> {
    match row.text(name) {
        Some(text) => take(&text, most, spent),
        None => Ok(String::new()),
    }
}

/// The text of cell `name` as [`text_of`] reads it, `None` when the row has no such cell.
fn held_text(row: &RowView<'_, '_>, name: &str, most: usize, spent: &mut usize) -> Result<Option<String>, Problem> {
    match row.text(name) {
        Some(text) => take(&text, most, spent).map(Some),
        None => Ok(None),
    }
}

/// The number cell `name` holds: a number, or a truth value as a word, saved or worked out.
fn number_of(row: &RowView<'_, '_>, name: &str) -> Option<f64> {
    row.number(name).or_else(|| match row.text(name)?.trim().to_ascii_lowercase().as_str() {
        "true" => Some(1.0),
        "false" => Some(0.0),
        _ => None,
    })
}

fn whole_of(row: &RowView<'_, '_>, name: &str) -> Option<u32> {
    number_of(row, name).and_then(whole)
}

/// The order the fields are listed in, by their sort keys as [`read_at`] lowers them: the keys as text, and a field with no key after every field that has one.
pub(crate) fn listed_order(a: &str, b: &str) -> std::cmp::Ordering {
    match (a.is_empty(), b.is_empty()) {
        (true, true) => std::cmp::Ordering::Equal,
        (true, false) => std::cmp::Ordering::Greater,
        (false, true) => std::cmp::Ordering::Less,
        (false, false) => a.cmp(b),
    }
}

/// The fields of the shape at `at`, every one, in the order listed. Refused, in words, past [`MAX_ROWS`] rows, [`MAX_FIELDS`] fields or [`MAX_READ_BYTES`] of text.
pub(crate) fn read_at(doc: &Document, at: &ShapeRef) -> Result<Listed, Problem> {
    read_sheet(doc, &SheetRef::Shape(at.clone()))
}

/// [`read_at`] for any sheet: a page's own shape data too.
pub(crate) fn read_sheet(doc: &Document, sheet: &SheetRef) -> Result<Listed, Problem> {
    read_sheet_with(doc, &Resolver::new(doc), sheet)
}

/// [`read_sheet`] read through `res`: a caller that reads the fields of every shape of a page (the web page export) makes one resolver and keeps what it builds.
pub(crate) fn read_sheet_with(doc: &Document, res: &Resolver<'_>, sheet: &SheetRef) -> Result<Listed, Problem> {
    let rows = match res.effective_rows_within(sheet, &key(), MAX_ROWS) {
        None => return Ok(Listed::default()),
        Some(Err(n)) => return Err(too_many_rows(n)),
        Some(Ok(rows)) => rows,
    };
    let mut spent = 0usize;
    let mut keyed: Vec<(String, Field)> = Vec::with_capacity(rows.len().min(MAX_FIELDS));
    // The cells of a row that hold a formula and no saved value are worked out, as the picture reads them: one reader for the shape's rows.
    let worked = Worked::new(doc);
    let section = key();
    for effective in &rows {
        let RowKey::Name(name) = &effective.key else { continue };
        let row = worked.row(sheet, &section, effective);
        if keyed.len() >= MAX_FIELDS {
            return Err(Problem::failed(format!("the shape has more than {MAX_FIELDS} shape data fields, and at most {MAX_FIELDS} are read")));
        }
        // No `Type` cell, or an empty one, is 0; a number is kept whole or not at all.
        let type_code = match row.text("Type") {
            None => Some(0),
            Some(text) if text.trim().is_empty() => Some(0),
            Some(_) => row.number("Type").and_then(type_number),
        };
        let known_kind = type_code.and_then(Kind::from_code);
        let kind = known_kind.unwrap_or(Kind::String);
        let label = text_of(&row, "Label", MAX_TEXT_CHARS, &mut spent)?;
        let format = text_of(&row, "Format", MAX_VALUE_CHARS, &mut spent)?;
        let value = text_of(&row, "Value", MAX_VALUE_CHARS, &mut spent)?;
        let prompt = text_of(&row, "Prompt", MAX_TEXT_CHARS, &mut spent)?;
        let sort_key = text_of(&row, "SortKey", MAX_TEXT_CHARS, &mut spent)?;
        let unit = row.unit("Value").map(str::to_owned);
        let formula = row.found("Value").and_then(|r| r.formula.cell?.formula.text().map(str::to_owned));
        let shown = shown_of(kind, &value, unit.as_deref(), &format);
        let field = Field {
            row: name.to_string(),
            label,
            kind,
            known: known_kind.is_some(),
            type_code,
            items: if kind.is_list() { items_of(&format) } else { Vec::new() },
            format,
            value,
            unit,
            formula,
            shown,
            prompt,
            invisible: number_of(&row, "Invisible").is_some_and(|n| n != 0.0),
            ask: number_of(&row, "Verify").is_some_and(|n| n != 0.0),
            lang_id: held_text(&row, "LangID", MAX_TEXT_CHARS, &mut spent)?,
            calendar: whole_of(&row, "Calendar"),
            sort_key: String::new(),
        };
        keyed.push((sort_key.to_lowercase(), Field { sort_key, ..field }));
    }
    // By sort key, the unkeyed last; the sort is stable, so equal keys keep the order of the rows.
    keyed.shared_sort_by(|(a, _), (b, _)| listed_order(a, b));
    Ok(Listed { fields: keyed.into_iter().map(|(_, f)| f).collect() })
}

/// The fields of shape `id` on a page, every one (hidden too), in the order listed.
pub fn read_fields(doc: &Document, page: u32, id: u32) -> Result<Listed, Problem> {
    let at = require_shape(doc, page, id)?;
    read_at(doc, &at)
}

/// The name a shape is shown by in the Shape Data window's title: its name, else its `NameU`, else `Sheet.<id>`, cut at 256 characters.
pub(crate) fn shape_title(doc: &Document, page: u32, id: u32) -> Result<String, Problem> {
    let at = require_shape(doc, page, id)?;
    let shape = doc.shape(&at).ok_or_else(|| Problem::failed("the shape went away"))?;
    let named = shape.name.as_deref().filter(|n| !n.is_empty()).or_else(|| shape.name_u.as_deref().filter(|n| !n.is_empty()));
    Ok(named.map_or_else(|| format!("Sheet.{id}"), |name| name.chars().take(256).collect()))
}

// ----------------------------------------------------------------------------------------------------------------------------------------------- what a value shows

/// Whether a value's text says true or false: a number (not zero is true) or the words, in any case.
fn truth(text: &str) -> Option<bool> {
    match text.trim().to_ascii_lowercase().as_str() {
        "true" | "yes" | "on" => Some(true),
        "false" | "no" | "off" => Some(false),
        other => parse_decimal(other).map(|n| n != 0.0),
    }
}

/// A number with thousands separators and `places` decimals: `1234.5` at 2 is `1,234.50`.
fn grouped(amount: f64, places: usize) -> String {
    let text = format!("{:.places$}", amount.abs());
    let (whole, rest) = text.split_once('.').map_or((text.as_str(), ""), |(w, r)| (w, r));
    let mut out = String::new();
    for (n, c) in whole.chars().enumerate() {
        if n > 0 && (whole.len() - n) % 3 == 0 {
            out.push(',');
        }
        out.push(c);
    }
    if !rest.is_empty() {
        out.push('.');
        out.push_str(rest);
    }
    if amount < 0.0 && out.chars().any(|c| c.is_ascii_digit() && c != '0') { format!("-{out}") } else { out }
}

/// What a value shows through the field's format.
fn shown_of(kind: Kind, text: &str, unit: Option<&str>, format: &str) -> String {
    if text.is_empty() || is_unset_date(kind, text, unit) {
        return String::new();
    }
    let picture = format.trim();
    match kind {
        Kind::String => field_text(&Calc::text(text), picture, None).unwrap_or_else(|| text.to_owned()),
        Kind::FixedList | Kind::VariableList => text.to_owned(),
        Kind::Boolean => match truth(text) {
            Some(true) => "TRUE".to_owned(),
            Some(false) => "FALSE".to_owned(),
            None => text.to_owned(),
        },
        Kind::Number | Kind::Duration => match decode(text, unit, None) {
            Calc::Number(q) => {
                if let Some(shown) = field_text(&Calc::Number(q), picture, None).filter(|_| !picture.is_empty()) {
                    return shown;
                }
                // A duration shows as the unit it was typed in, by its short word; a duration with no unit is days.
                let mut out = format_number(q.shown());
                let suffix = match q.unit {
                    Unit::Unitless => None,
                    Unit::ElapsedDay | Unit::DurationDefault => Some("d"),
                    Unit::ElapsedHour => Some("h"),
                    Unit::ElapsedMinute => Some("min"),
                    Unit::ElapsedSecond => Some("s"),
                    Unit::ElapsedWeek => Some("w"),
                    other => other.suffix(),
                };
                if let Some(suffix) = suffix {
                    out.push(' ');
                    out.push_str(&suffix.to_ascii_lowercase());
                }
                out
            }
            _ => text.to_owned(),
        },
        Kind::Date => match decode(text, unit.or(Some("DATE")), None) {
            Calc::Number(q) if q.unit == Unit::Date => {
                let default = if q.stored.fract() == 0.0 { "M/d/yyyy" } else { "M/d/yyyy h:mm am/pm" };
                let picture = if picture.is_empty() { default } else { picture };
                field_text(&Calc::Number(q), picture, None).unwrap_or_else(|| text.to_owned())
            }
            _ => text.to_owned(),
        },
        Kind::Currency => match decode(text, unit.or(Some("CY")), None) {
            Calc::Currency { amount, currency } => {
                if !picture.is_empty()
                    && let Some(shown) = field_text(&Calc::Currency { amount, currency }, picture, None)
                {
                    return shown;
                }
                match currency.map(|c| c.code).filter(|c| *c != "USD" && *c != "SYS") {
                    Some(code) => format!("{} {code}", grouped(amount, 2)),
                    None => format!("${}", grouped(amount, 2)),
                }
            }
            _ => text.to_owned(),
        },
    }
}

/// A date and a time as `YYYY-MM-DDThh:mm:ss`, the forms a person types: `2026-03-04`, `2026-03-04 14:30` and `3/4/2026 2:30 pm`. The calendar decides whether it is a day.
pub(crate) fn date_text(text: &str) -> Option<String> {
    let t = text.trim();
    let (date, time) = match t.split_once(['T', ' ']) {
        Some((d, rest)) => (d, rest.trim()),
        None => (t, ""),
    };
    let number = |s: &str, digits: usize| -> Option<u32> {
        (!s.is_empty() && s.len() <= digits && s.bytes().all(|b| b.is_ascii_digit())).then(|| s.parse().ok()).flatten()
    };
    let (y, m, d) = if date.contains('-') {
        let mut parts = date.split('-');
        let (y, m, d) = (parts.next()?, parts.next()?, parts.next()?);
        if parts.next().is_some() || y.len() != 4 {
            return None;
        }
        (number(y, 4)?, number(m, 2)?, number(d, 2)?)
    } else if date.contains('/') {
        let mut parts = date.split('/');
        let (m, d, y) = (parts.next()?, parts.next()?, parts.next()?);
        if parts.next().is_some() || y.len() != 4 {
            return None;
        }
        (number(y, 4)?, number(m, 2)?, number(d, 2)?)
    } else {
        return None;
    };
    let (mut hour, mut minute, mut second) = (0u32, 0u32, 0u32);
    if !time.is_empty() {
        let lower = time.to_ascii_lowercase();
        let (clock, meridiem) = match lower.strip_suffix("pm") {
            Some(c) => (c.trim(), Some(true)),
            None => match lower.strip_suffix("am") {
                Some(c) => (c.trim(), Some(false)),
                None => (lower.trim(), None),
            },
        };
        let mut parts = clock.split(':');
        hour = number(parts.next()?, 2)?;
        minute = number(parts.next()?, 2)?;
        second = match parts.next() {
            Some(s) => number(s, 2)?,
            None => 0,
        };
        if parts.next().is_some() || minute > 59 || second > 59 {
            return None;
        }
        match meridiem {
            Some(pm) => {
                if !(1..=12).contains(&hour) {
                    return None;
                }
                hour = hour % 12 + if pm { 12 } else { 0 };
            }
            None if hour > 23 => return None,
            None => {}
        }
    }
    Some(format!("{y:04}-{m:02}-{d:02}T{hour:02}:{minute:02}:{second:02}"))
}

/// A duration: a number and a unit word (days with none).
fn duration_of(text: &str) -> Option<Quantity> {
    let t = text.trim();
    let split = t.find(|c: char| c.is_alphabetic()).unwrap_or(t.len());
    let (number, word) = t.split_at(split);
    let n = parse_decimal(number.trim())?;
    let unit = match word.trim().trim_end_matches('.').to_ascii_lowercase().as_str() {
        "" | "d" | "day" | "days" | "ed" => Unit::ElapsedDay,
        "h" | "hr" | "hrs" | "hour" | "hours" | "eh" => Unit::ElapsedHour,
        "m" | "min" | "mins" | "minute" | "minutes" | "em" => Unit::ElapsedMinute,
        "s" | "sec" | "secs" | "second" | "seconds" | "es" => Unit::ElapsedSecond,
        "w" | "wk" | "wks" | "week" | "weeks" | "ew" => Unit::ElapsedWeek,
        _ => return None,
    };
    Some(Quantity::from_value(n, unit))
}

/// An amount and a currency: a leading symbol, thousands commas and a trailing three-letter code are read.
fn currency_of(text: &str) -> Option<(f64, Option<&'static diacraft_formula::Currency>)> {
    let mut t = text.trim();
    let mut currency = None;
    if t.chars().count() > 3 {
        let tail: String = t.chars().rev().take(3).collect::<Vec<_>>().into_iter().rev().collect();
        if tail.chars().all(|c| c.is_ascii_alphabetic()) {
            currency = Some(diacraft_formula::currency_by_code(&tail.to_ascii_uppercase())?);
            t = t.get(..t.len() - tail.len())?.trim_end();
        }
    }
    let t = t.trim_start_matches(['$', '\u{20ac}', '\u{a3}', '\u{a5}']).trim();
    let cleaned: String = t.chars().filter(|c| *c != ',').collect();
    Some((parse_decimal(&cleaned)?, currency))
}

/// What `text` is as a value of `kind`, as the cell holds it; `now` is the cell as it is (its unit and its value, for a number that takes the unit the cell has and a currency that
/// keeps its code), and `items` the list's. The refusal is in words.
fn coerce(kind: Kind, text: &str, unit_now: Option<&str>, value_now: &str, items: &[String]) -> Result<Stored, String> {
    if text.trim().is_empty() && !matches!(kind, Kind::String | Kind::FixedList | Kind::VariableList) || text.is_empty() {
        return Ok(Stored::clear(kind));
    }
    match kind {
        Kind::String | Kind::VariableList => Ok(Stored::of(text, Some("STR"))),
        Kind::FixedList => {
            if items.iter().any(|i| i == text) {
                Ok(Stored::of(text, Some("STR")))
            } else if items.is_empty() {
                Err(format!("{} is not an item of this list: the list has no items", q(text)))
            } else {
                Err(format!("{} is not one of the items of this list: {}", q(text), items.join(", ")))
            }
        }
        Kind::Number => {
            let said = "a number (a number, or a number with a unit: 12.5, 3 in, 1/8 in)";
            let mut quantity = read_quantity(text)
                .filter(|_| !matches!(text.trim().to_ascii_lowercase().as_str(), "true" | "false"))
                .ok_or_else(|| format!("{} is not {said}", q(text)))?;
            if quantity.unit == Unit::Unitless
                && let Some(unit) = unit_now.and_then(parse_unit).filter(|u| !matches!(u.measure(), Measure::None | Measure::Date))
            {
                quantity = Quantity::from_value(quantity.stored, unit);
            }
            Stored::encoded(&Calc::Number(quantity), text, said)
        }
        Kind::Boolean => match text.trim().to_ascii_lowercase().as_str() {
            "true" | "yes" | "on" | "1" => Ok(Stored::of("1", Some("BOOL"))),
            "false" | "no" | "off" | "0" => Ok(Stored::of("0", Some("BOOL"))),
            _ => Err(format!("{} is not true or false (true, false, yes, no, on, off, 1 or 0)", q(text))),
        },
        Kind::Date => {
            let said = "a date (2026-03-04, 3/4/2026, and a time may follow: 3/4/2026 2:30 pm)";
            let serial = date_text(text).and_then(|iso| iso_to_serial(&iso)).ok_or_else(|| format!("{} is not {said}", q(text)))?;
            Stored::encoded(&Calc::date(serial), text, said)
        }
        Kind::Duration => {
            let said = "a duration (a number and a unit: 1.5, 36 hours, 2 d, 30 min, 1 week)";
            let quantity = duration_of(text).ok_or_else(|| format!("{} is not {said}", q(text)))?;
            Stored::encoded(&Calc::Number(quantity), text, said)
        }
        Kind::Currency => {
            let said = "a currency amount ($1,234.50, 12.5, 12.50 EUR)";
            let (amount, code) = currency_of(text).ok_or_else(|| format!("{} is not {said}", q(text)))?;
            let kept = match decode(value_now, Some("CY"), None) {
                Calc::Currency { currency, .. } => currency,
                _ => None,
            };
            Stored::encoded(&Calc::Currency { amount, currency: code.or(kept) }, text, said)
        }
    }
}

fn cell_write(sheet: &SheetRef, row: &str, cell: &str, edit: CellEdit, origin: WriteOrigin) -> Write {
    (sheet.clone(), CellWrite { addr: CellAddr::in_row("Property", None, RowKey::name(row), cell), edit, origin })
}

/// Whether a `Value` cell's formula is one a `GUARD` holds, which nothing but a forced write changes.
pub(crate) fn guards(formula: &str) -> bool {
    Cell::with_formula(formula, None).is_guarded()
}

/// The cell a `SETATREF(<cell>)` formula names when it is a cell of the same sheet (a name of letters and digits, `Height`, `Width`): `None` for any other formula.
fn setatref_target(formula: &str) -> Option<&str> {
    let inner = formula.trim().strip_prefix("SETATREF(")?.strip_suffix(')')?.trim();
    (!inner.is_empty()
        && inner.len() <= 32
        && inner.bytes().all(|b| b.is_ascii_alphanumeric())
        && inner.bytes().next().is_some_and(|b| b.is_ascii_alphabetic()))
    .then_some(inner)
}

/// What `specs` make of the list `current` as `shapedata.define` reads them, without a shape: a shape data set's fields are defined so too. A row the list leaves out is
/// gone from the answer. → the fields, and the notes of a change of type.
pub(crate) fn planned(current: &Listed, specs: &[FieldSpec]) -> Result<(Vec<PlannedField>, Vec<String>), Problem> {
    if specs.len() > MAX_FIELDS {
        return Err(Problem::bad(format!("a list holds at most {MAX_FIELDS} shape data fields")));
    }
    let mut plan = Plan {
        current,
        by_row: current.fields.iter().map(|f| (f.row.as_str(), f)).collect(),
        taken: current.fields.iter().map(|f| f.row.to_lowercase()).collect(),
        seen: HashSet::new(),
        whole: true,
        notes: Vec::new(),
    };
    let mut out = Vec::with_capacity(specs.len());
    for (n, spec) in specs.iter().enumerate() {
        let made = plan.field(spec, n + 1)?;
        out.push(PlannedField { value: made.value.map(|s| (s.v, s.u)), is_new: made.is_new, field: made.field });
    }
    Ok((out, plan.notes))
}

/// A value as a person types it, which a field of the kind reads back as the same value: what a shape data set keeps in its `Value` cell, which holds no unit of its own. Empty for no value (a date
/// never set too).
pub(crate) fn typed_value(kind: Kind, v: &str, unit: Option<&str>) -> String {
    if v.is_empty() || is_unset_date(kind, v, unit) {
        return String::new();
    }
    match kind {
        Kind::Number | Kind::Duration => {
            let Calc::Number(q) = decode(v, unit, None) else { return v.to_owned() };
            if q.unit == Unit::Unitless {
                return v.to_owned();
            }
            let word = match q.unit {
                Unit::ElapsedDay | Unit::DurationDefault => "d".to_owned(),
                Unit::ElapsedHour => "h".to_owned(),
                Unit::ElapsedMinute => "min".to_owned(),
                Unit::ElapsedSecond => "s".to_owned(),
                Unit::ElapsedWeek => "w".to_owned(),
                other => other.code().to_ascii_lowercase(),
            };
            format!("{} {word}", format_number(q.shown()))
        }
        Kind::Currency => match decode(v, unit.or(Some("CY")), None) {
            Calc::Currency { amount, currency } => match currency.map(|c| c.code).filter(|c| *c != "SYS") {
                Some(code) => format!("{} {code}", format_number(amount)),
                None => format_number(amount),
            },
            _ => v.to_owned(),
        },
        Kind::Boolean => match truth(v) {
            Some(true) => "1".to_owned(),
            Some(false) => "0".to_owned(),
            None => v.to_owned(),
        },
        Kind::String | Kind::FixedList | Kind::VariableList | Kind::Date => v.to_owned(),
    }
}

/// Whether a field of the kind takes the text `typed` as a value (`items` are a list's).
pub(crate) fn reads_as(kind: Kind, typed: &str, items: &[String]) -> bool {
    coerce(kind, typed, None, "", items).is_ok()
}

/// What a field of the kind shows for the typed text `typed` through `format`, the text as it is when the field does not take it.
pub(crate) fn shown_typed(kind: Kind, typed: &str, format: &str) -> String {
    match coerce(kind, typed, None, "", &items_of(format)) {
        Ok(stored) => shown_of(kind, &stored.v, stored.u.as_deref(), format),
        Err(_) => typed.to_owned(),
    }
}

/// The shape at `at`, to change, on a page or in a master: every `Arc` on the way is made unique first, so older copies of the document keep what they had.
pub(crate) fn shape_at_mut<'a>(doc: &'a mut Document, at: &ShapeRef) -> Option<&'a mut Shape> {
    match at.owner {
        Owner::Page(page) => crate::draw::shape_mut(doc, page, &at.path),
        Owner::Master(master) => {
            let k = doc.masters.iter().position(|m| m.id == master)?;
            let master = Arc::make_mut(doc.masters.get_mut(k)?);
            let (first, rest) = at.path.split_first()?;
            let mut shape = Arc::make_mut(master.shapes.get_mut(usize::try_from(*first).ok()?)?);
            for step in rest {
                shape = Arc::make_mut(shape.children.get_mut(usize::try_from(*step).ok()?)?);
            }
            Some(shape)
        }
    }
}

/// Takes the rows `gone` away from the shape: a row of its own is removed, and one it takes from its master is marked deleted here.
fn take_away(doc: &mut Document, at: &ShapeRef, gone: &[&Field]) -> Result<(), Problem> {
    let names: HashSet<&str> = gone.iter().map(|f| f.row.as_str()).collect();
    let shape = shape_at_mut(doc, at).ok_or_else(|| Problem::failed("the shape went away"))?;
    if shape.sheet.section(&key()).is_some() {
        let mut counted = shape.counted_sheet();
        let section = counted.section_mut(&key()).map_err(|e| Problem::failed(e.to_string()))?;
        section.retain_rows(|row| !row.name.as_deref().is_some_and(|n| names.contains(n)));
    }
    let still: HashSet<String> = read_at(doc, at)?.fields.into_iter().map(|f| f.row).collect();
    for field in gone.iter().filter(|f| still.contains(&f.row)) {
        let shape = shape_at_mut(doc, at).ok_or_else(|| Problem::failed("the shape went away"))?;
        let mut counted = shape.counted_sheet();
        let row = counted.row_mut(&key(), &RowKey::name(&field.row)).map_err(|e| Problem::failed(e.to_string()))?;
        row.del = true;
    }
    Ok(())
}

/// Puts the units on the `Value` cells the writes made, and takes a section that has no row any more away.
fn finish_cells(doc: &mut Document, at: &ShapeRef, patches: Vec<(String, Option<String>)>) -> Result<(), Problem> {
    for (row, unit) in patches {
        let shape = shape_at_mut(doc, at).ok_or_else(|| Problem::failed("the shape went away"))?;
        let mut counted = shape.counted_sheet();
        let found = counted.row_mut(&key(), &RowKey::name(&row)).map_err(|e| Problem::failed(e.to_string()))?;
        if let Some(cell) = found.cells.get_mut(&CellName::new("Value")) {
            cell.unit = unit.map(|u| Arc::from(u.as_str()));
        }
    }
    // A section left with no row is no section.
    if let Some(shape) = shape_at_mut(doc, at)
        && shape.sheet.section(&key()).is_some_and(|s| s.rows.is_empty() && s.cells.is_empty())
    {
        shape.counted_sheet().retain_sections(|s| s.name.as_str() != "Property");
    }
    Ok(())
}

/// Applies a list of fields to shape `id` on a page. With `whole` the list is the shape's whole list and a row it leaves out is taken away; without, only the rows it names change.
/// Refused, with the document as it was, for a row the shape lacks, a row named twice, text a field may not hold, a value that is no value of its type, more than [`MAX_FIELDS`] fields and a cell a guard
/// protects (a `Value` cell is written as an entered value is, past a guard).
pub fn apply(doc: &mut Document, page: u32, id: u32, specs: &[FieldSpec], whole: bool) -> Result<Applied, Problem> {
    if specs.len() > MAX_FIELDS {
        return Err(Problem::bad(format!("a shape holds at most {MAX_FIELDS} shape data fields")));
    }
    let at = require_shape(doc, page, id)?;
    apply_at(doc, &at, specs, whole)
}

/// [`apply`] to the shape at `at`, on a page or in a master (a shape data set is applied to a master's shape too).
pub(crate) fn apply_at(doc: &mut Document, at: &ShapeRef, specs: &[FieldSpec], whole: bool) -> Result<Applied, Problem> {
    if specs.len() > MAX_FIELDS {
        return Err(Problem::bad(format!("a shape holds at most {MAX_FIELDS} shape data fields")));
    }
    let current = read_at(doc, at)?;
    let mut plan = Plan {
        current: &current,
        by_row: current.fields.iter().map(|f| (f.row.as_str(), f)).collect(),
        taken: current.fields.iter().map(|f| f.row.to_lowercase()).collect(),
        seen: HashSet::new(),
        whole,
        notes: Vec::new(),
    };
    let mut finals: Vec<Final> = Vec::with_capacity(specs.len());
    for (n, spec) in specs.iter().enumerate() {
        finals.push(plan.field(spec, n + 1)?);
    }
    let gone: Vec<&Field> = if whole { current.fields.iter().filter(|f| !plan.seen.contains(&f.row)).collect() } else { Vec::new() };
    // The writes, in the order of the list.
    let sheet = SheetRef::Shape(at.clone());
    // The fields linked to data, asked only when a value is typed into a field the shape has.
    let linked: HashSet<String> = if finals.iter().any(|f| !f.is_new && f.given) {
        seen_rows(doc, at)?.into_iter().filter(|r| r.linked).map(|r| r.name).collect()
    } else {
        HashSet::new()
    };
    let mut queue = Queue::default();
    for f in &finals {
        match (f.is_new, plan.by_row.get(f.field.row.as_str())) {
            (true, _) => queue.made(&sheet, f),
            (false, Some(now)) => queue.changed(&sheet, f, now, linked.contains(&f.field.row)),
            (false, None) => {}
        }
    }
    let notes = std::mem::take(&mut plan.notes);
    if queue.writes.is_empty() && gone.is_empty() {
        return Ok(Applied { changed: false, values: 0, notes });
    }
    let before = doc.clone();
    // The rows left out go first.
    if !gone.is_empty() {
        take_away(doc, at, &gone)?;
    }
    let touched: Vec<(SheetRef, CellAddr)> = queue
        .writes
        .iter()
        .map(|(s, w)| (s.clone(), w.addr.clone()))
        .chain(gone.iter().map(|f| (sheet.clone(), CellAddr::in_row("Property", None, RowKey::name(&f.row), "Value"))))
        .collect();
    let Queue { writes, unit_patches, values } = queue;
    let outcomes = doc.write_batch(writes).map_err(Problem::from)?;
    if outcomes.contains(&WriteOutcome::KeptGuarded) {
        return Err(Problem::failed("a cell of the field is protected by GUARD and cannot be changed here"));
    }
    finish_cells(doc, at, unit_patches)?;
    settle_written(doc, &before, at, touched)?;
    Ok(Applied { changed: true, values, notes })
}

/// Works out what reads the cells `touched` of the shape at `at`: on its page, or, for a master's shape, on the sheets no page works out and on every page that holds an instance of the master.
pub(crate) fn settle_written(doc: &mut Document, before: &Document, at: &ShapeRef, touched: Vec<(SheetRef, CellAddr)>) -> Result<(), Problem> {
    match at.owner {
        Owner::Page(page) => crate::draw::settle::settle_cells(doc, page, touched),
        Owner::Master(master) => {
            crate::draw::unpaged::work_out_written(doc, before, &touched)?;
            for page in crate::draw::sheet::pages_using_master(doc, master) {
                crate::draw::settle::settle(doc, before, page, &[], &[])?;
            }
            Ok(())
        }
    }
}

/// Sets `DataLinked` 0 on the linked fields of the shapes `shapes` of the page `page` that `claimed` picks (given the shape's `ID`, the field's row name and its label): what removing a data set leaves
/// on the shapes it had linked, and what Unlink leaves. The fields and their values stay. A shape that is not on the page, and a field whose `DataLinked` is 0 already, are left.
pub(crate) fn unmark_linked(doc: &mut Document, page: u32, shapes: &[u32], claimed: &dyn Fn(u32, &str, &str) -> bool) -> Result<(), Problem> {
    let mut writes: Vec<Write> = Vec::new();
    for &id in shapes {
        let Ok(at) = require_shape_indexed(doc, page, id) else { continue };
        let sheet = SheetRef::Shape(at);
        let res = Resolver::new(doc);
        let rows = match res.effective_rows_within(&sheet, &key(), MAX_ROWS) {
            None => continue,
            Some(Err(n)) => return Err(too_many_rows(n)),
            Some(Ok(rows)) => rows,
        };
        let worked = Worked::new(doc);
        let section = key();
        let mut spent = 0usize;
        for effective in &rows {
            let RowKey::Name(name) = &effective.key else { continue };
            let row = worked.row(&sheet, &section, effective);
            if number_of(&row, "DataLinked").is_none_or(|n| n == 0.0) {
                continue;
            }
            let label = text_of(&row, "Label", MAX_TEXT_CHARS, &mut spent)?;
            if claimed(id, name, &label) {
                writes.push(cell_write(&sheet, name, "DataLinked", CellEdit::Value(Value::from_text("0")), WriteOrigin::AutomationForce));
            }
        }
    }
    if writes.is_empty() {
        return Ok(());
    }
    let touched: Vec<(SheetRef, CellAddr)> = writes.iter().map(|(s, w)| (s.clone(), w.addr.clone())).collect();
    doc.write_batch(writes).map_err(Problem::from)?;
    crate::draw::settle::settle_cells(doc, page, touched)?;
    Ok(())
}

/// The rows of the shape at `at`, hidden ones too, in the order they are listed.
pub(crate) fn seen_rows(doc: &Document, at: &ShapeRef) -> Result<Vec<SeenRow>, Problem> {
    let listed = read_at(doc, at)?;
    let sheet = SheetRef::Shape(at.clone());
    let res = Resolver::new(doc);
    let rows = match res.effective_rows_within(&sheet, &key(), MAX_ROWS) {
        None => return Ok(Vec::new()),
        Some(Err(n)) => return Err(too_many_rows(n)),
        Some(Ok(rows)) => rows,
    };
    let worked = Worked::new(doc);
    let section = key();
    let mut linked: HashSet<&str> = HashSet::new();
    for effective in &rows {
        let RowKey::Name(name) = &effective.key else { continue };
        if number_of(&worked.row(&sheet, &section, effective), "DataLinked").is_some_and(|n| n != 0.0) {
            linked.insert(name.as_ref());
        }
    }
    Ok(listed
        .fields
        .into_iter()
        .map(|f| SeenRow {
            linked: linked.contains(f.row.as_str()),
            name: f.row,
            label: f.label,
            formula: f.formula,
            invisible: f.invisible,
            kind: f.kind,
            shown: f.shown,
        })
        .collect())
}

/// `text` as a cell can hold it: no control characters but a line break and a tab, nor the two XML cannot, cut at [`MAX_VALUE_CHARS`].
pub(crate) fn held(text: &str) -> String {
    text.chars().filter(|&c| !(c.is_control() && !matches!(c, '\n' | '\t')) && !matches!(c, '\u{fffe}' | '\u{ffff}')).take(MAX_VALUE_CHARS).collect()
}

/// Writes what linking asks for to the shapes of page `page`, each given by where it is, as one batch: the new rows with the language `language`, the values with their units, and the cells
/// that read them worked out again.
pub(crate) fn write_linked(doc: &mut Document, page: u32, shapes: &[(ShapeRef, Vec<LinkWrite>)], language: &str) -> Result<(), Problem> {
    let mut writes: Vec<Write> = Vec::new();
    let mut patches: Vec<(&ShapeRef, Units)> = Vec::new();
    for (at, wanted) in shapes {
        let sheet = SheetRef::Shape(at.clone());
        let mut units = Units::new();
        for write in wanted {
            match write {
                LinkWrite::Make(field) => made_row(&mut writes, &sheet, field, language),
                LinkWrite::Fill { row, value, formula } => {
                    let held_by_formula = formula.as_deref().is_some_and(guards);
                    if !held_by_formula {
                        match formula.as_deref().and_then(setatref_target) {
                            Some(target) => writes.push((
                                sheet.clone(),
                                CellWrite { addr: CellAddr::direct(target), edit: CellEdit::Cell(value_cell(value)), origin: WriteOrigin::Drawing },
                            )),
                            None => {
                                writes.push(cell_write(
                                    &sheet,
                                    row,
                                    "Value",
                                    CellEdit::Value(Value::from_text(&value.0.v)),
                                    WriteOrigin::AutomationForce,
                                ));
                                units.push((row.clone(), value.0.u.clone()));
                            }
                        }
                    }
                    writes.push(cell_write(&sheet, row, "DataLinked", CellEdit::Value(Value::from_text("1")), WriteOrigin::AutomationForce));
                }
                LinkWrite::Label { row, label } => {
                    writes.push(cell_write(&sheet, row, "Label", CellEdit::Value(Value::from_text(label)), WriteOrigin::Drawing));
                }
                LinkWrite::Type { row, kind } => {
                    let code = kind.code().to_string();
                    writes.push(cell_write(&sheet, row, "Type", CellEdit::Value(Value::from_text(&code)), WriteOrigin::Drawing));
                }
            }
        }
        if !units.is_empty() {
            patches.push((at, units));
        }
    }
    if writes.is_empty() {
        return Ok(());
    }
    let touched: Vec<(SheetRef, CellAddr)> = writes.iter().map(|(s, w)| (s.clone(), w.addr.clone())).collect();
    let outcomes = doc.write_batch(writes).map_err(Problem::from)?;
    if outcomes.contains(&WriteOutcome::KeptGuarded) {
        return Err(Problem::failed("a cell of a linked field is protected by GUARD and cannot be changed here"));
    }
    for (at, units) in patches {
        finish_cells(doc, at, units)?;
    }
    crate::draw::settle::settle_cells(doc, page, touched)
}

fn value_cell(value: &LinkedValue) -> Cell {
    let cell = Cell::constant(Value::from_text(&value.0.v));
    match &value.0.u {
        Some(unit) => cell.with_unit(unit),
        None => cell,
    }
}

/// The cells of a row linking makes: the value with its type's unit, the heading, the type, `DataLinked` 1 and the language, and six cells that say `No Formula`, so the row takes
/// nothing from a master's row of the same name.
fn made_row(writes: &mut Vec<Write>, sheet: &SheetRef, field: &NewField, language: &str) {
    let text = |t: &str| Cell::constant(Value::from_text(t));
    let blocked = |t: &str| Cell { formula: FormulaSlot::NoFormula, value: Some(Value::from_text(t)), ..Cell::default() };
    let mut put = |cell: &str, c: Cell| writes.push(cell_write(sheet, &field.row, cell, CellEdit::Cell(c), WriteOrigin::AutomationForce));
    put("Value", value_cell(&field.value));
    put("Label", text(&field.label));
    put("Type", text(&field.kind.code().to_string()));
    put("DataLinked", text("1"));
    put("LangID", text(language));
    for (cell, t) in [("Prompt", ""), ("Format", ""), ("SortKey", ""), ("Invisible", "0"), ("Verify", "0")] {
        put(cell, blocked(t));
    }
    put("Calendar", blocked(&field.calendar.to_string()));
}

/// Takes the rows `names` of the shape at `at` away: what hiding a column does to the fields linking made.
pub(crate) fn take_rows(doc: &mut Document, page: u32, at: &ShapeRef, names: &HashSet<String>) -> Result<(), Problem> {
    let listed = read_at(doc, at)?;
    let gone: Vec<&Field> = listed.fields.iter().filter(|f| names.contains(&f.row)).collect();
    if gone.is_empty() {
        return Ok(());
    }
    let sheet = SheetRef::Shape(at.clone());
    let touched: Vec<(SheetRef, CellAddr)> =
        gone.iter().map(|f| (sheet.clone(), CellAddr::in_row("Property", None, RowKey::name(&f.row), "Value"))).collect();
    take_away(doc, at, &gone)?;
    finish_cells(doc, at, Vec::new())?;
    crate::draw::settle::settle_cells(doc, page, touched)
}

#[cfg(test)]
#[path = "../../../../../unit-tests/crates/engine/src/draw/data/shapedata/tests.rs"]
mod tests;
