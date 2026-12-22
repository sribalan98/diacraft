//! Where a drag lands if the button comes up now, as the engine's snap gives it (`snapping.rs`): what the preview paints and what the release sends.

use diacraft_engine::draw::container::ListPlace;
use diacraft_engine::snap::{Axis, BoxAt};

use super::super::snapping::Mark;
use super::{LandKey, Target, Turning};
use crate::edit::connectors::legs::LegLanding;
use crate::edit::geom::P;
use crate::edit::handles::pin::Landed;

/// Where a drag lands if the button comes up now, as the engine's snap gives it (`snapping.rs`): what the preview paints and what the release sends.
/// Worked out once for each place of the pointer.
#[derive(Clone, Debug, Default)]
pub(in crate::edit) struct Landing {
    /// What it was worked out for.
    pub(super) key: Option<LandKey>,
    /// A move: the distance the pointer gives (as sent, with no hold: Shift's `lock` is the engine's), the page axis a Shift-drag keeps to, and the distance the shapes
    /// go, held to that axis and snapped.
    pub raw: P,
    pub lock: Option<Axis>,
    pub delta: P,
    /// A resize: the place, width and height the handle's drag gives and those the shape lands at, as sent; and the box it lands in, in the shape's own frame.
    /// `keep` is whether the proportions are kept (a corner always, a side with Shift), which the release asks of the engine with `snap`.
    pub raw_sized: Option<BoxAt>,
    /// The box the drag asks the command for (as the snap gave it), before the size locks: what the release sends when it sends no `snap`, and what says whether it changes anything.
    pub asked: Option<BoxAt>,
    /// The box the shape comes to: the box asked, as the shape's size locks leave it (`SizeLocks::frame_of`), which the preview shows.
    pub sized: Option<BoxAt>,
    pub frame: Option<(P, P)>,
    pub keep: bool,
    /// A turn.
    pub turn: Option<Turning>,
    /// A pin dragged: where it lands (`pin.rs`).
    pub pin: Option<Landed>,
    /// A join: where the connector begins. A join or a reshape: where the end dragged goes. A drawing tool: the connection point an end of the stroke comes to, if it comes to one
    /// (`draw.rs`).
    pub start: Option<Target>,
    pub end: Option<Target>,
    /// A leg dragged by hand: the line the pointer gives and the line it lands on (`legs.rs`).
    pub leg: Option<LegLanding>,
    /// A control handle's drag: where the handle comes to on the page, held to its row's axes (`controls.rs`).
    pub control: Option<P>,
    /// The Text tool's drag: the corners of the box. A drawing tool's: the two places, and the ends of a stroke that come to an extension line.
    pub corners: Option<(P, P)>,
    /// A drawing tool: whether a tangent of a curve holds the end of the line drawn (`extend.rs`).
    pub on_tangent: bool,
    /// A drag of a vertex or of the middle of a segment (`points.rs`): where it lands, snapped as a place is for a vertex.
    pub vertex: Option<P>,
    /// A drag of an eccentricity handle: the axis angle (degrees) and the ratio it gives.
    pub ecc: Option<(f64, f64)>,
    /// A guide's drag: where it goes, paper inches along its axis.
    pub guide_at: Option<f64>,
    /// A guide point's drag: where it goes, in paper inches.
    pub guide_point: Option<P>,
    /// What the snap pulled the drag to, drawn from where the box or the place lands.
    pub marks: Vec<Mark>,
    /// A move: where the Members and Separators moved would join a classifier list, one for each list (`list_place.rs`): the insertion bars.
    pub places: Vec<ListPlace>,
    /// Whether the release sends `snap`: not under Alt, and not while the page is not ready for the engine's snap (the first frames of a drag), where the preview shows the
    /// drag as it is and the release is what it showed.
    pub snap: bool,
    /// A move: the group that will take the shapes if the button comes up now, which wears the mark and which the release names as `into_group`.
    pub group: Option<u32>,
}

impl Landing {
    /// Whether it has been worked out (the drag is one, and the pointer has been seen since).
    pub fn worked_out(&self) -> bool {
        self.key.is_some()
    }
}
