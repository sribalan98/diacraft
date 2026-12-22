//! The sources of the extension lines, the newest first.

use super::{MAX_HOVERED, Over, Source};

/// The sources of the extension lines, the newest first.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Hovered {
    pub(super) held: [Option<Source>; MAX_HOVERED],
    /// Whether the lines of the newest are not shown until one is followed.
    pub(super) quiet: bool,
}

impl Hovered {
    /// The sources `list` names, the newest first; those past [`MAX_HOVERED`] are left out.
    pub fn new(list: &[Over]) -> Hovered {
        Hovered::of(list.iter().map(|over| Source { over: *over, traced: false }))
    }

    pub(super) fn of(sources: impl Iterator<Item = Source>) -> Hovered {
        let mut held = [None; MAX_HOVERED];
        for (slot, source) in held.iter_mut().zip(sources) {
            *slot = Some(source);
        }
        Hovered { held, quiet: false }
    }

    pub(super) fn sources(&self) -> impl Iterator<Item = Source> + '_ {
        self.held.iter().flatten().copied()
    }

    /// The sources, the newest first.
    pub fn list(&self) -> impl Iterator<Item = Over> + '_ {
        self.sources().map(|source| source.over)
    }

    pub fn is_empty(&self) -> bool {
        self.sources().next().is_none()
    }

    /// The same sources, whose lines show only where one is followed: for the place a drag began at.
    pub fn quiet(self) -> Hovered {
        Hovered { quiet: true, ..self }
    }
}
