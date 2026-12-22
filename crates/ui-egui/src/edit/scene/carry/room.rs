//! What the shapes of one page share, and how much is left of it: the members read so far, and what is left of the vertices and bytes of constructors and of the looks into the text blocks of members that are not read as items.

use super::Spent;
use crate::edit::scene::{MAX_MEMBERS, MAX_SHAPE_VERTICES, Reading, VERTEX_BYTES};

/// The most bytes of one `PolylineTo` constructor that a shape's room lets be read: more is refused whatever the page has left.
const SHAPE_CONSTRUCTOR_BYTES: usize = (MAX_SHAPE_VERTICES + 1) * VERTEX_BYTES;

/// What the shapes of one page share, and how much is left of it: the members read so far, and what is left of the vertices and bytes of constructors and of the looks into the
/// text blocks of members that are not read as items.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(in crate::edit::scene) struct Room {
    members: usize,
    vertices: usize,
    bytes: usize,
    visits: usize,
}

impl Room {
    /// The room that is left in `reading` when `members` members have been read.
    pub(in crate::edit::scene) fn of(reading: &Reading<'_>, members: usize) -> Room {
        Room { members, vertices: reading.polylines.vertices.get(), bytes: reading.polylines.bytes.get(), visits: reading.visits.get() }
    }

    pub(super) fn spent_to(self, end: Room) -> Spent {
        Spent {
            members: end.members.saturating_sub(self.members),
            vertices: self.vertices.saturating_sub(end.vertices),
            bytes: self.bytes.saturating_sub(end.bytes),
            visits: self.visits.saturating_sub(end.visits),
        }
    }

    /// Whether the room that is left after a read that [`Span::ample`](crate::edit::scene::carry::Span::ample) says no limit of the page bound is still more than any limit could bind in a read of the same shape: the very read,
    /// then, whatever the room at its start.
    pub(super) fn spares(self, spent: &Spent) -> bool {
        self.members.saturating_add(spent.members) < MAX_MEMBERS
            && self.vertices >= spent.vertices.saturating_add(MAX_SHAPE_VERTICES)
            && self.bytes >= spent.bytes.saturating_add(SHAPE_CONSTRUCTOR_BYTES)
            && self.visits > spent.visits
    }

    /// Whether what the page shares is as much as a read that left `self` could have been bound by none of: the room at the end of a read, for [`Span::ample`](crate::edit::scene::carry::Span::ample).
    pub(super) fn is_ample(self) -> bool {
        self.members < MAX_MEMBERS && self.vertices >= MAX_SHAPE_VERTICES && self.bytes >= SHAPE_CONSTRUCTOR_BYTES && self.visits >= 1
    }
}

#[cfg(test)]
#[path = "../../../../../../unit-tests/crates/ui-egui/src/edit/scene/carry/room/tests.rs"]
mod tests;
