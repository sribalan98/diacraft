//! The kind of value a field holds: the `Type` cell.

use diacraft_calc::{Value as Calc, decode, field_text};
use diacraft_units::{Quantity, Unit};

/// A string's menu, by the reference's words.
const STRING_MENU: [(&str, &str); 3] = [("@", "Normal"), ("@+", "UPPERCASE"), ("@-", "lowercase")];

/// A duration's menu, by the reference's pictures and words.
const DURATION_MENU: [(&str, &str); 7] = [
    ("[w] 'ew.'", "Weeks"),
    ("[d] 'ed.'", "Days"),
    ("[h] 'eh.'", "Hours"),
    ("[m] 'em.'", "Minutes"),
    ("[s] 'es.'", "Seconds"),
    ("[h]:[mm]", "Hours and minutes (1:23)"),
    ("[m]:[ss]", "Minutes and seconds (0:12)"),
];

/// A number's menu: the reference's pictures, its words, and whether the words end in what [`NUMBER_SAMPLE`] shows through the picture.
const NUMBER_MENU: [(&str, &str, bool); 8] = [
    ("#.####", "General", false),
    ("#.#### u", "General units", false),
    ("0", "Whole number", true),
    ("0 u", "Whole number w/ units", true),
    ("0.00", "Floating pt", true),
    ("0.00 u", "Floating pt w/ units", true),
    ("# ##/##", "Fraction", true),
    ("# ##/## u", "Fraction w/ units", true),
];

/// The number the menu's examples show, in the drawing's unit.
const NUMBER_SAMPLE: f64 = 2.75;

/// The moment a date menu's examples show: Sunday 3 October 1993, 5:00:00 PM.
const DATE_SAMPLE: &str = "1993-10-03T17:00:00";

/// The kind of value a field holds: the `Type` cell.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Kind {
    String,
    FixedList,
    Number,
    Boolean,
    VariableList,
    Date,
    Duration,
    Currency,
}

impl Kind {
    /// The eight, by the `Type` cell's number.
    pub const ALL: [Kind; 8] =
        [Kind::String, Kind::FixedList, Kind::Number, Kind::Boolean, Kind::VariableList, Kind::Date, Kind::Duration, Kind::Currency];

    /// The `Type` cell's number.
    pub const fn code(self) -> u8 {
        match self {
            Kind::String => 0,
            Kind::FixedList => 1,
            Kind::Number => 2,
            Kind::Boolean => 3,
            Kind::VariableList => 4,
            Kind::Date => 5,
            Kind::Duration => 6,
            Kind::Currency => 7,
        }
    }

    /// The kind of a `Type` cell's number.
    pub fn from_code(code: i64) -> Option<Kind> {
        Kind::ALL.into_iter().find(|k| i64::from(k.code()) == code)
    }

    /// The word the commands use.
    pub const fn word(self) -> &'static str {
        match self {
            Kind::String => "string",
            Kind::FixedList => "fixed_list",
            Kind::Number => "number",
            Kind::Boolean => "boolean",
            Kind::VariableList => "variable_list",
            Kind::Date => "date",
            Kind::Duration => "duration",
            Kind::Currency => "currency",
        }
    }

    /// The name the dialog's list shows.
    pub const fn label(self) -> &'static str {
        match self {
            Kind::String => "String",
            Kind::FixedList => "Fixed List",
            Kind::Number => "Number",
            Kind::Boolean => "Boolean",
            Kind::VariableList => "Variable List",
            Kind::Date => "Date",
            Kind::Duration => "Duration",
            Kind::Currency => "Currency",
        }
    }

    /// The kind a word or a label names, in any case, with a space or an underscore between words.
    pub fn from_word(text: &str) -> Option<Kind> {
        let t = text.trim().to_ascii_lowercase().replace([' ', '-'], "_");
        Kind::ALL.into_iter().find(|k| k.word() == t)
    }

    /// Whether the field's `Format` holds its items.
    pub const fn is_list(self) -> bool {
        matches!(self, Kind::FixedList | Kind::VariableList)
    }

    /// Whether the Define dialog's Language box is live for the type (a control that does not apply is shown greyed, not hidden).
    pub const fn has_language(self) -> bool {
        matches!(self, Kind::String | Kind::FixedList | Kind::VariableList | Kind::Date)
    }

    /// Whether the Calendar box is live: only a date reads a calendar.
    pub(crate) const fn has_calendar(self) -> bool {
        matches!(self, Kind::Date)
    }

    /// Whether the List formats button is live: a list's `Format` is its items and a truth value has no picture, so those offer no menu.
    pub const fn has_format_menu(self) -> bool {
        !matches!(self, Kind::FixedList | Kind::VariableList | Kind::Boolean)
    }

    /// The type's format menu, `(picture, words)` in its order: the picture a pick writes into `Format` and the words the menu shows for it. `unit` is the
    /// drawing's, which a number's examples are in. Empty where [`Kind::has_format_menu`] is false.
    pub fn formats(self, unit: Unit) -> Vec<(String, String)> {
        let named = |list: &[(&str, &str)]| list.iter().map(|(picture, words)| ((*picture).to_owned(), (*words).to_owned())).collect();
        match self {
            Kind::String => named(&STRING_MENU),
            Kind::Number => number_menu(unit),
            Kind::Date => date_menu(),
            Kind::Duration => named(&DURATION_MENU),
            // The pictures of the reference's eight currency entries are unread, so the menu keeps the two forms the program has.
            Kind::Currency => named(&[("0", "0"), ("0.00", "0.00")]),
            Kind::FixedList | Kind::VariableList | Kind::Boolean => Vec::new(),
        }
    }
}

/// The whole number a `Type` cell's number is, `None` for a fraction, an infinity or a number past those a double holds exactly (such a cell is of an unknown type, and not the type it
/// rounds to).
#[expect(clippy::cast_possible_truncation, reason = "the number is kept whole and exact in a double, at most 2^53")]
pub fn type_number(n: f64) -> Option<i64> {
    const EXACT: f64 = 9_007_199_254_740_992.0;
    // The cast is exact for the numbers kept, and saturates (never panics) for the others, which are dropped.
    (n.is_finite() && n.fract() == 0.0 && n.abs() <= EXACT).then_some(n as i64)
}

/// A cell's number as the whole number of a `LangID` or a `Calendar` field: the number itself when it is a whole number of a `u32`, else none.
#[expect(clippy::cast_possible_truncation, clippy::cast_sign_loss, reason = "the number is checked whole from 0 to u32::MAX")]
pub(crate) fn whole(n: f64) -> Option<u32> {
    (n >= 0.0 && n <= f64::from(u32::MAX) && n.fract() == 0.0).then_some(n as u32)
}

/// A number's menu with its examples, made by the formatter that shows a field.
fn number_menu(unit: Unit) -> Vec<(String, String)> {
    // A compound unit (feet and inches, picas and points) has no short label of its own: the sample is in its small unit, as the rulers' numbers are.
    let sample = Calc::Number(Quantity::from_value(NUMBER_SAMPLE, crate::lengths::ruler_unit(unit)));
    NUMBER_MENU
        .iter()
        .map(|(picture, words, has_example)| {
            let label = match field_text(&sample, picture, None).filter(|_| *has_example) {
                Some(example) => format!("{words} ({example})"),
                None => (*words).to_owned(),
            };
            ((*picture).to_owned(), label)
        })
        .collect()
}

/// A date's menu: each picture between double braces, labelled by what [`DATE_SAMPLE`] shows through it in US English.
fn date_menu() -> Vec<(String, String)> {
    let sample = decode(DATE_SAMPLE, Some("DATE"), None);
    crate::draw::fields::SHAPE_DATE_PICTURES
        .iter()
        .map(|(_, picture)| {
            let written = format!("{{{{{picture}}}}}");
            let label = field_text(&sample, &written, None).unwrap_or_else(|| written.clone());
            (written, label)
        })
        .collect()
}

#[cfg(test)]
#[path = "../../../../../../unit-tests/crates/engine/src/draw/data/shapedata/kind/tests.rs"]
mod tests;
