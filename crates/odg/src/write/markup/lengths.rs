//! Lengths as the writer writes them: the shortest decimal that reads back to the cell's value, in the attribute's own unit, never with an exponent
//! (the design's "Lengths").
//!
//! The writer asks the reader's own function (`read::units::length`) whether a candidate reads back, and does not repeat its arithmetic. A candidate
//! is the value in the unit rounded to 1, 2, 3, ... significant digits, and the first that reads back wins, so **a value that came from a file is
//! reached exactly** (`2.5cm` is 2.5 divided by 2.54, and 2.5 gives that number back). A value a calculation made can differ from any short decimal's
//! reading by the last bit or two: up to 11 digits a candidate within [`TOLERANCE`] of the value is taken as the value (a millionth of a millimetre
//! at the size of a page, below what any producer writes), beyond them only an exact reading is, and a value no decimal reads back to the bit is
//! written with the 17 digits that always give a double back.

use crate::read::values::units::{LenUnit, length};

/// How far a candidate's reading may be from the value, in inches, at most 11 digits in: 1E-12 of an inch and a millionth of that for
/// each inch of the value's size, a small part of a nanometre at the size of a page.
pub(crate) const TOLERANCE: f64 = 1e-12;

/// The most digits at which a candidate within [`TOLERANCE`] is taken for the value.
const SHORT: usize = 11;

/// The largest size, in the attribute's own unit, the writer writes: a length of more digits than this is no drawing's, and writing it
/// would give an attribute of hundreds of digits.
const LARGEST: f64 = 1e15;

/// Whether two lengths in inches are the same length for a save: within [`TOLERANCE`] scaled by their size, which keeps a value a
/// calculation made as the file's own and tells a move of a hundredth of a millimetre from none.
pub(crate) fn same(a: f64, b: f64) -> bool {
    (a - b).abs() <= TOLERANCE * (1.0 + a.abs().max(b.abs()))
}

/// Whether the length `found` is the length `wanted` mirrored across a frame `extent` inches across: how a save writes a callout's own point for a flip given since the drawing was read
/// (the bullet on flips, item 6).
pub fn is_mirrored_length(wanted: &str, found: &str, extent: f64) -> bool {
    let inches = |text: &str| length(text).map(|length| length.inches);
    matches!((inches(wanted), inches(found)), (Some(wanted), Some(found)) if (extent - wanted - found).abs() <= 1e-3)
}

/// `inches` as the text of a length in `unit`, with the unit after it, or `None` for a value that is not finite or is past [`LARGEST`] in
/// the unit.
pub(crate) fn length_text(inches: f64, unit: LenUnit) -> Option<String> {
    let number = number_text(inches, unit)?;
    Some(format!("{number}{}", unit_suffix(unit)))
}

/// The unit a length attribute's two-letter suffix names (`cm`, `mm`, `in`, `pt`, `pc`, `px`), as a held unit records it.
pub(crate) fn unit_of_suffix(suffix: &str) -> Option<LenUnit> {
    Some(match suffix {
        "cm" => LenUnit::Cm,
        "mm" => LenUnit::Mm,
        "in" => LenUnit::In,
        "pt" => LenUnit::Pt,
        "pc" => LenUnit::Pc,
        "px" => LenUnit::Px,
        _ => return None,
    })
}

/// The unit a cell's `U` names (`CM`, `MM`, `IN`, `PT`, `P`: [`LenUnit::word`]); a cell with none shows no unit a length attribute can spell.
pub(crate) fn unit_of_word(word: &str) -> Option<LenUnit> {
    Some(match word {
        "CM" => LenUnit::Cm,
        "MM" => LenUnit::Mm,
        "IN" => LenUnit::In,
        "PT" => LenUnit::Pt,
        "P" => LenUnit::Pc,
        _ => return None,
    })
}

/// The unit's suffix as it is written.
pub(crate) fn unit_suffix(unit: LenUnit) -> &'static str {
    match unit {
        LenUnit::Cm => "cm",
        LenUnit::Mm => "mm",
        LenUnit::In => "in",
        LenUnit::Pt => "pt",
        LenUnit::Pc => "pc",
        LenUnit::Px => "px",
    }
}

/// The number part of [`length_text`]: no exponent, no unit, no `-0`.
fn number_text(inches: f64, unit: LenUnit) -> Option<String> {
    if !inches.is_finite() {
        return None;
    }
    let in_unit = inches / unit.inches();
    if !in_unit.is_finite() || in_unit.abs() > LARGEST {
        return None;
    }
    if in_unit == 0.0 {
        return Some("0".to_owned());
    }
    let suffix = unit_suffix(unit);
    let reads = |text: &str| length(&format!("{text}{suffix}")).map(|l| l.inches);
    for digits in 1..=17usize {
        let Some(candidate) = round_to(in_unit, digits) else { continue };
        let Some(back) = reads(&candidate) else { continue };
        if back == inches || (digits <= SHORT && (back - inches).abs() <= TOLERANCE * (1.0 + inches.abs())) {
            return Some(candidate);
        }
    }
    // No decimal of at most 17 digits gives the value back: the nearest of 17 is what there is.
    round_to(in_unit, 17)
}

/// `value` rounded to `digits` significant digits, as a plain decimal with no exponent and no trailing zeros (`-0` is `0`).
fn round_to(value: f64, digits: usize) -> Option<String> {
    let scientific = format!("{:.*e}", digits.saturating_sub(1), value);
    let (mantissa, exponent) = scientific.split_once('e')?;
    let exponent: i32 = exponent.parse().ok()?;
    let (sign, mantissa) = match mantissa.strip_prefix('-') {
        Some(rest) => ("-", rest),
        None => ("", mantissa),
    };
    let digits: String = mantissa.chars().filter(char::is_ascii_digit).collect();
    // The value is 0.d1d2d3... times 10^(exponent + 1).
    let point = i64::from(exponent) + 1;
    let (whole, fraction) = if point <= 0 {
        let zeros = usize::try_from(-point).ok()?;
        (String::new(), format!("{}{digits}", "0".repeat(zeros)))
    } else {
        let at = usize::try_from(point).ok()?;
        if at >= digits.len() {
            (format!("{digits}{}", "0".repeat(at - digits.len())), String::new())
        } else {
            (digits.get(..at)?.to_owned(), digits.get(at..)?.to_owned())
        }
    };
    let fraction = fraction.trim_end_matches('0');
    let whole = if whole.is_empty() { "0" } else { whole.as_str() };
    let text = if fraction.is_empty() { whole.to_owned() } else { format!("{whole}.{fraction}") };
    // A magnitude that rounds to nothing has no sign.
    Some(if text == "0" { text } else { format!("{sign}{text}") })
}

#[cfg(test)]
#[path = "../../../../../unit-tests/crates/odg/src/write/markup/lengths/tests.rs"]
mod tests;
