//! A key column's value as keys compare it (project rule): text with case, numbers as numbers.

use super::{Cell, ColumnType};

/// A key column's value as keys compare it (project rule): text with case, numbers as numbers.
#[derive(Clone, Debug, PartialEq, Eq, Hash)]
pub enum KeyValue {
    Blank,
    /// The bits of the 64-bit float a number column's text reads as, `-0` the same as `0`.
    Number(u64),
    Text(Box<str>),
}

impl KeyValue {
    /// The value `cell` of a column of type `kind` as a key compares it: what an import asks to find a column whose values are all different.
    pub fn of(kind: ColumnType, cell: &Cell) -> KeyValue {
        let Some(text) = cell else { return KeyValue::Blank };
        if kind.is_numeric()
            && let Ok(number) = text.trim().parse::<f64>()
            && number.is_finite()
        {
            // `-0.0 == 0.0`, and only their bits differ.
            return KeyValue::Number(if number == 0.0 { 0 } else { number.to_bits() });
        }
        KeyValue::Text(text.clone())
    }
}
