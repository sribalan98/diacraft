//! The edges of a shape's outline and the connection points on each (`docs/commands/draw.md`, "Connection points: double and
//! halve").
//!
//! The outline is what the shape's effective `Geometry` rows draw, as the renderer reads them (`diacraft_render::geom_rows`,
//! `diacraft_geom::build_row_draws`), in the shape's own frame; a section whose `NoShow` is 1 gives no edge. A straight step is an edge, the curved
//! steps of one row are one, a closed run of curved rows that turns nowhere is one closed edge (`CORNER_TURN`), an edge shorter than `MIN_EDGE` is
//! none, and edges are numbered from 0, in `IX` order and then as drawn. A row is a point of an edge within [`ON_EDGE`] of it, of the nearer edge,
//! then of the lower-numbered. Everything is charged to the call's [`OutlineWork`] before it is done; a call that spends one refuses the shape that
//! met the limit and every later one in words.

mod builder;
mod edge;
mod section_cost;
mod spent;

pub use builder::MAX_EDGES_PER_SHAPE;
pub use edge::MAX_PATH_POINTS;
pub use spent::Spent;

pub(crate) use edge::{Edge, smallest_new_gap};
pub(crate) use section_cost::SectionCost;

use std::sync::Arc;

use self::builder::Builder;
use diacraft_doc::{CellAddr, EffectiveRow, FormulaSlot, RowKey, SectionKey, ShapeRef, SheetRef};
use diacraft_geom::kurbo::{ParamCurveArclen, PathSeg, Point, Rect, Size, Vec2};
use diacraft_geom::{Bound, DrawStep, GeomError, MAX_ROWS, RowDraw, build_row_draws};
use diacraft_sort::SharedSort as _;

use super::{MAX_CONNECTION_ROWS_READ, Skip};
use crate::draw::Reader;
use crate::draw::worked::RowView;

/// How far a connection point may lie from an edge and belong to it: a thousandth of an inch in the shape's own frame, the tolerance within which the files' point-glued
/// ends lie on their rows (26,649 of 26,649).
pub(crate) const ON_EDGE: f64 = 0.001;

/// The slack the comparison with [`ON_EDGE`] allows for the floating-point places a distance is worked out from: a point exactly a thousandth off is on.
const ON_EDGE_SLACK: f64 = 1.0e-12;

/// The most `Geometry` sections of one shape that are read, counted over the shape, its master and the styles before any is merged.
pub(crate) const MAX_OUTLINE_SECTIONS: usize = 64;

/// The most rows of `Geometry` sections that one call merges, over all its shapes (**ours**: the plan's table bounds steps, and a row that draws nothing costs a merge
/// and no step).
pub(crate) const MAX_OUTLINE_ROWS: usize = 1_000_000;

/// The most steps one call draws, over all its shapes (`diacraft_geom::Bound::path_elements`).
pub const MAX_OUTLINE_STEPS: usize = 1_000_000;

/// The most spline work, in multiplications, one call spends, over all its shapes (`diacraft_geom::Bound::curve_work`).
pub(crate) const MAX_OUTLINE_WORK: u64 = 50_000_000;

/// The most arc calls one call makes, over all its shapes: a length worked out, a place found by length and a piece tried against a point, each one.
pub const MAX_ARC_CALLS: usize = 1_000_000;

/// How close two distances must be to tie, in inches: the earlier edge or piece wins a tie.
const TIE: f64 = 1.0e-12;

/// A length as a share of the section's extent that counts as nothing (a curve's accuracy), as `calc`'s path walk takes it, so that this reading and the path functions'
/// agree far inside the 1E-6 the doubling's tests hold them to.
const LENGTH_ACCURACY: f64 = 1.0e-11;

/// A closed edge's place within this many inches of its length is its start (a place a hair short of the end is the start of the curve).
const CLOSE_SLACK: f64 = 1.0e-9;

/// What an edge is (§1.2).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum EdgeKind {
    /// A straight step: a `LineTo`, an `ArcTo` whose bow is 0, a piece of a `PolylineTo` or of a degree 1 `NURBSTo`.
    Straight,
    /// The curved steps of one row: an arc, a spline, a Bézier.
    Curved,
    /// A whole closed curve: an `Ellipse` row, or curved rows that end where they began and turn nowhere.
    Closed,
}

/// What a call has spent reading outlines, over all its shapes: the counts its limits cap, which tests read and which stop a hostile shape. A limit spent is
/// [`OutlineWork::stopped`], and every later charge of the call is refused with it.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct OutlineWork {
    /// Rows of `Geometry` sections merged, counted over the shape, its master and the styles and charged before any was merged.
    pub rows: usize,
    /// Steps drawn.
    pub steps: usize,
    /// Spline multiplications spent.
    pub curve_work: u64,
    /// Arc calls: a length worked out for a curved piece, a place found by length, a piece tried against a point.
    pub arc_calls: usize,
    /// `Connection` rows read, counted over the shape, its master and the styles and charged before any was merged.
    pub point_rows: usize,
    /// The limit that was spent, if one was.
    pub stopped: Option<Spent>,
}

/// One piece of an edge: a line, a quadratic or a cubic, with the length before it and its own, and the segment (the drawn row, counted from 1 over the section's drawn rows with
/// moves left out) that made it, as the path functions number it.
#[derive(Clone, Copy, Debug)]
struct Piece {
    seg: PathSeg,
    start: f64,
    len: f64,
    segment: u32,
}

/// A step of a run as drawn, before its length is known; `draw` is the index of the row draw that made it and `step` the step's index in that draw.
#[derive(Clone, Copy)]
struct Raw {
    seg: PathSeg,
    draw: usize,
    step: usize,
}

/// What a shape's outline is made of.
#[derive(Clone, Debug, Default)]
pub(crate) struct Outline {
    pub edges: Vec<Edge>,
    /// Whether the shape has more edges than [`MAX_EDGES_PER_SHAPE`]: those listed are the first.
    pub truncated: bool,
    /// The sections read, each with what a walk of it costs.
    pub sections: Vec<SectionCost>,
}

/// A row of the `Connection` section, in the shape's own frame.
#[derive(Clone, Debug, PartialEq)]
pub(crate) struct PointRow {
    /// The row's `IX` (the first row is 0), or its place in a section keyed by name: the number `Connections.X<index + 1>` names and `ToPart` is 100 plus.
    pub index: u32,
    /// The row's name, in a section keyed by name.
    pub name: Option<Arc<str>>,
    pub x: f64,
    pub y: f64,
    /// The way out: `DirX` and `DirY`.
    pub dir_x: f64,
    pub dir_y: f64,
    /// `Type`: 0 inward, 1 outward, 2 both.
    pub kind: f64,
    /// Whether the row is extended: a formula in `D`.
    pub extended: bool,
    /// Whether the row's `X` or `Y` is guarded (`GUARD(...)`): a halving does not remove it.
    pub guarded: bool,
    /// The `Geometry` section a path formula in the row's `X` or `Y` walks (its `IX`), `u32::MAX` for one that does not say: what the row costs calc each time the section or
    /// the shape's size changes.
    pub path_section: Option<u32>,
}

/// A point of an edge, and where along it.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) struct OnEdge {
    pub index: u32,
    pub along: f64,
}

/// The rows of the `Connection` section sorted by the edge each belongs to.
#[derive(Clone, Debug, Default, PartialEq)]
pub(crate) struct OnEdges {
    /// For each edge of the outline, its points in their order along it (the lower row first at one place).
    pub edges: Vec<Vec<OnEdge>>,
    /// The rows on no edge, in row order: kept as they are.
    pub other: Vec<u32>,
}

// ---- the outline ----------------------------------------------------------------------------------------------------------------------

/// What one section is read with.
struct Section<'a> {
    id: u32,
    ix: Option<u32>,
    draws: &'a [RowDraw],
    /// The number of each geometry row (their `IX`), by the row's place among the rows drawn.
    numbers: &'a [u32],
    /// Whether each geometry row is an `Ellipse`.
    ellipse: &'a [bool],
    /// By draw: the segment number of the row (drawn rows counted from 1, moves left out).
    segments: &'a [u32],
    /// By draw: the number of the last row of the draw before it, which set the pen.
    before: &'a [Option<u32>],
    /// The section's extent, and the accuracy its curves' lengths are worked out to (a tiny share of it).
    extent: f64,
    accuracy: f64,
}

/// Whether to go on with the next run.
#[derive(Clone, Copy, PartialEq, Eq)]
enum Flow {
    Go,
    Stop,
}

/// Where the next run of the draws is: the run is pen-continuous, from one move (or the start of an `Ellipse`) to the next.
#[derive(Default)]
struct Cursor {
    draw: usize,
    step: usize,
    pen: Option<Point>,
}

impl OutlineWork {
    fn check(&self) -> Result<(), Skip> {
        self.stopped.map_or(Ok(()), |what| Err(Skip::Call(what)))
    }

    /// The call is out of `what`: what was left is gone, and so is every later charge.
    fn stop(&mut self, what: Spent) -> Skip {
        match what {
            Spent::Rows => self.rows = MAX_OUTLINE_ROWS,
            Spent::Steps => self.steps = MAX_OUTLINE_STEPS,
            Spent::Work => self.curve_work = MAX_OUTLINE_WORK,
            Spent::ArcCalls => self.arc_calls = MAX_ARC_CALLS,
        }
        self.stopped = Some(what);
        Skip::Call(what)
    }

    pub(super) fn charge_rows(&mut self, rows: usize) -> Result<(), Skip> {
        self.check()?;
        if self.rows.saturating_add(rows) > MAX_OUTLINE_ROWS {
            return Err(self.stop(Spent::Rows));
        }
        self.rows += rows;
        Ok(())
    }

    fn charge_arcs(&mut self, calls: usize) -> Result<(), Skip> {
        self.check()?;
        if self.arc_calls.saturating_add(calls) > MAX_ARC_CALLS {
            return Err(self.stop(Spent::ArcCalls));
        }
        self.arc_calls += calls;
        Ok(())
    }
}

/// How many cells of a row a path function reads, by the row's type: its `X` and `Y` and the cells of the type (`fn_path.rs` `draw_rows`). A row of a type it does not know is skipped.
pub(crate) fn cells_read(row_type: Option<&str>) -> usize {
    match row_type {
        Some("MoveTo" | "RelMoveTo" | "LineTo" | "RelLineTo") => 2,
        Some("ArcTo" | "SplineKnot" | "PolylineTo") => 3,
        Some("RelQuadBezTo" | "InfiniteLine") => 4,
        Some("EllipticalArcTo" | "RelEllipticalArcTo" | "SplineStart" | "RelCubBezTo" | "Ellipse") => 6,
        Some("NURBSTo") => 7,
        _ => 0,
    }
}

// ---- the rows -------------------------------------------------------------------------------------------------------------------------

pub(super) fn cell_number(row: &EffectiveRow<'_>, name: &str) -> f64 {
    row.cells
        .iter()
        .find(|(n, _)| n.as_str() == name)
        .and_then(|(_, found)| found.value.cell)
        .and_then(|c| c.value.as_ref())
        .and_then(|v| v.number())
        .unwrap_or(0.0)
}

/// The number a cell of a connection row holds, 0 for a cell the row lacks. A cell that holds a formula and no saved value is what the formula works out to, as the
/// picture reads it.
fn worked_number(row: &RowView<'_, '_>, name: &str) -> f64 {
    row.number(name).unwrap_or(0.0)
}

pub(super) fn row_number(row: &EffectiveRow<'_>, position: usize) -> u32 {
    match &row.key {
        RowKey::Ix(ix) => *ix,
        RowKey::Name(_) => u32::try_from(position).unwrap_or(u32::MAX),
    }
}

/// The formula text of a cell of the row, as the resolver finds it (through the master).
pub(super) fn formula_text<'r>(row: &'r EffectiveRow<'_>, name: &str) -> Option<&'r str> {
    row.cells.iter().find(|(n, _)| n.as_str() == name).and_then(|(_, found)| found.formula.cell).and_then(|c| c.formula.text())
}

/// The section a `POINTALONGPATH(Geometry<n>.Path, ...)` in a formula walks, as its `IX` (`n` less one): `Some(u32::MAX)` for a call that does not name one a reader can find,
/// `None` for a formula with no such call.
fn path_section(text: &str) -> Option<u32> {
    let upper = text.to_ascii_uppercase();
    let call = upper.find("POINTALONGPATH(")?;
    let rest = upper.get(call..)?;
    let digits: String =
        rest.find("GEOMETRY").and_then(|g| rest.get(g + "GEOMETRY".len()..)).unwrap_or("").chars().take_while(char::is_ascii_digit).collect();
    Some(digits.parse::<u32>().ok().and_then(|n| n.checked_sub(1)).unwrap_or(u32::MAX))
}

/// Whether a formula is a `GUARD(...)`: the cell is protected from a drag.
fn is_guard(text: &str) -> bool {
    text.trim_start().get(..6).is_some_and(|head| head.eq_ignore_ascii_case("GUARD("))
}

/// Whether the row has a formula in `D`: the sign of an extended row.
fn has_d_formula(row: &EffectiveRow<'_>) -> bool {
    row.cells.iter().any(|(n, found)| n.as_str() == "D" && found.formula.cell.is_some_and(|c| matches!(c.formula, FormulaSlot::Local(_))))
}

/// The `Connection` rows of the shape `at` in its own frame, within [`MAX_CONNECTION_ROWS_READ`], counted over the shape, its master and the styles before any is
/// merged: a shape with more is [`Skip::Shape`], and none is merged or charged.
pub(crate) fn point_rows<'a>(reader: &Reader<'a>, at: &ShapeRef, work: &mut OutlineWork) -> Result<Vec<PointRow>, Skip> {
    let held = reader.connection_rows(at);
    if held > MAX_CONNECTION_ROWS_READ {
        let id = reader.doc().shape(at).map_or(0, |s| s.id);
        return Err(Skip::Shape(format!(
            "shape {id} has more than {MAX_CONNECTION_ROWS_READ} connection points, counted over the shape and its master: it is not read"
        )));
    }
    work.point_rows = work.point_rows.saturating_add(held);
    let sheet = SheetRef::Shape(at.clone());
    let key = SectionKey::new("Connection", None);
    let Some(Ok(rows)) = reader.resolver().effective_rows_within(&sheet, &key, held) else {
        return Ok(Vec::new());
    };
    Ok(rows
        .iter()
        .enumerate()
        .map(|(position, effective)| {
            let row = reader.worked().row(&sheet, &key, effective);
            PointRow {
                index: row_number(effective, position),
                name: if let RowKey::Name(name) = &effective.key { Some(Arc::clone(name)) } else { None },
                x: worked_number(&row, "X"),
                y: worked_number(&row, "Y"),
                dir_x: worked_number(&row, "DirX"),
                dir_y: worked_number(&row, "DirY"),
                kind: worked_number(&row, "Type"),
                extended: has_d_formula(effective),
                guarded: ["X", "Y"].iter().any(|name| formula_text(effective, name).is_some_and(is_guard)),
                path_section: ["X", "Y"].iter().find_map(|name| formula_text(effective, name).and_then(path_section)),
            }
        })
        .collect())
}

fn seg_of(pen: Point, step: &DrawStep) -> Option<(PathSeg, Point)> {
    use diacraft_geom::kurbo::{CubicBez, Line, QuadBez};
    let (seg, end) = match *step {
        DrawStep::Jump(_) => return None,
        DrawStep::Line(e) => (PathSeg::Line(Line::new(pen, e)), e),
        DrawStep::Quad(c, e) => (PathSeg::Quad(QuadBez::new(pen, c, e)), e),
        DrawStep::Cubic(a, b, e) => (PathSeg::Cubic(CubicBez::new(pen, a, b, e)), e),
    };
    (pen.is_finite() && end.is_finite()).then_some((seg, end))
}

fn is_line(seg: &PathSeg) -> bool {
    matches!(seg, PathSeg::Line(_))
}

/// The length of a piece. A curve whose control polygon has no length is 0: kurbo's `arclen` of a quadratic whose three points coincide is not a number (the same
/// rule as the path walk's).
fn piece_len(seg: &PathSeg, accuracy: f64) -> f64 {
    let polygon = match seg {
        PathSeg::Line(l) => return l.p0.distance(l.p1),
        PathSeg::Quad(q) => q.p0.distance(q.p1) + q.p1.distance(q.p2),
        PathSeg::Cubic(c) => c.p0.distance(c.p1) + c.p1.distance(c.p2) + c.p2.distance(c.p3),
    };
    if polygon <= accuracy { 0.0 } else { seg.arclen(accuracy) }
}

/// The box round a piece's control points: a curve lies inside it.
fn seg_box(seg: &PathSeg) -> Rect {
    let points: [Option<Point>; 4] = match seg {
        PathSeg::Line(l) => [Some(l.p0), Some(l.p1), None, None],
        PathSeg::Quad(q) => [Some(q.p0), Some(q.p1), Some(q.p2), None],
        PathSeg::Cubic(c) => [Some(c.p0), Some(c.p1), Some(c.p2), Some(c.p3)],
    };
    let mut found = points.into_iter().flatten();
    let first = found.next().unwrap_or(Point::ORIGIN);
    found.fold(Rect::from_points(first, first), |r, p| r.union_pt(p))
}

/// The unit direction of a piece at its start or its end, where the piece has one: the first control point that is not on the end, as the path walk takes it.
fn tangent(seg: &PathSeg, at_start: bool, floor: f64) -> Option<Vec2> {
    let candidates: [Option<Vec2>; 3] = match (seg, at_start) {
        (PathSeg::Line(l), _) => [Some(l.p1 - l.p0), None, None],
        (PathSeg::Quad(q), true) => [Some(q.p1 - q.p0), Some(q.p2 - q.p0), None],
        (PathSeg::Quad(q), false) => [Some(q.p2 - q.p1), Some(q.p2 - q.p0), None],
        (PathSeg::Cubic(c), true) => [Some(c.p1 - c.p0), Some(c.p2 - c.p0), Some(c.p3 - c.p0)],
        (PathSeg::Cubic(c), false) => [Some(c.p3 - c.p2), Some(c.p3 - c.p1), Some(c.p3 - c.p0)],
    };
    candidates.into_iter().flatten().find_map(|v| {
        let l = v.hypot();
        (l.is_finite() && l > floor).then(|| v / l)
    })
}

/// The section's extent, for the accuracy of its curves: the larger of its size and its reach from the origin, and at least 1 (as the path walk takes it).
fn extent_of(draws: &[RowDraw]) -> f64 {
    let (mut lo, mut hi) = (Point::new(f64::INFINITY, f64::INFINITY), Point::new(f64::NEG_INFINITY, f64::NEG_INFINITY));
    let mut grow = |p: Point| {
        lo = Point::new(lo.x.min(p.x), lo.y.min(p.y));
        hi = Point::new(hi.x.max(p.x), hi.y.max(p.y));
    };
    for step in draws.iter().flat_map(|d| d.steps.iter()) {
        match *step {
            DrawStep::Jump(p) | DrawStep::Line(p) => grow(p),
            DrawStep::Quad(c, e) => {
                grow(c);
                grow(e);
            }
            DrawStep::Cubic(a, b, e) => {
                grow(a);
                grow(b);
                grow(e);
            }
        }
    }
    let size = (hi.x - lo.x).max(hi.y - lo.y);
    let reach = lo.x.abs().max(lo.y.abs()).max(hi.x.abs()).max(hi.y.abs());
    let s = size.max(reach);
    if s.is_finite() { s.max(1.0) } else { 1.0 }
}

/// The next run of the section's pieces, or `None` at its end. A step that needs a pen when there is none is passed over, as the drawing passes it over.
fn next_run(draws: &[RowDraw], c: &mut Cursor) -> Option<Vec<Raw>> {
    let mut run: Vec<Raw> = Vec::new();
    while let Some(draw) = draws.get(c.draw) {
        let Some(step) = draw.steps.get(c.step) else {
            c.draw += 1;
            c.step = 0;
            continue;
        };
        c.step += 1;
        if let DrawStep::Jump(p) = *step {
            c.pen = Some(p);
            if !run.is_empty() {
                return Some(run);
            }
            continue;
        }
        let Some((seg, to)) = c.pen.and_then(|pen| seg_of(pen, step)) else { continue };
        run.push(Raw { seg, draw: c.draw, step: c.step.saturating_sub(1) });
        c.pen = Some(to);
    }
    (!run.is_empty()).then_some(run)
}

/// Reads one `Geometry` section of the shape and adds its edges.
fn read_section(
    reader: &Reader<'_>,
    at: &ShapeRef,
    id: u32,
    key: &SectionKey,
    size: Size,
    work: &mut OutlineWork,
    out: &mut Builder,
) -> Result<Flow, Skip> {
    let sheet = SheetRef::Shape(at.clone());
    let res = reader.resolver();
    if reader.addr_number(&sheet, &CellAddr::in_section("Geometry", key.ix, "NoShow")) != 0.0 {
        return Ok(Flow::Go);
    }
    // The rows are counted over the layers and charged before any is merged.
    let raw = res.rows_held(&sheet, key).unwrap_or(0);
    if raw == 0 {
        return Ok(Flow::Go);
    }
    if raw > MAX_ROWS {
        return Err(Skip::Shape(format!("shape {id} has a Geometry section of {raw} rows, more than the {MAX_ROWS} that are read")));
    }
    work.charge_rows(raw)?;
    let Some(Ok(rows)) = res.effective_rows_within(&sheet, key, raw) else { return Ok(Flow::Go) };
    let (mut geom, mut numbers, mut ellipse) = (Vec::with_capacity(rows.len()), Vec::with_capacity(rows.len()), Vec::with_capacity(rows.len()));
    for (position, row) in rows.iter().enumerate() {
        // A row of a type nobody lists draws nothing and has no place among the rows drawn.
        let (found, _) = reader.worked().geom_rows(&sheet, key, std::slice::from_ref(row));
        if let Some(g) = found.into_iter().next() {
            geom.push(g);
            numbers.push(row_number(row, position));
            ellipse.push(row.row_type.as_deref() == Some("Ellipse"));
        }
    }
    let bound = Bound { curve_work: MAX_OUTLINE_WORK.saturating_sub(work.curve_work), path_elements: MAX_OUTLINE_STEPS.saturating_sub(work.steps) };
    let drawn = match build_row_draws(&geom, size, bound) {
        Ok(drawn) => drawn,
        Err(GeomError::PathTooLarge { .. }) => return Err(work.stop(Spent::Steps)),
        Err(GeomError::SplineWorkSpent) => return Err(work.stop(Spent::Work)),
        Err(other) => return Err(Skip::Shape(format!("shape {id}: its outline cannot be drawn: {other}"))),
    };
    let steps: usize = drawn.rows.iter().map(|r| r.steps.len()).fold(0, usize::saturating_add);
    work.steps = work.steps.saturating_add(steps);
    work.curve_work = work.curve_work.saturating_add(drawn.curve_work);
    let extent = extent_of(&drawn.rows);
    // The segment each draw is (drawn rows counted from 1, a draw of nothing but moves none), and the row that set the pen each draw starts from.
    let mut count = 0_u32;
    let segments: Vec<u32> = drawn
        .rows
        .iter()
        .map(|d| {
            if d.steps.iter().any(|step| !matches!(step, DrawStep::Jump(_))) {
                count = count.saturating_add(1);
            }
            count
        })
        .collect();
    let before: Vec<Option<u32>> = (0..drawn.rows.len())
        .map(|i| {
            let last = i.checked_sub(1).and_then(|p| drawn.rows.get(p)).map(|d| d.first.saturating_add(d.rows).saturating_sub(1))?;
            numbers.get(last).copied()
        })
        .collect();
    out.sections.push(SectionCost {
        ix: key.ix,
        cells: rows.iter().map(|r| cells_read(r.row_type.as_deref())).fold(0, usize::saturating_add),
        steps,
        curve_work: drawn.curve_work,
    });
    let sect = Section {
        id,
        ix: key.ix,
        draws: &drawn.rows,
        numbers: &numbers,
        ellipse: &ellipse,
        segments: &segments,
        before: &before,
        extent,
        accuracy: LENGTH_ACCURACY * extent,
    };
    let mut cursor = Cursor::default();
    while let Some(run) = next_run(sect.draws, &mut cursor) {
        if out.emit_run(&run, &sect, work)? == Flow::Stop {
            return Ok(Flow::Stop);
        }
    }
    Ok(Flow::Go)
}

/// The outline of the shape `at`: its edges, in the shape's own frame. A shape with more sections, rows or steps than the caps allow is [`Skip::Shape`] or, where the
/// call's own limit was spent, [`Skip::Call`].
pub(crate) fn outline_of(reader: &Reader<'_>, at: &ShapeRef, work: &mut OutlineWork) -> Result<Outline, Skip> {
    work.check()?;
    let sheet = SheetRef::Shape(at.clone());
    let id = reader.doc().shape(at).map_or(0, |s| s.id);
    let keys = match reader.resolver().effective_sections_within(&sheet, "Geometry", MAX_OUTLINE_SECTIONS) {
        Some(Ok(keys)) => keys,
        Some(Err(count)) => {
            return Err(Skip::Shape(format!(
                "shape {id} has more than {MAX_OUTLINE_SECTIONS} Geometry sections ({count}, counted over the shape and its master): it is not read"
            )));
        }
        None => return Ok(Outline::default()),
    };
    let size = Size::new(reader.number(&sheet, "Width"), reader.number(&sheet, "Height"));
    let mut out = Builder { edges: Vec::new(), truncated: false, sections: Vec::new() };
    for key in &keys {
        if read_section(reader, at, id, key, size, work, &mut out)? == Flow::Stop {
            break;
        }
    }
    Ok(Outline { edges: out.edges, truncated: out.truncated, sections: out.sections })
}

// ---- places on an edge ----------------------------------------------------------------------------------------------------------------

/// The edge a row belongs to and how far along it (§2): the nearest edge within [`ON_EDGE`], the lower-numbered of two as near, and on an open edge not within
/// [`ON_EDGE`] of either end.
fn owner_of(outline: &Outline, row: &PointRow, work: &mut OutlineWork) -> Result<Option<(usize, f64)>, Skip> {
    // An extended row is a point of no direction that is kept; an outward point glues to other shapes' inward ones: neither takes connectors.
    if row.extended || !(row.kind == 0.0 || row.kind == 2.0) {
        return Ok(None);
    }
    let p = Point::new(row.x, row.y);
    if !p.is_finite() {
        return Ok(None);
    }
    let reach = ON_EDGE + ON_EDGE_SLACK;
    let mut best: Option<(f64, usize, f64)> = None;
    for (i, edge) in outline.edges.iter().enumerate() {
        let Some(near) = edge.nearest_within(p, reach, work)? else { continue };
        if !edge.is_closed() && (p.distance(edge.start()) <= reach || p.distance(edge.end()) <= reach) {
            continue;
        }
        let along = if edge.is_closed() && edge.length - near.along <= CLOSE_SLACK * edge.length.max(1.0) { 0.0 } else { near.along };
        if best.is_none_or(|(d, _, _)| near.distance < d - TIE) {
            best = Some((near.distance, i, along));
        }
    }
    Ok(best.map(|(_, i, along)| (i, along)))
}

/// The rows sorted by the edge each is a point of, each edge's in their order along it, and the rows on no edge.
pub(crate) fn points_on(outline: &Outline, rows: &[PointRow], work: &mut OutlineWork) -> Result<OnEdges, Skip> {
    let mut edges: Vec<Vec<OnEdge>> = outline.edges.iter().map(|_| Vec::new()).collect();
    let mut other = Vec::new();
    for row in rows {
        match owner_of(outline, row, work)? {
            Some((edge, along)) => {
                if let Some(list) = edges.get_mut(edge) {
                    list.push(OnEdge { index: row.index, along });
                }
            }
            None => other.push(row.index),
        }
    }
    for list in &mut edges {
        list.shared_sort_by(|a, b| a.along.total_cmp(&b.along).then(a.index.cmp(&b.index)));
    }
    Ok(OnEdges { edges, other })
}

#[cfg(test)]
#[path = "../../../../../../unit-tests/crates/engine/src/draw/connect/conn_points/edges/tests.rs"]
mod tests;

#[cfg(kani)]
#[path = "../../../../../../kani-tests/crates/engine/src/draw/connect/conn_points/edges/kani_proofs.rs"]
mod kani_proofs;
