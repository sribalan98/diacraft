//! Where a drag puts each shape it moves: the rule of [`hold_named`](crate::draw::protect::move_lock::hold_named), read once for a drag and then asked at each distance of the pointer, so that the window's ghost is where the release puts the shape.

use crate::draw::route::P;
use crate::snap::Axis;
use crate::snap::SnapMark;
use diacraft_sort::SharedSort as _;
use std::collections::HashMap;

/// The most shapes [`DragHolds::locked`] lists.
pub const MAX_LISTED: usize = 512;

/// Where a drag puts each shape it moves: the rule of `hold_named`, read once for a drag and then asked at each distance of the pointer, so
/// that the window's ghost is where the release puts the shape. A shape with no lock goes where the pointer does.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct DragHolds {
    /// For each shape a lock holds: where a distance of one along x, and of one along y, on the page takes it (the rule is linear).
    pub(super) held: HashMap<u32, [P; 2]>,
    /// Whether every shape the drag moves is held all along x (and y): no ghost moves on that axis.
    pub(super) all: (bool, bool),
}

impl DragHolds {
    /// How far the shape `id` goes when the pointer has gone `delta` (on the page).
    pub fn gone(&self, id: u32, delta: P) -> P {
        match self.held.get(&id) {
            Some([x, y]) => (x.0 * delta.0 + y.0 * delta.1, x.1 * delta.0 + y.1 * delta.1),
            None => delta,
        }
    }

    /// The shapes a lock holds in a drag that has gone `delta` (on the page), each with how far it goes, in the order of their `ID`s, at most [`MAX_LISTED`]: the shapes whose
    /// ghost is not where the pointer is. A shape with a lock on an axis the drag does not go along is not held by it, and is not listed.
    pub fn locked(&self, delta: P) -> Vec<(u32, P)> {
        let mut out: Vec<(u32, P)> = self.held.keys().map(|id| (*id, self.gone(*id, delta))).filter(|(_, went)| *went != delta).collect();
        out.shared_sort_by_key(|(id, _)| *id);
        out.truncate(MAX_LISTED);
        out
    }

    /// The marks of a snap that the ghosts of the drag still bear out: not a line or a gap of an axis that no ghost moves on, and no mark at all when none moves.
    pub fn marks(&self, mut marks: Vec<SnapMark>) -> Vec<SnapMark> {
        let (x, y) = self.all;
        if x || y {
            marks.retain(|mark| match mark {
                SnapMark::Line { axis, normal: None, .. } | SnapMark::Gap { axis, normal: None, .. } => !if *axis == Axis::X { x } else { y },
                _ => !(x && y),
            });
        }
        marks
    }
}
