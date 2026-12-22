//! The value of an expression: a number, or the error it is.

/// The value of an expression: a number, or the error it is.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) struct Eval {
    pub value: f64,
    pub error: Option<&'static str>,
}

impl Eval {
    pub(super) const ZERO: Eval = Eval { value: 0.0, error: None };

    pub(super) fn number(value: f64) -> Eval {
        if value.is_finite() { Eval { value, error: None } } else { Eval { value: 0.0, error: Some("#NUM!") } }
    }

    pub(super) fn failed(error: &'static str) -> Eval {
        Eval { value: 0.0, error: Some(error) }
    }
}

#[cfg(test)]
#[path = "../../../../../../unit-tests/crates/odg/src/read/elements/equations/eval/tests.rs"]
mod tests;
