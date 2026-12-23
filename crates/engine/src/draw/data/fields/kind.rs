//! What kind of value a field holds: the `Type` cell.

use diacraft_calc::Value as Calc;

use super::default_format;

/// What kind of value a field holds: the `Type` cell.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Kind {
    Text,
    Number,
    Date,
    Duration,
    Currency,
}

impl Kind {
    /// The `Type` cell's number.
    pub fn type_cell(self) -> u8 {
        match self {
            Kind::Text => 0,
            Kind::Number => 2,
            Kind::Date => 5,
            Kind::Duration => 6,
            Kind::Currency => 7,
        }
    }

    pub fn word(self) -> &'static str {
        match self {
            Kind::Text => "text",
            Kind::Number => "number",
            Kind::Date => "date",
            Kind::Duration => "duration",
            Kind::Currency => "currency",
        }
    }

    /// The kind a value is of.
    pub(super) fn of_value(value: &Calc) -> Kind {
        match value {
            Calc::Number(q) if q.unit == diacraft_units::Unit::Date => Kind::Date,
            Calc::Number(_) => Kind::Number,
            Calc::Currency { .. } => Kind::Currency,
            _ => Kind::Text,
        }
    }
}

/// The kind a shape data row's `Type` says (0 string, 2 number, 5 date, 6 duration, 7 currency; the lists are strings).
#[expect(clippy::cast_possible_truncation, reason = "the type cell is rounded to a whole number, saturating at i64's range")]
pub(crate) fn prop_kind(cell: Option<f64>) -> Kind {
    match cell.map(|n| n.round() as i64) {
        Some(2) => Kind::Number,
        Some(5) => Kind::Date,
        Some(6) => Kind::Duration,
        Some(7) => Kind::Currency,
        _ => Kind::Text,
    }
}

/// The picture a field that shows a shape data row is made with: the row's own `Format` when it holds a picture, and its kind's default when it holds none (a string's usually
/// does not) or holds the items of a list (`Type` 1 and 4), which are no picture.
#[expect(clippy::cast_possible_truncation, reason = "the type cell is rounded to a whole number, saturating at i64's range")]
pub(super) fn row_picture(type_cell: Option<f64>, format: &str) -> String {
    let listed = matches!(type_cell.map(|n| n.round() as i64), Some(1 | 4));
    if listed || format.trim().is_empty() { default_format(prop_kind(type_cell)).to_owned() } else { format.to_owned() }
}
