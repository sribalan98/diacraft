//! The frames of the groups above shapes taken in document order, each group's pose read once for all the shapes in it, and how far the groups named have taken what is in them along the page.

use std::collections::HashMap;

use diacraft_doc::{ShapeRef, SheetRef};

use super::{Iso, NO_SHIFT};
use crate::draw::read::Reader;
use crate::draw::route::P;

/// The frames of the groups above shapes taken in document order, each group's pose read once for all the shapes in it, and how far the groups
/// named have taken what is in them along the page.
pub(super) struct Ancestry {
    /// For each group above the last shape: its place in the list that holds it, the frame of its members in the page's, and how far the groups named
    /// among it and the groups above it take their members along the page.
    stack: Vec<(u32, Iso, P)>,
    /// How far each group that was named has gone on the page, by its path. Only the groups that moved are here.
    shifts: HashMap<Vec<u32>, P>,
}

impl Ancestry {
    pub(super) fn new() -> Ancestry {
        Ancestry { stack: Vec::new(), shifts: HashMap::new() }
    }

    /// The frame of the parent of the shape at `at` in the page's, and how far the groups above it have taken it along the page: the identity and no shift
    /// for a shape at the top of the page. `at` follows, in document order, the shapes this was asked about before, and so follows its groups, which
    /// were placed (and [`Ancestry::went`]) before it.
    pub(super) fn parent_frame(&mut self, reader: &Reader<'_>, at: &ShapeRef) -> (Iso, P) {
        let groups = at.path.len().saturating_sub(1);
        // The groups above this shape that were above the last one too stay; the others were left, and are never entered again.
        let kept = self.stack.iter().zip(&at.path).take(groups).take_while(|(entry, here)| entry.0 == **here).count();
        self.stack.truncate(kept);
        for depth in kept..groups {
            let Some(ix) = at.path.get(depth) else { break };
            let (above, carried) = self.stack.last().map_or((Iso::IDENTITY, NO_SHIFT), |(_, iso, shift)| (*iso, *shift));
            let path = at.path.get(..=depth).map(<[u32]>::to_vec).unwrap_or_default();
            let own = self.shifts.get(&path).copied().unwrap_or(NO_SHIFT);
            let frame = above.after(&Iso::of_pose(&reader.pose(&SheetRef::Shape(ShapeRef { owner: at.owner, path }))));
            self.stack.push((*ix, frame, (carried.0 + own.0, carried.1 + own.1)));
        }
        self.stack.last().map_or((Iso::IDENTITY, NO_SHIFT), |(_, iso, shift)| (*iso, *shift))
    }

    /// The group at `at` goes `shift` along the page: what is in it goes with it.
    pub(super) fn went(&mut self, at: &ShapeRef, shift: P) {
        if shift != NO_SHIFT {
            self.shifts.insert(at.path.clone(), shift);
        }
    }
}
