//! What a value cell holds: its text and unit.

use diacraft_units::{Measure, Unit, parse_unit};
use std::sync::Arc;

/// What a value cell holds: its text and unit. Two are the same value when their numbers or texts are, and their units are.
#[derive(Clone, Debug)]
pub(in crate::solutions::garden) struct Held {
    pub text: String,
    pub unit: Option<Arc<str>>,
}

impl Held {
    /// The finite number the text is.
    pub(in crate::solutions::garden) fn number(&self) -> Option<f64> {
        self.text.trim().parse::<f64>().ok().filter(|n| n.is_finite())
    }

    /// The unit when it is one of a length.
    pub(in crate::solutions::garden) fn length_unit(&self) -> Option<Unit> {
        self.unit.as_deref().and_then(parse_unit).filter(|u| u.measure() == Measure::Length)
    }
}

impl PartialEq for Held {
    fn eq(&self, other: &Held) -> bool {
        let unit = match (self.unit.as_deref(), other.unit.as_deref()) {
            (Some(a), Some(b)) => a.eq_ignore_ascii_case(b),
            (a, b) => a.is_none() && b.is_none(),
        };
        let text = match (self.number(), other.number()) {
            (Some(a), Some(b)) => (a - b).abs() <= 1e-9 * a.abs().max(1.0),
            _ => self.text == other.text,
        };
        unit && text
    }
}
