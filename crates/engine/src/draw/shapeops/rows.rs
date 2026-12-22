//! Loops to `Geometry` rows, and the box that gives a made shape its frame (SHAPEOPS-FRAME, SHAPEOPS-ROWS; `docs/commands/draw.md`
//! "What is written").
//!
//! [`clean`] reads the library's contours as [`Loop`]s: vertices closer than [`MERGE`] merge, the vertices a straight run passes through go, a region
//! of less area than [`MIN_AREA`] is dropped, and outer boundaries run anticlockwise and holes clockwise. Each loop is a section of a
//! `MoveTo`, a `LineTo` for each straight edge and a clamped cubic `NURBSTo` for each curved one, its flags 0. Each
//! coordinate is a share of the box written to twelve places, so that it is within 1E-9 of the one worked out (a cell's number holds nine,
//! `stencil::number_text`).

mod flags;
#[path = "rows/loop.rs"]
mod loop_;

pub(super) use flags::Flags;
pub(super) use loop_::{Loop, bounds};

use std::sync::Arc;

use diacraft_doc::{Cell, CellName, Row, Section, Value};
use kurbo::{BezPath, PathEl, Point, Rect};

use super::runs::{Run, Seg};
use super::{MERGE, MIN_AREA};
use crate::stencil::number_text;

/// How far a vertex may lie from the line through its two neighbours to be taken out of a straight run (cell units), and the share of the coordinates' size added
/// to it for rounding.
const STRAIGHT: f64 = 1.0e-9;
const STRAIGHT_RELATIVE: f64 = 1.0e-13;

/// The edge that leaves a node of a loop for the next.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(super) enum Edge {
    Line,
    /// One cubic Bezier: its two control points.
    Cubic(Point, Point),
}

/// A vertex of a loop and the edge from it to the next vertex (the first, for the last).
#[derive(Clone, Copy, Debug, PartialEq)]
pub(super) struct Node {
    pub p: Point,
    pub out: Edge,
}

/// A box a section's rows are shares of: its lower-left corner in the frame of the loops, and its size.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) struct Frame {
    pub min: Point,
    pub width: f64,
    pub height: f64,
}

impl Frame {
    /// The frame of a box, a side under a billionth being flat: the noise of a vertical edge is not a width.
    pub(crate) fn of(rect: Rect) -> Frame {
        let flat = |side: f64| if side <= 1.0e-9 { 0.0 } else { side };
        Frame { min: Point::new(rect.x0, rect.y0), width: flat(rect.width()), height: flat(rect.height()) }
    }

    fn x(&self, p: Point) -> f64 {
        share_of(p.x - self.min.x, self.width)
    }

    fn y(&self, p: Point) -> f64 {
        share_of(p.y - self.min.y, self.height)
    }

    fn x_cell(&self, p: Point) -> Cell {
        share_cell("Width", self.x(p), self.width)
    }

    fn y_cell(&self, p: Point) -> Cell {
        share_cell("Height", self.y(p), self.height)
    }
}

fn cubic_of_quad(from: Point, c: Point, to: Point) -> (Point, Point) {
    (from + (c - from) * (2.0 / 3.0), to + (c - to) * (2.0 / 3.0))
}

/// The contours of `path` as rings. A contour with a point that is not a number is left out.
pub(super) fn rings_of(path: &BezPath) -> Vec<Loop> {
    let mut out: Vec<Loop> = Vec::new();
    let mut pts: Vec<Point> = Vec::new();
    let mut edges: Vec<Edge> = Vec::new();
    let finish = |pts: &mut Vec<Point>, edges: &mut Vec<Edge>, out: &mut Vec<Loop>| {
        let (points, edge_list) = (std::mem::take(pts), std::mem::take(edges));
        if let Some(ring) = close_ring(points, edge_list) {
            out.push(ring);
        }
    };
    for el in path.elements() {
        match *el {
            PathEl::MoveTo(p) => {
                finish(&mut pts, &mut edges, &mut out);
                pts.push(p);
            }
            PathEl::LineTo(p) => {
                if !pts.is_empty() {
                    edges.push(Edge::Line);
                    pts.push(p);
                }
            }
            PathEl::QuadTo(c, p) => {
                if let Some(&from) = pts.last() {
                    let (a, b) = cubic_of_quad(from, c, p);
                    edges.push(Edge::Cubic(a, b));
                    pts.push(p);
                }
            }
            PathEl::CurveTo(a, b, p) => {
                if !pts.is_empty() {
                    edges.push(Edge::Cubic(a, b));
                    pts.push(p);
                }
            }
            PathEl::ClosePath => finish(&mut pts, &mut edges, &mut out),
        }
    }
    finish(&mut pts, &mut edges, &mut out);
    out
}

/// A ring from the points of a contour and the edges between them: the contour's last edge comes back to its first point (it is dropped as a point of its own
/// when it ends within [`MERGE`] of it) or a straight edge is added to close it.
fn close_ring(mut pts: Vec<Point>, mut edges: Vec<Edge>) -> Option<Loop> {
    if pts.len() < 2 || !pts.iter().all(|p| p.is_finite()) {
        return None;
    }
    let first = *pts.first()?;
    let last = *pts.last()?;
    if last.distance(first) <= MERGE {
        pts.pop();
    } else {
        edges.push(Edge::Line);
    }
    if pts.len() != edges.len() || pts.len() < 2 {
        return None;
    }
    let edge_points = edges.iter().filter_map(|e| if let Edge::Cubic(a, b) = e { Some([*a, *b]) } else { None }).flatten();
    if !edge_points.clone().all(|p| p.is_finite()) {
        return None;
    }
    Some(Loop { nodes: pts.into_iter().zip(edges).map(|(p, out)| Node { p, out }).collect() })
}

/// Whether `b` lies on the straight way from `a` to `c`: in the middle of it, within [`STRAIGHT`] of the line, and not a spike that goes back.
fn passes_straight(a: Point, b: Point, c: Point) -> bool {
    let (ab, bc, ac) = (b - a, c - b, c - a);
    let length = ac.hypot();
    if ab.dot(bc) <= 0.0 || length <= 0.0 {
        return false;
    }
    let off = ab.cross(ac).abs() / length;
    let size = a.x.abs() + a.y.abs() + b.x.abs() + b.y.abs() + c.x.abs() + c.y.abs();
    off <= STRAIGHT + STRAIGHT_RELATIVE * size
}

/// The ring with the vertices that add nothing taken out: a straight edge shorter than [`MERGE`] (its end goes) and a vertex a straight run passes through. Two
/// nodes at least are kept. One pass: each removal puts its neighbours back to be looked at again, so the work is a few steps for each node.
fn simplify(ring: &Loop) -> Loop {
    let n = ring.nodes.len();
    if n < 3 {
        return ring.clone();
    }
    let mut nodes = ring.nodes.clone();
    let mut next: Vec<usize> = (0..n).map(|i| (i + 1) % n).collect();
    let mut prev: Vec<usize> = (0..n).map(|i| (i + n - 1) % n).collect();
    let mut alive = vec![true; n];
    let mut count = n;
    let mut stack: Vec<usize> = (0..n).rev().collect();
    while let Some(i) = stack.pop() {
        if count <= 2 || !alive.get(i).copied().unwrap_or(false) {
            continue;
        }
        let (p, q) = (prev.get(i).copied().unwrap_or(i), next.get(i).copied().unwrap_or(i));
        let (Some(here), Some(before), Some(after)) = (nodes.get(i).copied(), nodes.get(p).copied(), nodes.get(q).copied()) else { continue };
        if here.out == Edge::Line && here.p.distance(after.p) <= MERGE {
            // The edge to the next vertex is too short to be one: the next vertex goes, and its edge is this one's.
            let beyond = next.get(q).copied().unwrap_or(q);
            if let Some(node) = nodes.get_mut(i) {
                node.out = after.out;
            }
            set(&mut next, i, beyond);
            set(&mut prev, beyond, i);
            set_flag(&mut alive, q, false);
            count -= 1;
            stack.push(i);
            stack.push(beyond);
        } else if before.out == Edge::Line && here.out == Edge::Line && passes_straight(before.p, here.p, after.p) {
            set(&mut next, p, q);
            set(&mut prev, q, p);
            set_flag(&mut alive, i, false);
            count -= 1;
            stack.push(p);
            stack.push(q);
        }
    }
    let Some(start) = alive.iter().position(|a| *a) else { return ring.clone() };
    let mut out = Vec::with_capacity(count);
    let mut at = start;
    for _ in 0..count {
        if let Some(node) = nodes.get(at) {
            out.push(*node);
        }
        at = next.get(at).copied().unwrap_or(start);
    }
    Loop { nodes: out }
}

fn set(list: &mut [usize], at: usize, to: usize) {
    if let Some(slot) = list.get_mut(at) {
        *slot = to;
    }
}

fn set_flag(list: &mut [bool], at: usize, to: bool) {
    if let Some(slot) = list.get_mut(at) {
        *slot = to;
    }
}

/// The loops of the path the library gave: merged, thinned, the slivers dropped, and turned so that outer boundaries run anticlockwise.
pub(super) fn clean(path: &BezPath) -> Vec<Loop> {
    let mut loops: Vec<Loop> = rings_of(path).iter().map(simplify).filter(|ring| ring.area().abs() >= MIN_AREA).collect();
    // The largest loop is an outer boundary, whatever else is: a hole lies inside another loop and has less area.
    let biggest = loops.iter().map(Loop::area).fold(0.0_f64, |best, a| if a.abs() > best.abs() { a } else { best });
    if biggest < 0.0 {
        loops = loops.iter().map(Loop::reversed).collect();
    }
    loops
}

// ---- cells ----------------------------------------------------------------------------------------------------------------------

fn put(cells: &mut std::collections::BTreeMap<CellName, Cell>, name: &str, cell: Cell) {
    cells.insert(CellName::new(name), cell);
}

/// A plain number constant.
pub(super) fn plain(n: f64) -> Cell {
    Cell::constant(Value::from_text(&number_text(n)))
}

/// A length constant, in inches.
pub(super) fn length(n: f64) -> Cell {
    plain(n).with_unit("IN")
}

/// A length formula with the value it gives.
pub(super) fn length_formula(formula: &str, n: f64) -> Cell {
    Cell::with_formula(formula, Some(Value::from_text(&number_text(n)))).with_unit("IN")
}

/// A share as text: twelve places, the trailing zeros taken off. A share too small to show is 0.
pub(crate) fn share_text(k: f64) -> String {
    let text = format!("{k:.12}");
    let trimmed = text.trim_end_matches('0').trim_end_matches('.');
    match trimmed {
        "" | "-" | "-0" => "0".to_owned(),
        other => other.to_owned(),
    }
}

/// A share of the box as it is written: the offset over the side, to the twelve places the text holds, so that what is within half of the last of them of 0 or of 1 is
/// that number. A flat side (nothing to be a share of) and an offset that is no number give 0.
pub(crate) fn share_of(offset: f64, size: f64) -> f64 {
    if size <= 0.0 {
        return 0.0;
    }
    let k = offset / size;
    if !k.is_finite() {
        return 0.0;
    }
    share_text(k).parse::<f64>().unwrap_or(0.0)
}

/// A coordinate cell: `Width*k` (or `Height*k`) with its value, the constant 0 for a share of 0 and plain `Width` for 1. `size` is the box's side, which
/// the cell's value is a share of.
pub(super) fn share_cell(of: &str, k: f64, size: f64) -> Cell {
    if k == 0.0 || size <= 0.0 {
        length(0.0)
    } else if k == 1.0 {
        length_formula(of, size)
    } else {
        // What the formula gives: the cell `Width` holds the box's side to nine places, and the share its twelve.
        let side = (size * 1.0e9).round() / 1.0e9;
        length_formula(&format!("{of}*{}", share_text(k)), side * k)
    }
}

/// A coordinate cell as the drawing tools and the edits of points write it: `Width*k` (or `Height*k`) for every share, `Width*0` and `Width*1` included, with its value. A flat
/// side, which has nothing to be a share of, is the constant 0.
pub(super) fn written_share_cell(of: &str, k: f64, size: f64) -> Cell {
    if size <= 0.0 {
        return length(0.0);
    }
    let side = (size * 1.0e9).round() / 1.0e9;
    length_formula(&format!("{of}*{}", share_text(k)), side * k)
}

/// A row of a `Geometry` section, keyed by its `IX`.
fn row(ix: u32, row_type: &str, cells: Vec<(&str, Cell)>) -> Arc<Row> {
    let mut row = Row { ix: Some(ix), row_type: Some(Arc::from(row_type)), ..Row::default() };
    for (name, cell) in cells {
        put(&mut row.cells, name, cell);
    }
    Arc::new(row)
}

/// The `NURBSTo` row of one cubic, ending at `to`: the control points between the pen and the end are in the constructor as shares.
fn cubic_row(ix: u32, frame: &Frame, (a, b): (Point, Point), to: Point) -> Arc<Row> {
    let pair = |p: Point| format!("{},{}", share_text(frame.x(p)), share_text(frame.y(p)));
    let constructor = format!("NURBS(1,3,0,0,{},0,1,{},0,1)", pair(a), pair(b));
    row(
        ix,
        "NURBSTo",
        vec![
            ("X", frame.x_cell(to)),
            ("Y", frame.y_cell(to)),
            ("A", plain(0.0)),
            ("B", plain(1.0)),
            ("C", plain(0.0)),
            ("D", plain(1.0)),
            ("E", Cell::constant(Value::from_text(&constructor)).with_unit("NURBS")),
        ],
    )
}

/// A `Geometry` section with its five flags: `no_fill` for a section that only strokes.
pub(crate) fn flagged(ix: u32, no_fill: bool) -> Section {
    let mut section = Section::new("Geometry", Some(ix));
    for flag in ["NoFill", "NoLine", "NoShow", "NoSnap", "NoQuickDrag"] {
        put(&mut section.cells, flag, plain(if flag == "NoFill" && no_fill { 1.0 } else { 0.0 }));
    }
    section
}

/// The section of one loop, its coordinates shares of `frame`, numbered `ix`; the rows start at `IX` 1 as a file's do.
pub(super) fn section_of(ring: &Loop, frame: &Frame, ix: u32) -> Section {
    let mut section = flagged(ix, false);
    let Some(first) = ring.nodes.first() else { return section };
    let mut row_ix = 1_u32;
    section.append_row(row(row_ix, "MoveTo", vec![("X", frame.x_cell(first.p)), ("Y", frame.y_cell(first.p))]));
    for (i, node) in ring.nodes.iter().enumerate() {
        row_ix = row_ix.saturating_add(1);
        // The last edge comes back to the first vertex, whose formulas the row repeats.
        let to = ring.nodes.get(i + 1).map_or(first.p, |next| next.p);
        let new_row = match node.out {
            Edge::Line => row(row_ix, "LineTo", vec![("X", frame.x_cell(to)), ("Y", frame.y_cell(to))]),
            Edge::Cubic(a, b) => cubic_row(row_ix, frame, (a, b), to),
        };
        section.append_row(new_row);
    }
    section
}

/// The section of one run (a path that is not a ring of the area operations: a chain Join made, a stretch Trim cut, a side Offset drew), its coordinates shares of `frame`,
/// numbered `ix`: a `MoveTo`, a `LineTo` for each straight segment and one clamped cubic `NURBSTo` for each curved one. A run whose ends meet ends on the formulas its
/// `MoveTo` starts with, so that it closes exactly. `no_fill` is the section's `NoFill`: 1 for a section that strokes only, which is every open one, and every piece
/// that cutting made even where its ends meet.
pub(super) fn section_of_run(run: &Run, frame: &Frame, ix: u32, no_fill: bool) -> Section {
    section_of_runs(std::slice::from_ref(run), frame, ix, Flags::new(no_fill))
}

/// The section of several runs one after the other, each starting with a `MoveTo` (a section of many paths, as Fit Curve keeps one and Offset's side of a section is), numbered
/// `ix`, with the five flags as `flags` gives them; the rows are numbered on from 1. A segment that is an arc is an `ArcTo` row: `X`, `Y` and `A`, the bow, a length.
pub(super) fn section_of_runs(runs: &[Run], frame: &Frame, ix: u32, flags: Flags) -> Section {
    let mut section = flagged(ix, flags.no_fill);
    for (name, on) in [("NoLine", flags.no_line), ("NoSnap", flags.no_snap), ("NoQuickDrag", flags.no_quick_drag)] {
        put(&mut section.cells, name, plain(if on { 1.0 } else { 0.0 }));
    }
    let mut row_ix = 0_u32;
    let mut next = || {
        row_ix = row_ix.saturating_add(1);
        row_ix
    };
    for run in runs {
        let closes = run.closed();
        section.append_row(row(next(), "MoveTo", vec![("X", frame.x_cell(run.start)), ("Y", frame.y_cell(run.start))]));
        for (i, seg) in run.segs.iter().enumerate() {
            let last = i + 1 == run.segs.len();
            let to = if last && closes { run.start } else { seg.end() };
            let at = next();
            let new_row = match *seg {
                Seg::Line(_) => row(at, "LineTo", vec![("X", frame.x_cell(to)), ("Y", frame.y_cell(to))]),
                Seg::Cubic(a, b, _) => cubic_row(at, frame, (a, b), to),
                Seg::Arc { bow, .. } => row(at, "ArcTo", vec![("X", frame.x_cell(to)), ("Y", frame.y_cell(to)), ("A", length(bow))]),
            };
            section.append_row(new_row);
        }
    }
    section
}

#[cfg(test)]
#[path = "../../../../../unit-tests/crates/engine/src/draw/shapeops/rows/tests.rs"]
mod tests;
