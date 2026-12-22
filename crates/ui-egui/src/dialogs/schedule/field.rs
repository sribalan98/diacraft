//! One field of a dialog: the param it gives and how a person sets it.

use serde_json::{Value, json};

use super::{WEEKDAYS, number};

/// One field of a dialog: the param it gives and how a person sets it.
#[derive(Clone, Debug)]
pub(super) enum Field {
    /// A line of text (a date `YYYY-MM-DD`, a time `hh:mm`, a subject).
    Text { key: &'static str, label: &'static str, value: String },
    /// A whole number or a number of hours, typed.
    Number { key: &'static str, label: &'static str, value: String },
    /// One of a list: the words the command takes and the words shown.
    Choice { key: &'static str, label: &'static str, words: &'static [&'static str], shown: &'static [&'static str], at: usize, number: bool },
    /// On or off.
    Check { key: &'static str, label: &'static str, on: bool },
    /// The working days, Monday to Sunday.
    Days { key: &'static str, label: &'static str, on: [bool; 7] },
}

impl Field {
    pub(super) fn key(&self) -> &'static str {
        match self {
            Field::Text { key, .. } | Field::Number { key, .. } | Field::Choice { key, .. } | Field::Check { key, .. } | Field::Days { key, .. } => {
                key
            }
        }
    }

    /// The label of a number box that holds something that is no finite number; `None` for a box that is empty or holds one.
    pub(super) fn not_a_number(&self) -> Option<&'static str> {
        match self {
            Field::Number { label, value, .. } if !value.trim().is_empty() && number(value).is_none() => Some(label),
            _ => None,
        }
    }

    /// The value the command takes; `None` for a number left empty.
    pub(super) fn param(&self) -> Option<Value> {
        Some(match self {
            Field::Text { value, .. } => json!(value.trim()),
            Field::Number { value, .. } => {
                let n = number(value)?;
                if n.fract() == 0.0 && n >= 0.0 { json!(n as u64) } else { json!(n) }
            }
            Field::Choice { words, at, number, .. } => {
                if *number {
                    json!(at + 1)
                } else {
                    json!(words.get(*at).copied().unwrap_or(""))
                }
            }
            Field::Check { on, .. } => json!(on),
            Field::Days { on, .. } => json!(WEEKDAYS.iter().zip(on).filter(|(_, on)| **on).map(|(d, _)| *d).collect::<Vec<_>>()),
        })
    }
}
