//! What a field's number is.

use diacraft_units::Unit;

use crate::panes::measure::{number_text, parse_angle, parse_length};

/// What a field's number is.
#[derive(Clone, Copy, PartialEq, Eq)]
pub(in crate::panes) enum Measure {
    /// A share, shown as percent.
    Percent,
    /// A length on the paper in points.
    Points,
    /// An angle in degrees.
    Degrees,
}

impl Measure {
    pub(in crate::panes) fn shown(self, value: f64) -> String {
        match self {
            Measure::Percent => format!("{}%", number_text(value)),
            Measure::Points => format!("{} pt", number_text(value)),
            Measure::Degrees => format!("{} deg", number_text(value)),
        }
    }

    /// The number a person typed, in the field's unit. Any finite number: the engine holds it to the range of the cell.
    pub(in crate::panes) fn typed(self, text: &str, label: &str) -> Result<f64, String> {
        match self {
            Measure::Percent => text
                .trim()
                .trim_end_matches('%')
                .trim()
                .parse::<f64>()
                .ok()
                .filter(|n| n.is_finite())
                .ok_or_else(|| format!("{label} is a number of percent.")),
            Measure::Points => {
                let points = (Unit::Point.from_internal(parse_length(text, Unit::Point)?) * 1000.0).round() / 1000.0;
                if points.is_finite() { Ok(points) } else { Err(format!("{label} is a number of points.")) }
            }
            Measure::Degrees => {
                let degrees = parse_angle(text)?;
                if degrees.is_finite() { Ok(degrees) } else { Err(format!("{label} is a number of degrees.")) }
            }
        }
    }
}
