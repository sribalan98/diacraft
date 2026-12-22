//! Snapping: where a shape, or a point, that is being dropped, moved, resized or glued comes to rest.
//!
//! [`snap`] is a pure function of the document, a [`SnapPage`] (what a snap reads of a page once), the document's [`SnapSettings`], the zoom and what
//! moves: a point or a box, and the `ID`s of the shapes that move with it. It gives the distance to add and what each axis snapped to ([`Snapped`]).
//! Every length is in paper inches, y up; the page's cells, in drawing units, are divided once, in `grid` and `page`.
//!
//! The rules are `docs/commands/page.md`, "Snapping" and "Guides": the targets,
//! strength and order, `InhibitSnap`,
//! cost, glue to guides ([`hold`]) and extension lines ([`extend`]). Not done: a background page's shapes, a group's
//! members (a group is one box) and layers' own snap settings (`docs/gaps.md` F16).

pub mod angles;
pub mod dropped;
pub mod extend;
pub mod guides;
pub mod hold;
pub mod index;
pub mod label;
pub mod reads;
pub mod settings;
pub mod subject;

mod adapter;
mod anchor;
pub(crate) mod geometry;
mod glue;
mod grid;
mod hit;
mod members;
mod offers;
mod page;
mod rooms;
mod target;

pub use anchor::Anchor;
pub use angles::{Angles, MAX_ANGLES, NotAngles};
pub use dropped::{DropMaster, DropPreview, drop_copy, drop_preview, dropped_points, dropped_points_of_file, size_on_paper};
pub use extend::Extension;
pub use extend::hover::{Hovered, Looked, MAX_HOVERED, Over, hover};
pub use geometry::{
    MAX_BOX_MEMBERS, MAX_BUILD_ELEMENTS, MAX_BUILD_POINTS, MAX_BUILD_WORK, MAX_CONSTRUCTOR_BYTES, OutlineWork, PAGE_BUILD_BYTES, PAGE_BUILD_ELEMENTS,
    PAGE_BUILD_POINTS, PAGE_BUILD_WORK,
};
pub use glue::Glue;
pub use grid::{Axis, GridCells, GridLook, Ladder, Marks};
pub use hit::Hit;
pub use hold::Hold;
pub use index::{P, Rect, ShapeIndex};
pub use page::{GuideLine, GuidePoint, MAX_GUIDES, Margins, SlantedGuide, SnapPage};
pub use reads::{Counts, Kind, MAX_KEPT_BYTES, PageReads, counts, make_ready, reset_counts};
pub use settings::{Home, OPTIONS, OptionDef, STRENGTH_MAX, STRENGTHS, SnapSettings, Strength, StrengthDef, Word, blank_drawing, strength_pixels};
pub use subject::{BoxAt, MAX_OWN_SHAPES, MAX_SNAPPED_SHAPES, SubjectBounds, bounds_of, box_of, frame_of_shapes, is_square, own_points, pin_of};
pub use subject::{resized_by, snap_resize, snap_resize_ext, snap_resize_set, snaps_in_its_own_axes};
pub use target::Target;

use diacraft_doc::Document;
pub(crate) use geometry::{Budget, Purpose, outline_for};
pub(crate) use subject::{bounds_each, own_points_each};

/// The most shapes near a subject that a snap looks into.
pub const MAX_CANDIDATES: usize = 64;

/// The most library queries one call of [`snap`] makes: a box or a point is asked, then, when it snapped on one axis only, the other axis alone, and, when the
/// moving shapes have places of their own, the outlines apart; a resize that moves both sides of an axis is asked side by side. The engine's budgets (points,
/// pieces, pairs, outlines, connection rows) are the call's, not each query's.
pub const MAX_LIBRARY_QUERIES: usize = 3;

/// The most times a call reads the index for the shapes near a window: the library's own bound for one query (`craft_snap::MAX_GATHERS`: five windows to find
/// the candidates and the rest to check one on the geometry it would give) times [`MAX_LIBRARY_QUERIES`]. Each is cut at [`index::MAX_VISITS`] bucket entries,
/// so a call visits at most this many times that, whatever the page holds. (It was 3 before the library: once for the region of the subject and once along each
/// axis for the spacing.)
pub const MAX_GATHERS: usize = 16 * MAX_LIBRARY_QUERIES;

/// The most straight pieces of outline whose crossings a snap works out: the pieces near the subject, from the candidate shapes.
pub const MAX_PIECES: usize = 96;

/// How far from a box or a point, in paper inches, another shape may be and still line up with it (the dynamic grid and the alignment boxes): a shape
/// across the page is not what a drag lines up with. At the most [`MAX_CANDIDATES`] of the shapes within it are looked into, the nearest.
pub const ALIGN_REACH: f64 = 2.0;

/// How far from a box, in paper inches, the shapes whose gaps it matches may be: the neighbour, and the one beyond it.
const SPACING_REACH: f64 = 4.0;

/// The screen points per paper inch when none is given: 100% zoom (`ui-egui` `POINTS_PER_INCH`).
pub const DEFAULT_ZOOM: f64 = 96.0;

/// The most target points one query weighs, the most straight pieces of outline it tests, the shapes whose outlines it reads, the rows of a `Connection`
/// section it reads (a section with more is skipped whole), the places of the moving shapes it pulls, and the pairs of outlines whose crossings it works out.
/// Each is a cap on work: a query that meets one is `truncated`.
pub const MAX_TARGET_POINTS: usize = 4_096;
pub const MAX_TARGET_PIECES: usize = 16_384;
pub const MAX_OUTLINE_SHAPES: usize = 16;
pub const MAX_CONNECTION_ROWS: usize = 256;

/// The most rows of `Connection` sections that a query merges, over all the shapes it reads connection points of (the rows are counted over the shape, its
/// master and the styles and charged before any is merged; a shape whose section the query cannot pay for is read by its box only, and the query is `truncated`).
pub const MAX_CONNECTION_ROWS_PER_QUERY: usize = 1_024;
pub const MAX_OWN_POINTS: usize = 32;
const MAX_PATH_PAIRS: usize = 64;

/// What is being moved.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Subject {
    /// A place: a drawing tool's point, the end of a connector.
    Point(P),
    /// A box: the alignment box of the shapes that are being dropped or moved. Its edges and its middle (three anchors on each axis) are what snap.
    Box(Rect),
    /// A box whose edges are being dragged (a resize): only the edges named snap, and the middle does not.
    Edges(Rect, Edges),
}

/// The edges of a box that a resize drags.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Edges {
    pub left: bool,
    pub bottom: bool,
    pub right: bool,
    pub top: bool,
}

/// Whether the subject is being placed or being connected.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Use {
    /// A shape or a point put down: the snap targets (grid, ruler, guides, alignment boxes, dynamic grid, intersections).
    Place,
    /// The end of a connector: the glue targets as well (connection points, vertices, handles, outlines, guides).
    Connect,
}

/// What a snap is asked.
#[derive(Clone, Copy, Debug)]
pub struct Query<'a> {
    pub subject: Subject,
    pub using: Use,
    /// The `ID`s of the shapes that are moving, which are never a target.
    pub moving: &'a [u32],
    /// The screen points to a paper inch: the zoom (it sets a variable grid's pitch, and how far a target pulls in inches). [`DEFAULT_ZOOM`] if it is
    /// not a positive number.
    pub zoom: f64,
    /// For a box: places of the shapes that move (their connection points, at most [`MAX_OWN_POINTS`] are used) that may be pulled to the connection points,
    /// vertices, outlines and intersections of other shapes, as the corners and middles of the box are. Empty for a point.
    pub own_points: &'a [P],
}

/// A shape's own box on the page, turned about its middle: what its own sides, corners and proportions are made of. A call that is told the
/// subject's frame ([`Extras::frame`]) aligns its own sides with the like sides of shapes turned the same way, and with slanted guides parallel to them.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct OwnFrame {
    /// The middle of the box, in paper inches.
    pub centre: P,
    /// The box's size along its own x axis, which is the direction `angle` points, and along its own y axis, a quarter turn from it (counterclockwise).
    pub width: f64,
    pub height: f64,
    /// The direction of the box's own x axis, in radians (`atan2` of its x edge: a flipped shape's is turned a half turn).
    pub angle: f64,
}

/// Something to draw about a snap, derived from where the box lands: it holds on the geometry the snap returns (the library never gives a mark that does not).
#[derive(Clone, Debug, PartialEq)]
pub enum SnapMark {
    /// A line the landed box lies on: upright at x = `at` (`Axis::X`) or level at y = `at` (`Axis::Y`), drawn from `from` to `to`. `targets` are the kinds of
    /// target on it and `count` how many shapes (or guides) it stands for; `shape` the first. The segment runs from the box to the nearest shape on each side of
    /// it (the adoption's `line_span`), however many more lie beyond. **`normal`**: a line along one of a turned shape's own sides or a slanted guide is drawn
    /// from `from` to `to` all the same, and `normal` is the angle of its normal in radians within `[0, π)` (`at` is then its offset along that normal, and `axis` the page
    /// axis the normal is nearer to); `None` for a line along an axis.
    Line { axis: Axis, normal: Option<f64>, at: f64, from: P, to: P, targets: Vec<Target>, shape: Option<u32>, count: u32, hit: bool },
    /// A gap equal to another, drawn from `from` to `to` across the middle of the two shapes' overlap, with its length `value` and its `label` (the
    /// page's drawing units, at most three places). Gaps that run on from one another share a `chain` number; `own` says it is one of the box's own gaps. **`normal`**:
    /// a gap of a row of shapes turned alike runs along their own x or y axis, and `normal` is the angle of the direction the row runs in, in radians within `[0, π)`
    /// (the row's normal is the one the gap's own sides lie along; `axis` is the page axis nearer to the row); `None` for a gap along an axis.
    Gap { axis: Axis, normal: Option<f64>, from: P, to: P, value: f64, label: String, chain: u16, own: bool, hit: bool },
    /// A place of the box that lies on a target place.
    Place { at: P, target: Target, shape: Option<u32>, point: Option<u32>, hit: bool },
    /// A width or height of the resized box that another shape has too: `side` is the box's side, `matched` the other shape (its `ID` and side) that is nearest
    /// among those with that length, and `count` how many have it. `value` is the length and `label` its text.
    Size { value: f64, label: String, side: (P, P), matched: Option<(u32, (P, P))>, count: u32, hit: bool },
    /// A shape extension line: what is drawn of it, dotted, from where it starts on the shape (`points`: the two ends of a line, the places along a curve, or the one place of an
    /// extension point). `hit` says that the place was pulled to it; one that was not lies on it all the same, or is a stub of the newest source's, which shows where it may be followed.
    Extension { kind: Extension, points: Vec<P>, shape: u32, hit: bool },
    /// The angle a turn comes to equals another shape's (`matched`) or is a whole number of steps (`step`, in degrees); `label` is its text.
    Angle { pivot: P, degrees: f64, label: String, matched: Option<u32>, step: Option<f64>, hit: bool },
}

/// What a snap gave.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Snapped {
    /// What to add to the subject, in paper inches.
    pub dx: f64,
    pub dy: f64,
    /// What it snapped to: one hit for each axis that moved, or one for a place.
    pub hits: Vec<Hit>,
    /// What a connector's end landed on, for [`Use::Connect`].
    pub glue: Option<Glue>,
    /// The guides a box being placed is held to: a hit on a guide, for [`Use::Place`] of a box, with the Glue switch and glue to
    /// guides on. At most one for each axis; the commands write them with [`hold::hold_shapes`].
    pub holds: Vec<Hold>,
    /// What to draw, from where the box lands: every line it lies on, every equal gap, the places it meets, each with whether it was
    /// snapped to (`hit`). The window and `snap.marks` of the commands read these.
    pub marks: Vec<SnapMark>,
    /// For a resize that keeps the proportions: the box the dragged one comes to, which the snap and the ratio together decide (the edges' own changes are not
    /// enough, since the other axis follows).
    pub landed: Option<Rect>,
    /// For a resize of a turned or flipped shape (a call that was given [`Extras::frame`] and `Subject::Edges`): the box it comes to, in the shape's own axes. `dx` and `dy` are
    /// 0 for it, since no page axis is what its sides move along; [`snap_resize_ext`] works the box the command writes out of this.
    pub frame: Option<OwnFrame>,
    /// For a turn: the angle the shape comes to, in radians.
    pub turned: Option<f64>,
    /// Whether something that could have been a snap target was left out or measured by less than it is, for what it costs: the page holds more shapes than the index reads
    /// A query met a cap (more shapes near than it looks into, outlines, pieces, rows), or a turned shape that is a target is lined up by the box round its corners
    /// because the page's budget could not pay for the box round its paths (a shape that draws no path is not that).
    pub truncated: bool,
    /// How many of the moving shapes were aligned by the box round their corners where the box round their paths was meant: a turned shape whose paths the
    /// subject's budget could not pay for, one that draws no path, or a group of too many members. Set by the command that made the subject's box (`bounds_of`).
    pub corner_boxes: usize,
    /// The shapes the query looked at, and the shapes it took as candidates: the work it did, whatever the page holds.
    pub examined: usize,
    pub candidates: usize,
    /// The bucket entries the queries visited (a shape in several buckets once for each) and the target points they weighed: the rest of the work, with the
    /// rows merged that `diacraft_doc::work::rows_merged` counts. Each is bounded by a cap whatever the page holds, and a query that hits a cap is `truncated`.
    pub visited: usize,
    pub points: usize,
    /// The straight pieces of outline weighed (the elements of the paths read, the pieces the curves were estimated to make, the pairs of pieces crossed).
    pub pieces: usize,
    /// The straight pieces the curves of the outlines were estimated to flatten into (`osnap::Pieces::charged`), worked out before any curve was flattened:
    /// a curve too big or too far from the pointer is not charged and is not flattened.
    pub flattened: usize,
    /// The containers the query looked at to find the one the subject would join (the dynamic grid inside a container), at most [`crate::draw::container::MAX_ROOMS`].
    pub rooms_looked: usize,
    /// The pairs of a line guide and a connection point of the moving shapes the query weighed, at most [`MAX_GUIDES`] times [`MAX_OWN_POINTS`].
    pub guide_pairs: usize,
    /// The queries the call made of the library: those of the page's targets and the one of a container's room, at most [`MAX_LIBRARY_QUERIES`].
    pub queries: usize,
    /// What building the outlines the queries read cost: constructor bytes and points, path elements, spline work, and the sections left out for their cost. The box of the
    /// moving shapes is paid for by another budget, and its cost is [`SubjectBounds::cost`].
    pub outline: OutlineWork,
}

/// What a call may be told besides the query: the commands' new `snap` words (the window sends the same).
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Extras {
    /// A move that keeps to one page axis (a Shift-drag): the other axis moves not at all, to the bit, and the free axis snaps to everything a free
    /// move snaps to. A pull on the locked axis is ignored. Places (connection points, vertices, outlines) do not pull a locked move: the library does not
    /// offer a place to a move on a line (`docs/gaps.md`, F16).
    pub lock: Option<Axis>,
    /// The window's visible part of the page, `[x0, y0, x1, y1]` in paper inches: a size match looks only at shapes whose bounds meet it.
    /// `None`: every indexed shape.
    pub view: Option<[f64; 4]>,
    /// A resize that keeps the shape's own proportions (`keep: "proportions"`): from a corner the opposite corner stays, from a side the
    /// opposite side stays and the other axis grows about its middle, and the snap works inside the proportions.
    pub keep: bool,
    /// The width over the height a resize keeps: filled by [`snap_resize_ext`] from the shape's box when `keep` is asked; a call of [`snap_ext`] that has `keep`
    /// but no ratio keeps nothing.
    pub ratio: Option<f64>,
    /// An arrow key (`nudge: {tick}`): the box goes to the next place it can snap to along the axis, however far, and with none by `tick`.
    pub nudge: Option<Nudge>,
    /// The subject's own frame, when it is one shape turned by other than whole quarter turns ([`subject::frame_of_shapes`] makes it for a move and
    /// a resize makes its own). With a box (a move, a nudge) the query's rect is the box the shape aligns by on the page (round its paths) and the frame is where its own box
    /// is: the shape's own sides line up with the like sides of other shapes turned the same way and with slanted guides parallel to them, beside the rect's page lines. With
    /// `Subject::Edges` the frame is the box the resize drags to and the flags of `Edges` are its own sides, `left` and `right` the low and high side along its x axis, `bottom`
    /// and `top` along its y axis (a handle is mapped to its side through the shape's corners by [`snap_resize_ext`]); the answer's box is [`Snapped::frame`].
    pub frame: Option<OwnFrame>,
    /// The screen's device pixels to a point (a command's `snap.scaling`, the window's display scaling): the grid's lines a shape snaps to are the ones drawn at
    /// it. `None` is 1, 100% display scaling.
    pub scaling: Option<f64>,
    /// The shapes the pointer came near ([`hover`]), whose extension lines a place is pulled along while the options for them are on. None for a box.
    pub hovered: Hovered,
}

/// One press of an arrow key.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Nudge {
    /// The page axis the key moves along.
    pub axis: Axis,
    /// Whether it moves toward larger x or y (right, up).
    pub forward: bool,
    /// How far it moves when nothing is ahead: one ruler tick, in paper inches.
    pub tick: f64,
}

/// A turn by the rotation handle: the pointer's angle, and how far it is from the pin.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Turn {
    /// The pin the shape turns about, in paper inches: where the angle mark is drawn.
    pub pivot: P,
    /// The angle the pointer gives, in radians.
    pub angle: f64,
    /// How far the pointer is from the pin, in paper inches.
    pub radius: f64,
    /// The screen points to a paper inch.
    pub zoom: f64,
}

impl Snapped {
    /// The place `p` after the snap.
    pub fn apply(&self, p: P) -> P {
        (p.0 + self.dx, p.1 + self.dy)
    }
}

/// Whether a snap takes `zoom`, the screen points to a paper inch: a finite number above 0 **at which the strongest pull ([`STRENGTH_MAX`] points) is a distance on the page**. Below about
/// 5.6E-306 points to an inch the pull in inches is past the largest number, and an alignment, whose reach is at least a pull (`alignment_reach`), reached nothing: the
/// commands refuse such a zoom in words, and a query given one takes [`DEFAULT_ZOOM`], as for a zoom that is no number.
pub fn takes_zoom(zoom: f64) -> bool {
    zoom.is_finite() && zoom > 0.0 && (f64::from(STRENGTH_MAX) / zoom).is_finite()
}

/// How far from a subject, in paper inches, the shapes it lines up with may be at `zoom`: [`ALIGN_REACH`], or the strongest of the pulls of the points, the outlines and the guides when
/// that is farther, and the `overhang` of the places of the shapes that move with the subject beyond its box.
pub(crate) fn alignment_reach(strength: &Strength, zoom: f64, overhang: f64) -> f64 {
    let pull = f64::from(strength.points.max(strength.geometry).max(strength.guides)) / zoom;
    ALIGN_REACH.max(pull) + overhang
}

/// The step the rotation handle snaps to, in degrees, by how far the pointer is from the pin in screen points (ours): the inventory says
/// only that the further the pointer from the shape, the finer the steps, so they are 15 degrees near the shape, 5 further out, 1 further, and a tenth past that.
pub fn rotation_step(points_from_pin: f64) -> f64 {
    if points_from_pin < 110.0 {
        15.0
    } else if points_from_pin < 190.0 {
        5.0
    } else if points_from_pin < 300.0 {
        1.0
    } else {
        0.1
    }
}

/// Snaps a turn by the rotation handle (spec): the angle comes to another shape's angle when within the pull of 6 screen points at the
/// pointer (the angle whose tangent is 6 over the distance in points), which beats the step; else to the step of [`rotation_step`]. The match is on a full turn,
/// and needs the Snap switch; the step does not.
pub fn snap_turn(doc: &Document, page: &SnapPage, settings: &SnapSettings, moving: &[u32], turn: Turn) -> Snapped {
    adapter::snap_turn(doc, page, settings, moving, turn)
}

/// [`snap`] with the `Extras` of a command.
pub fn snap_ext(doc: &Document, page: &SnapPage, settings: &SnapSettings, query: &Query<'_>, extras: Extras) -> Snapped {
    adapter::snap_ext(doc, page, settings, query, extras)
}

/// Snaps the subject of `query` on `page` of `doc`, by `settings` (the options, and the [`Strength`] of each kind of target): the page's targets as `craft-snap` holds them
/// (`adapter.rs`), and what it gives told in this module's words. The commands and the window's drags call this one function, so they cannot disagree.
pub fn snap(doc: &Document, page: &SnapPage, settings: &SnapSettings, query: &Query<'_>) -> Snapped {
    adapter::snap(doc, page, settings, query)
}

#[cfg(test)]
#[path = "../../../unit-tests/crates/engine/src/snap/equal.rs"]
mod equal;

#[cfg(test)]
#[path = "../../../unit-tests/crates/engine/src/snap/oracle.rs"]
mod oracle;

#[cfg(test)]
#[path = "../../../unit-tests/crates/engine/src/snap/turned_cost.rs"]
mod turned_cost;

// The object snaps live in `craft-snap` now: this file is the oracle's (`oracle.rs`) and nothing else's.
#[cfg(test)]
#[path = "../../../unit-tests/crates/engine/src/snap/osnap.rs"]
mod osnap;

#[cfg(test)]
#[path = "../../../unit-tests/crates/engine/src/snap/zoom_tests.rs"]
mod zoom_tests;
