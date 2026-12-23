//! Values: the six types of a key, and the numbers, flags and colours of a look.

mod kind;

use std::sync::Arc;

use diacraft_color::Rgba;

use crate::limits::MAX_COORDINATE;

pub(crate) use kind::Kind;

/// The largest magnitude up to which every whole number is a 64-bit real.
const EXACT: u64 = 1 << 53;

/// What a data value is.
#[derive(Clone, Debug, PartialEq)]
pub enum Value {
    Text(Arc<str>),
    Boolean(bool),
    /// A finite number, and for a whole-number type exactly the one the file has.
    Number(f64),
}

impl Value {
    /// The bytes of its text.
    pub(crate) fn bytes(&self) -> usize {
        match self {
            Value::Text(text) => text.len(),
            Value::Boolean(_) | Value::Number(_) => 0,
        }
    }
}

/// Reads `text` as a value of `kind`. → the value, and whether the text was one: a text that is not is kept as a text.
pub(crate) fn typed(kind: Kind, text: Arc<str>) -> (Value, bool) {
    let word = trimmed(&text);
    #[expect(clippy::cast_precision_loss, reason = "`is_exact` holds: a real has this whole number")]
    let found = match kind {
        Kind::Text => return (Value::Text(text), true),
        Kind::Boolean => boolean(word).map(Value::Boolean),
        Kind::Int => word.parse::<i32>().ok().map(|n| Value::Number(f64::from(n))),
        Kind::Long => match word.parse::<i64>() {
            Ok(n) if is_exact(n) => Some(Value::Number(n as f64)),
            // A number a real cannot hold is a value of its type all the same: its digits are kept.
            Ok(_) => return (Value::Text(Arc::from(word)), true),
            Err(_) => None,
        },
        Kind::Real => real(word).map(Value::Number),
    };
    match found {
        Some(value) => (value, true),
        None => (Value::Text(text), false),
    }
}

fn is_exact(n: i64) -> bool {
    n.unsigned_abs() <= EXACT
}

/// `text` without the white space of XML at its ends.
pub(crate) fn trimmed(text: &str) -> &str {
    text.trim_matches([' ', '\t', '\n', '\r'])
}

/// `true` or `false` in any case, `1` or `0`.
fn boolean(word: &str) -> Option<bool> {
    match word {
        "1" => Some(true),
        "0" => Some(false),
        _ if word.eq_ignore_ascii_case("true") => Some(true),
        _ if word.eq_ignore_ascii_case("false") => Some(false),
        _ => None,
    }
}

/// A finite decimal number. The words the language reads as numbers (`inf`, `NaN`) are none.
pub(crate) fn real(word: &str) -> Option<f64> {
    if !word.bytes().all(|byte| matches!(byte, b'0'..=b'9' | b'.' | b'+' | b'-' | b'e' | b'E')) {
        return None;
    }
    word.parse::<f64>().ok().filter(|n| n.is_finite())
}

/// An attribute that is `true` or `false`, or `1` or `0`.
pub(crate) fn flag(word: &str) -> Option<bool> {
    match trimmed(word) {
        "true" | "1" => Some(true),
        "false" | "0" => Some(false),
        _ => None,
    }
}

/// A coordinate or a length in the file's units.
pub(crate) fn coordinate(text: &str) -> Option<f64> {
    real(trimmed(text)).filter(|n| in_reach(*n))
}

fn in_reach(n: f64) -> bool {
    n.abs() <= MAX_COORDINATE
}

/// A colour: `#` and three or four pairs of hexadecimal digits, the fourth pair how opaque it is.
pub(crate) fn colour(text: &str) -> Option<Rgba> {
    let digits = trimmed(text).strip_prefix('#')?;
    if !matches!(digits.len(), 6 | 8) || !digits.bytes().all(|byte| byte.is_ascii_hexdigit()) {
        return None;
    }
    Rgba::from_hex(digits)
}

#[cfg(test)]
#[path = "../../../unit-tests/crates/graphml/src/value/tests.rs"]
mod tests;

#[cfg(kani)]
#[path = "../../../kani-tests/crates/graphml/src/value/kani_proofs.rs"]
mod kani_proofs;
