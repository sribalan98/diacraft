//! Which shapes an Edit Data Graphic change is for.

/// Which shapes an Edit Data Graphic change is for.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum Scope {
    /// Every shape that has the data graphic.
    All,
    /// The shapes selected when the dialog opened: they get a copy of the data graphic.
    Selected,
}

impl Scope {
    pub(super) fn word(self) -> &'static str {
        match self {
            Scope::All => "all",
            Scope::Selected => "selected",
        }
    }
}
