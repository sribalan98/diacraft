//! Number text and cell values of the built-in masters: rounded text, constants, lengths and shares.

use diacraft_doc::{Cell, Value};

/// A number as the text of a value: rounded to nine places, so that arithmetic noise (`0.30000000000000004`) is not kept. **A zero is `0`, whichever way it came**: a negative zero
/// (`-0.0`, or a number a hair below 0 that the rounding takes to it, which is what a point of a route carried into a connector's own frame and out again is) is no `-0` in a cell,
/// where it would be noise in a file, and the difference between two writes of one route that is none.
pub fn number_text(n: f64) -> String {
    let rounded = if n.abs() < 1.0e15 { (n * 1.0e9).round() / 1.0e9 } else { n };
    let rounded = if rounded.is_finite() && rounded != 0.0 { rounded } else { 0.0 };
    Value::from_number(rounded).map_or_else(|| "0".to_owned(), |v| v.text().to_owned())
}

/// A length constant, in inches.
pub(crate) fn length(n: f64) -> Cell {
    Cell::constant(Value::from_text(&number_text(n))).with_unit("IN")
}

/// A plain number constant.
pub(crate) fn plain(n: f64) -> Cell {
    Cell::constant(Value::from_text(&number_text(n)))
}

/// A length formula with the value it gives.
pub(crate) fn length_formula(formula: &str, n: f64) -> Cell {
    Cell::with_formula(formula, Some(Value::from_text(&number_text(n)))).with_unit("IN")
}

/// A length cell with a value, and the formula that gives it when there is one.
pub(crate) fn length_cell(formula: Option<&str>, value: f64) -> Cell {
    match formula {
        Some(formula) => length_formula(formula, value),
        None => length(value),
    }
}

/// A share of `of` (`Width` or `Height`), as a cell: `Width*0.5` with its value at `size`, `Width` for 1, and the constant 0 for 0.
pub(crate) fn share(of: &str, f: f64, size: f64) -> Cell {
    if f == 0.0 {
        length(0.0)
    } else if f == 1.0 {
        length_formula(of, size)
    } else {
        length_formula(&format!("{of}*{}", number_text(f)), f * size)
    }
}

/// A text cell: the text as its formula with a quote written twice, the text as its value, and `STR`.
pub(crate) fn text_cell(text: &str) -> Cell {
    Cell::with_formula(&format!("\"{}\"", text.replace('"', "\"\"")), Some(Value::from_text(text))).with_unit("STR")
}

#[cfg(test)]
#[path = "../../../../unit-tests/crates/engine/src/stencil/cell_values/tests.rs"]
mod tests;
