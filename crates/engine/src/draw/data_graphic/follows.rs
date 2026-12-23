//! What a design that follows a field draws of it.

/// What a design that follows a field draws of it.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Follows {
    /// The number of the field between a minimum and a maximum.
    Number,
    /// The text of the field.
    Text,
}

impl Follows {
    /// The word the commands say it by.
    pub fn word(self) -> &'static str {
        match self {
            Follows::Number => "min_max",
            Follows::Text => "text",
        }
    }
}
