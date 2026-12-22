//! Where the External Data window docks.

/// Where the External Data window docks.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub(crate) enum DataDock {
    /// Below the drawing area.
    #[default]
    Bottom,
    /// A pane of the right-hand dock.
    Right,
}

impl DataDock {
    /// The word the command, the settings and the window state call it.
    pub(crate) const fn word(self) -> &'static str {
        match self {
            DataDock::Bottom => "bottom",
            DataDock::Right => "right",
        }
    }

    pub(crate) fn from_word(word: &str) -> Option<DataDock> {
        [DataDock::Bottom, DataDock::Right].into_iter().find(|d| d.word() == word)
    }
}
