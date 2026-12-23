//! A coordinate: a constant number of inches, a share of the width or the height, or a formula.

use diacraft_doc::{Cell, Value};

use crate::stencil::number_text;

use super::constant_length;

/// A coordinate: a constant number of inches, a share of the width or the height, or a formula.
#[derive(Clone, Debug)]
pub(in crate::stencil) enum E {
    N(f64),
    W(f64),
    H(f64),
    F(String),
}

impl E {
    /// The text of the expression, which a formula can hold.
    pub(in crate::stencil) fn text(&self) -> String {
        let share = |of: &str, k: f64| {
            if k == 0.0 {
                "0".to_owned()
            } else if k == 1.0 {
                of.to_owned()
            } else {
                format!("{of}*{}", number_text(k))
            }
        };
        match self {
            E::N(n) => number_text(*n),
            E::W(k) => share("Width", *k),
            E::H(k) => share("Height", *k),
            E::F(text) => text.clone(),
        }
    }

    /// The sum of two expressions, as one share of the box where both are shares of the same side: a point beside another says `Width`, not `Width*0.5+Width*0.5`, which a writer
    /// reads as the box's own point.
    pub(super) fn plus(&self, other: &E) -> E {
        match (self, other) {
            (E::N(a), E::N(b)) => E::N(a + b),
            (E::W(a), E::W(b)) => E::W(a + b),
            (E::H(a), E::H(b)) => E::H(a + b),
            (E::N(zero), e) | (e, E::N(zero)) if *zero == 0.0 => e.clone(),
            (a, b) => E::F(format!("{}+{}", a.text(), b.text())),
        }
    }

    /// The cell: the formula with no value yet, or the constant.
    pub(super) fn cell(&self) -> Cell {
        match self {
            E::N(n) => constant_length(*n),
            // A formula that is a number alone is that number.
            E::F(text) if text.parse::<f64>().is_ok() => constant_length(text.parse().unwrap_or_default()),
            E::W(k) | E::H(k) if *k == 0.0 => constant_length(0.0),
            other => Cell::with_formula(&other.text(), None).with_unit("IN"),
        }
    }

    /// A plain number cell: a formula with no unit.
    pub(super) fn number_cell(&self) -> Cell {
        match self {
            E::N(n) => Cell::constant(Value::from_text(&number_text(*n))),
            other => Cell::with_formula(&other.text(), None),
        }
    }
}
