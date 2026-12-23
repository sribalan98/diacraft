//! Editing a connector's path by hand, and resetting it ("Reset Connector";  `docs/commands/connectors.md` "A path edited by hand", ours where give
//! only the cell).
//!
//! [`edit_leg`] moves one level or upright leg of a right-angle route across to a new line; the legs next to it stretch and **the glued ends do not
//! move**, so a leg at an end gets a jog, and a path that would fold back or pass [`MAX_HAND_POINTS`] points is refused in words. The route is
//! written as constants in the connector's own frame, its last `X` as `Width*1`, with `ConFixedCode` **3** locally, in one undo step. A
//! fixed route follows its ends square ([`follow_ends`]). [`reset_connectors`] is Reset Connector: `ConFixedCode` 0
//! locally, and the connector routed again by its style.

use diacraft_doc::{CellAddr, CellEdit, CellWrite, Document, Lookup, ShapeRef, SheetRef, Value, WriteOrigin};
use diacraft_geom::GeomRow;

use crate::draw::connectors::{Routed, inherited_rows, write_route};
use crate::draw::read::{Pose, Reader};
use crate::draw::reroute::MAX_CROSSING_ROWS;
use crate::draw::route::{self, P};
use crate::draw::rows;
use crate::draw::rows::cubic;
use crate::draw::scan;
use crate::draw::settle::{self, settle_forced};
use crate::draw::style::{PathStyle, path_style};
use crate::draw::{Problem, checked, jumps, label, write_cells};
use crate::snap::Axis;
use crate::snap::geometry::{MAX_CONSTRUCTOR_BYTES, constructor_text};
use crate::stencil::number_text;

/// The most points a route edited by hand has: more than a route the router makes (`diacraft_route::MAX_ROUTE_POINTS`, 48), so that every route DiaCraft makes can be
/// edited by hand, and each jog adds two.
pub const MAX_HAND_POINTS: usize = 64;

/// The most points past [`MAX_HAND_POINTS`] that the routes one edit follows have together.
pub(in crate::draw) const MAX_EXTRA_POINTS: usize = 65_536;

/// The `ConFixedCode` a hand edit writes.
pub(crate) const HAND_EDITED: f64 = 3.0;

/// The most rows of a connector's route that are read.
pub(crate) const MAX_ROWS: usize = 4_096;

/// Coordinates closer than this are the same.
const EPS: f64 = 1.0e-9;

/// The most bytes of the constructor of a curve of one straight leg: two groups of numbers, several times what DiaCraft writes.
const STRAIGHT_CURVE_BYTES: usize = 2_048;

/// How close to level or upright a leg is for the rounding of its rows (nine places, then carried through a turn) not to count: a hundred-thousandth
/// of an inch is a tenth of a micron.
const SNAP: f64 = 1.0e-6;

/// How far a jog goes out along a leg at an end before it turns, as the routes' standoff.
const STANDOFF_HAND: f64 = route::STANDOFF;

/// A three-leg bend has no visible middle leg while its ends align. Keep just its position along
/// the aligned segment. A common translation then carries the bend with the two ends.
const BEND_FRACTION: &str = "DiaCraftCollapsedBendFraction";

/// A fixed route after its ends moved.
#[derive(Clone, Debug, PartialEq)]
pub(crate) struct Followed {
    /// The route from the new begin to the new end, repeated points and points between their neighbours dropped.
    pub points: Vec<P>,
    /// Both ends moved by one vector: the route goes with them as it is, which the rows in the connector's frame already do, so nothing is written.
    pub carried: bool,
    /// An end moved past its corner, so that an end leg runs the other way, or the route now runs over itself where it did not: a route made so is kept by a connector that
    /// never reroutes, and made again by the style by one that reroutes as needed or on crossover (a leg would pass through the shape).
    pub folded: bool,
}

/// What the snap of a leg dragged by hand looks at: the place the leg's handle, the middle of the leg, comes to when the leg lies on a line, and the page
/// axis the leg travels along. The handle is the place the snap pulls, along the one axis the leg can move on (a place that lies on the line the leg travels along pulls
/// it too, as for a box that keeps to an axis); the window's preview and the command both ask it of this, so they land alike.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct LegSubject {
    /// The handle's place, in paper inches.
    pub place: P,
    /// The axis the leg travels along: y for a level leg (it moves up and down), x for an upright one.
    pub axis: Axis,
}

/// A connector's route as a window needs it to draw handles on the legs.
#[derive(Clone, Debug, PartialEq)]
pub struct ConnectorPath {
    /// The corners of the route on the page, begin first, a line jump's arc being no corner.
    pub points: Vec<P>,
    /// What the connector draws.
    pub style: PathStyle,
    /// Whether its `ConFixedCode` is 3: a path edited by hand (or by another application), which is not routed again when its shapes move.
    pub hand_edited: bool,
    /// Whether its legs can be moved by [`edit_leg`]: a connector of right angles that is not in a group, with level and upright legs only.
    pub editable: bool,
}

/// Whether `rows`, a `MoveTo` to `pen` and one `NURBSTo` to `end` (in the connector's frame), draw the straight line: a curved connector of ours of one leg is one cubic,
/// and is read as that leg. A section of any other length is not, so that reading a route costs one short constructor at most.
fn draws_a_line<'a>(
    reader: &Reader<'a>,
    sheet: &SheetRef,
    section: &diacraft_doc::SectionKey,
    rows: &[diacraft_doc::EffectiveRow<'a>],
    pen: P,
    end: P,
) -> bool {
    let [_, effective] = rows else { return false };
    if !reader.is_routed(sheet) || constructor_text(effective).is_none_or(|text| text.len() > STRAIGHT_CURVE_BYTES) {
        return false;
    }
    let (read, _) = reader.worked().geom_rows(sheet, section, std::slice::from_ref(effective));
    let Some(GeomRow::NurbsTo { nurbs: Some(nurbs), .. }) = read.first() else { return false };
    let (sx, sy) =
        (if nurbs.x_is_share { reader.number(sheet, "Width") } else { 1.0 }, if nurbs.y_is_share { reader.number(sheet, "Height") } else { 1.0 });
    let middle = nurbs.points.iter().map(|p| (p.x * sx, p.y * sy));
    let control: Vec<P> = std::iter::once(pen).chain(middle).chain(std::iter::once(end)).collect();
    cubic::is_straight(&control)
}

/// The route a connector draws now, as the points it passes through in the frame of its parent (the page's, for a connector that is not in a
/// group): the end of every row of its first `Geometry` section, carried through its pose, repeated points and points between their neighbours
/// dropped (so the two sides of a line jump are one leg). `None` for a connector whose rows are not `MoveTo`, `LineTo`, `ArcTo` and `PolylineTo`
/// (a curve, an ellipse; a curved connector of ours of one straight leg is read as that leg) or are fewer than two points.
pub(crate) fn base_route(reader: &Reader<'_>, sheet: &SheetRef, pose: &Pose) -> Option<Vec<P>> {
    route_of_section(reader, sheet, pose, Some(0))
}

/// [`base_route`] of the `Geometry` section `ix`, which need not be the first: the first may be hidden.
pub(crate) fn route_of_section(reader: &Reader<'_>, sheet: &SheetRef, pose: &Pose, ix: Option<u32>) -> Option<Vec<P>> {
    let section = diacraft_doc::SectionKey::new("Geometry", ix);
    let rows = reader.resolver().effective_rows(sheet, &section)?;
    if rows.len() > MAX_ROWS {
        return None;
    }
    points_of_rows(reader, sheet, &section, &rows, pose)
}

/// [`base_route`] of a connector whose route has at most `max_rows` rows (and [`MAX_ROWS`] at the most), counted over the connector and its master before any is
/// merged: `Err` with the count when it has more, and then no row is merged or read (the crossing test of a fixed route, is asked of
/// every connector an edit moves, and a file's route of thousands of rows must not cost thousands each time).
pub(crate) fn base_route_within(reader: &Reader<'_>, sheet: &SheetRef, pose: &Pose, max_rows: usize) -> Result<Option<Vec<P>>, usize> {
    match reader.resolver().effective_rows_within(sheet, &diacraft_doc::SectionKey::new("Geometry", Some(0)), max_rows.min(MAX_ROWS)) {
        None => Ok(None),
        Some(Err(rows)) => Err(rows),
        Some(Ok(rows)) => Ok(route_of_rows(reader, sheet, &rows, pose)),
    }
}

/// The points of a route's rows, as [`base_route`] gives them, from the first [`MAX_ROWS`] (its callers have refused more). A row's `X` and `Y` that hold a formula and no saved value are
/// what the formula works out to, as the picture draws them: a route a file leaves the values out of is a route, and not a connector with no path to edit.
pub(crate) fn route_of_rows<'a>(reader: &Reader<'a>, sheet: &SheetRef, rows: &[diacraft_doc::EffectiveRow<'a>], pose: &Pose) -> Option<Vec<P>> {
    points_of_rows(reader, sheet, &diacraft_doc::SectionKey::new("Geometry", Some(0)), rows, pose)
}

/// [`route_of_rows`] of rows of the section `section`.
fn points_of_rows<'a>(
    reader: &Reader<'a>,
    sheet: &SheetRef,
    section: &diacraft_doc::SectionKey,
    rows: &[diacraft_doc::EffectiveRow<'a>],
    pose: &Pose,
) -> Option<Vec<P>> {
    let mut points: Vec<P> = Vec::with_capacity(rows.len().min(MAX_ROWS));
    let mut pen = (0.0, 0.0);
    for (i, effective) in rows.iter().take(MAX_ROWS).enumerate() {
        let row = reader.worked().row(sheet, section, effective);
        // A `MoveTo` after the first row is the gap of a line jump: a point on the leg, which the collinear points dropped below take away.
        let kind = effective.row_type.as_deref()?;
        if !matches!(kind, "MoveTo" | "LineTo" | "ArcTo" | "PolylineTo" | "NURBSTo") || (i == 0 && kind != "MoveTo") {
            return None;
        }
        let end = (row.number("X")?, row.number("Y")?);
        if kind == "NURBSTo" && !draws_a_line(reader, sheet, section, rows, pen, end) {
            return None;
        }
        pen = end;
        points.push(pose.up(end));
    }
    let tidy = route::tidy_all(snapped(points));
    (tidy.len() >= 2 && tidy.iter().all(|p| p.0.is_finite() && p.1.is_finite())).then_some(tidy)
}

/// What a path of lines **draws**, in the frame of the connector's parent: the rows [`route_of_rows`] reads, with every vertex of a `PolylineTo` as well as the end of each
/// row, so that a shape in the bend of a polyline is not taken for one on the line from its begin to its end; and the largest bow of an `ArcTo` row, whose curve the points leave out.
/// Nothing is tidied away: a line jump is in it as it is drawn. `Ok(None)` for rows that are not a path of lines or give fewer than two finite points; `Err` for more than [`MAX_ROWS`]
/// rows or constructors longer than [`MAX_CONSTRUCTOR_BYTES`], which are not read.
pub(crate) fn drawn_path<'a>(
    reader: &Reader<'a>,
    sheet: &SheetRef,
    rows: &[diacraft_doc::EffectiveRow<'a>],
    pose: &Pose,
) -> Result<Option<(Vec<P>, f64)>, ()> {
    if rows.len() > MAX_ROWS || rows.iter().filter_map(constructor_text).map(str::len).fold(0_usize, usize::saturating_add) > MAX_CONSTRUCTOR_BYTES {
        return Err(());
    }
    let section = diacraft_doc::SectionKey::new("Geometry", Some(0));
    let (width, height) = (reader.number(sheet, "Width"), reader.number(sheet, "Height"));
    let mut points: Vec<P> = Vec::with_capacity(rows.len());
    let mut bow = 0.0_f64;
    let mut pen = (0.0, 0.0);
    for (i, effective) in rows.iter().enumerate() {
        let Some(kind) = effective.row_type.as_deref() else { return Ok(None) };
        if !matches!(kind, "MoveTo" | "LineTo" | "ArcTo" | "PolylineTo" | "NURBSTo") || (i == 0 && kind != "MoveTo") {
            return Ok(None);
        }
        if kind == "PolylineTo" {
            // A constructor that cannot be read draws a straight piece to the row's end.
            let (read, _) = reader.worked().geom_rows(sheet, &section, std::slice::from_ref(effective));
            if let Some(GeomRow::PolylineTo { polyline: Some(polyline), .. }) = read.first() {
                let (sx, sy) = (if polyline.x_is_share { width } else { 1.0 }, if polyline.y_is_share { height } else { 1.0 });
                points.extend(polyline.points.iter().map(|(x, y)| pose.up((x * sx, y * sy))));
            }
        }
        let row = reader.worked().row(sheet, &section, effective);
        if kind == "ArcTo" {
            bow = bow.max(row.number("A").unwrap_or(0.0).abs());
        }
        let (Some(x), Some(y)) = (row.number("X"), row.number("Y")) else { return Ok(None) };
        if kind == "NURBSTo" && !draws_a_line(reader, sheet, &section, rows, pen, (x, y)) {
            return Ok(None);
        }
        pen = (x, y);
        points.push(pose.up((x, y)));
    }
    Ok((points.len() >= 2 && points.iter().all(|p| p.0.is_finite() && p.1.is_finite())).then_some((points, bow)))
}

/// The points with each one that is within [`SNAP`] of the one before on a line made exactly level or upright with it, so that the legs of a route
/// that was written in the connector's own frame and carried through its turn are the level and upright legs they were written as.
fn snapped(points: Vec<P>) -> Vec<P> {
    let mut out: Vec<P> = Vec::with_capacity(points.len());
    for p in points {
        let q = match out.last() {
            Some(last) => (if (p.0 - last.0).abs() < SNAP { last.0 } else { p.0 }, if (p.1 - last.1).abs() < SNAP { last.1 } else { p.1 }),
            None => p,
        };
        out.push(q);
    }
    out
}

/// A route's legs are all level or upright, and none has no length.
fn square(points: &[P]) -> bool {
    points.windows(2).all(|w| ((w[0].0 - w[1].0).abs() < EPS) != ((w[0].1 - w[1].1).abs() < EPS))
}

/// Moves leg `leg` of the route `points` (0 is the first) across to the line `to`: the new route, or `None` when the leg is not
/// there or not square, the route is not square, the position folds the path back on itself, or the route would have more than
/// [`MAX_HAND_POINTS`] points. The first and the last point are the route's own.
pub(crate) fn move_leg(points: &[P], leg: usize, to: f64) -> Option<Vec<P>> {
    // `leg` is a count from a command, up to the largest whole number: the next one is taken without overflow.
    let next = leg.saturating_add(1);
    if !to.is_finite() || !square(points) || next >= points.len() {
        return None;
    }
    let level = (points.get(leg)?.1 - points.get(next)?.1).abs() < EPS;
    // The work is done for a level leg; an upright one is the same with the axes swapped.
    let flip = |p: &P| if level { *p } else { (p.1, p.0) };
    let work: Vec<P> = points.iter().map(flip).collect();
    let n = work.len() - 1;
    let (a, b) = (*work.get(leg)?, *work.get(next)?);
    let direction = (b.0 - a.0).signum();
    let both_ends = leg == 0 && next == n;
    let stub = |length: f64| if both_ends { STANDOFF_HAND.min(length / 3.0) } else { STANDOFF_HAND.min(length / 2.0) };
    let reach = stub((b.0 - a.0).abs());
    let mut out: Vec<P> = Vec::with_capacity(work.len() + 4);
    if leg == 0 {
        out.extend([a, (a.0 + direction * reach, a.1), (a.0 + direction * reach, to)]);
    } else {
        out.extend(work.iter().take(leg).copied());
        out.push((a.0, to));
    }
    if next == n {
        out.extend([(b.0 - direction * reach, to), (b.0 - direction * reach, b.1), b]);
    } else {
        out.push((b.0, to));
        out.extend(work.iter().skip(leg + 2).copied());
    }
    let mut tidy = route::tidy_all(out);
    if tidy.len() > MAX_HAND_POINTS || route::flaws(&tidy) > 0 {
        return None;
    }
    if tidy.first() != work.first() || tidy.last() != work.last() {
        return None;
    }
    for p in &mut tidy {
        *p = flip(p);
    }
    Some(tidy)
}

/// The corner (ours; "the end legs stretch along their own direction": "the interior corners unchanged and only the ends and their
/// neighbouring corners moved"). The corner `corner` of a fixed route, next to an end that has moved to `end`, on a leg that was `level` (or upright): it takes the end's
/// coordinate **across** the leg (a level leg's `y`, an upright leg's `x`) and keeps its own **along** it, so that the leg stays level (or upright) and the leg after it
/// stretches.
pub(crate) fn square_corner(end: P, corner: P, level: bool) -> P {
    if level { (corner.0, end.1) } else { (end.0, corner.1) }
}

/// How a leg lies: `Some(true)` level, `Some(false)` upright, `None` slanted or of no length (to [`EPS`]).
fn lies(a: P, b: P) -> Option<bool> {
    let (along_x, along_y) = ((a.0 - b.0).abs() >= EPS, (a.1 - b.1).abs() >= EPS);
    match (along_x, along_y) {
        (true, false) => Some(true),
        (false, true) => Some(false),
        _ => None,
    }
}

/// Whether the end leg from `old_from` to `old_to`, which lay level (or upright), now runs the other way along its axis between `from` and `to`: an end moved past its corner. A
/// leg that has shrunk to nothing is no fold, it is dropped with its repeated point.
fn runs_back(old_from: P, old_to: P, from: P, to: P, level: bool) -> bool {
    let (was, is) = if level { (old_to.0 - old_from.0, to.0 - from.0) } else { (old_to.1 - old_from.1, to.1 - from.1) };
    is.abs() > EPS && was * is < 0.0
}

pub(in crate::draw) fn bend_fraction(reader: &Reader<'_>, at: &ShapeRef) -> Option<f64> {
    let sheet = &reader.doc().shape(at)?.sheet;
    let Lookup::Found(cell) = sheet.lookup(&label::user_value(BEND_FRACTION)) else { return None };
    cell.value.as_ref()?.number().filter(|&value| cell.error.is_none() && value > 0.0 && value < 1.0)
}

/// A new route or hand edit supersedes any dormant bend. Zero means no bend to restore.
pub(in crate::draw) fn bend_write(reader: &Reader<'_>, at: &ShapeRef, wanted: Option<f64>) -> Option<(SheetRef, CellWrite)> {
    if bend_fraction(reader, at) == wanted {
        return None;
    }
    let edit = CellEdit::Value(Value::from_text(&wanted.unwrap_or(0.0).to_string()));
    Some((SheetRef::Shape(at.clone()), CellWrite { addr: label::user_value(BEND_FRACTION), edit, origin: WriteOrigin::Drawing }))
}

/// Recover the coincident corners of a collapsed middle leg in the old (aligned) route.
pub(in crate::draw) fn restore_bend(route: &mut Vec<P>, fraction: f64) {
    if let &[start, end] = route.as_slice()
        && lies(start, end).is_some()
    {
        let corner = (start.0 + fraction * (end.0 - start.0), start.1 + fraction * (end.1 - start.1));
        *route = vec![start, corner, corner, end];
    }
}

/// If the two outer legs of a square bend have become one segment, measure where their
/// corners met. The axis and station come from the old corners, including a previous collapse.
pub(in crate::draw) fn collapsed_fraction(old: &[P], new: &[P]) -> Option<f64> {
    let (&[a, b, c, d], &[start, end]) = (old, new) else { return None };
    let level = lies(start, end)?;
    if lies(a, b) != Some(level) || lies(c, d) != Some(level) {
        return None;
    }
    let along = |p: P| if level { p.0 } else { p.1 };
    if (along(b) - along(c)).abs() >= EPS {
        return None;
    }
    let fraction = (along(b) - along(start)) / (along(end) - along(start));
    (fraction > 0.0 && fraction < 1.0).then_some(fraction)
}

/// The route `old` (corners on the page, begin first) of a connector whose ends are now at `begin` and `end`, **followed square** (
/// "the bends stay in the connector's frame", which turned the legs with the frame): the interior corners stay where they are on the page, and the corner next to an end that is
/// not at its place moves across the end's leg ([`square_corner`]) so that the leg stays level or upright and the leg after it stretches. Ours where the specifications stop:
///
/// * **both ends moved by one vector** (a shape and its neighbour moved together): the whole route goes with them ([`Followed::carried`]);
/// * **a route of two legs** has one corner, next to both ends: it goes where the two end legs meet (the begin's leg's level or upright line and the end's);
/// * **a route of one leg** has no corner: it stays one leg and slants where it has to (finds saved connectors with one slanted leg);
/// * an end leg that was **slanted** keeps its corner where it is: only the end moves.
///
/// `None` for fewer than two points, a number that is not one, and a route of more than [`MAX_CROSSING_ROWS`] points. A route of more than [`MAX_HAND_POINTS`] is folded when an end leg runs
/// back, and is not tested for running over itself, which takes a time that grows with the square of its points.
pub(crate) fn follow_ends(old: &[P], begin: P, end: P) -> Option<Followed> {
    let (&first, &last) = (old.first()?, old.last()?);
    let finite = |p: &P| p.0.is_finite() && p.1.is_finite();
    if old.len() < 2 || old.len() > MAX_CROSSING_ROWS || !old.iter().all(finite) || !finite(&begin) || !finite(&end) {
        return None;
    }
    let (by_begin, by_end) = ((begin.0 - first.0, begin.1 - first.1), (end.0 - last.0, end.1 - last.1));
    if (by_begin.0 - by_end.0).abs() < EPS && (by_begin.1 - by_end.1).abs() < EPS {
        let carried = old.iter().map(|p| (p.0 + by_begin.0, p.1 + by_begin.1)).collect();
        return Some(Followed { points: with_ends(carried, begin, end), carried: true, folded: false });
    }
    // The legs at the ends, as they lay (level, upright or neither): the corners next to the ends move across them, and an end leg that runs the other way is a fold.
    let n = old.len();
    let (second, before_last) = (*old.get(1)?, *old.get(n.checked_sub(2)?)?);
    let (first_leg, last_leg) = (lies(first, second), lies(before_last, last));
    let mut points = with_ends(old.to_vec(), begin, end);
    if n >= 3 {
        if let (Some(level), Some(corner)) = (first_leg, points.get_mut(1)) {
            *corner = square_corner(begin, *corner, level);
        }
        if let (Some(level), Some(corner)) = (last_leg, points.get_mut(n - 2)) {
            *corner = square_corner(end, *corner, level);
        }
    }
    let ran_back = |old_from: P, old_to: P, from: usize, to: usize, level: Option<bool>| match (points.get(from), points.get(to), level) {
        (Some(from), Some(to), Some(level)) => runs_back(old_from, old_to, *from, *to, level),
        _ => false,
    };
    let folded = ran_back(first, second, 0, 1, first_leg) || ran_back(before_last, last, n - 2, n - 1, last_leg);
    let tidy = with_ends(route::tidy_all(points), begin, end);
    let folded = folded || (n <= MAX_HAND_POINTS && route::flaws(&tidy) > route::flaws(old));
    Some(Followed { folded, points: tidy, carried: false })
}

/// `points` starting exactly on `begin` and ending exactly on `end` (points dropped as repeats may differ from the ends by rounding).
fn with_ends(mut points: Vec<P>, begin: P, end: P) -> Vec<P> {
    if let Some(slot) = points.first_mut() {
        *slot = begin;
    }
    if let Some(slot) = points.last_mut() {
        *slot = end;
    }
    points
}

/// The route that moving leg `leg` of the route `points` (the corners of [`ConnectorPath::points`]) across to the line `to` makes, in the same units: what
/// [`edit_leg`] writes, so that a window can draw it while the leg is dragged. `None` for a leg that is not there or not square, a route that is not square, a number that
/// is not one, and a position that folds the path back or makes it too long (the command refuses these in words).
pub fn moved_route(points: &[P], leg: usize, to: f64) -> Option<Vec<P>> {
    move_leg(points, leg, to)
}

/// The place and the axis of the snap of leg `leg` of the route `points` (in drawing units, `k` of them to a paper inch) moved to the line `to` (paper inches). `None` for a
/// leg that is not there or not square, and for numbers that are not usable.
pub fn leg_subject(points: &[P], k: f64, leg: usize, to: f64) -> Option<LegSubject> {
    if !(k.is_finite() && k > 0.0 && to.is_finite()) {
        return None;
    }
    let (a, b) = (points.get(leg)?, points.get(leg.checked_add(1)?)?);
    let middle = ((a.0 + b.0) / 2.0 / k, (a.1 + b.1) / 2.0 / k);
    let (level, upright) = ((a.1 - b.1).abs() < EPS, (a.0 - b.0).abs() < EPS);
    match (level, upright) {
        (true, false) => Some(LegSubject { place: (middle.0, to), axis: Axis::Y }),
        (false, true) => Some(LegSubject { place: (to, middle.1), axis: Axis::X }),
        _ => None,
    }
}

/// The route of connector `id` for a window. `None` for a page or shape that is not there, a shape that is not a connector and one whose rows are
/// not a path of lines.
pub fn connector_path(doc: &Document, page: u32, id: u32) -> Option<ConnectorPath> {
    let reader = Reader::new(doc);
    let at = reader.find(page, id)?;
    let sheet = SheetRef::Shape(at.clone());
    if !reader.is_one_d(&sheet) {
        return None;
    }
    let local = base_route(&reader, &sheet, &reader.pose(&sheet))?;
    let points: Vec<P> = local.iter().map(|p| reader.parent_to_page(&at, *p)).collect();
    let style = path_style(&reader, page, &sheet);
    let editable = at.path.len() == 1 && style == PathStyle::RightAngle && square(&local) && !reader.groups_turn(&at);
    Some(ConnectorPath { points, style, hand_edited: (reader.number(&sheet, "ConFixedCode") - HAND_EDITED).abs() < 0.5, editable })
}

/// Moves leg `leg` of connector `id` to the line `to` (a height for a level leg, a place along x for an upright one, in drawing units on the page),
/// writing the route and `ConFixedCode` 3. → whether anything changed: a leg already on the line is no edit.
pub fn edit_leg(doc: &mut Document, page: u32, id: u32, leg: usize, to: f64) -> Result<bool, Problem> {
    let to = checked("to", to)?;
    let before = doc.clone();
    crate::draw::require_page(doc, page)?;
    let reader = Reader::new(doc);
    let at = reader.find(page, id).ok_or_else(|| Problem::bad(format!("page {page} has no shape {id}")))?;
    let sheet = SheetRef::Shape(at.clone());
    if !reader.is_one_d(&sheet) {
        return Err(Problem::bad(format!("shape {id} is not a connector")));
    }
    if at.path.len() != 1 {
        return Err(Problem::bad(format!("connector {id} is inside a group; take it out of the group to move its legs")));
    }
    if path_style(&reader, page, &sheet) != PathStyle::RightAngle {
        return Err(Problem::bad(format!("connector {id} is straight or curved and has no legs to move")));
    }
    let pose = reader.pose(&sheet);
    let points = base_route(&reader, &sheet, &pose).ok_or_else(|| Problem::bad(format!("connector {id} has no path of lines to edit")))?;
    if !square(&points) {
        return Err(Problem::bad(format!("connector {id} has a slanted leg; reset it first")));
    }
    let legs = points.len() - 1;
    let line = points.get(leg).zip(points.get(leg.saturating_add(1))).map(|(a, b)| if (a.1 - b.1).abs() < EPS { a.1 } else { a.0 });
    let Some(line) = line else {
        return Err(Problem::bad(format!("connector {id} has {legs} legs and no leg {leg}")));
    };
    // A leg that is already on the line is not moved: no edit, and the path is not marked as edited.
    if (line - to).abs() < EPS {
        return Ok(false);
    }
    let moved = move_leg(&points, leg, to).ok_or_else(|| {
        Problem::bad(format!("leg {leg} of connector {id} cannot go to {}: the path would fold back on itself or be too long", number_text(to)))
    })?;
    let local: Vec<P> = moved.iter().map(|p| pose.down(*p)).collect();
    let (path, inherited, ours) = (at.path.clone(), inherited_rows(&reader, &at), reader.is_routed(&sheet));
    let segs = rows::polyline(&local);
    let held = (reader.number(&sheet, "ConFixedCode") - HAND_EDITED).abs() < 0.5;
    let clear_bend = bend_write(&reader, &at, None);
    drop(reader);
    write_route(doc, page, &path, rows::rows(&segs, true), &inherited)?;
    // The cells written besides the route, which what reads the route is worked out with below.
    let mut written: Vec<(SheetRef, CellAddr)> = Vec::new();
    if let Some((sheet, write)) = clear_bend {
        written.push((sheet.clone(), write.addr.clone()));
        doc.write_batch(vec![(sheet, write)])?;
    }
    if !held {
        write_cells(doc, vec![(sheet.clone(), CellAddr::direct("ConFixedCode"), CellEdit::Value(Value::from_text(&number_text(HAND_EDITED))))])?;
        written.push((sheet.clone(), CellAddr::direct("ConFixedCode")));
    }
    written.extend(label::place(doc, page, id, &Routed { points: moved, pose, ours }, ours, &before)?);
    jumps::refresh(doc, &before, page, &[id], false)?;
    // A path is written after the recalculation, which no command here makes, so what reads the route (a shape tied to it by `POINTALONGPATH`) or a cell written with it is worked
    // out now, as it is for the routes an edit makes again (`settle`). Past its budget the edit stands and what reads the route holds what it held.
    let _ = settle::recalculate_written(doc, page, std::slice::from_ref(&at), written);
    Ok(*doc != before)
}

/// Reset Connector: connectors `ids` go back to the route their style gives, now, and to `ConFixedCode` 0. → how many
/// connectors changed. A shape that is not a connector is an error and nothing changes.
pub(crate) fn reset_connectors(doc: &mut Document, page: u32, ids: &[u32]) -> Result<usize, Problem> {
    let before = doc.clone();
    let (_, found) = scan::named(doc, page, ids)?;
    let mut writes = Vec::new();
    {
        let reader = Reader::new(doc);
        for (id, at) in &found {
            let sheet = SheetRef::Shape(at.clone());
            if !reader.is_one_d(&sheet) {
                return Err(Problem::bad(format!("shape {id} is not a connector")));
            }
            if reader.number(&sheet, "ConFixedCode") != 0.0 {
                writes.push((sheet, CellAddr::direct("ConFixedCode"), CellEdit::Value(Value::from_text("0"))));
            }
        }
    }
    write_cells(doc, writes)?;
    let all: Vec<u32> = found.iter().map(|(id, _)| *id).collect();
    settle_forced(doc, &before, page, &[], &all, &all)?;
    // Each connector as it was (where the walk before the edit found it, in `before`, which the document was then) and as it is now (found in one walk of the page): a search
    // of both drawings for each walks the page from its top twice for each.
    let now = scan::Named::of(doc, page, all.iter().copied())?;
    let changed = found.iter().filter(|(id, at)| before.shape(at) != now.get(*id).and_then(|at| doc.shape(at))).count();
    Ok(changed)
}

#[cfg(test)]
#[path = "../../../../../unit-tests/crates/engine/src/draw/route/hand/tests.rs"]
mod tests;

#[cfg(kani)]
#[path = "../../../../../kani-tests/crates/engine/src/draw/route/hand/bend_return_proofs.rs"]
mod bend_return_proofs;
