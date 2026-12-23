//! A shape read: the shape, its `draw:z-index`, and the box it takes up on the page.

use crate::ext::line_place::LinePlace;
use crate::index::PageShapes;
use crate::read::elements::shapes::Bounds;
use crate::read::elements::shapes::MemberPositions;
use crate::read::elements::shapes::frame_shows::EndCells;
use crate::read::elements::shapes::turned;
use diacraft_doc::Shape;

/// A shape read: the shape, its `draw:z-index`, and the box it takes up on the page.
pub(crate) struct Built {
    pub shape: Shape,
    pub z: Option<i64>,
    pub bounds: Bounds,
    /// The shape's own style carried tier 2, which was put over what the markup gave.
    pub tier2: bool,
    /// The shape's link to a master and the rows its carried `User` section was given for the title and the description of its element, whose texts may be the master's.
    pub given_alt: Option<(crate::index::MasterLink, Vec<&'static str>)>,
    pub(super) positions: Option<Box<MemberPositions>>,
    /// The points the shape takes up on the page where the box's corners are not them ([`turned::leaf_corners`], a turned group's place): what the box of a turned group round it is made of.
    pub(super) corners: Option<Box<turned::Corners>>,
    /// What tier 2 carried over the markup's turn and route.
    pub(super) carried: turned::Carried,
    /// The pin and the turn DiaCraft's data holds for a line in a group, put on it once the group has measured it ([`LinePlace::restore`]).
    pub(super) line_place: Option<LinePlace>,
    /// The angle a group holds in the group round it, from its entry, where the reader gives the same turn as another number: put on it once the group has measured it ([`turned::put_own_turn`]).
    pub(super) own_turn: Option<f64>,
    /// The markup shears the shape's frame.
    pub(super) sheared: bool,
    /// The keys of the tier-2 items that were stale (their native outputs changed) and were left out (tier 3).
    pub stale: Vec<crate::ext::fingerprint::Key>,
    /// The `Master` and `MasterShape` of the link that was left out as stale.
    pub stale_link: Option<crate::index::MasterLink>,
    /// The native outputs of the shape's markup that its tier-2 items rest on, as the file has them: what the writer stamps a missing fingerprint from.
    pub natives: Option<crate::ext::tier3::Natives>,
    /// The formulas of a member group's frame and pose from its entry: put over the cells the reader rebuilds once the group round it has measured the member in its own frame.
    pub(super) frame_formulas: Vec<(diacraft_doc::CellName, diacraft_doc::Cell)>,
    /// The ends of a member group that is a one-dimensional shape, from its entry: put on its sheet then too.
    pub(super) ends: Option<Box<EndCells>>,
}

impl Built {
    /// The points the shape takes up on the page.
    pub(super) fn points(&self) -> turned::Corners {
        self.corners.as_deref().copied().unwrap_or_else(|| turned::box_corners(self.bounds))
    }

    pub(super) fn index_stale(&mut self, index: &mut PageShapes) {
        if !self.stale.is_empty() {
            index.note_stale(self.shape.id, std::mem::take(&mut self.stale), self.stale_link.take());
        }
    }
}
