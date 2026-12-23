//! Which kind of document an id names.

/// Which kind of document an id names.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum DocKind {
    /// The session's drawing.
    Drawing,
    /// A stencil open for editing.
    Stencil,
    /// A master drawing window.
    Master,
}

impl DocKind {
    /// The word `document.list` says for the kind.
    pub(crate) const fn word(self) -> &'static str {
        match self {
            DocKind::Drawing => "drawing",
            DocKind::Stencil => "stencil",
            DocKind::Master => "master",
        }
    }
}
