//! Line jumps: where two connectors cross, one of them hops over the other (`docs/commands/connectors.md` "Line jumps";  and its sisters).
//!
//! A jump is rows of the connector that carries it, written when connectors are routed ([`refresh`], [`rewrite`]), never at open and never by the
//! renderer. The docs page says who takes part, which connector carries a jump, and its size, room, look and side; at most [`MAX_PARTICIPANTS`]
//! connectors take part. A connector whose rows come out the same, numbers compared as numbers (`-0` is `0`), is not written,
//! and one on a locked layer takes no jump and loses none. An arc's `A` is the half chord, negative to the left of the leg's
//! way, in the connector's own frame.

use std::collections::{BTreeSet, HashSet};
use std::sync::Arc;

use diacraft_doc::{Cell, CellAddr, Document, Owner, Row, ShapeRef, SheetRef, Value};

use crate::draw::Problem;
use crate::draw::connectors::{inherited_rows, route_section_rows, write_route};
use crate::draw::hand::{MAX_ROWS, route_of_rows};
use crate::draw::read::{Pose, Reader};
use crate::draw::reroute::is_wire;
use crate::draw::route::P;
use crate::draw::rows::{self, Seg};
use crate::draw::scan;
use crate::draw::style::{PathStyle, path_style};
use crate::draw::worked::Worked;

/// The most connectors that take part; a page with more has no jumps made, so that the work is the connectors and their crossings and no more.
pub const MAX_PARTICIPANTS: usize = 2_000;

/// The size of a jump when the page's cells are absent, as the root style of every file holds them (0.125 inch, 2/3).
const DEFAULT_SPACING: f64 = 0.125;
pub(in crate::draw) const DEFAULT_FACTOR: f64 = 2.0 / 3.0;

/// The most legs a connector that takes part has, and the most points all of them have between them: a connector with more is no route a person
/// drew or an application made, and a page of them has no jumps made.
const MAX_LEGS: usize = 256;
const MAX_TOTAL_POINTS: usize = 100_000;

/// The most pairs of legs one rebuild tests for a crossing; past it nothing is written (so that the work is bounded whatever the file holds).
const MAX_WORK: u64 = 4_000_000;

/// The most rows of routes one rebuild reads: the routes of the connectors that take part and the old routes of those routed, counted over each
/// connector and its master before any row is merged. Four rows for each of the `MAX_TOTAL_POINTS` points a pass takes, room for the jumps on the legs; past it
/// nothing is written.
pub const MAX_JUMP_ROWS: usize = 4 * MAX_TOTAL_POINTS;

/// A crossing nearer than this to an end of a leg is the leg meeting another, not crossing it.
const END: f64 = 1.0e-9;

/// The page's jump settings (and a connector's overrides, read beside them).
#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) struct Settings {
    pub code: u32,
    pub style: u32,
    pub factor: (f64, f64),
    pub spacing: (f64, f64),
    pub dir: (u32, u32),
}

/// One connector that takes part.
struct Part {
    id: u32,
    at: ShapeRef,
    /// Its place in the page's drawing order: higher is nearer the top.
    stack: usize,
    pose: Pose,
    points: Vec<P>,
    bbox: (f64, f64, f64, f64),
    code: u32,
    style: u32,
    dir: (u32, u32),
    follow_width: bool,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Side {
    First,
    Second,
}

/// A jump on a leg: how far along it the crossing is (a length), the leg's look and side.
struct Hop {
    along: f64,
}

/// A connector's route to write: where it is, its rows, and the rows its master gives it.
type Rewrite = (Vec<u32>, Vec<Arc<Row>>, Option<Vec<u32>>);

impl Settings {
    /// The cells of page `page`; a cell found nowhere is the root's value (every file's root holds `LineJumpCode` 1).
    pub(crate) fn of_page(reader: &Reader<'_>, page: u32) -> Settings {
        let sheet = SheetRef::Page(page);
        let get = |name: &str, default: f64| if reader.is_set(&sheet, &CellAddr::direct(name)) { reader.number(&sheet, name) } else { default };
        Settings {
            code: whole(get("LineJumpCode", 1.0)),
            style: whole(get("LineJumpStyle", 0.0)),
            factor: (get("LineJumpFactorX", DEFAULT_FACTOR), get("LineJumpFactorY", DEFAULT_FACTOR)),
            spacing: (get("LineToLineX", DEFAULT_SPACING), get("LineToLineY", DEFAULT_SPACING)),
            dir: (whole(get("PageLineJumpDirX", 0.0)), whole(get("PageLineJumpDirY", 0.0))),
        }
    }
}

/// Takes `n` pairs of legs from the budget: `false` when it holds fewer.
fn spend(work: &mut u64, n: usize) -> bool {
    let n = u64::try_from(n).unwrap_or(u64::MAX);
    if *work < n {
        return false;
    }
    *work -= n;
    crate::tally::draw::pair_tested(n);
    true
}

#[expect(clippy::cast_possible_truncation, clippy::cast_sign_loss, reason = "the number is rounded and clamped from 0 to 1000")]
fn whole(n: f64) -> u32 {
    if n.is_finite() && n >= 0.0 { n.round().min(1000.0) as u32 } else { 0 }
}

/// How far a line jump of page `page` stands off the line it is drawn on, in drawing units: half the longer of its two chords, as an arc's bow, a square's corners and a
/// two-sided jump's point stand.
pub(in crate::draw) fn height(reader: &Reader<'_>, page: u32) -> f64 {
    let settings = Settings::of_page(reader, page);
    let half = (settings.spacing.0 * settings.factor.0).abs().max((settings.spacing.1 * settings.factor.1).abs()) / 2.0;
    if half.is_finite() { half } else { 0.0 }
}

fn extent(points: &[P]) -> (f64, f64, f64, f64) {
    points
        .iter()
        .fold((f64::INFINITY, f64::INFINITY, f64::NEG_INFINITY, f64::NEG_INFINITY), |b, p| (b.0.min(p.0), b.1.min(p.1), b.2.max(p.0), b.3.max(p.1)))
}

fn overlap(a: (f64, f64, f64, f64), b: (f64, f64, f64, f64)) -> bool {
    a.0 <= b.2 && b.0 <= a.2 && a.1 <= b.3 && b.1 <= a.3
}

/// Whether the last of a route's rows has an `X` of `Width*1`, as a fixed route's does (and a hand edit's).
fn follows_width(rows: &[diacraft_doc::EffectiveRow<'_>]) -> bool {
    rows.last()
        .and_then(|row| row.cells.iter().find(|(n, _)| n.as_str() == "X"))
        .and_then(|(_, found)| found.formula.cell?.formula.text())
        .is_some_and(|text| text.replace(' ', "").eq_ignore_ascii_case("Width*1"))
}

/// The route of the connector at `sheet`, as [`base_route`](super::hand::base_route) gives it, and whether its last row follows `Width`
/// ([`follows_width`]), read once and charged to `rows_left`.
/// `None` when the rows it holds, counted over the connector and its master before any is merged, are more than are left: the pass is given up.
/// `Some(None)` for a connector that takes no part: no route, more rows than a route is read for (refused before any is read), or rows that are not a path of lines.
fn route_read(reader: &Reader<'_>, sheet: &SheetRef, pose: &Pose, rows_left: &mut usize) -> Option<Option<(Vec<P>, bool)>> {
    let key = diacraft_doc::SectionKey::new("Geometry", Some(0));
    let Some(held) = reader.resolver().rows_held(sheet, &key) else { return Some(None) };
    if held > MAX_ROWS {
        return Some(None);
    }
    *rows_left = rows_left.checked_sub(held)?;
    let Some(rows) = reader.resolver().effective_rows(sheet, &key) else { return Some(None) };
    Some(route_of_rows(reader, sheet, &rows, pose).map(|points| (points, follows_width(&rows))))
}

/// The connectors of page `page` that take part, in drawing order, found in one walk of its top-level shapes, their routes read within `rows_left`. `None` when there
/// are more than [`MAX_PARTICIPANTS`], or their routes hold more rows than are left.
fn participants(doc: &Document, reader: &Reader<'_>, page: u32, rows_left: &mut usize) -> Option<Vec<Part>> {
    let p = doc.page(page)?;
    let glued: HashSet<u32> =
        p.connects.iter().filter(|c| matches!(c.from_cell.as_deref(), Some("BeginX" | "BeginY" | "EndX" | "EndY"))).map(|c| c.from_sheet).collect();
    let mut parts = Vec::new();
    let mut total_points = 0_usize;
    for (stack, shape) in p.shapes.iter().enumerate() {
        // A connector is glued at an end or made by DiaCraft (a `User` row): the cheap test before any cell is looked up.
        if !glued.contains(&shape.id) && !shape.sheet.sections.iter().any(|s| s.name.as_str() == "User") {
            continue;
        }
        let at = ShapeRef { owner: Owner::Page(page), path: vec![u32::try_from(stack).ok()?] };
        let sheet = SheetRef::Shape(at.clone());
        let ours = reader.is_routed(&sheet);
        // A line that is no connector takes no part: a figure and a drawn line keep their rows.
        if !reader.is_one_d(&sheet) || !(ours || (glued.contains(&shape.id) && is_wire(reader, page, &at))) {
            continue;
        }
        if matches!(path_style(reader, page, &sheet), PathStyle::Curved) {
            continue;
        }
        let pose = reader.pose(&sheet);
        let Some((points, follow_width)) = route_read(reader, &sheet, &pose, rows_left)? else { continue };
        if points.len() > MAX_LEGS + 1 {
            continue;
        }
        total_points += points.len();
        if parts.len() >= MAX_PARTICIPANTS || total_points > MAX_TOTAL_POINTS {
            return None;
        }
        let con = |name: &str| whole(reader.number(&sheet, name));
        parts.push(Part {
            id: shape.id,
            at,
            stack,
            bbox: extent(&points),
            pose,
            points,
            code: con("ConLineJumpCode"),
            style: con("ConLineJumpStyle"),
            dir: (con("ConLineJumpDirX"), con("ConLineJumpDirY")),
            follow_width,
        });
    }
    Some(parts)
}

/// Where two legs cross, if they cross at a point inside both: the point and how far along each (0 to 1).
fn crossing(a: (P, P), b: (P, P)) -> Option<(P, f64, f64)> {
    let (r, s) = ((a.1.0 - a.0.0, a.1.1 - a.0.1), (b.1.0 - b.0.0, b.1.1 - b.0.1));
    let denominator = r.0 * s.1 - r.1 * s.0;
    let scale = (r.0.hypot(r.1) * s.0.hypot(s.1)).max(1.0e-300);
    if denominator.abs() < 1.0e-9 * scale {
        return None;
    }
    let q = (b.0.0 - a.0.0, b.0.1 - a.0.1);
    let (t, u) = ((q.0 * s.1 - q.1 * s.0) / denominator, (q.0 * r.1 - q.1 * r.0) / denominator);
    let inside = |v: f64| v > END && v < 1.0 - END;
    (inside(t) && inside(u)).then_some(((a.0.0 + r.0 * t, a.0.1 + r.1 * t), t, u))
}

/// How steep a leg is: 0 for a level one, 1 for an upright one.
fn steepness(leg: (P, P)) -> f64 {
    let (dx, dy) = ((leg.1.0 - leg.0.0).abs(), (leg.1.1 - leg.0.1).abs());
    if dx + dy > 0.0 { dy / (dx + dy) } else { 0.0 }
}

/// The connector of the pair that the page's `LineJumpCode` gives the jump to: `a` and `b` are the two legs, `upper` says which of the two
/// connectors is higher in the drawing order.
fn page_choice(code: u32, a: (P, P), b: (P, P), upper: Side) -> Option<Side> {
    let (sa, sb) = (steepness(a), steepness(b));
    let lesser = |less: bool| {
        if (sa - sb).abs() < 1.0e-9 {
            Some(upper)
        } else if (sa < sb) == less {
            Some(Side::First)
        } else {
            Some(Side::Second)
        }
    };
    match code {
        1 => lesser(true),
        2 => lesser(false),
        3 | 4 => Some(upper),
        5 => Some(if upper == Side::First { Side::Second } else { Side::First }),
        _ => None,
    }
}

/// Applies the connectors' own codes to the page's choice (with the page's choice winning a conflict).
fn carrier(choice: Option<Side>, first: u32, second: u32) -> Option<Side> {
    let code = |side: Side| if side == Side::First { first } else { second };
    let other = |side: Side| if side == Side::First { Side::Second } else { Side::First };
    let may = |side: Side| first != 4 && second != 4 && !matches!(code(side), 1 | 3);
    let pushed = |side: Side| code(side) == 2 || code(other(side)) == 3;
    match choice {
        Some(side) if may(side) => Some(side),
        Some(side) => Some(other(side)).filter(|o| may(*o) && pushed(*o)),
        None => [Side::First, Side::Second].into_iter().find(|s| may(*s) && pushed(*s)),
    }
}

/// The unit vector of a leg, from its start to its end.
fn unit(leg: (P, P)) -> Option<(P, f64)> {
    let (dx, dy) = (leg.1.0 - leg.0.0, leg.1.1 - leg.0.1);
    let length = dx.hypot(dy);
    (length > END && length.is_finite()).then(|| ((dx / length, dy / length), length))
}

/// The jumps of every leg of `me`, as a path in the page's frame: its legs with the hops it carries. `None` when the budget of `work`
/// is spent.
fn path_of(me: &Part, others: &[&Part], page: &Settings, work: &mut u64) -> Option<Vec<Seg>> {
    let style = if me.style == 0 { page.style } else { me.style };
    let dir = (if me.dir.0 == 0 { page.dir.0 } else { me.dir.0 }, if me.dir.1 == 0 { page.dir.1 } else { me.dir.1 });
    // The pose carries the page into the connector's frame; a mirrored one swaps left and right.
    let mirrored = me.pose.flip_x != me.pose.flip_y;
    let mut segs: Vec<Seg> = Vec::new();
    let Some(first) = me.points.first() else { return Some(segs) };
    segs.push(Seg::Move(*first));
    // The connectors whose box meets this one's: the only ones a leg can cross.
    let reach = (me.bbox.0 - 1.0e-9, me.bbox.1 - 1.0e-9, me.bbox.2 + 1.0e-9, me.bbox.3 + 1.0e-9);
    let near: Vec<&&Part> = others.iter().filter(|other| overlap(reach, other.bbox)).collect();
    for w in me.points.windows(2) {
        let (from, to) = (w[0], w[1]);
        let leg = (from, to);
        let Some((t, length)) = unit(leg) else {
            segs.push(Seg::Line(to));
            continue;
        };
        let upright = (to.0 - from.0).abs() < END;
        let (spacing, factor) = if upright { (page.spacing.1, page.factor.1) } else { (page.spacing.0, page.factor.0) };
        let chord = spacing * factor;
        let half = chord / 2.0;
        let mut hops: Vec<Hop> = Vec::new();
        if chord.is_finite() && chord > END {
            for other in &near {
                if !spend(work, other.points.len()) {
                    return None;
                }
                let upper = if me.stack > other.stack { Side::First } else { Side::Second };
                for o in other.points.windows(2) {
                    let Some((_, ta, _)) = crossing(leg, (o[0], o[1])) else { continue };
                    let choice = page_choice(page.code, leg, (o[0], o[1]), upper);
                    if carrier(choice, me.code, other.code) == Some(Side::First) {
                        hops.push(Hop { along: ta * length });
                    }
                }
            }
        }
        hops.sort_by(|a, b| a.along.total_cmp(&b.along));
        let mut last_end = f64::NEG_INFINITY;
        for hop in &hops {
            if hop.along < half || length - hop.along < half || hop.along - half < last_end + END {
                continue;
            }
            last_end = hop.along + half;
            let (start, centre, end) = (
                (from.0 + t.0 * (hop.along - half), from.1 + t.1 * (hop.along - half)),
                (from.0 + t.0 * hop.along, from.1 + t.1 * hop.along),
                (from.0 + t.0 * (hop.along + half), from.1 + t.1 * (hop.along + half)),
            );
            // The side the jump bulges to, on the page: up (or down) on a level or slanted leg, left (or right) on an upright one.
            let side: P = if upright {
                if dir.1 == 2 { (1.0, 0.0) } else { (-1.0, 0.0) }
            } else {
                let normal = (-t.1, t.0);
                let up = if normal.1 >= 0.0 { normal } else { (-normal.0, -normal.1) };
                if dir.0 == 2 { (-up.0, -up.1) } else { up }
            };
            segs.push(Seg::Line(start));
            let left = (-t.1, t.0);
            let page_bow = if side.0 * left.0 + side.1 * left.1 > 0.0 { -half } else { half };
            let bow = if mirrored { -page_bow } else { page_bow };
            segs.push(match style {
                2 => Seg::Move(end),
                3 => Seg::Poly {
                    to: end,
                    via: vec![(start.0 + side.0 * half, start.1 + side.1 * half), (end.0 + side.0 * half, end.1 + side.1 * half)],
                },
                4 => Seg::Poly { to: end, via: vec![(centre.0 + side.0 * half, centre.1 + side.1 * half)] },
                _ => Seg::Arc { to: end, bow },
            });
        }
        segs.push(Seg::Line(to));
    }
    Some(segs)
}

/// A path's points carried from the page's frame into the connector's own.
fn local(segs: &[Seg], pose: &Pose) -> Vec<Seg> {
    let down = |p: &P| pose.down(*p);
    segs.iter()
        .map(|seg| match seg {
            Seg::Move(p) => Seg::Move(down(p)),
            Seg::Line(p) => Seg::Line(down(p)),
            Seg::Arc { to, bow } => Seg::Arc { to: down(to), bow: *bow },
            Seg::Poly { to, via } => Seg::Poly { to: down(to), via: via.iter().map(down).collect() },
            Seg::Spline { to, via } => Seg::Spline { to: down(to), via: via.iter().map(down).collect() },
        })
        .collect()
}

/// The rows of `me` now, as the section holds them (with the rows its master gives it and the route does not use marked deleted).
fn current_rows(doc: &Document, at: &ShapeRef) -> Option<Vec<Arc<Row>>> {
    let shape = doc.shape(at)?;
    let section = shape.sheet.sections.iter().find(|s| s.name.as_str() == "Geometry" && s.ix == Some(0))?;
    Some(section.rows.iter().cloned().collect())
}

/// How many rows the route section of the connector at `at` holds, without taking them.
fn route_row_count(doc: &Document, at: &ShapeRef) -> usize {
    doc.shape(at)
        .and_then(|shape| shape.sheet.sections.iter().find(|s| s.name.as_str() == "Geometry" && s.ix == Some(0)))
        .map_or(0, |section| section.rows.len())
}

/// Whether a path is one start and straight legs, with no hop.
fn is_plain(path: &[Seg]) -> bool {
    !path.is_empty() && path.iter().enumerate().all(|(i, seg)| if i == 0 { matches!(seg, Seg::Move(_)) } else { matches!(seg, Seg::Line(_)) })
}

/// Whether rows are a `MoveTo` and `LineTo` rows only: a route with no hop.
fn rows_are_plain(rows: &[Arc<Row>]) -> bool {
    !rows.is_empty() && rows.iter().enumerate().all(|(i, row)| row.row_type.as_deref() == Some(if i == 0 { "MoveTo" } else { "LineTo" }))
}

/// Whether two values are the same: the same text, or two numbers that are equal, so that `-0` and `0` and a number spelled twice are one value. A value that is no number (a
/// word, `NaN`, `1.#INF`) is the same only as the same text, and a number is never a word.
fn same_value(a: Option<&Value>, b: Option<&Value>) -> bool {
    match (a, b) {
        (Some(x), Some(y)) => x == y || x.number().zip(y.number()).is_some_and(|(p, q)| p == q),
        (None, None) => true,
        _ => false,
    }
}

/// Whether two cells are the same to a route: every field, and the value by [`same_value`].
fn same_cell(a: &Cell, b: &Cell) -> bool {
    // Every field is named, so that a field a cell gains is a compile error here and not a difference no one compares.
    let Cell { formula, value, unit, error, raw, extra } = a;
    *formula == b.formula
        && *unit == b.unit
        && *error == b.error
        && *raw == b.raw
        && *extra == b.extra
        && same_value(value.as_ref(), b.value.as_ref())
}

/// Whether two rows are the same: every field, and the cells by [`same_cell`].
fn same_row(a: &Row, b: &Row) -> bool {
    let Row { name, ix, local_name, row_type, del, cells, raw, passthrough, ext } = a;
    *name == b.name
        && *ix == b.ix
        && *local_name == b.local_name
        && *row_type == b.row_type
        && *del == b.del
        && *raw == b.raw
        && *passthrough == b.passthrough
        && *ext == b.ext
        && cells.len() == b.cells.len()
        && cells.iter().all(|(n, cell)| b.cells.get(n).is_some_and(|other| same_cell(cell, other)))
}

/// Whether two lists of rows are the same route: row for row the same ([`same_row`]), the numbers compared as numbers, so that a route that differs from the one just written
/// only by the sign of a zero is that route (`-0` is `0`: a route a file holds with a `-0` is not written again for the rows the pass has with a `0`, and the file's text stays).
fn same_rows(a: &[Arc<Row>], b: &[Arc<Row>]) -> bool {
    a.len() == b.len() && a.iter().zip(b).all(|(x, y)| Arc::ptr_eq(x, y) || same_row(x, y))
}

/// The route of connector `id` in `doc` before a command, found with the others in one walk, read within `rows_left`: `None` when they hold more rows than are left.
fn old_routes(before: &Document, page: u32, ids: &[u32], rows_left: &mut usize) -> Option<Vec<Vec<P>>> {
    let wanted: HashSet<u32> = ids.iter().copied().collect();
    let Ok(found) = scan::scan(before, page, &wanted) else { return Some(Vec::new()) };
    let reader = Reader::new(before);
    let mut routes = Vec::new();
    for at in found.found.values().filter(|at| at.path.len() == 1) {
        let sheet = SheetRef::Shape(at.clone());
        if !reader.is_one_d(&sheet) {
            continue;
        }
        if let Some((points, _)) = route_read(&reader, &sheet, &reader.pose(&sheet), rows_left)? {
            routes.push(points);
        }
    }
    Some(routes)
}

/// Whether any leg of `points` crosses any leg of `route`; `None` when the budget of `work` is spent.
fn crosses(points: &[P], route: &[P], work: &mut u64) -> Option<bool> {
    if !spend(work, points.len().saturating_mul(route.len())) {
        return None;
    }
    Some(points.windows(2).any(|a| route.windows(2).any(|b| crossing((a[0], a[1]), (b[0], b[1])).is_some())))
}

/// Rebuilds the jumps after connectors `rerouted` were routed (or removed): theirs, and those of every connector that crosses their old route (in
/// `before`) or their new one. With `all` every connector's are rebuilt (the page's jump cells changed). What reads the routes written
/// is worked out too, in the budget a commit has.
pub(crate) fn refresh(doc: &mut Document, before: &Document, page: u32, rerouted: &[u32], all: bool) -> Result<(), Problem> {
    let rewritten = rewrite(doc, before, page, rerouted, all)?;
    // The rows are written after the recalculation of the edit that moved the connectors, so what reads a route that was given a hop, or lost one (a shape tied to it by
    // `POINTALONGPATH`, a text that shows its length), is worked out now, and nothing else is (`Changes::only_if_read`). A recalculation that runs out of its budget is no refusal of
    // the edit, whose jumps are made: what reads the routes holds what it held, as it did before it was worked out here, so the result is let go.
    if !rewritten.is_empty() {
        let _ = crate::draw::settle::recalculate_written(doc, page, &rewritten, Vec::new());
    }
    Ok(())
}

/// [`refresh`] without the recalculation of what reads the routes it writes, which is then the caller's to make: a routing works it out with the routes it wrote itself, within the steps it was
/// given. → the connectors whose routes were written.
pub(in crate::draw) fn rewrite(doc: &mut Document, before: &Document, page: u32, rerouted: &[u32], all: bool) -> Result<Vec<ShapeRef>, Problem> {
    let writes = {
        let reader = Reader::new(doc);
        let settings = Settings::of_page(&reader, page);
        let mut rows_left = MAX_JUMP_ROWS;
        let Some(parts) = participants(doc, &reader, page, &mut rows_left) else { return Ok(Vec::new()) };
        // With the page's code at 0 only a connector with a code of its own (2, always) can carry a jump, and none does at an edit that changes
        // none: nothing to rebuild unless the page's cells were just changed.
        if !all && settings.code == 0 && !parts.iter().any(|p| p.code != 0) {
            return Ok(Vec::new());
        }
        let mut work = MAX_WORK;
        let changed: BTreeSet<u32> = rerouted.iter().copied().collect();
        let mut affected: BTreeSet<usize> = BTreeSet::new();
        if all {
            affected.extend(0..parts.len());
        } else {
            let Some(mut routes) = old_routes(before, page, rerouted, &mut rows_left) else { return Ok(Vec::new()) };
            for (i, part) in parts.iter().enumerate() {
                if changed.contains(&part.id) {
                    affected.insert(i);
                    routes.push(part.points.clone());
                }
            }
            for route in &routes {
                let bbox = extent(route);
                for (i, part) in parts.iter().enumerate() {
                    if affected.contains(&i) || !overlap(bbox, part.bbox) {
                        continue;
                    }
                    match crosses(&part.points, route, &mut work) {
                        Some(true) => {
                            affected.insert(i);
                        }
                        Some(false) => {}
                        None => return Ok(Vec::new()),
                    }
                }
            }
        }
        let mut writes: Vec<Rewrite> = Vec::new();
        let everyone: Vec<&Part> = parts.iter().collect();
        // A connector on a locked layer takes no jump and loses none: its route is rows of its own, which a locked shape does not have written.
        // It still crosses the others, which carry a jump over it as the page's code gives them one.
        let mut locks = crate::draw::layers::Locks::default();
        let worked = Worked::new(doc);
        for &i in &affected {
            let Some(me) = parts.get(i) else { continue };
            if let Some(shape) = doc.shape(&me.at)
                && locks.of(&worked, page, shape, || SheetRef::Shape(me.at.clone()))?.is_some()
            {
                continue;
            }
            let others: Vec<&Part> = everyone.iter().enumerate().filter(|(j, _)| *j != i).map(|(_, p)| *p).collect();
            let Some(path) = path_of(me, &others, &settings, &mut work) else { return Ok(Vec::new()) };
            // A connector is rewritten only when its route changes: a hop is made, taken away or moved. One that has no hop and needs none keeps the
            // rows it has, though they are not the rows this writes. For a connector the command did not route, which the rebuild reached because its
            // legs cross the old or the new route of one that was, they are a route a file made, or a point on a leg, which a rebuild takes out:
            // rewriting them changes a connector nobody touched, and a save of the drawing writes its path again. For one the command routed they are
            // the router's rows, which are the router's numbers: the rows this works out are worked out from the points they give, snapped and
            // rounded again, and a unit in the ninth place from the router's, so that a page of right angles that cross nothing would be written
            // again after the router, and again by every rebuild after that (32 of 48 routes, and more at the second rebuild).
            if is_plain(&path) {
                // The look at the rows is charged to the budget of the rebuild, before it is made.
                if !spend(&mut work, route_row_count(doc, &me.at)) {
                    return Ok(Vec::new());
                }
                if current_rows(doc, &me.at).as_deref().is_some_and(rows_are_plain) {
                    continue;
                }
            }
            let segs = local(&path, &me.pose);
            let inherited = inherited_rows(&reader, &me.at);
            let rows = rows::rows(&segs, me.follow_width);
            let wanted = route_section_rows(rows.clone(), &inherited);
            if !current_rows(doc, &me.at).is_some_and(|held| same_rows(&held, &wanted)) {
                writes.push((me.at.path.clone(), rows, inherited));
            }
        }
        writes
    };
    let mut rewritten: Vec<ShapeRef> = Vec::with_capacity(writes.len());
    for (path, rows, inherited) in writes {
        write_route(doc, page, &path, rows, &inherited)?;
        crate::tally::draw::jump_route_written();
        rewritten.push(ShapeRef { owner: Owner::Page(page), path });
    }
    Ok(rewritten)
}

#[cfg(test)]
#[path = "../../../../../unit-tests/crates/engine/src/draw/route/jumps/tests.rs"]
mod tests;
