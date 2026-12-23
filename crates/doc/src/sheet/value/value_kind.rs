//! The kind of value a cell holds, which decides what it is when nothing gives it a value: by the cell's type, and R20 by its unit when the cell is there with no `V`.

use diacraft_units::{Measure, parse_unit};

/// The kind of value a cell holds, which decides what it is when nothing gives it a value: by the cell's
/// type, and R20 by its unit when the cell is there with no `V`.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum ValueKind {
    /// A plain number, a truth value or an enumeration: 0.
    Scalar,
    /// A length (`vLength`) or a type size: 0 inches.
    Length,
    /// An angle (`vAngle`): 0 radians.
    Angle,
    /// A date or any value (`vAny`): 0 days. Durations are in days too.
    Days,
    /// A colour: black.
    Color,
    /// A string or a format string: the empty string.
    Text,
    /// A font: the string `"0"`.
    Font,
    /// A point: `PNT(0, 0)`, from the unit `PNT` of R20.
    Point,
}

impl ValueKind {
    /// What a cell with unit `code` and no `V` is: 0 inches for a length or type unit and for `AC`
    /// and `HA`; 0 radians for an angle; 0 days for a duration; 0 for `BOOL`, `CY`, `DATE` and `PER`; black for `COLOR`;
    /// `PNT(0, 0)`; the empty string for `STR`. `None` for no unit and for a unit the spec does not list (`NURBS`,
    /// `POLYLINE`, `GUID`, `NUM`, `MULTIDIM`, anything a file invents): then R19 applies, by the cell's own type.
    pub fn from_unit(code: &str) -> Option<ValueKind> {
        let is = |word: &str| code.trim().eq_ignore_ascii_case(word);
        if ["BOOL", "CY", "DATE", "PER"].iter().any(|w| is(w)) {
            return Some(ValueKind::Scalar);
        }
        if is("COLOR") {
            return Some(ValueKind::Color);
        }
        if is("PNT") {
            return Some(ValueKind::Point);
        }
        if is("STR") {
            return Some(ValueKind::Text);
        }
        match parse_unit(code)?.measure() {
            Measure::Length | Measure::Area => Some(ValueKind::Length),
            Measure::Angle => Some(ValueKind::Angle),
            Measure::Duration => Some(ValueKind::Days),
            Measure::None | Measure::Percent | Measure::Date => None,
        }
    }
}
