//! Where the edge to change is looked for.

/// Where the edge to change is looked for.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Aim {
    /// Under the pointer, else every edge: the keys.
    Pointer,
    /// Every edge of the shapes selected: the ribbon.
    All,
    /// At the right click that opened the menu, else every edge: the right-click rows.
    Menu,
}

impl Aim {
    pub(super) fn from_word(word: &str) -> Option<Aim> {
        match word {
            "pointer" => Some(Aim::Pointer),
            "all" => Some(Aim::All),
            "menu" => Some(Aim::Menu),
            _ => None,
        }
    }
}
