//! What [`write`](crate::draw::data_graphic::saved::write) puts into a master.

use super::super::definition::{Definition, Item};
use super::{Held, Saved};

/// What [`write`](crate::draw::data_graphic::saved::write) puts into a master.
pub(in crate::draw::data_graphic) struct Plan<'a> {
    /// The definition with the numbers its items have now, in list order.
    pub definition: &'a Definition,
    /// The number the next item takes.
    pub next: u32,
    /// What the master held, when it is replaced.
    pub old: Option<&'a Saved<'a>>,
    /// For each item, which item of `old` it was.
    pub origins: &'a [Option<usize>],
    /// For each item that draws, the master of its style.
    pub styles: &'a [Option<u32>],
}

impl<'a> Plan<'a> {
    /// Which item of the old definition item `i` was, and where the master held it.
    pub(super) fn was(&self, i: usize) -> Option<(&'a Item, &'a Held)> {
        let old = self.old?;
        let at = (*self.origins.get(i)?)?;
        Some((old.definition.items.get(at)?, old.held.get(at)?))
    }

    /// Whether item `i` says what it said before.
    pub(super) fn stays(&self, i: usize) -> bool {
        let now = self.definition.items.get(i);
        now.zip(self.was(i)).is_some_and(|(now, (before, _))| now.same_content(before))
    }
}
