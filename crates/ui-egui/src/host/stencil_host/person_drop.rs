//! A drop a person made, as the window follows it once the shape is there: on which page, and what kind of drop.

/// A drop a person made, as the window follows it once the shape is there: on which page, and what kind of drop.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum PersonDrop {
    /// One master dragged from the Shapes window, or inserted by Ctrl+Enter (`shape.drop`).
    One { page: u32 },
    /// Several masters inserted at once (`command.batch`).
    Many { page: u32 },
    /// A master put on an AutoConnect arrow (`connector.autoconnect`).
    Arrow { page: u32 },
}

impl PersonDrop {
    pub(super) fn page(self) -> u32 {
        match self {
            PersonDrop::One { page } | PersonDrop::Many { page } | PersonDrop::Arrow { page } => page,
        }
    }
}
