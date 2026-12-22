//! What the caller asked of snapping.

use diacraft_doc::Document;

use crate::snap::{
    Axis, Extras, Hovered, Nudge, OwnFrame, P, Query, SnapPage, SnapSettings, Snapped, Subject, Turn, Use, pin_of, snap_ext, snap_turn,
};

/// What the caller asked of snapping.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(in crate::cmd) struct Ask {
    pub zoom: f64,
    /// The screen's device pixels to a point (`scaling`): the grid drawn at it is the one snapped to. `None` is 1.
    pub scaling: Option<f64>,
    /// A move that keeps to this page axis (`lock`): the other axis does not move, and the free axis snaps.
    pub lock: Option<Axis>,
    /// The window's visible part of the page, `[x0, y0, x1, y1]` in paper inches (`view`): a size match looks only at the shapes that meet it.
    pub view: Option<[f64; 4]>,
    /// `keep: "proportions"`: a resize keeps the shape's own proportions and snaps inside them.
    pub keep: bool,
    /// The width over the height a resize keeps, when the caller has it (`snap.at`; a resize works it out from the shape's box).
    pub ratio: Option<f64>,
    /// How far the pointer is from the pin, in paper inches (`radius`): a turn needs it, for how far a shape's angle pulls and for the rotation handle's step.
    pub radius: Option<f64>,
    /// `nudge: {tick}`: the move is one press of an arrow key (the direction is `dx` and `dy`); the inner number is `tick`, how far it moves when nothing is ahead,
    /// in inches, and `None` is the ruler's tick at the zoom.
    pub nudge: Option<Option<f64>>,
    /// The press the command worked out from `nudge`, `dx` and `dy`: which way it goes and how far with nothing ahead.
    pub pressed: Option<Nudge>,
    /// The own frame of the one turned shape that moves (`snap::frame_of_shapes`), where the box the call snaps is: the command that has the shape sets it.
    pub frame: Option<OwnFrame>,
    /// The shapes the pointer came near (`hovered`): their extension lines pull a place while the options for them are on.
    pub hovered: Hovered,
}

impl Ask {
    /// An ask of nothing but the zoom: every word left out.
    pub(in crate::cmd::page) fn at_zoom(zoom: f64) -> Ask {
        Ask {
            zoom,
            scaling: None,
            lock: None,
            view: None,
            keep: false,
            ratio: None,
            radius: None,
            nudge: None,
            pressed: None,
            frame: None,
            hovered: Hovered::default(),
        }
    }

    /// What the snap is told besides the query.
    pub(in crate::cmd) fn extras(&self) -> Extras {
        Extras {
            lock: self.lock,
            view: self.view,
            keep: self.keep,
            ratio: self.ratio,
            nudge: self.pressed,
            frame: self.frame,
            scaling: self.scaling,
            hovered: self.hovered,
        }
    }
}

/// The snap of `subject` on the page read `read` (`None`: no such page, and the snap says nothing) by the document's settings, with the places of the shapes that move that are
/// pulled too (their connection points, in paper inches; none for a place). A resize's snap is `snap::snap_resize`.
pub(in crate::cmd) fn run_with(
    doc: &Document,
    read: Option<&SnapPage>,
    subject: Subject,
    using: Use,
    moving: &[u32],
    own_points: &[P],
    ask: Ask,
) -> Snapped {
    let Some(snap_page) = read else { return Snapped::default() };
    run_on(doc, snap_page, subject, using, moving, own_points, ask)
}

/// [`run_with`] on a page already read, so that a command with several things to snap reads the page and builds the index of its shapes once.
pub(in crate::cmd) fn run_on(
    doc: &Document,
    snap_page: &SnapPage,
    subject: Subject,
    using: Use,
    moving: &[u32],
    own_points: &[P],
    ask: Ask,
) -> Snapped {
    let settings = SnapSettings::of(doc);
    snap_ext(doc, snap_page, &settings, &Query { subject, using, moving, zoom: ask.zoom, own_points }, ask.extras())
}

/// The snap of a turn of the shape `id` to the angle `raw` (radians, what the pointer gives) with the pointer `radius` inches from the pin, on the page read `read`.
pub(in crate::cmd) fn run_turn(doc: &Document, read: Option<&SnapPage>, page: u32, id: u32, raw: f64, radius: f64, ask: Ask) -> Snapped {
    let Some(snap_page) = read else { return Snapped::default() };
    // The pin the shape turns about, where the angle mark is drawn (a shape's pin is not the middle of its box: `snap::pin_of`).
    let pivot = pin_of(doc, page, id).unwrap_or((0.0, 0.0));
    snap_turn(doc, snap_page, &SnapSettings::of(doc), &[id], Turn { pivot, angle: raw, radius, zoom: ask.zoom })
}
