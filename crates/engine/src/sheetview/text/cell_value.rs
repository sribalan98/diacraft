//! A value of a cell, typed: what a program reads in the `value` of a cell.

use serde_json::{Number, Value};

/// A value of a cell, typed: what a program reads in the `value` of a cell.
#[derive(Clone, Debug, PartialEq)]
pub enum CellValue {
    /// A number in the unit of the cell.
    Number(f64),
    Text(String),
    Bool(bool),
    /// No value: an empty cell, an error, an infinity, a point.
    None,
}

impl CellValue {
    /// The JSON of the value: a number that is not finite is `null`.
    pub fn json(&self) -> Value {
        match self {
            CellValue::Number(n) => Number::from_f64(*n).map_or(Value::Null, Value::Number),
            CellValue::Text(t) => Value::String(t.clone()),
            CellValue::Bool(b) => Value::Bool(*b),
            CellValue::None => Value::Null,
        }
    }
}
