//! The kind of value (or of comparison) a salted cell was compared by.

/// The kind of value (or of comparison) a salted cell was compared by.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub enum SaltClass {
    Number,
    Date,
    Bool,
    Text,
    Colour,
    Currency,
    Point,
    Constructor,
    /// A cell compared by its error alone.
    Error,
}

impl SaltClass {
    /// Every class, once.
    pub const ALL: [SaltClass; 9] = [
        SaltClass::Number,
        SaltClass::Date,
        SaltClass::Bool,
        SaltClass::Text,
        SaltClass::Colour,
        SaltClass::Currency,
        SaltClass::Point,
        SaltClass::Constructor,
        SaltClass::Error,
    ];

    /// The word a report uses.
    pub fn word(self) -> &'static str {
        match self {
            SaltClass::Number => "number",
            SaltClass::Date => "date",
            SaltClass::Bool => "bool",
            SaltClass::Text => "text",
            SaltClass::Colour => "colour",
            SaltClass::Currency => "currency",
            SaltClass::Point => "point",
            SaltClass::Constructor => "constructor",
            SaltClass::Error => "error",
        }
    }

    pub(super) fn slot(self) -> usize {
        SaltClass::ALL.iter().position(|c| *c == self).unwrap_or(0)
    }
}
