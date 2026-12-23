//! Auto Align, and Auto Align & Space: the shapes that connectors join moved into line with one another (Home, Arrange, Align and Position).
//!
//! The rules are to 6; `docs/commands/shapes.md` ("Auto Align, and Auto Align & Space") names what is ours. [`pair`] says
//! how far a child is from being in line with its parent, [`walk`] which shape is placed after which, [`stack`] which children of one parent stand in a column or a row, and [`spots`]
//! whether a shape would come to lie on another. Auto Align & Space puts each shape one space from the one it follows, on the same walk.
//!
//! **What it costs**: the reading of the scope, one pass over the connectors and a heap of them, and at most [`spots::MAX_LOOKS`] looks at a box near a shape that is moved.

mod pair;
mod placing;
mod spots;
mod stack;
mod walk;

pub use placing::{Aligned, autoalign, autoalign_space};

use crate::draw::move_lock::MoveLock;
use pair::Link;
use walk::Step;

/// Which shapes go along with which: those the walk reaches from a shape, directly or through others, up to a shape that something holds where it is.
struct Below {
    /// For each shape, its place in a list that holds every shape before those that go along with it, and how many of the list go with it, itself included.
    spans: Vec<(usize, usize)>,
}

impl Below {
    fn new(steps: &[Step], links: &[Link], stops: &[MoveLock]) -> Below {
        let parent = |step: &Step| {
            let held = stops.get(step.shape).copied().unwrap_or(MoveLock::NONE).any();
            step.by.filter(|_| !held).and_then(|k| links.get(k)).map(|link| link.from)
        };
        let mut sizes = vec![1_usize; stops.len()];
        // The walk reaches a shape after its parent, so from the last step back each shape is whole before it is added to its parent.
        for step in steps.iter().rev() {
            let size = sizes.get(step.shape).copied().unwrap_or(0);
            if let Some(sum) = parent(step).and_then(|p| sizes.get_mut(p)) {
                *sum += size;
            }
        }
        // Where the next shape that goes along with each is put, and where the next that goes with none is.
        let mut next = vec![0_usize; stops.len()];
        let mut free = 0_usize;
        let mut spans = vec![(0, 0); stops.len()];
        for step in steps {
            let size = sizes.get(step.shape).copied().unwrap_or(0);
            let slot = match parent(step).and_then(|p| next.get_mut(p)) {
                Some(slot) => slot,
                None => &mut free,
            };
            let at = *slot;
            *slot += size;
            if let (Some(span), Some(inside)) = (spans.get_mut(step.shape), next.get_mut(step.shape)) {
                (*span, *inside) = ((at, size), at + 1);
            }
        }
        Below { spans }
    }

    /// Whether shape `other` goes along with shape `n`.
    fn follows(&self, n: usize, other: usize) -> bool {
        match (self.spans.get(n), self.spans.get(other)) {
            (Some(&(from, size)), Some(&(at, _))) => at > from && at < from + size,
            _ => false,
        }
    }
}

#[cfg(test)]
#[path = "../../../../../unit-tests/crates/engine/src/draw/relayout/align/tests.rs"]
mod tests;
