//! The engine's side of `craft-snap`: what a page gives the shared library as targets, what a query asks of it, and what it gives told in the
//! engine's words ([`Snapped`], [`Hit`]).
//!
//! **The targets** of a page (`targets.rs`) are built once for a gesture or a command and kept on the [`SnapPage`] (`TargetsCache`), which keeps the last set it built with its
//! shapes and the last without: the guides and the page margins as lines, and each indexed top-level shape that does not move as an object framed by its corners, with the box
//! round them as its bounds. A snap that needs no shape reads none. **The policy** is the engine's and is passed as data on each query: the document's [`Strength`] as
//! the pulls, as the priorities (`rank_of`), and the rest of `Policy` (`policy.rs`). **What stays here:** the shapes' cells (frames,
//! connection points, outlines under their budgets), `InhibitSnap`, the Snap and Glue switches, and the mapping of a hit to [`Target`], [`Anchor`],
//! `Glue` and `Hold`. The unit tests hold this module equal to a test-only oracle (`oracle.rs`, `equal.rs`).

mod call;
mod doc_detail;
mod guide_point;
mod kinds;
mod opts;
mod policy;
mod room;
mod rules;
mod same_place;
mod targets;
mod targets_cache;

use std::collections::HashMap;
use std::sync::Arc;

use craft_snap as cs;
use diacraft_doc::Document;
use kurbo::{BezPath, Point};

use super::Nudge;
use super::geometry;
use super::index::MAX_VISITS;
use super::label;
use super::{
    Anchor, Axis, DEFAULT_ZOOM, Extras, Hit, MAX_CANDIDATES, MAX_CONNECTION_ROWS_PER_QUERY, MAX_OWN_POINTS, MAX_PATH_PAIRS, MAX_TARGET_PIECES,
    MAX_TARGET_POINTS, OwnFrame, P, Query, Rect, SPACING_REACH, SnapMark, SnapPage, SnapSettings, Snapped, Strength, Subject, Target, Turn, Use,
};

pub(super) use call::rank_of;
pub(super) use policy::Policy;
pub(super) use targets_cache::{TargetsCache, price};

use self::call::{Call, holds_of, with_marks_of};
use self::doc_detail::DocDetail;
use self::kinds::Kinds;
use self::opts::Opts;
use self::rules::Rules;
use self::targets::targets_for;

// Extended: the order kinds of target win in, strongest first. An extension point ranks as a vertex and an extension line as an alignment;
// `offers.rs` weighs them.
const PRIORITY_CONNECTION_POINT: u8 = 0;
const PRIORITY_VERTEX: u8 = 1;
const PRIORITY_HANDLE: u8 = 2;
const PRIORITY_INTERSECTION: u8 = 3;
const PRIORITY_GUIDE: u8 = 4;
const PRIORITY_OUTLINE: u8 = 5;
const PRIORITY_ALIGNMENT: u8 = 6;
const PRIORITY_GRID: u8 = 7;
const PRIORITY_RULER: u8 = 8;

struct Cached {
    /// The `ID`s of the shapes that move, sorted.
    moving: Vec<u32>,
    objects: bool,
    /// Whether the guides that lie along no axis are in the set: a subject with sides of its own turned off the page's axes is told them, and a point is not.
    slanted: bool,
    /// The policy the set was built by: a shape that draws no line has no lines (`no_line_is_no_target`), and a turned shape is bounded by its paths (`path_boxes`).
    policy: Policy,
    built: Built,
}

/// A target set, and how many of its objects are bounded by their corners where their paths were meant, for what the paths cost: turned targets, not moving, that the
/// page's budget could not pay for. A result that lines something up by them is `truncated`.
#[derive(Clone)]
struct Built {
    targets: Arc<cs::Targets>,
    by_corners_for_cost: usize,
    /// The shapes whose layers allow no glue: a connector's end is pulled to none of their connection points or outlines and glued to none of them.
    no_glue: Arc<std::collections::HashSet<u32>>,
}

/// What one call of [`snap`] spent over all the library queries it made (a box asked on each axis alone, outlines asked apart, a resize asked side by side):
/// the budgets of the engine are the call's, so a query that asks the library more than once is charged as one.
struct Spent {
    /// The rows of `Connection` sections the call may still merge.
    rows_left: usize,
    /// The shapes whose outlines were read.
    outlined: usize,
    /// What building the outlines cost.
    geometry: geometry::Budget,
    /// The outlines already built in this call, by the shape's `ID`: a later query of the call that asks for the same shape (the outlines are asked apart when the moving
    /// shapes have places of their own, after the vertices and crossings were asked for) is given the paths of the first and is charged nothing, so the budgets above are
    /// for the call's distinct shapes, as they were for the one query the old function made.
    outlines_read: HashMap<u32, Vec<BezPath>>,
    /// Whether the detail source left something out for its cost.
    cut: bool,
    /// The library queries made.
    queries: u32,
    examined: u64,
    visited: u64,
    candidates: u64,
    points: u64,
    pieces: u64,
    flattened: u64,
    pairs: u64,
    /// The containers a question for a room looked at.
    rooms_looked: usize,
    /// The pairs of a line guide and a connection point of the moving shapes weighed for a pull (`guide_point.rs`).
    guide_pairs: usize,
}

/// What a query does about the outlines of other shapes (`Kind::Nearest`).
#[derive(Clone, Copy, PartialEq, Eq)]
enum OutlineMode {
    Normal,
    /// The outlines are not pulled to.
    Without,
    /// Only the outlines are pulled to, and only by the nine places of the box: the library offers each point of an outline to every place of the subject, the
    /// moving shapes' own connection points among them, and the engine always paired a point with the place it was found for and left the own places out.
    Alone,
}

impl Spent {
    fn new() -> Spent {
        Spent {
            rows_left: MAX_CONNECTION_ROWS_PER_QUERY,
            outlined: 0,
            geometry: geometry::Budget::new(),
            outlines_read: HashMap::new(),
            cut: false,
            queries: 0,
            examined: 0,
            visited: 0,
            candidates: 0,
            points: 0,
            pieces: 0,
            flattened: 0,
            pairs: 0,
            rooms_looked: 0,
            guide_pairs: 0,
        }
    }

    /// The library's budget for the next query: the engine's caps less what the call has spent.
    #[expect(clippy::cast_possible_truncation, reason = "the caps MAX_VISITS, MAX_CANDIDATES and MAX_OWN_POINTS fit u32")]
    fn budget(&self) -> cs::Budget {
        let left = |cap: usize, spent: u64| u32::try_from((cap as u64).saturating_sub(spent)).unwrap_or(u32::MAX);
        cs::Budget {
            window_visits: MAX_VISITS as u32,
            candidates: MAX_CANDIDATES as u32,
            own: MAX_OWN_POINTS as u32,
            points: left(MAX_TARGET_POINTS, self.points),
            outlines: MAX_CANDIDATES as u32,
            pieces: left(MAX_TARGET_PIECES, self.pieces),
            pairs: left(MAX_PATH_PAIRS, self.pairs),
            row: MAX_CANDIDATES as u32,
            ..cs::Budget::default()
        }
    }

    fn add(&mut self, work: &cs::Work) {
        self.queries = self.queries.saturating_add(1);
        self.examined = self.examined.saturating_add(work.examined);
        self.visited = self.visited.saturating_add(work.visited);
        self.candidates = self.candidates.saturating_add(work.candidates);
        self.points = self.points.saturating_add(work.points);
        self.pieces = self.pieces.saturating_add(work.pieces);
        self.flattened = self.flattened.saturating_add(work.flattened);
        self.pairs = self.pairs.saturating_add(work.pairs);
    }

    /// The counters of the call, told in the engine's words.
    fn tell(&self, out: &mut Snapped) {
        out.examined = to_usize(self.examined);
        out.visited = to_usize(self.visited);
        out.candidates = to_usize(self.candidates);
        out.points = to_usize(self.points);
        out.pieces = to_usize(self.pieces);
        out.flattened = to_usize(self.flattened);
        out.rooms_looked = self.rooms_looked;
        out.guide_pairs = self.guide_pairs;
        out.queries = to_usize(u64::from(self.queries));
        out.outline = self.geometry.spent();
        out.truncated |= self.cut;
    }
}

fn id_of(id: u32) -> cs::Id {
    cs::Id(u64::from(id))
}

fn axis_of(axis: Axis) -> cs::Axis {
    match axis {
        Axis::X => cs::Axis::X,
        Axis::Y => cs::Axis::Y,
    }
}

/// The frame of a shape from its corners on the page (in the order of its own frame), if they make a rectangle with a size: its size is the shape's
/// width and height as drawn, its angle that of its own x edge.
pub(super) fn frame_of(corners: &[P; 4]) -> Option<cs::TurnedBox> {
    let p = |i: usize| corners.get(i).map(|c| Point::new(c.0, c.1));
    let (c0, c1, c2, c3) = (p(0)?, p(1)?, p(2)?, p(3)?);
    let (u, v) = (c1 - c0, c3 - c0);
    let (w, h) = (u.hypot(), v.hypot());
    let skew = (c2 - c1 - v).hypot().max((c3 + u - c2).hypot());
    // A billionth of the sides and the rounding of the corners (at 1e8 inches a corner is known to 1.5e-8, so the sides of a turned shape there
    // are not square to a billionth).
    let noise = super::index::corner_noise(corners);
    let tol = 1.0e-9 * (w + h).max(1.0) + 4.0 * noise;
    if !(w.is_finite() && h.is_finite() && w > 0.0 && h > 0.0) || noise >= w.min(h) || u.dot(v).abs() > tol * w.max(h) || skew > tol {
        return None;
    }
    Some(cs::TurnedBox { centre: c0.midpoint(c2), size: kurbo::Size::new(w, h), angle: u.y.atan2(u.x) })
}

/// [`frame_of`] with the direction of the shape's own x axis taken from its cells (`cells`, in radians) when the corners agree with it within the rounding of their numbers: the
/// corners' `atan2` is known to the rounding of the corners over the shape's size, which is a few steps of the pin's distance from the origin, and a line along a side that is
/// off by that angle is off by it times the distance (a slanted guide, whose angle is exact, then does not meet the shape's side where it is drawn).
pub(super) fn frame_from(corners: &[P; 4], cells: f64) -> Option<cs::TurnedBox> {
    let mut f = frame_of(corners)?;
    let d = (f.angle - cells).rem_euclid(std::f64::consts::TAU);
    let d = d.min(std::f64::consts::TAU - d);
    if cells.is_finite() && d <= 1.0e-6 + 8.0 * super::index::corner_noise(corners) / f.size.width.min(f.size.height) {
        f.angle = cells;
    }
    Some(f)
}

/// The own frame of a shape from its corners on the page (and the direction of its own x axis by its cells, `cells`), when it is turned by other than whole quarter turns and the
/// corners make a rectangle with a size.
pub(super) fn own_frame(corners: &[P; 4], cells: f64) -> Option<OwnFrame> {
    if !super::index::is_turned(corners) {
        return None;
    }
    let f = frame_from(corners, cells)?;
    Some(OwnFrame { centre: (f.centre.x, f.centre.y), width: f.size.width, height: f.size.height, angle: f.angle })
}

/// The library's settings for a query: the engine's policy (as priorities and the ranked choice, places before lines, the spacing reach, and what the policy
/// says of places on a line of travel) and the rules of the query (`rules`). `align_reach` is how far across another shape may be and still be lined up with: `None`
/// anywhere on the page.
fn settings_of(policy: Policy, rules: &Rules, align_reach: Option<cs::Reach>) -> cs::Settings {
    cs::Settings {
        kinds: rules.table(),
        choose: cs::Choose::Ranked,
        places: cs::Places::First,
        matching: policy.matching,
        frames: cs::Frames { page: true, own: policy.turned_sides },
        align_reach,
        spacing_reach: cs::SpacingReach { times: 4.0, at_least: SPACING_REACH },
        spacing_row: policy.spacing_row,
        spacing_gaps: policy.spacing_gaps,
        size_axes: cs::SizeAxes::SameAxis,
        angle_period: std::f64::consts::TAU,
        marks: policy.marks,
        coincide: cs::Coincide::default(),
        line_span: policy.line_span,
        locked_places: policy.locked_places,
        nudge_places: policy.nudge_places,
    }
}

/// Snaps the subject of `query` on `page` of `doc`, by `settings` (its options and its [`Strength`]).
pub(super) fn snap(doc: &Document, page: &SnapPage, settings: &SnapSettings, query: &Query<'_>) -> Snapped {
    snap_ext(doc, page, settings, query, Extras::default())
}

/// [`snap`] with the `Extras` of a command.
pub(super) fn snap_ext(doc: &Document, page: &SnapPage, settings: &SnapSettings, query: &Query<'_>, extras: Extras) -> Snapped {
    snap_in(Policy::ADOPTED, extras, doc, page, settings, query)
}

fn snap_in(policy: Policy, extras: Extras, doc: &Document, page: &SnapPage, settings: &SnapSettings, query: &Query<'_>) -> Snapped {
    let mut call = Call { policy, doc, page, settings, extras, spent: Spent::new(), room: None };
    let mut out = call.solve(query);
    if let Subject::Point(p) = query.subject {
        call.offer(query, p, &mut out);
    }
    call.spent.tell(&mut out);
    out
}

fn to_usize(n: u64) -> usize {
    usize::try_from(n).unwrap_or(usize::MAX)
}

/// The engine's target kind of a library kind.
fn target_of(kind: cs::Kind) -> Option<Target> {
    Some(match kind {
        cs::Kind::Guide => Target::Guide,
        cs::Kind::Edge | cs::Kind::Centre => Target::Alignment,
        cs::Kind::Layout => Target::PageMargin,
        cs::Kind::Grid => Target::Grid,
        cs::Kind::Ruler => Target::Ruler,
        cs::Kind::Spacing => Target::Spacing,
        cs::Kind::Size => Target::Size,
        cs::Kind::Angle => Target::Angle,
        cs::Kind::AngleStep => Target::AngleStep,
        cs::Kind::Point(_) => Target::ConnectionPoint,
        cs::Kind::Corner | cs::Kind::SideMiddle => Target::Handle,
        cs::Kind::Vertex => Target::Vertex,
        cs::Kind::Nearest => Target::Outline,
        cs::Kind::Intersection => Target::Intersection,
        _ => return None,
    })
}

/// The page axis nearer to a direction (the normal of a family of lines): the axis of a line along an axis, and for any other direction the one it is closer to.
fn axis_back(d: cs::Direction) -> Axis {
    let a = d.angle();
    if a < std::f64::consts::FRAC_PI_4 || a >= 3.0 * std::f64::consts::FRAC_PI_4 { Axis::X } else { Axis::Y }
}

/// The page axis a direction is, within the library's tolerance for two directions to be one; `None` for any other (a turned shape's own side, a slanted guide).
fn page_axis(d: cs::Direction) -> Option<Axis> {
    let (a, tol) = (d.angle(), cs::Coincide::default().angle);
    if a <= tol || std::f64::consts::PI - a <= tol {
        Some(Axis::X)
    } else if (a - std::f64::consts::FRAC_PI_2).abs() <= tol {
        Some(Axis::Y)
    } else {
        None
    }
}

/// The angle of the normal of a direction that is not a page axis (the `turn` of a hit or a mark).
fn normal_of(d: cs::Direction) -> Option<f64> {
    page_axis(d).is_none().then(|| d.angle())
}

/// The library's marks in the engine's words. A mark of a kind the engine has no word for is left out; one along a direction that is not a page axis is told with its `normal`.
fn marks_of(res: &cs::Snapped, page: &SnapPage) -> Vec<SnapMark> {
    let unit = page.grid.ruler_unit;
    let p = |p: Point| (p.x, p.y);
    let shape = |id: Option<cs::Id>| id.and_then(|i| u32::try_from(i.0).ok());
    res.marks
        .iter()
        .filter_map(|m| match m {
            cs::Mark::Line { direction, offset, segment, kinds, first, count, hit } => {
                let mut targets: Vec<Target> = Vec::new();
                for t in kinds.iter().filter_map(|k| target_of(*k)) {
                    if !targets.contains(&t) {
                        targets.push(t);
                    }
                }
                Some(SnapMark::Line {
                    axis: axis_back(*direction),
                    normal: normal_of(*direction),
                    at: *offset,
                    from: p(segment.p0),
                    to: p(segment.p1),
                    targets,
                    shape: shape(*first),
                    count: *count,
                    hit: *hit,
                })
            }
            cs::Mark::Gap { direction, segment, value, chain, subject, hit } => Some(SnapMark::Gap {
                axis: axis_back(*direction),
                normal: normal_of(*direction),
                from: p(segment.p0),
                to: p(segment.p1),
                value: *value,
                label: label::length(*value, page.k, unit),
                chain: *chain,
                own: *subject,
                hit: *hit,
            }),
            cs::Mark::Size { value, side, matched, count, hit } => Some(SnapMark::Size {
                value: *value,
                label: label::length(*value, page.k, unit),
                side: (p(side.p0), p(side.p1)),
                matched: matched.and_then(|(id, l)| Some((u32::try_from(id.0).ok()?, (p(l.p0), p(l.p1))))),
                count: *count,
                hit: *hit,
            }),
            cs::Mark::Angle { pivot, angle, matched, step, hit } => Some(SnapMark::Angle {
                pivot: p(*pivot),
                degrees: angle.to_degrees(),
                label: label::angle(angle.to_degrees()),
                matched: shape(*matched),
                step: step.map(f64::to_degrees),
                hit: *hit,
            }),
            cs::Mark::Place { at, kind, id, number, hit } => {
                let target = target_of(*kind)?;
                Some(SnapMark::Place {
                    at: p(*at),
                    target,
                    shape: shape(*id),
                    point: number.filter(|_| target == Target::ConnectionPoint),
                    hit: *hit,
                })
            }
        })
        .collect()
}

/// A turn by the rotation handle (`snap_turn`): one library query on the page's angles and the step, charged like any call.
pub(super) fn snap_turn(doc: &Document, page: &SnapPage, settings: &SnapSettings, moving: &[u32], turn: Turn) -> Snapped {
    let mut out = Snapped::default();
    let finite = [turn.pivot.0, turn.pivot.1, turn.angle, turn.radius].iter().all(|v| v.is_finite());
    if !finite {
        return out;
    }
    let zoom = if super::takes_zoom(turn.zoom) { turn.zoom } else { DEFAULT_ZOOM };
    let policy = Policy::ADOPTED;
    // The step is the handle's, and needs no switch; matching another shape's angle is a snap, and needs the Snap switch (and a page that does not inhibit it).
    let matching = settings.snap && !page.inhibit;
    let step = super::rotation_step(turn.radius.max(0.0) * zoom).to_radians();
    let rules = Rules {
        strength: settings.strength,
        kinds: Kinds::default(),
        lines_up: false,
        spacing: false,
        size: false,
        angle: matching,
        step: true,
        guides: false,
        guide_points: false,
        margins: false,
        grid: false,
        ruler: false,
    };
    let call = Call { policy, doc, page, settings, extras: Extras::default(), spent: Spent::new(), room: None };
    let targets = targets_for(doc, page, moving, matching, false, policy).targets;
    let settings_cs = settings_of(policy, &rules, None);
    let q = cs::Query {
        subject: cs::Subject::Rotate {
            pivot: Point::new(turn.pivot.0, turn.pivot.1),
            angle: turn.angle,
            radius: turn.radius.max(0.0),
            step: Some((step, 0.0)),
        },
        zoom,
        settings: &settings_cs,
        constraint: cs::Constraint::None,
        rounding: cs::Rounding::None,
        lattices: &[],
        view: None,
        budget: call.spent.budget(),
    };
    let res = cs::snap(&targets, &q, &mut cs::NoDetail);
    out.truncated = res.work.truncated || (matching && page.shapes(doc).truncated);
    out.turned = res.angle.filter(|a| a.is_finite());
    for h in &res.hits {
        let Some(target) = target_of(h.kind) else { continue };
        let degrees = out.turned.map_or(0.0, f64::to_degrees);
        out.hits.push(Hit {
            target,
            axis: None,
            normal: None,
            line: degrees,
            at: None,
            anchor: Anchor::Point,
            shape: h.id.and_then(|i| u32::try_from(i.0).ok()),
            point: None,
            span: None,
            gap: None,
            extension: None,
        });
    }
    out.marks = marks_of(&res, page);
    let mut spent = call.spent;
    spent.add(&res.work);
    spent.tell(&mut out);
    out
}

#[cfg(test)]
#[path = "../../../../unit-tests/crates/engine/src/snap/adapter/frame_tests.rs"]
mod frame_tests;

#[cfg(test)]
#[path = "../../../../unit-tests/crates/engine/src/snap/adapter/spent_tests.rs"]
mod spent_tests;

#[cfg(test)]
#[path = "../../../../unit-tests/crates/engine/src/snap/adapter/direction_tests.rs"]
mod direction_tests;

#[cfg(test)]
#[path = "../../../../unit-tests/crates/engine/src/snap/adapter/policy_tests.rs"]
mod policy_tests;

#[cfg(test)]
#[path = "../../../../unit-tests/crates/engine/src/snap/adapter/tests.rs"]
mod tests;

#[cfg(test)]
#[path = "../../../../unit-tests/crates/engine/src/snap/adapter/fixtures.rs"]
pub(in crate::snap) mod fixtures;
