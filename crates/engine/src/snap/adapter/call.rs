//! One call of [`snap`](crate::snap::snap): what it is asked by, and what it has spent.

mod map_phases;
mod run_phases;

use std::sync::Arc;

use craft_snap as cs;
use diacraft_doc::Document;
use kurbo::{BezPath, Point, Rect as KRect, Vec2};

use super::super::extend;
use super::super::offers;
use super::super::{
    Anchor, Axis, DEFAULT_ZOOM, Edges, Extras, Hit, Hold, MAX_LIBRARY_QUERIES, MAX_TARGET_PIECES, OwnFrame, P, Query, SnapMark, SnapPage,
    SnapSettings, Snapped, Subject, Target, Use,
};
use super::{
    Opts, OutlineMode, PRIORITY_ALIGNMENT, PRIORITY_CONNECTION_POINT, PRIORITY_GRID, PRIORITY_GUIDE, PRIORITY_HANDLE, PRIORITY_INTERSECTION,
    PRIORITY_OUTLINE, PRIORITY_RULER, PRIORITY_VERTEX, Policy, Rect, Spent, axis_of, marks_of, normal_of, page_axis, room, target_of,
};

use self::map_phases::map_sizes;
use self::run_phases::{drop_barred_glue, nudge_fallback};

/// How near a part of the box must come to a guide point, in paper inches, to be on it: the snap puts it there exactly, but for the arithmetic.
const ON_POINT: f64 = 1.0e-6;

/// One call of [`snap`](crate::snap::snap): what it is asked by, and what it has spent.
pub(super) struct Call<'a> {
    pub(super) policy: Policy,
    pub(super) doc: &'a Document,
    pub(super) page: &'a SnapPage,
    pub(super) settings: &'a SnapSettings,
    pub(super) extras: Extras,
    pub(super) spent: Spent,
    /// The room of the container the subject would join, once asked for (`room.rs`): the outer `None` is not asked yet.
    pub(super) room: Option<Option<Arc<room::RoomCall>>>,
}

impl Call<'_> {
    /// Pulls the place `p` to what is worked out for it beside the targets of the page (`offers.rs`), `out` being what the library gave. An end that is glued stays on its point.
    pub(super) fn offer(&mut self, query: &Query<'_>, p: P, out: &mut Snapped) {
        let (doc, page, settings) = (self.doc, self.page, self.settings);
        if out.glue.is_some() || !extend::offered(settings, page.inhibit) || !(p.0.is_finite() && p.1.is_finite()) {
            return;
        }
        let zoom = if super::super::takes_zoom(query.zoom) { query.zoom } else { DEFAULT_ZOOM };
        let (hovered, at) = (self.extras.hovered, Point::new(p.0, p.1));
        let reach = f64::from(settings.strength.extensions) / zoom;
        let offered = extend::hover::offers((doc, page, settings), &hovered, at, reach, query.moving);
        self.spent.cut |= offered.cut;
        if offered.offers.is_empty() {
            return;
        }
        let (strength, offers, stubs) = (settings.strength, offered.offers.as_slice(), offered.newest);
        let mut asked = offers::Asked { at, lock: self.extras.lock, zoom, strength, offers, stubs, crossings: &[] };
        // Where a line crosses the outline of a shape is a crossing, of the outlines the library's query read.
        let crossings = if settings.intersections { self.crossings(&asked) } else { Vec::new() };
        asked.crossings = &crossings;
        offers::settle(&asked, out);
    }

    /// Where the lines offered cross the outlines of other shapes that this call read, near the place asked about: charged to the pieces of the call.
    pub(super) fn crossings(&mut self, asked: &offers::Asked<'_>) -> Vec<(Point, u32)> {
        let mut outlines: Vec<(u32, &Vec<BezPath>)> = self.spent.outlines_read.iter().map(|(id, paths)| (*id, paths)).collect();
        outlines.sort_unstable_by_key(|(id, _)| *id);
        let mut left = (MAX_TARGET_PIECES as u64).saturating_sub(self.spent.pieces);
        let given = left;
        let found = offers::crossings(asked, &outlines, &mut left);
        self.spent.cut |= left == 0;
        self.spent.pieces = self.spent.pieces.saturating_add(given - left);
        found
    }

    /// The subject's own frame, when the policy has own sides and the caller told one that is a box: a frame with a size and numbers, which the library can use.
    pub(super) fn subject_frame(&self) -> Option<OwnFrame> {
        self.extras.frame.filter(|f| self.policy.turned_sides && to_turned(*f).is_valid())
    }

    fn free(&mut self, subject: Subject, query: &Query<'_>) -> Snapped {
        match subject {
            // A resize that keeps the proportions is solved inside them: the library moves the dragged box along its diagonal, or from a side the other axis with it.
            Subject::Edges(..) if self.extras.keep && self.extras.ratio.is_some_and(|r| r.is_finite() && r > 0.0) => {
                let ratio = self.extras.ratio.unwrap_or(1.0);
                self.run(query, Opts { constraint: cs::Constraint::Aspect { ratio, about: cs::About::Fixed }, ..Opts::new() })
            }
            // A resize that moves both sides of an axis snaps one of them, the stronger kind and then the nearer, as it did: the library snaps every side
            // that moves. (A turned or flipped shape's resize is asked as it is: its sides are its own, and every side that moves snaps.)
            Subject::Edges(r, e) if ((e.left && e.right) || (e.bottom && e.top)) && self.subject_frame().is_none() => {
                self.one_side_of_each_axis(query, r, e)
            }
            Subject::Point(_) | Subject::Box(_) => self.each_axis_alone(query),
            Subject::Edges(..) => self.run(query, Opts::new()),
        }
    }

    /// A box or a point is pulled on each axis by that axis's own best target, and a place pulls both. The library takes the best *pair* of targets for a move,
    /// and a pair whose two pulls together reach farther than the larger of the two reaches is not taken (so two lines nearly parallel cannot throw a box):
    /// for the page's two square axes that is a round reach where the engine's is square. So when the answer holds a line on one axis only, the other axis is
    /// asked alone, with the move locked to it: its own best target is what that axis snapped to.
    fn each_axis_alone(&mut self, query: &Query<'_>) -> Snapped {
        // The outlines are asked apart when the moving shapes have places of their own (see `OutlineMode::Alone`): a place of another kind beats an outline.
        let own = matches!(query.subject, Subject::Box(_)) && query.own_points.iter().any(|p| p.0.is_finite() && p.1.is_finite());
        let split = own && self.settings.snap && !self.page.inhibit && query.using == Use::Place && self.settings.snap_geometry;
        let mut out = if split {
            let without = self.run(query, Opts { outline: OutlineMode::Without, ..Opts::new() });
            if without.hits.iter().any(Hit::is_place) {
                return without;
            }
            let alone = self.run(query, Opts { outline: OutlineMode::Alone, ..Opts::new() });
            if alone.hits.iter().any(Hit::is_place) {
                return Snapped { truncated: alone.truncated || without.truncated, ..alone };
            }
            Snapped { truncated: alone.truncated || without.truncated, ..without }
        } else {
            self.run(query, Opts::new())
        };
        // A subject with sides of its own turned off the page's axes has up to four directions, and the library solves them together (two that are not parallel fix the
        // move, and the combination that snaps the most is taken): it is asked once.
        if self.subject_frame().is_some() {
            return out;
        }
        let lines: Vec<Axis> = out.hits.iter().filter_map(|h| h.axis).collect();
        if out.hits.is_empty() || lines.len() != out.hits.len() || lines.len() >= 2 {
            return out;
        }
        for axis in [Axis::X, Axis::Y] {
            if lines.contains(&axis) || !self.queries_left() {
                continue;
            }
            let outline = if split { OutlineMode::Without } else { OutlineMode::Normal };
            let alone = self.run(query, Opts { constraint: cs::Constraint::Axis(axis_of(axis)), outline, nudge: None });
            out.truncated |= alone.truncated;
            let found = alone.hits.iter().filter(|h| h.axis == Some(axis)).count();
            for h in alone.hits.iter().filter(|h| h.axis == Some(axis)) {
                out.hits.push(*h);
                match axis {
                    Axis::X => out.dx = alone.dx,
                    Axis::Y => out.dy = alone.dy,
                }
            }
            // The lines and gaps drawn on that axis are those of the query that found them: the first query's box had not moved along it.
            if found > 0 {
                out.marks = with_marks_of(std::mem::take(&mut out.marks), &alone.marks, axis);
            }
        }
        out.hits.sort_by_key(|h| h.axis == Some(Axis::Y));
        out.holds = holds_of(&out.hits, (out.dx, out.dy), self.settings, self.page, query);
        out
    }

    /// A resize of which both sides of an axis move: each side is asked alone (the first side of the other axis stands in while one axis is asked, since an
    /// unturned box's two axes are solved apart), and of each axis the answer with the stronger kind, then the nearer, is the one taken.
    fn one_side_of_each_axis(&mut self, query: &Query<'_>, r: Rect, e: Edges) -> Snapped {
        let xs: Vec<(bool, bool)> = if e.left && e.right { vec![(true, false), (false, true)] } else { vec![(e.left, e.right)] };
        let ys: Vec<(bool, bool)> = if e.bottom && e.top { vec![(true, false), (false, true)] } else { vec![(e.bottom, e.top)] };
        let ask = |call: &mut Call<'_>, x: (bool, bool), y: (bool, bool)| {
            let edges = Edges { left: x.0, right: x.1, bottom: y.0, top: y.1 };
            call.run(&Query { subject: Subject::Edges(r, edges), ..*query }, Opts::new())
        };
        let (x0, y0) = (xs.first().copied().unwrap_or_default(), ys.first().copied().unwrap_or_default());
        let first = ask(self, x0, y0);
        let mut by_x = vec![first.clone()];
        for x in xs.iter().skip(1) {
            by_x.push(ask(self, *x, y0));
        }
        let mut by_y = vec![first.clone()];
        for y in ys.iter().skip(1) {
            by_y.push(ask(self, x0, *y));
        }
        let best = |runs: &[Snapped], axis: Axis| -> Option<(Hit, f64, usize)> {
            runs.iter()
                .enumerate()
                .filter_map(|(i, s)| s.hits.iter().find(|h| h.axis == Some(axis)).map(|h| (*h, if axis == Axis::X { s.dx } else { s.dy }, i)))
                .min_by(|a, b| rank_of(a.0.target).cmp(&rank_of(b.0.target)).then(a.1.abs().total_cmp(&b.1.abs())))
        };
        let mut out = first;
        out.truncated = by_x.iter().chain(&by_y).any(|s| s.truncated);
        out.hits.clear();
        out.holds.clear();
        // The marks are those of the queries that found the hits, each axis from its own; an axis with no hit keeps the first query's marks only if the first did not move it.
        let kept = std::mem::take(&mut out.marks);
        let (moved_x, moved_y) = (out.dx != 0.0, out.dy != 0.0);
        (out.dx, out.dy) = (0.0, 0.0);
        let mut marks: Vec<SnapMark> = kept.iter().filter(|m| mark_axis(m).is_none()).cloned().collect();
        for (axis, runs, moved) in [(Axis::X, &by_x, moved_x), (Axis::Y, &by_y, moved_y)] {
            match best(runs, axis) {
                Some((h, d, i)) => {
                    out.hits.push(h);
                    match axis {
                        Axis::X => out.dx = d,
                        Axis::Y => out.dy = d,
                    }
                    marks.extend(runs.get(i).into_iter().flat_map(|r| r.marks.iter()).filter(|m| mark_axis(m) == Some(axis)).cloned());
                }
                None if !moved => marks.extend(kept.iter().filter(|m| mark_axis(m) == Some(axis)).cloned()),
                None => {}
            }
        }
        out.marks = marks;
        out.holds = holds_of(&out.hits, (out.dx, out.dy), self.settings, self.page, query);
        out
    }

    /// One query of the library, charged to the call.
    fn run(&mut self, query: &Query<'_>, opts: Opts) -> Snapped {
        let settings = self.settings;
        let zoom = if super::super::takes_zoom(query.zoom) { query.zoom } else { DEFAULT_ZOOM };
        let query = Query { zoom, ..*query };
        let mut out = Snapped::default();
        let region = subject_rect(&query.subject);
        if !(region.x0.is_finite() && region.y0.is_finite() && region.x1.is_finite() && region.y1.is_finite()) {
            return out;
        }
        let snapping = settings.snap;
        let gluing = settings.glue && query.using == Use::Connect && matches!(query.subject, Subject::Point(_));
        if !snapping && !gluing {
            return out;
        }
        let setup = self.run_rules(&query, opts, gluing, snapping);
        let targets = self.query_targets(&query, opts, &setup);
        let aligned = self.aligned_subject(&query, opts, &setup, &targets);
        let res = self.view_and_snap(&query, opts, &setup, &targets, gluing, &aligned);
        crate::tally::snap::record_last(&res);
        self.spent.add(&res.work);
        self.mark_cut(&setup, &targets, &res, &mut out);
        self.map_result(&query, &res, gluing, &mut out);
        drop_barred_glue(&targets, &mut out);
        nudge_fallback(opts, &res, &mut out);
        out = self.pull_guide_points(&query, opts, &targets, out);
        self.pull_room_lines(&query, opts, &aligned, out)
    }
}

impl Call<'_> {
    /// The subject of `query` snapped to the kinds the call asks for.
    pub(super) fn solve(&mut self, query: &Query<'_>) -> Snapped {
        let extras = self.extras;
        match (query.subject, extras.lock) {
            // An arrow key is one query: the next place ahead on the axis, from the box where it is (the library does the rest: a line, a lattice line, an equal gap or, under
            // `nudge_places`, a place on the line of travel, whichever is nearest).
            (Subject::Box(_), _) if extras.nudge.is_some() => self.run(query, Opts { nudge: extras.nudge, ..Opts::new() }),
            // A move that keeps to an axis is one query with the move bound to it: the library solves inside the lock (a place pulls it where it lies on a line the box travels
            // along, under `locked_places`), so what is drawn is where the box lands.
            (Subject::Box(_) | Subject::Point(_), Some(axis)) => {
                self.run(query, Opts { constraint: cs::Constraint::Axis(axis_of(axis)), ..Opts::new() })
            }
            (subject, _) => self.free(subject, query),
        }
    }

    /// Whether the call may still ask the library: a call asks it at most [`MAX_LIBRARY_QUERIES`] times.
    pub(super) fn queries_left(&self) -> bool {
        usize::try_from(self.spent.queries).is_ok_and(|asked| asked < MAX_LIBRARY_QUERIES)
    }
}

impl Call<'_> {
    pub(super) fn map_result(&self, query: &Query<'_>, res: &cs::Snapped, gluing: bool, out: &mut Snapped) {
        if self.map_turned_resize(query, res, out) {
            return;
        }
        let (mut dx, mut dy) = self.map_hits(query, res, gluing, out);
        map_sizes(query, res, out, &mut dx, &mut dy);
        self.map_turned_delta(res, &mut dx, &mut dy);
        out.dx = dx;
        out.dy = dy;
        out.hits.sort_by_key(|h| match (h.axis, h.normal) {
            (None, None) => 0,
            (Some(Axis::X), _) => 1,
            (Some(Axis::Y), _) => 2,
            (None, Some(_)) => 3,
        });
        out.holds = holds_of(&out.hits, (out.dx, out.dy), self.settings, self.page, query);
        out.marks = marks_of(res, self.page);
        if self.extras.keep && matches!(query.subject, Subject::Edges(..)) {
            out.landed = res.frame.map(|f| f.bounds()).map(|b| Rect { x0: b.x0, y0: b.y0, x1: b.x1, y1: b.y1 });
        }
    }
}

impl Call<'_> {
    /// The result of a resize of a turned or flipped shape (`Extras::frame` and `Subject::Edges`), told in the shape's own axes: the box it comes to (`frame`), a hit for each
    /// side that was pulled (the line it is on, and the side), a hit for each width or height that was matched, and no move along a page axis (`dx` and `dy` are 0).
    fn map_turned_edges(&self, query: &Query<'_>, res: &cs::Snapped, out: &mut Snapped) {
        let (page, settings) = (self.page, self.settings);
        let Subject::Edges(_, e) = query.subject else { return };
        out.frame = res.frame.as_ref().map(from_turned);
        for h in &res.hits {
            let Some(target) = target_of(h.kind) else { continue };
            // A size is told below, from its mark; a resize is pulled by lines and sizes only.
            let Some(direction) = h.direction.filter(|_| target != Target::Size) else { continue };
            let anchor = match h.side {
                Some((cs::Side::Min, _)) => Anchor::Low,
                Some((cs::Side::Max, _)) => Anchor::High,
                Some((cs::Side::Mid, _)) => Anchor::Middle,
                None => Anchor::Point,
            };
            out.hits.push(Hit {
                target,
                axis: page_axis(direction),
                normal: normal_of(direction),
                line: line_of_hit(res, h, direction).filter(|l| l.is_finite()).unwrap_or(0.0),
                at: None,
                anchor,
                shape: h.id.and_then(|i| u32::try_from(i.0).ok()),
                point: None,
                span: None,
                gap: None,
                extension: None,
            });
        }
        // A size match: the width (along the shape's own x axis) or the height, whichever the mark's side runs along, pulled by the side that moves on that axis (the middle,
        // for both or neither: the proportions grow the other axis about it).
        if let Some(f) = &res.frame {
            let (u, v) = (f.u(), f.v());
            for m in &res.marks {
                let cs::Mark::Size { value, side, matched, hit: true, .. } = m else { continue };
                let run = side.p1 - side.p0;
                let width = run.dot(u).abs() >= run.dot(v).abs();
                let (axis, sides) = if width { (Axis::X, (e.left, e.right)) } else { (Axis::Y, (e.bottom, e.top)) };
                let anchor = match sides {
                    (true, false) => Anchor::Low,
                    (false, true) => Anchor::High,
                    _ => Anchor::Middle,
                };
                out.hits.push(Hit {
                    target: Target::Size,
                    axis: Some(axis),
                    normal: None,
                    line: *value,
                    at: None,
                    anchor,
                    shape: matched.and_then(|(id, _)| u32::try_from(id.0).ok()),
                    point: None,
                    span: None,
                    gap: Some(*value),
                    extension: None,
                });
            }
        }
        out.hits.sort_by_key(|h| match (h.axis, h.normal) {
            (Some(Axis::X), _) => 1,
            (Some(Axis::Y), _) => 2,
            (None, Some(_)) => 3,
            (None, None) => 0,
        });
        out.holds = holds_of(&out.hits, (out.dx, out.dy), settings, page, query);
        out.marks = marks_of(res, page);
    }
}

fn subject_rect(subject: &Subject) -> Rect {
    match subject {
        Subject::Point(p) => Rect { x0: p.0, y0: p.1, x1: p.0, y1: p.1 },
        Subject::Box(r) | Subject::Edges(r, _) => *r,
    }
}

/// The library's box of an own frame.
fn to_turned(f: OwnFrame) -> cs::TurnedBox {
    cs::TurnedBox { centre: Point::new(f.centre.0, f.centre.1), size: kurbo::Size::new(f.width, f.height), angle: f.angle }
}

/// The engine's own frame of the library's box.
fn from_turned(b: &cs::TurnedBox) -> OwnFrame {
    OwnFrame { centre: (b.centre.x, b.centre.y), width: b.size.width, height: b.size.height, angle: b.angle }
}

fn to_frame(r: &Rect) -> cs::TurnedBox {
    cs::TurnedBox::from_rect(KRect::new(r.x0, r.y0, r.x1, r.y1))
}

/// A lattice of the page's grid or ruler, from the marks of each axis; none when neither axis has lines.
fn lattice(x: Option<super::super::Marks>, y: Option<super::super::Marks>, kind: cs::Kind) -> Option<cs::Lattice> {
    if x.is_none() && y.is_none() {
        return None;
    }
    let line = |m: &Option<super::super::Marks>| m.map_or((0.0, 0.0), |m| (m.origin, m.pitch));
    let ((ox, px), (oy, py)) = (line(&x), line(&y));
    Some(cs::Lattice { origin: Point::new(ox, oy), pitch: Vec2::new(px, py), kind })
}

/// The page axis a mark of a line or a gap runs along; `None` for a mark of another kind.
fn mark_axis(m: &SnapMark) -> Option<Axis> {
    match m {
        SnapMark::Line { axis, normal: None, .. } | SnapMark::Gap { axis, normal: None, .. } => Some(*axis),
        _ => None,
    }
}

/// `first`'s marks, with those along `axis` taken from `from` instead: a call that asks the library again for one axis draws what that query found there.
pub(super) fn with_marks_of(first: Vec<SnapMark>, from: &[SnapMark], axis: Axis) -> Vec<SnapMark> {
    let mut marks: Vec<SnapMark> = first.into_iter().filter(|m| mark_axis(m) != Some(axis)).collect();
    marks.extend(from.iter().filter(|m| mark_axis(m) == Some(axis)).cloned());
    marks
}

/// As a number: the lower wins, whatever the strengths are (a strength is how far a kind reaches, never where it stands).
pub(in crate::snap) fn rank_of(target: Target) -> u8 {
    match target {
        Target::ConnectionPoint => PRIORITY_CONNECTION_POINT,
        Target::Vertex | Target::ExtensionPoint => PRIORITY_VERTEX,
        Target::Handle => PRIORITY_HANDLE,
        Target::Intersection => PRIORITY_INTERSECTION,
        Target::Guide => PRIORITY_GUIDE,
        Target::Outline => PRIORITY_OUTLINE,
        Target::Alignment | Target::Extension | Target::PageMargin | Target::Spacing | Target::Size | Target::Angle => PRIORITY_ALIGNMENT,
        Target::Grid | Target::AngleStep => PRIORITY_GRID,
        Target::Ruler => PRIORITY_RULER,
    }
}

fn anchor_of(side: Option<(cs::Side, cs::OwnOrBounds)>, subject: &Subject) -> Anchor {
    if matches!(subject, Subject::Point(_)) {
        return Anchor::Point;
    }
    match side {
        Some((cs::Side::Min, _)) => Anchor::Low,
        Some((cs::Side::Mid, _)) => Anchor::Middle,
        Some((cs::Side::Max, _)) => Anchor::High,
        None => Anchor::Point,
    }
}

fn along(r: &Rect, axis: Axis) -> (f64, f64) {
    match axis {
        Axis::X => (r.x0, r.x1),
        Axis::Y => (r.y0, r.y1),
    }
}

fn other(axis: Axis) -> Axis {
    match axis {
        Axis::X => Axis::Y,
        Axis::Y => Axis::X,
    }
}

/// Where each anchor of the subject is on `axis` before the snap.
fn anchor_at(subject: &Subject, axis: Axis, anchor: Anchor) -> f64 {
    match subject {
        Subject::Point(p) => match axis {
            Axis::X => p.0,
            Axis::Y => p.1,
        },
        Subject::Box(r) | Subject::Edges(r, _) => {
            let (lo, hi) = along(r, axis);
            match anchor {
                Anchor::Low => lo,
                Anchor::High => hi,
                _ => (lo + hi) / 2.0,
            }
        }
    }
}

/// Whether two directions of the library are one, within its tolerance for it and across the half turn where a direction just under it is the one just over 0.
fn same_direction(a: cs::Direction, b: cs::Direction) -> bool {
    let (d, tol) = ((a.angle() - b.angle()).abs(), cs::Coincide::default().angle);
    d <= tol || std::f64::consts::PI - d <= tol
}

/// Where the own side of a turned subject lies once it has moved by `delta`, along the normal of `direction` (a folded unit normal, as the library has it): the centre of its
/// frame along it, and half the frame's length that way (its width along its own x axis, its height along its own y axis) either side.
fn own_side_line(frame: &OwnFrame, delta: Vec2, direction: cs::Direction, side: Option<cs::Side>) -> f64 {
    let n = direction.normal();
    let u = cs::frame::unit(frame.angle);
    let v = Vec2::new(-u.y, u.x);
    let half = if n.dot(u).abs() >= n.dot(v).abs() { frame.width } else { frame.height } / 2.0;
    let centre = n.dot(Vec2::new(frame.centre.0 + delta.x, frame.centre.1 + delta.y));
    match side {
        Some(cs::Side::Min) => centre - half,
        Some(cs::Side::Max) => centre + half,
        _ => centre,
    }
}

/// The hit on a line along no page axis: a side of a turned subject's own frame (a hit of the move `res`) with the like side of another shape or with a slanted guide. Its
/// `normal` is the line's, its `line` the line's offset along it, and the span and the gap are those of the marks of the same line.
fn own_hit(target: Target, h: &cs::Hit, direction: cs::Direction, frame: &OwnFrame, res: &cs::Snapped, subject: &Subject) -> Hit {
    let delta = Vec2::new(if res.delta.x.is_finite() { res.delta.x } else { 0.0 }, if res.delta.y.is_finite() { res.delta.y } else { 0.0 });
    let n = direction.normal();
    let t = Vec2::new(-n.y, n.x);
    let mut hit = Hit {
        target,
        axis: None,
        normal: Some(direction.angle()),
        line: own_side_line(frame, delta, direction, h.side.map(|(s, _)| s)),
        at: None,
        anchor: anchor_of(h.side, subject),
        shape: h.id.and_then(|i| u32::try_from(i.0).ok()),
        point: None,
        span: None,
        gap: None,
        extension: None,
    };
    let sorted = |a: f64, b: f64| (a.min(b), a.max(b));
    match target {
        Target::Alignment => {
            hit.span = res.marks.iter().find_map(|m| match m {
                cs::Mark::Line { direction: d, offset, segment, hit: true, .. }
                    if same_direction(*d, direction) && (*offset - hit.line).abs() <= 1.0e-9 * hit.line.abs().max(1.0) =>
                {
                    Some(sorted(t.dot(segment.p0.to_vec2()), t.dot(segment.p1.to_vec2())))
                }
                _ => None,
            });
        }
        Target::Spacing => {
            hit.line = own_side_line(frame, delta, direction, None);
            hit.anchor = Anchor::Middle;
            if let Some((span, value)) = res.marks.iter().find_map(|m| match m {
                cs::Mark::Gap { direction: d, segment, value, subject: true, hit: true, .. } if same_direction(*d, direction) => {
                    Some((sorted(n.dot(segment.p0.to_vec2()), n.dot(segment.p1.to_vec2())), *value))
                }
                _ => None,
            }) {
                hit.span = Some(span);
                hit.gap = Some(value);
            }
        }
        _ => {}
    }
    hit
}

/// The offset of the line a hit of a resize lies on: that of the mark of a line in its direction that was snapped to, preferring the one that names the shape and the kind the hit
/// names (the moving side carries three places, and which of them met the line is the library's to say).
fn line_of_hit(res: &cs::Snapped, h: &cs::Hit, direction: cs::Direction) -> Option<f64> {
    let marks = || {
        res.marks.iter().filter_map(|m| match m {
            cs::Mark::Line { direction: d, offset, hit: true, first, kinds, .. } if same_direction(*d, direction) => Some((*offset, *first, kinds)),
            _ => None,
        })
    };
    marks().find(|(_, first, kinds)| *first == h.id && kinds.contains(&h.kind)).or_else(|| marks().next()).map(|(offset, ..)| offset)
}

/// A box placed onto a guide is held to it when the Glue switch and glue to guides are on. A box placed so that a part of it is on a guide point is
/// held to that point on both axes. Any other place pulls both axes and holds nothing. `moved` is how far the snap takes the box.
pub(super) fn holds_of(hits: &[Hit], moved: (f64, f64), settings: &SnapSettings, page: &SnapPage, query: &Query<'_>) -> Vec<Hold> {
    if !(query.using == Use::Place && !matches!(query.subject, Subject::Point(_)) && settings.glue && settings.glue_guides && !page.inhibit) {
        return Vec::new();
    }
    hits.iter()
        .flat_map(|h| match (h.target, h.axis, h.shape, h.at) {
            (Target::Guide, Some(axis), Some(guide), _) => [Some(Hold { guide, axis, anchor: h.anchor, line: h.line }), None],
            (Target::Guide, None, Some(guide), Some(at)) if h.is_place() => point_holds(guide, at, &query.subject, moved),
            _ => [None, None],
        })
        .flatten()
        .collect()
}

/// The two holds of a box that came to rest with a part of it on the guide point `at`: along each axis the part that is on it, its middle before its edges.
/// None when the point took something else of the shape (a connection point of its own).
fn point_holds(guide: u32, at: (f64, f64), subject: &Subject, moved: (f64, f64)) -> [Option<Hold>; 2] {
    let Subject::Box(r) = subject else { return [None, None] };
    let part = |low: f64, high: f64, shift: f64, line: f64| {
        [(Anchor::Middle, (low + high) / 2.0), (Anchor::Low, low), (Anchor::High, high)]
            .into_iter()
            .find(|(_, v)| (v + shift - line).abs() <= ON_POINT)
            .map(|(anchor, _)| anchor)
    };
    match (part(r.x0, r.x1, moved.0, at.0), part(r.y0, r.y1, moved.1, at.1)) {
        (Some(x), Some(y)) => {
            [Some(Hold { guide, axis: Axis::X, anchor: x, line: at.0 }), Some(Hold { guide, axis: Axis::Y, anchor: y, line: at.1 })]
        }
        _ => [None, None],
    }
}

#[cfg(test)]
#[path = "../../../../../unit-tests/crates/engine/src/snap/adapter/call/tests.rs"]
mod tests;

#[cfg(kani)]
#[path = "../../../../../kani-tests/crates/engine/src/snap/adapter/call/kani_proofs.rs"]
mod kani_proofs;
