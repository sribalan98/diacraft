//! What a formula evaluates to.
//!
//! A value is one of the classes: a string, a number (with its unit, dimension and a date among
//! the units), a Boolean, a currency, a colour, a point, a constructor of a path, or an error. Two more are the evaluator's own: a
//! sheet (what `LISTSHEETREF()` and its kin give), which no function but a qualifier takes, and
//! [`Value::Unsupported`], which a function the evaluator does not have gives, and which anything built on it shares, so that drawing
//! uses the saved value as it does when a formula does not parse.

mod cell_error;
mod rgb;

pub use cell_error::CellError;
pub use rgb::Rgb;

use std::sync::Arc;

use diacraft_doc::SheetRef;
use diacraft_formula::Currency;
use diacraft_units::{Quantity, Unit};

/// A point (`PNT`): two numbers with their units, and the sheet whose frame they are in. A point made
/// from another shape's cells is in that shape's frame whatever the cells mean, so the tag comes from the references; with
/// none the point is in the sheet's own frame (`frame` is `None`).
#[derive(Clone, Debug, PartialEq)]
pub struct Point {
    pub x: Quantity,
    pub y: Quantity,
    pub frame: Option<SheetRef>,
    /// Set when the references of the point name more than one sheet: the numbers are kept, and a
    /// function that carries the point between frames gives `#VALUE!`.
    pub mixed: bool,
}

/// What a `NURBS` or `POLYLINE` call makes: the numbers, in the order given.
#[derive(Clone, Debug, PartialEq)]
pub struct Constructor {
    pub kind: ConstructorKind,
    pub numbers: Vec<f64>,
}

/// Which constructor.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ConstructorKind {
    Nurbs,
    Polyline,
}

/// A value.
#[derive(Clone, Debug, PartialEq)]
pub enum Value {
    /// A number with its unit and dimension; a date is a number whose unit is [`Unit::Date`].
    Number(Quantity),
    /// A currency: the amount and its entry in the table of currencies, or `None` for the undefined currency (ID -1).
    Currency { amount: f64, currency: Option<&'static Currency> },
    /// A string.
    Text(Arc<str>),
    /// A Boolean.
    Bool(bool),
    /// A colour.
    Color(Rgb),
    /// A point.
    Point(Box<Point>),
    /// The result of `NURBS` or `POLYLINE`.
    Constructor(Box<Constructor>),
    /// A sheet.
    Sheet(Box<SheetRef>),
    /// A set of shapes: what the validation functions make and take (`functions/validation.rs`). Never stored in a cell, and never made outside a validation evaluation.
    Set(Arc<Vec<SheetRef>>),
    /// An error value.
    Error(CellError),
    /// The name of a function this evaluator does not have: the value is unknown, and the saved one stands.
    Unsupported(Arc<str>),
}

impl Value {
    /// A plain number, with no unit.
    pub fn num(x: f64) -> Value {
        Value::Number(Quantity::new(x, Unit::Unitless))
    }

    /// A number as stored, in a unit.
    pub fn stored(stored: f64, unit: Unit) -> Value {
        Value::Number(Quantity::new(stored, unit))
    }

    /// A date, given its serial.
    pub fn date(serial: f64) -> Value {
        Value::Number(Quantity::new(serial, Unit::Date))
    }

    /// A string.
    pub fn text(s: &str) -> Value {
        Value::Text(Arc::from(s))
    }

    /// An unsupported function.
    pub fn unsupported(name: &str) -> Value {
        Value::Unsupported(Arc::from(name))
    }

    /// The error, if this is one.
    pub fn error(&self) -> Option<CellError> {
        match self {
            Value::Error(e) => Some(*e),
            _ => None,
        }
    }

    /// Whether this is an error or an unsupported function: what an argument may be that a function must not work on, and which it
    /// hands back.
    pub(crate) fn is_failure(&self) -> bool {
        matches!(self, Value::Error(_) | Value::Unsupported(_))
    }

    /// The number, if this is one.
    pub fn quantity(&self) -> Option<Quantity> {
        match self {
            Value::Number(q) => Some(*q),
            _ => None,
        }
    }

    /// The bytes the value holds on the heap beyond itself, as accounted: its text, or its numbers.
    pub(crate) fn heap_bytes(&self) -> u64 {
        match self {
            Value::Text(t) => t.len() as u64,
            Value::Unsupported(n) => n.len() as u64,
            Value::Constructor(c) => 8 * c.numbers.len() as u64,
            // A set shares its list between the values that name it; a handle costs what the sheet reference it holds costs, at a generous count.
            Value::Set(s) => 64 * s.len() as u64,
            _ => 0,
        }
    }

    /// A short name of the kind, for messages and reports.
    pub fn kind_name(&self) -> &'static str {
        match self {
            Value::Number(q) if q.unit == Unit::Date => "date",
            Value::Number(_) => "number",
            Value::Currency { .. } => "currency",
            Value::Text(_) => "text",
            Value::Bool(_) => "bool",
            Value::Color(_) => "color",
            Value::Point(_) => "point",
            Value::Constructor(_) => "constructor",
            Value::Sheet(_) => "sheet",
            Value::Set(_) => "set",
            Value::Error(_) => "error",
            Value::Unsupported(_) => "unsupported",
        }
    }
}
