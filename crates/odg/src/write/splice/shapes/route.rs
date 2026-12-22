//! A connector's route as `svg:d` and `svg:viewBox` (the connector rows): the writer's half of what
//! `read/elements/connectors.rs` reads.
//!
//! The writer does not route: it writes the model's route as a path when it differs from the file's (an engine command rerouted the connector), and
//! keeps `svg:d` otherwise, whatever `User.DiaCraftRoute` says. The form is LibreOffice's: an absolute `M` in hundredths of a millimetre from
//! the page's top left, then relative `h`, `v`, `l` and `c` commands, and `svg:viewBox="0 0 <w+1> <h+1>"`; each point is rounded once and the
//! commands are the differences of the rounded points, so the path ends where the route does. The route is the `MoveTo`, `LineTo` and `NURBSTo` rows
//! of `Geometry` section 0, in the connector's frame, taken to the page through its groups' map; any other row is [`Route::Unreadable`], and the
//! file's path is kept with a note. A curve of one straight leg is that leg, and a new curved connector is written as its cubics
//! ([`curve`]).

use diacraft_doc::{Row, Sheet, Value};
use diacraft_geom::Nurbs;
use diacraft_geom::kurbo::{Point, Size};

use super::super::super::elements::own;
use super::super::shapes::poly::spline_pieces;
use crate::read::Affine;
use crate::read::elements::geometry::Tokens;

/// The most bytes of a constructor that is looked at for a straight curve: a curve of one leg lists two control points.
const MOST_STRAIGHT_BYTES: usize = 2_048;

/// How far two corners of a route may lie apart, inches, and still be one corner (the writer's own unit is 0.01 mm, 3.9E-4 of an inch).
const SAME_CORNER: f64 = 1.0e-6;

/// The most control points one quadratic spline of a route is cut into cubics for (a route of a connector has a handful): a row with more is not a route this writes.
const MOST_CONTROLS: usize = 4096;

/// Hundredths of a millimetre in an inch, the unit of a path's numbers.
pub(crate) const HUNDREDTHS_PER_INCH: f64 = 2540.0;

/// The most bytes of `svg:d` that [`shifted`] reads: a connector's path is a few hundred bytes, and the text made is at most twenty times the text read (see
/// [`most_shifted_bytes`]).
const MOST_PATH_BYTES: usize = 1 << 20;

/// The most a number of a path may come to, a trillion hundredths of a millimetre: [`push_number`] writes none past it and [`shifted`] makes none.
const MOST_PATH_NUMBER: f64 = 1.0e12;

/// The fewest places after the point a number that moves is written to (hundredths of a millimetre, so a millionth of a millimetre).
const LEAST_PLACES: usize = 4;

/// The most places after the point a number that moves is written to: a number the file holds to more keeps them up to here, which is every digit a double has at the
/// size of a page (a hundred thousand hundredths of a millimetre is a metre).
const MOST_PLACES: usize = 10;

/// How many times as many bytes as the path has [`shifted`] makes at most: a number of one byte that moves is written as one of up to eighteen characters (a sign,
/// twelve digits, a point and four places; the one value of thirteen digits has no places), and a space may be put on each side of it.
const SHIFT_GROWTH: usize = 20;

/// One segment of a route: points on the page, in inches, y up.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) enum Seg {
    Move((f64, f64)),
    Line((f64, f64)),
    Curve((f64, f64), (f64, f64), (f64, f64)),
}

/// A connector's route in the model.
#[derive(Clone, Debug, PartialEq)]
pub(crate) enum Route {
    Path(Vec<Seg>),
    /// The model's route has rows the writer cannot write as a path.
    Unreadable,
}

/// What one argument of a path command is.
#[derive(Clone, Copy, PartialEq)]
enum Arg {
    /// A distance along the page, or an arc's radius or turn: copied as it is written.
    Other,
    /// A distance down the page, `y`: the one an absolute command shifts.
    Down,
    /// An arc's flag.
    Flag,
}

/// The corners of a route, and for each the row (by its place in the section) whose end it is, rising.
type Kept = (Vec<(f64, f64)>, Vec<usize>);

fn number(sheet: &Sheet, name: &str) -> Option<f64> {
    sheet.cell(name)?.value.as_ref()?.number()
}

/// The two control points of a cubic `NURBSTo` row's `E` cell, in the form the reader writes (`NURBS(1,3,1,1,x1,y1,0,1,x2,y2,0,1)`).
pub(crate) fn control_points(row: &diacraft_doc::Row) -> Option<[f64; 4]> {
    let cell = row.cells.get("E")?;
    let text = cell.formula.text().or_else(|| cell.value.as_ref().map(diacraft_doc::Value::text))?;
    let inside = text.trim().strip_prefix("NURBS(")?.strip_suffix(')')?;
    let numbers: Vec<f64> = inside.split(',').map(|n| n.trim().parse::<f64>().ok().filter(|v| v.is_finite())).collect::<Option<_>>()?;
    match numbers.as_slice() {
        [knot, degree, x_type, y_type, x1, y1, _, _, x2, y2, _, _] if (*knot, *degree, *x_type, *y_type) == (1.0, 3.0, 1.0, 1.0) => {
            Some([*x1, *y1, *x2, *y2])
        }
        _ => None,
    }
}

/// The constructor of a `NURBSTo` row that is a cubic of weights 1 in the connector's own lengths, of at most `most` bytes of text.
fn local_cubic(row: &Row, most: usize) -> Option<Nurbs> {
    let cell = row.cells.get("E")?;
    let text = cell.formula.text().or_else(|| cell.value.as_ref().map(Value::text))?;
    if text.len() > most {
        return None;
    }
    let nurbs = Nurbs::from_text(text).ok()?;
    (nurbs.degree == 3.0 && !nurbs.x_is_share && !nurbs.y_is_share && nurbs.points.iter().all(|p| p.weight == 1.0)).then_some(nurbs)
}

/// Whether the `NURBSTo` row from `pen` to `end` (in the connector's frame) draws the straight leg between them: a cubic whose control points all lie on the leg.
fn is_straight(row: &Row, pen: (f64, f64), end: (f64, f64)) -> bool {
    local_cubic(row, MOST_STRAIGHT_BYTES)
        .is_some_and(|nurbs| nurbs.points.iter().map(|p| (p.x, p.y)).all(|at| near(at, pen) || near(at, end) || on_leg(pen, at, end)))
}

/// The route of the connector whose own sheet is `sheet`, in a group whose map to the page is `outer`: `None` when it is not a route this writes.
pub(crate) fn of(sheet: &Sheet, outer: &Affine) -> Option<Vec<Seg>> {
    read(sheet, outer, false)
}

/// [`of`], with a curve of one straight leg taken as that leg: the line a route the model holds draws.
pub(crate) fn drawn(sheet: &Sheet, outer: &Affine) -> Option<Vec<Seg>> {
    read(sheet, outer, true)
}

fn read(sheet: &Sheet, outer: &Affine, straight_is_a_leg: bool) -> Option<Vec<Seg>> {
    let (bx, by, ex, ey) = (number(sheet, "BeginX")?, number(sheet, "BeginY")?, number(sheet, "EndX")?, number(sheet, "EndY")?);
    let angle = (ey - by).atan2(ex - bx);
    let (s, c) = if angle.is_finite() { angle.sin_cos() } else { (0.0, 1.0) };
    let to_page = |u: f64, v: f64| outer.apply(bx + u * c - v * s, by + u * s + v * c);
    let section = sheet.sections.iter().find(|s| s.name.as_str() == "Geometry" && s.ix == Some(0))?;
    let mut out = Vec::with_capacity(section.rows.len());
    let mut pen = (0.0, 0.0);
    for (i, row) in section.rows.iter().enumerate() {
        if row.del {
            return None;
        }
        let at = |name: &str| row.cells.get(name).and_then(|cell| cell.value.as_ref()?.number());
        let (u, v) = (at("X")?, at("Y")?);
        let end = to_page(u, v);
        out.push(match (row.row_type.as_deref(), i) {
            (Some("MoveTo"), 0) => Seg::Move(end),
            (Some("LineTo"), 1..) => Seg::Line(end),
            (Some("NURBSTo"), 1..) => match control_points(row) {
                Some([x1, y1, x2, y2]) => Seg::Curve(to_page(x1, y1), to_page(x2, y2), end),
                None if straight_is_a_leg && is_straight(row, pen, (u, v)) => Seg::Line(end),
                None => return None,
            },
            _ => return None,
        });
        pen = (u, v);
    }
    (out.len() >= 2).then_some(out)
}

/// The corners of the route of the connector whose own sheet is `sheet`, on the page (inches, y up), **with its hops taken out**: a route is the same route
/// whatever way its rows spell it (the rebuild of line jumps writes a connector's rows in the engine's form, and one it takes a hop away from has no
/// hop left, but not the rows the file made). Every row's end is a point (the chord of a hop, an `ArcTo`, a `PolylineTo` or the `MoveTo` of a gap, ends on the
/// leg it hops), and a point that lies on the leg between its two neighbours is dropped, which takes a hop's two chord ends out, and the points a file may hold
/// on a leg. A curve of one straight leg is that leg. `None` for a route of any other row (a curve that bends), of a deleted row, or of fewer than two rows; **a route whose rows are all one point has that one corner** (a connector whose ends are one point: the fuzz target's first find on the fix), and equals another such. Each row is one step of `steps`.
pub(crate) fn corners(sheet: &Sheet, outer: &Affine, steps: &mut u64) -> Option<Vec<(f64, f64)>> {
    corners_kept(sheet, outer, steps).map(|(corners, _)| corners)
}

/// The route of a new connector whose rows hold line jumps, **without them**: the [`corners`] of the route as a path of lines, when every row that is
/// not a line (an `ArcTo`, a `PolylineTo`, a `MoveTo` past the first) is a hop: its end lies on the leg it hops, so it is no corner of the route. `None` when a row of
/// those kinds is a corner (a rounded corner, a route of two pieces), or the route has no corners. The rows looked at are counted in `steps`.
pub(crate) fn without_hops(sheet: &Sheet, outer: &Affine, steps: &mut u64) -> Option<Vec<Seg>> {
    let (corners, kept) = corners_kept(sheet, outer, steps)?;
    let section = sheet.sections.iter().find(|s| s.name.as_str() == "Geometry" && s.ix == Some(0))?;
    let hop_kept = section
        .rows
        .iter()
        .enumerate()
        .any(|(i, row)| i > 0 && matches!(row.row_type.as_deref(), Some("ArcTo" | "PolylineTo" | "MoveTo")) && kept.binary_search(&i).is_ok());
    if hop_kept || corners.len() < 2 {
        return None;
    }
    let mut out = Vec::new();
    out.try_reserve(corners.len()).ok()?;
    for (i, p) in corners.into_iter().enumerate() {
        out.push(if i == 0 { Seg::Move(p) } else { Seg::Line(p) });
    }
    Some(out)
}

/// The control points a quadratic `NURBSTo` row lists in its `E` cell as the engine writes a curved connector's route (`NURBS(k,2,1,1,x,y,k,1,...)`: the control points
/// between the pen and the row's end, each with its knot and a weight of 1, and the last knot first), or `None` for a row that is not that form: a knot out of the clamped
/// uniform list (`0, 0, 0, 1, 2, ..., n-2, n-2, n-2` for `n` control points counting the pen and the end), a weight other than 1, or another degree.
#[expect(clippy::cast_precision_loss, reason = "the control count is held to MOST_CONTROLS (4096), exact in f64")]
fn quadratic_controls(row: &diacraft_doc::Row) -> Option<Vec<(f64, f64)>> {
    let cell = row.cells.get("E")?;
    let text = cell.formula.text().or_else(|| cell.value.as_ref().map(diacraft_doc::Value::text))?;
    let inside = text.trim().strip_prefix("NURBS(")?.strip_suffix(')')?;
    let numbers: Vec<f64> = inside.split(',').map(|n| n.trim().parse::<f64>().ok().filter(|v| v.is_finite())).collect::<Option<_>>()?;
    let [last, degree, x_type, y_type, rest @ ..] = numbers.as_slice() else { return None };
    if (*degree, *x_type, *y_type) != (2.0, 1.0, 1.0) || rest.len() % 4 != 0 || rest.len() / 4 + 2 > MOST_CONTROLS {
        return None;
    }
    let n = rest.len() / 4 + 2;
    let knot = |place: usize| if place < 3 { 0.0 } else { place.saturating_sub(2).min(n.saturating_sub(2)) as f64 };
    if *last != knot(n) {
        return None;
    }
    let mut points = Vec::with_capacity(rest.len() / 4);
    let (groups, _) = rest.as_chunks::<4>();
    for (i, [x, y, k, w]) in groups.iter().enumerate() {
        if *w != 1.0 || *k != knot(i + 1) {
            return None;
        }
        points.push((*x, *y));
    }
    Some(points)
}

/// The route of a new connector whose rows are a `MoveTo` and `LineTo` rows and **curves** (the engine's curved connector: one cubic `NURBSTo` row with every weight 1; a curve
/// an import makes: quadratic `NURBSTo` rows), as cubics. A clamped quadratic spline of `n` control points is `n - 2` quadratic pieces that join at the middles of the legs of its
/// control polygon, and each piece raised to a cubic is the same curve; a cubic spline is the pieces the renderer cuts it into. `None` for a route of any other row, or of no
/// curve. The result is not the rows the reader makes of a path, so the caller carries the model's own rows. Each control point of a cubic is a step of `steps`.
pub(crate) fn curve(sheet: &Sheet, outer: &Affine, steps: &mut u64) -> Option<Vec<Seg>> {
    let (bx, by, ex, ey) = (number(sheet, "BeginX")?, number(sheet, "BeginY")?, number(sheet, "EndX")?, number(sheet, "EndY")?);
    let angle = (ey - by).atan2(ex - bx);
    let (s, c) = if angle.is_finite() { angle.sin_cos() } else { (0.0, 1.0) };
    let frame = own::compose(outer, &Affine { a: c, b: s, c: -s, d: c, e: bx, f: by });
    let section = sheet.sections.iter().find(|s| s.name.as_str() == "Geometry" && s.ix == Some(0))?;
    let mut out: Vec<Seg> = Vec::new();
    out.try_reserve(section.rows.len()).ok()?;
    let mut pen: Option<(f64, f64)> = None;
    for (i, row) in section.rows.iter().enumerate() {
        if row.del {
            return None;
        }
        let at = |name: &str| row.cells.get(name).and_then(|cell| cell.value.as_ref()?.number());
        let end = (at("X")?, at("Y")?);
        let on_page = frame.apply(end.0, end.1);
        if !(on_page.0.is_finite() && on_page.1.is_finite()) {
            return None;
        }
        match (row.row_type.as_deref(), i) {
            (Some("MoveTo"), 0) => out.push(Seg::Move(on_page)),
            (Some("LineTo"), 1..) => out.push(Seg::Line(on_page)),
            (Some("NURBSTo"), 1..) => match quadratic_controls(row) {
                Some(controls) => {
                    let points = std::iter::once(pen?).chain(controls).chain(std::iter::once(end));
                    raised(&points.map(|p| frame.apply(p.0, p.1)).collect::<Vec<_>>(), &mut out)?;
                }
                None => {
                    local_cubic(row, usize::MAX)?;
                    let (from, to) = (pen?, end);
                    spline_pieces(row, (Point::new(from.0, from.1), Point::new(to.0, to.1)), Size::ZERO, &frame, &mut out, steps)?;
                }
            },
            _ => return None,
        }
        pen = Some(end);
    }
    (out.len() >= 2 && out.iter().any(|s| matches!(s, Seg::Curve(..)))).then_some(out)
}

/// The quadratic pieces of the clamped spline on `polygon`, each raised to a cubic, added to `out`.
fn raised(polygon: &[(f64, f64)], out: &mut Vec<Seg>) -> Option<()> {
    let pieces = polygon.len().checked_sub(2)?;
    let mid = |a: (f64, f64), b: (f64, f64)| ((a.0 + b.0) / 2.0, (a.1 + b.1) / 2.0);
    for k in 0..pieces {
        let start = if k == 0 { *polygon.first()? } else { mid(*polygon.get(k)?, *polygon.get(k + 1)?) };
        let control = *polygon.get(k + 1)?;
        let stop = if k + 1 == pieces { *polygon.last()? } else { mid(*polygon.get(k + 1)?, *polygon.get(k + 2)?) };
        let lift = |from: (f64, f64)| (from.0 + (control.0 - from.0) * 2.0 / 3.0, from.1 + (control.1 - from.1) * 2.0 / 3.0);
        out.try_reserve(1).ok()?;
        out.push(Seg::Curve(lift(start), lift(stop), stop));
    }
    Some(())
}

/// [`corners`], and for each corner the row (by its place in the section) whose end it is, rising.
fn corners_kept(sheet: &Sheet, outer: &Affine, steps: &mut u64) -> Option<Kept> {
    let (bx, by, ex, ey) = (number(sheet, "BeginX")?, number(sheet, "BeginY")?, number(sheet, "EndX")?, number(sheet, "EndY")?);
    let angle = (ey - by).atan2(ex - bx);
    let (s, c) = if angle.is_finite() { angle.sin_cos() } else { (0.0, 1.0) };
    let section = sheet.sections.iter().find(|s| s.name.as_str() == "Geometry" && s.ix == Some(0))?;
    // The rows are counted before they are looked at: the work is theirs.
    *steps = steps.saturating_add(section.rows.len() as u64);
    let mut out: Vec<(f64, f64)> = Vec::new();
    let mut rows: Vec<usize> = Vec::new();
    out.try_reserve(section.rows.len()).ok()?;
    rows.try_reserve(section.rows.len()).ok()?;
    let mut pen = (0.0, 0.0);
    for (i, row) in section.rows.iter().enumerate() {
        if row.del {
            return None;
        }
        let at = |name: &str| row.cells.get(name).and_then(|cell| cell.value.as_ref()?.number());
        let (u, v) = (at("X")?, at("Y")?);
        match (row.row_type.as_deref(), i) {
            (Some("MoveTo"), 0) | (Some("LineTo" | "ArcTo" | "PolylineTo" | "MoveTo"), 1..) => {}
            (Some("NURBSTo"), 1..) if is_straight(row, pen, (u, v)) => {}
            _ => return None,
        }
        pen = (u, v);
        let end = outer.apply(bx + u * c - v * s, by + u * s + v * c);
        if !(end.0.is_finite() && end.1.is_finite()) {
            return None;
        }
        // A point where the pen already is is no corner; and the one before it, when it lies on the leg between its own neighbours, is none either.
        if out.last().is_some_and(|q| near(*q, end)) {
            continue;
        }
        while let [.., a, b] = out[..] {
            if !on_leg(a, b, end) {
                break;
            }
            out.pop();
            rows.pop();
        }
        out.push(end);
        rows.push(i);
    }
    (section.rows.len() >= 2).then_some((out, rows))
}

fn near(a: (f64, f64), b: (f64, f64)) -> bool {
    (a.0 - b.0).abs() <= SAME_CORNER && (a.1 - b.1).abs() <= SAME_CORNER
}

/// Whether `b` lies on the straight leg from `a` to `c`, strictly between them: within [`SAME_CORNER`] of the line, and neither at an end nor past one.
fn on_leg(a: (f64, f64), b: (f64, f64), c: (f64, f64)) -> bool {
    let (ac, ab) = ((c.0 - a.0, c.1 - a.1), (b.0 - a.0, b.1 - a.1));
    // A leg of no length (or a NaN one) has nothing strictly between its ends: the comparisons below are false for it.
    let length = ac.0.hypot(ac.1);
    let (along, off) = ((ab.0 * ac.0 + ab.1 * ac.1) / length, (ab.0 * ac.1 - ab.1 * ac.0).abs() / length);
    off <= SAME_CORNER && along > SAME_CORNER && along < length - SAME_CORNER
}

/// Whether two routes' corners are the same corners, each within [`SAME_CORNER`].
pub(crate) fn same_corners(a: &[(f64, f64)], b: &[(f64, f64)]) -> bool {
    a.len() == b.len() && a.iter().zip(b).all(|(p, q)| near(*p, *q))
}

/// The most bytes [`shifted`] makes of a path of `len` bytes: twenty times as many, and what a move put in front of it takes (`M 0 `, a number, a space). The caller charges
/// it to the memory a save may hold **before** the text is made, and the pass reserves it, so the text made never grows the memory past what was charged.
pub(crate) fn most_shifted_bytes(len: usize) -> u64 {
    (len as u64).saturating_mul(SHIFT_GROWTH as u64).saturating_add(64)
}

/// The most bytes a shift of a path of `len` bytes holds at once: the path as it was read and the text made of it.
pub(crate) fn shift_peak(len: usize) -> u64 {
    most_shifted_bytes(len).saturating_add(len as u64)
}

/// The arguments of one path command, by its upper-case letter.
fn arguments(command: u8) -> Option<&'static [Arg]> {
    use Arg::{Down, Flag, Other};
    Some(match command {
        b'M' | b'L' | b'T' => &[Other, Down],
        b'H' => &[Other],
        b'V' => &[Down],
        b'C' => &[Other, Down, Other, Down, Other, Down],
        b'S' | b'Q' => &[Other, Down, Other, Down],
        b'A' => &[Other, Other, Other, Flag, Flag, Other, Down],
        b'Z' => &[],
        _ => return None,
    })
}

/// The places after the point a number's text has, counting its exponent (`0.00003` has five, `5e-6` six, `2.5e1` none: it is 25), up to [`MOST_PLACES`].
fn places_of(text: &str) -> usize {
    let (mantissa, exponent) = match text.split_once(['e', 'E']) {
        Some((mantissa, exponent)) => (mantissa, exponent.parse::<i64>().unwrap_or(0)),
        None => (text, 0),
    };
    let fraction = mantissa.split_once('.').map_or(0, |(_, places)| places.len()) as i64;
    usize::try_from(fraction.saturating_sub(exponent).clamp(0, MOST_PLACES as i64)).unwrap_or(0)
}

/// Writes a number as a path does, to `places` places after the point, with no trailing zeros and no negative zero (`12000`, `10012.3456`, `-2000`), after what `out` holds,
/// set apart from it by a space where the number would run on from a digit or a point (a number that begins with its sign needs none). `None` for one past
/// [`MOST_PATH_NUMBER`] or not a number, and `out` as it was.
fn push_number(out: &mut String, value: f64, places: usize) -> Option<()> {
    use std::fmt::Write;
    if !value.is_finite() || value.abs() > MOST_PATH_NUMBER {
        return None;
    }
    let start = out.len();
    write!(out, "{value:.places$}").ok()?;
    if out.get(start..)?.contains('.') {
        let kept = out.trim_end_matches('0').trim_end_matches('.').len();
        out.truncate(kept);
    }
    if out.get(start..)? == "-0" {
        out.truncate(start);
        out.push('0');
    }
    let runs_on = start > 0 && out.as_bytes().get(start - 1).is_some_and(|b| b.is_ascii_digit() || *b == b'.');
    if runs_on && out.as_bytes().get(start) != Some(&b'-') {
        out.insert(start, ' ');
    }
    Some(())
}

/// The connector path `path` (`svg:d`, in hundredths of a millimetre from the page's top left) moved **down the page** by `by` of them (up for a negative `by`): the whole
/// path translated, as a height edit that keeps `PinY` translates every shape and every connector end.
///
/// * **What moves** is each `y` an absolute command gives (`M`, `L`, `C`, `S`, `Q`, `T`, `A` and `V`), and the `y` of the path's first move whatever its case (the first `m`
///   is absolute). A relative command moves with the pen and an `H` has no `y`, so LibreOffice's own form, an absolute `M` and relative steps, has its one start moved.
/// * **A path that begins with no move** (the reader reads one: it starts at the origin) has `M 0 <by>` put in front of it, and its absolute `y` move with it, so it moves
///   exactly. None is put in where nothing moves.
/// * **Every other byte is copied as it is written**: the commands, the separators, the numbers that do not move, the other coordinates. A number that moves is written to
///   [`LEAST_PLACES`] places after the point, or to the places it had when it had more, up to [`MOST_PLACES`] (a shift that cut `100.00003` to `100` would turn an
///   arc from a point to itself into one between two points a hair apart), and set apart from the numbers beside it when they ran together (`1-2`). Nothing is rewritten for a
///   shift of nothing.
/// * **`None`** when the writer cannot place the path, and the caller keeps it as it is: data that breaks SVG's syntax (by the reader's own tokenizer and grammar, so exactly
///   the paths the reader refuses), a result past [`MOST_PATH_NUMBER`] or not a number (a `by` that is not a number makes every result one), or more than
///   [`MOST_PATH_BYTES`] bytes. An empty path has nothing to move and is given back.
///
/// The work is one pass over the path, which takes at least a byte at each step and is held to as many steps as the path has bytes (a step that took none would be a fault of
/// this and ends as `None`, not as a loop), and the text made is at most [`most_shifted_bytes`].
pub(crate) fn shifted(path: &str, by: f64) -> Option<String> {
    shifted_within(path, by, path.len())
}

/// [`shifted`], with the most steps (commands, and the repeats of one) it may take over the path.
fn shifted_within(path: &str, by: f64, most_steps: usize) -> Option<String> {
    if path.len() > MOST_PATH_BYTES {
        return None;
    }
    let mut tokens = Tokens::new(path);
    let mut out = String::new();
    out.try_reserve(usize::try_from(most_shifted_bytes(path.len())).ok()?).ok()?;
    // Bytes of `path` already in `out`; the rest is copied when a number is replaced and at the end.
    let mut copied = 0usize;
    let mut command: Option<u8> = None;
    let mut first = true;
    let mut steps = 0usize;
    loop {
        tokens.skip();
        if tokens.at >= path.len() {
            break;
        }
        // Every step takes a byte at least (a command, a number, a flag), so a path of `n` bytes takes `n` steps at most: more is a fault, and ends here.
        steps += 1;
        if steps > most_steps {
            return None;
        }
        let c = match tokens.command() {
            Some(c) => c,
            // More numbers after a command repeat it. (After a move the pairs are lines, which take the same arguments and move the same way as a move does, so the move
            // is repeated: the reader's rule that they are `L` and `l` changes nothing here.)
            None => match command {
                Some(c) if !matches!(c, b'Z' | b'z') => c,
                _ => return None,
            },
        };
        // The first move is absolute whatever its case. A path that begins with another command starts at the origin: a move to where the shift puts that, in front.
        let absolute = c.is_ascii_uppercase() || (first && c == b'm');
        if first && !matches!(c, b'M' | b'm') && by != 0.0 {
            out.push_str("M 0 ");
            push_number(&mut out, by, LEAST_PLACES)?;
            if out == "M 0 0" {
                // The shift rounds to nothing: the origin is where it is.
                out.clear();
            } else if path.as_bytes().first().is_some_and(|b| !b.is_ascii_whitespace() && *b != b',') {
                out.push(' ');
            }
        }
        first = false;
        command = Some(c);
        for arg in arguments(c.to_ascii_uppercase())? {
            if *arg == Arg::Flag {
                tokens.flag().ok()?;
                continue;
            }
            let ((from, to), value) = tokens.number_at().ok()?;
            if *arg != Arg::Down || !absolute || by == 0.0 {
                continue;
            }
            out.push_str(path.get(copied..from)?);
            // The numbers beside this one may have been run together with it by their signs or points: they are set apart (`push_number` puts the space before it).
            let places = places_of(path.get(from..to)?).max(LEAST_PLACES);
            push_number(&mut out, value + by, places)?;
            if path.as_bytes().get(to).is_some_and(|b| b.is_ascii_digit() || *b == b'.') {
                out.push(' ');
            }
            copied = to;
        }
    }
    out.push_str(path.get(copied..)?);
    Some(out)
}

/// A point of the route in whole hundredths of a millimetre from the page's top left: `None` for one that is not a number or is past what a
/// path can hold.
#[expect(clippy::cast_possible_truncation, reason = "the coordinate is checked finite and within MOST_PATH_NUMBER (1e12), inside i64")]
pub(crate) fn hundredths(p: (f64, f64), height: f64) -> Option<(i64, i64)> {
    let (x, y) = (p.0 * HUNDREDTHS_PER_INCH, (height - p.1) * HUNDREDTHS_PER_INCH);
    if !(x.is_finite() && y.is_finite()) || x.abs() > MOST_PATH_NUMBER || y.abs() > MOST_PATH_NUMBER {
        return None;
    }
    Some((x.round() as i64, y.round() as i64))
}

/// `svg:d` and `svg:viewBox` for a route on a page `height` inches high, or `None` for a route with a point that cannot be written.
pub(crate) fn text(route: &[Seg], height: f64) -> Option<(String, String)> {
    if !matches!(route.first(), Some(Seg::Move(_))) {
        return None;
    }
    let mut path = String::new();
    let mut at = (0i64, 0i64);
    let (mut lo, mut hi) = ((i64::MAX, i64::MAX), (i64::MIN, i64::MIN));
    let mut see = |p: (i64, i64)| {
        lo = (lo.0.min(p.0), lo.1.min(p.1));
        hi = (hi.0.max(p.0), hi.1.max(p.1));
    };
    for seg in route {
        match *seg {
            Seg::Move(p) => {
                let p = hundredths(p, height)?;
                if !path.is_empty() {
                    return None;
                }
                path.push_str(&format!("M {} {}", p.0, p.1));
                see(p);
                at = p;
            }
            Seg::Line(p) => {
                let p = hundredths(p, height)?;
                let (dx, dy) = (p.0.checked_sub(at.0)?, p.1.checked_sub(at.1)?);
                path.push_str(&match (dx, dy) {
                    (_, 0) if dx != 0 => format!(" h {dx}"),
                    (0, _) => format!(" v {dy}"),
                    _ => format!(" l {dx} {dy}"),
                });
                see(p);
                at = p;
            }
            Seg::Curve(c1, c2, p) => {
                let (c1, c2, p) = (hundredths(c1, height)?, hundredths(c2, height)?, hundredths(p, height)?);
                let rel = |q: (i64, i64)| Some((q.0.checked_sub(at.0)?, q.1.checked_sub(at.1)?));
                let (a, b, e) = (rel(c1)?, rel(c2)?, rel(p)?);
                path.push_str(&format!(" c {} {} {} {} {} {}", a.0, a.1, b.0, b.1, e.0, e.1));
                for q in [c1, c2, p] {
                    see(q);
                }
                at = p;
            }
        }
    }
    let (w, h) = (hi.0.checked_sub(lo.0)?.checked_add(1)?, hi.1.checked_sub(lo.1)?.checked_add(1)?);
    Some((path, format!("0 0 {w} {h}")))
}

#[cfg(test)]
#[path = "../../../../../../unit-tests/crates/odg/src/write/splice/shapes/route/tests.rs"]
mod tests;
