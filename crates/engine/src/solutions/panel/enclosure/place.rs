//! The spaces a part is in or is aimed at: one, or for a double-pole breaker one and the next of its column.

/// The spaces a part is in or is aimed at: one, or for a double-pole breaker one and the next of its column.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(in crate::solutions::panel) struct Place {
    /// The lower space number.
    pub first: u32,
    pub double: bool,
}

impl Place {
    /// The space numbers, the lower first.
    pub(in crate::solutions::panel) fn spaces(self) -> impl Iterator<Item = u32> {
        [Some(self.first), self.double.then(|| self.first.saturating_add(2))].into_iter().flatten()
    }
}
