//! A cell's value, `V`.
//!
//! **One source of truth.** The file's text is the value. A [`Value`] holds that text and nothing else, behind an `Arc`, and
//! every reading of it ([`Value::reading`], [`Value::number`]) is derived from the text on the call. So the typed value and
//! the text cannot disagree: there is no second field to fall behind. A number made by a calculation enters through
//! [`Value::from_number`], which writes it as text that reads back as exactly that number. An evaluation that gives the number
//! a cell already holds writes nothing, so the file's own text stays (`1.50` stays `1.50`).

mod value_kind;

pub use value_kind::ValueKind;

use std::sync::Arc;

/// The text of a `V` attribute, as the file gave it. It is the one source of truth of a value: every reading is derived from it.
#[derive(Clone, Debug, PartialEq, Eq, Hash)]
pub struct Value(Arc<str>);

/// What a value's text reads as.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Reading {
    /// `V=""`, which is common in files.
    Empty,
    /// A finite number.
    Number(f64),
    /// `1.#INF`, which a file writes for a number too large for a double, or `-1.#INF`.
    Infinite { negative: bool },
    /// The theme marker, `Themed` in any case: the value comes from theme inheritance.
    Themed,
    /// Anything else: a colour (`#FF0000`), a string, a date text, a truth word.
    Text,
}

impl Value {
    /// A value holding `text` exactly.
    pub fn from_text(text: &str) -> Value {
        Value(Arc::from(text))
    }

    /// A value holding the text `text` itself, shared and not copied: a cell whose value is the text of its element holds one string
    /// for both, which a count of the memory a model holds counts once.
    pub fn from_shared(text: Arc<str>) -> Value {
        Value(text)
    }

    /// A value made by calculation: a number written so that it reads back as that number. `1.#INF` and `-1.#INF` for the
    /// infinities, `None` for NaN, which no value can be.
    pub fn from_number(n: f64) -> Option<Value> {
        if n.is_nan() {
            return None;
        }
        if n.is_infinite() {
            return Some(Value::from_text(if n > 0.0 { "1.#INF" } else { "-1.#INF" }));
        }
        // Rust prints the shortest text that reads back as the same number. Plain digits suit ordinary sizes; the
        // extremes would run to hundreds of digits, so they take the exponent form, which `number` reads too.
        let magnitude = n.abs();
        let text = if magnitude >= 1e16 || (magnitude != 0.0 && magnitude < 1e-6) { format!("{n:e}") } else { format!("{n}") };
        Some(Value::from_text(&text))
    }

    /// The value that holds `n` rounded to nine places ([`round9`]): `0` for what is no number.
    pub fn number9(n: f64) -> Value {
        Value::from_number(round9(n)).unwrap_or_else(|| Value::from_text("0"))
    }

    /// The text, exactly as given.
    pub fn text(&self) -> &str {
        &self.0
    }

    /// The text behind the pointer it is shared by: a copy of a cell shares it, and a count of the memory a model holds counts it once (`Arc::as_ptr`).
    pub fn shared_text(&self) -> &Arc<str> {
        &self.0
    }

    /// What the text reads as.
    pub fn reading(&self) -> Reading {
        let text = self.text();
        if text.is_empty() {
            Reading::Empty
        } else if text == "1.#INF" {
            Reading::Infinite { negative: false }
        } else if text == "-1.#INF" {
            Reading::Infinite { negative: true }
        } else if text.eq_ignore_ascii_case("themed") {
            Reading::Themed
        } else if let Some(n) = parse_number(text) {
            Reading::Number(n)
        } else {
            Reading::Text
        }
    }

    /// The number the text reads as, if it is one (finite).
    pub fn number(&self) -> Option<f64> {
        parse_number(self.text())
    }

    /// Whether the value comes from the theme (`Themed`, in any case).
    pub fn is_themed(&self) -> bool {
        self.reading() == Reading::Themed
    }
}

/// `n` rounded to six places, the precision a reply and a share use, and 0 for a number that is not finite. A number too large to be rounded this way is kept as it
/// is, and `-0` is 0.
pub fn round6(n: f64) -> f64 {
    if !n.is_finite() {
        return 0.0;
    }
    let r = (n * 1.0e6).round() / 1.0e6;
    if r.is_finite() { r + 0.0 } else { n + 0.0 }
}

/// `n` rounded to nine places, the precision the diagram importers write shares in, and 0 for a number that is not finite. A number too large to be rounded this
/// way is kept as it is, and `-0` is 0.
pub fn round9(n: f64) -> f64 {
    if !n.is_finite() {
        return 0.0;
    }
    let r = (n * 1.0e9).round() / 1.0e9;
    if r.is_finite() { r + 0.0 } else { n + 0.0 }
}

/// A finite number written with digits, a sign, a point and an exponent, and nothing else: not `inf`, `nan`, `0x10`, `1_000`,
/// or text with blanks around it, which Rust's own reading would take or refuse in ways a file's value must not depend on.
fn parse_number(text: &str) -> Option<f64> {
    if text.is_empty() || !text.bytes().all(|b| b.is_ascii_digit() || matches!(b, b'.' | b'+' | b'-' | b'e' | b'E')) {
        return None;
    }
    finite_number(text)
}

/// Rust's reading of `text`, whose characters [`parse_number`] has checked, as a number, kept when it is finite. A function of its own so that a proof can take any answer in
/// its place: the standard library's reading of a text of unknown letters is more than the model checker can hold (`kani_proofs.rs`).
pub(crate) fn finite_number(text: &str) -> Option<f64> {
    text.parse::<f64>().ok().filter(|n| n.is_finite())
}

#[cfg(test)]
#[path = "../../../../unit-tests/crates/doc/src/sheet/value/tests.rs"]
mod tests;
