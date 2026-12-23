//! What a button of the window, or `window.spellingAct`, does.

/// What a button of the window, or `window.spellingAct`, does.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Act {
    Ignore,
    IgnoreAll,
    Add,
    Change,
    ChangeAll,
    Delete,
    DeleteAll,
    Cancel,
}

impl Act {
    /// The word `window.spellingAct` takes for each, in the order of the card.
    pub(crate) const NAMES: [(&'static str, Act); 8] = [
        ("ignore", Act::Ignore),
        ("ignore_all", Act::IgnoreAll),
        ("add", Act::Add),
        ("change", Act::Change),
        ("change_all", Act::ChangeAll),
        ("delete", Act::Delete),
        ("delete_all", Act::DeleteAll),
        ("cancel", Act::Cancel),
    ];

    pub(crate) fn from_name(name: &str) -> Option<Act> {
        Self::NAMES.iter().find(|(word, _)| *word == name).map(|(_, act)| *act)
    }
}
