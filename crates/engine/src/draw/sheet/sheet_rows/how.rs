//! What a delete did to the row or the section.

/// What a delete did to the row or the section.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum How {
    /// It was taken out.
    Removed,
    /// It is given by a master or a style: the sheet holds a deleted row or section (`Del`) in its place.
    Marked,
}

impl How {
    pub fn word(self) -> &'static str {
        match self {
            How::Removed => "removed",
            How::Marked => "marked",
        }
    }
}
