//! Why a match is not replaced.

/// Why a match is not replaced.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Why {
    /// It touches what a field shows.
    InField,
    /// The cell is worked out by a formula.
    Computed,
    /// The text it is in would be longer than the most a shape's text may be.
    TooLong,
    /// The result is not one that place can hold (an empty or too long name, a number in a cell of text, a control character).
    NotAllowed,
    /// The shape is on a locked layer, and a shape on a locked layer is not edited: a replace passes over it.
    Locked,
}

impl Why {
    /// The words for a person.
    pub fn words(self) -> &'static str {
        match self {
            Why::InField => "it is in a field, which is worked out and not typed over",
            Why::Computed => "its cell is worked out by a formula",
            Why::TooLong => "the text would be too long",
            Why::NotAllowed => "the result is not allowed there",
            Why::Locked => "its shape is on a locked layer, and a shape on a locked layer is not edited until the layer is unlocked",
        }
    }
}
