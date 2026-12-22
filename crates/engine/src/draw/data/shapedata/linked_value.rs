//! A value of a data set as the cell of a linked field holds it.

use diacraft_calc::{Value as Calc, decode};
use diacraft_units::Unit;

use super::{Kind, Stored, coerce, held, is_unset_date, shown_of, truth};

/// A value of a data set as the cell of a linked field holds it.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) struct LinkedValue(pub(super) Stored);

impl LinkedValue {
    /// `text`, the value of a column of type `kind` (`None` for a blank cell), as that type's value with that type's unit, as a typed Shape Data value is: a number
    /// with no unit takes `unit` (the column's), an amount with no code takes `currency`. A text that is no value of the type is kept as text, and a text no file can hold is cut of what
    /// it cannot.
    pub(crate) fn new(kind: Kind, text: Option<&str>, unit: Option<&str>, currency: Option<&str>) -> LinkedValue {
        let Some(text) = text.map(held).filter(|t| !t.is_empty()) else { return LinkedValue(Stored::clear(kind)) };
        let with_code = match currency.filter(|_| kind == Kind::Currency && !text.ends_with(|c: char| c.is_ascii_alphabetic())) {
            Some(code) => format!("{text} {code}"),
            None => text.clone(),
        };
        LinkedValue(coerce(kind, &with_code, unit, "", &[]).unwrap_or_else(|_| Stored::of(text, Some("STR"))))
    }

    /// What the field would show for the value: the form Link Data compares a value by.
    pub(crate) fn shown(&self, kind: Kind) -> String {
        shown_of(kind, &self.0.v, self.0.u.as_deref(), "")
    }

    /// The number the value stands for: a number in the unit it is stored in (inches for a length, whatever unit was typed), a date as days, a duration in days, an amount of money, and
    /// 1 or 0 for a Boolean. `None` for a text, an empty value and a value that was kept as text because it is no value of the type.
    pub(crate) fn number(&self, kind: Kind) -> Option<f64> {
        let (v, u) = (self.0.v.as_str(), self.0.u.as_deref());
        if v.is_empty() || is_unset_date(kind, v, u) {
            return None;
        }
        let number = match kind {
            Kind::String | Kind::FixedList | Kind::VariableList => None,
            Kind::Boolean => truth(v).map(|on| if on { 1.0 } else { 0.0 }),
            Kind::Number | Kind::Duration => match decode(v, u, None) {
                Calc::Number(q) => Some(q.stored),
                _ => None,
            },
            Kind::Date => match decode(v, u.or(Some("DATE")), None) {
                Calc::Number(q) if q.unit == Unit::Date => Some(q.stored),
                _ => None,
            },
            Kind::Currency => match decode(v, u.or(Some("CY")), None) {
                Calc::Currency { amount, .. } => Some(amount),
                _ => None,
            },
        };
        number.filter(|n| n.is_finite())
    }
}
