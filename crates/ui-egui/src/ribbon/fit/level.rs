//! The size of a group.

#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub enum Level {
    /// As designed.
    Full,
    /// Small icon buttons without labels.
    Compact,
    /// One button that opens the group.
    Folded,
}

impl Level {
    /// The next larger size, if there is one.
    pub(super) fn larger(self) -> Option<Level> {
        match self {
            Level::Full => None,
            Level::Compact => Some(Level::Full),
            Level::Folded => Some(Level::Compact),
        }
    }
}

#[cfg(test)]
#[path = "../../../../../unit-tests/crates/ui-egui/src/ribbon/fit/level/tests.rs"]
mod tests;
