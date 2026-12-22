//! The values of attributes and properties: numbers, lengths, colours and transforms. The grammar is `svgtypes`' (the parsers `usvg` reads
//! with); this module holds what a number may be and what a unit is worth.

use std::str::FromStr as _;

use diacraft_color::Rgba;
use kurbo::Affine;
use svgtypes::{Color, Length, LengthUnit, NumberListParser, Transform};

/// The largest number a drawing may hold, in user units. A document of 96 px to the inch that reaches it is 10 million inches wide.
pub(super) const MAX_NUMBER: f64 = 1.0e9;

/// CSS pixels to an inch.
pub const PX_PER_IN: f64 = 96.0;

/// The size of a letter when nothing says one, in user units (CSS `medium`).
pub(super) const DEFAULT_FONT_SIZE: f64 = 16.0;

/// The most characters of a transform list.
const MAX_TRANSFORM_BYTES: usize = 4096;

/// What a length may be measured against.
#[derive(Clone, Copy)]
pub(super) struct Measure {
    /// What 100% is.
    pub percent_of: f64,
    /// What 1em is.
    pub font_size: f64,
}

/// `n` when it is a number a drawing may hold.
pub(super) fn bounded(n: f64) -> Option<f64> {
    (n.is_finite() && n.abs() <= MAX_NUMBER).then_some(n)
}

/// A length in user units (CSS pixels).
pub(super) fn length(text: &str, m: Measure) -> Option<f64> {
    let l = Length::from_str(text.trim()).ok()?;
    let px = match l.unit {
        LengthUnit::None | LengthUnit::Px => l.number,
        LengthUnit::In => l.number * PX_PER_IN,
        LengthUnit::Cm => l.number * PX_PER_IN / 2.54,
        LengthUnit::Mm => l.number * PX_PER_IN / 25.4,
        LengthUnit::Pt => l.number * PX_PER_IN / 72.0,
        LengthUnit::Pc => l.number * PX_PER_IN / 6.0,
        LengthUnit::Em => l.number * m.font_size,
        LengthUnit::Ex => l.number * m.font_size * 0.5,
        LengthUnit::Percent => l.number * m.percent_of / 100.0,
    };
    bounded(px)
}

/// A number, or a percentage as a share of 1.
pub(super) fn share(text: &str) -> Option<f64> {
    let l = Length::from_str(text.trim()).ok()?;
    match l.unit {
        LengthUnit::None => bounded(l.number),
        LengthUnit::Percent => bounded(l.number / 100.0),
        _ => None,
    }
}

/// A list of numbers separated by white space or commas, at most `most` of them. `None` for a list with anything else in it, or too long.
pub(super) fn numbers(text: &str, most: usize) -> Option<Vec<f64>> {
    let mut out = Vec::new();
    for n in NumberListParser::from(text.trim()) {
        if out.len() >= most {
            return None;
        }
        out.push(bounded(n.ok()?)?);
    }
    Some(out)
}

/// A list of lengths separated by white space or commas, at most `most` of them.
pub(super) fn lengths(text: &str, m: Measure, most: usize) -> Option<Vec<f64>> {
    let mut out = Vec::new();
    for word in text.split(|c: char| c.is_ascii_whitespace() || c == ',').filter(|w| !w.is_empty()) {
        if out.len() >= most {
            return None;
        }
        out.push(length(word, m)?);
    }
    Some(out)
}

/// A colour: its red, green and blue, and its alpha as a share.
pub(super) fn colour(text: &str) -> Option<(Rgba, f64)> {
    let c = Color::from_str(text.trim()).ok()?;
    Some((Rgba { r: c.red, g: c.green, b: c.blue, a: 255 }, f64::from(c.alpha) / 255.0))
}

/// A `transform` list as one map. `None` for a list that cannot be read, or that leads to a number too large to hold.
pub(super) fn transform(text: &str) -> Option<Affine> {
    if text.len() > MAX_TRANSFORM_BYTES {
        return None;
    }
    let t = Transform::from_str(text.trim()).ok()?;
    affine([t.a, t.b, t.c, t.d, t.e, t.f])
}

/// A map from its six coefficients, each a number a drawing may hold.
pub(super) fn affine(c: [f64; 6]) -> Option<Affine> {
    c.iter().all(|n| bounded(*n).is_some()).then(|| Affine::new(c))
}

#[cfg(test)]
#[path = "../../../../unit-tests/crates/svg/src/read/values/tests.rs"]
mod tests;
