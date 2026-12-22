//! What a field counts: a length, or an angle.

/// What a field counts: a length, or an angle.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Dim {
    Length,
    Angle,
}

impl Dim {
    pub(super) fn words(self) -> &'static str {
        match self {
            Dim::Length => "a length",
            Dim::Angle => "an angle",
        }
    }
}
