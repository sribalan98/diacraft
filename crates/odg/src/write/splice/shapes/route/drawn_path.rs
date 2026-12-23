//! The one line a connector draws, whatever its rows are.
//!
//! The parent module reads a route of lines, hops and cubic curves row by row. Any other geometry (an arc, a polyline row, a spline, rows in shares of
//! the frame, several sections) is drawn here as the renderer draws it ([`build_row_draws`]), and what it draws is the path of the file while the pen
//! is never lifted from it. The path does not say the rows, so the caller carries them in DiaCraft's data.

use diacraft_doc::{Row, Section, Sheet, Value};
use diacraft_geom::kurbo::{Point, Size};
use diacraft_geom::{Bound, DrawStep, GeomRow, Nurbs, Polyline, build_row_draws};

use super::super::super::super::elements::own;
use super::{LineFrame, Seg, curve, drawn, near, rows_read_back, without_hops};
use crate::read::Affine;

/// What the rows of one section may draw: a connector has a handful of steps, and one that draws more is no path this writes.
const BOUND: Bound = Bound { curve_work: 640_000, path_elements: 10_000 };

/// The multiplications of a spline that are one step of the work.
const WORK_A_STEP: u64 = 64;

/// The pen that draws the sections of one connector on the page.
struct Pen {
    /// The map of the connector's own frame to the page.
    map: Affine,
    /// Where the pen is, in the connector's own frame.
    at: Point,
    /// The path drawn so far, on the page.
    path: Vec<Seg>,
    /// Where the path ends, on the page.
    end: Option<(f64, f64)>,
}

impl Pen {
    /// Draws one step: `None` for a step that begins where the path does not end, which would be a second line.
    fn draw(&mut self, step: &DrawStep) -> Option<()> {
        let map = self.map;
        let on_page = |p: Point| map.apply(p.x, p.y);
        let from = self.at;
        // A quadratic with the control `c` is the cubic whose controls are two thirds of the way to it from its ends.
        let toward = |p: Point, c: Point| p + (c - p) * (2.0 / 3.0);
        let (seg, to) = match *step {
            DrawStep::Jump(p) => {
                self.at = p;
                return Some(());
            }
            DrawStep::Line(p) => (Seg::Line(on_page(p)), p),
            DrawStep::Quad(c, p) => (Seg::Curve(on_page(toward(from, c)), on_page(toward(p, c)), on_page(p)), p),
            DrawStep::Cubic(c1, c2, p) => (Seg::Curve(on_page(c1), on_page(c2), on_page(p)), p),
        };
        self.path.try_reserve(2).ok()?;
        match self.end {
            None => self.path.push(Seg::Move(on_page(from))),
            Some(end) if near(end, on_page(from)) => {}
            Some(_) => return None,
        }
        self.path.push(seg);
        self.at = to;
        self.end = Some(on_page(to));
        Some(())
    }
}

/// The path that the connector whose own sheet is `sheet` draws, in a group whose map to the page is `outer`: its sections that are shown and have a line, in their order. `None` when they draw
/// nothing, more than one line, a line with no ends, or more than [`BOUND`]. Each row and each piece of a spline's work is a step of `steps`.
pub(crate) fn one_path(sheet: &Sheet, outer: &Affine, steps: &mut u64) -> Option<Vec<Seg>> {
    let size = Size::new(own::cell_number(sheet, "Width")?, own::cell_number(sheet, "Height")?);
    let map = LineFrame::of(sheet, outer)?.map();
    let mut pen = Pen { map, at: Point::ZERO, path: Vec::new(), end: None };
    for section in sheet.sections.iter().filter(|s| s.name.as_str() == "Geometry" && draws_a_line(s)) {
        *steps = steps.saturating_add(section.rows.len() as u64);
        let mut rows: Vec<GeomRow> = Vec::new();
        rows.try_reserve(section.rows.len()).ok()?;
        for row in section.rows.iter().filter(|row| !row.del) {
            rows.push(geom_row(row)?);
        }
        let drawn = build_row_draws(&rows, size, BOUND).ok()?;
        *steps = steps.saturating_add(drawn.curve_work / WORK_A_STEP);
        pen.at = Point::ZERO;
        for step in drawn.rows.iter().flat_map(|row| row.steps.iter()) {
            pen.draw(step)?;
        }
    }
    (pen.path.len() >= 2).then_some(pen.path)
}

/// Where the line of [`one_path`] begins and ends.
pub(crate) fn path_ends(sheet: &Sheet, outer: &Affine, steps: &mut u64) -> Option<((f64, f64), (f64, f64))> {
    let path = one_path(sheet, outer, steps)?;
    let at = |seg: &Seg| match seg {
        Seg::Move(to) | Seg::Line(to) | Seg::Curve(_, _, to) => *to,
    };
    Some((at(path.first()?), at(path.last()?)))
}

/// The route a connector of the file has in the model, for a save that writes it into the file's element: its lines and curves ([`drawn`]), else the curve or the one line its rows draw. `None`
/// for a route with a hop, whose path the file keeps with a note, and for one that is no one line.
pub(crate) fn in_model(sheet: &Sheet, outer: &Affine, steps: &mut u64) -> Option<Vec<Seg>> {
    drawn(sheet, outer).or_else(|| match without_hops(sheet, outer, steps) {
        Some(_) => None,
        None => curve(sheet, outer, steps).or_else(|| one_path(sheet, outer, steps)),
    })
}

/// Whether the reader makes the rows of the route again from the path that [`in_model`] gives it: they are lines and cubic curves in the frame the reader makes.
pub(crate) fn path_reads_back(sheet: &Sheet, outer: &Affine) -> bool {
    rows_read_back(sheet) && drawn(sheet, outer).is_some()
}

/// Whether a connector draws no line at all: none of its `Geometry` sections does.
pub(crate) fn draws_no_line(sheet: &Sheet) -> bool {
    !sheet.sections.iter().any(|s| s.name.as_str() == "Geometry" && draws_a_line(s))
}

/// Whether a section is one the connector draws a line for: it is not deleted, neither hidden nor without a line, and has a row that draws (any but a move).
pub(super) fn draws_a_line(section: &Section) -> bool {
    let set = |name: &str| section.cells.get(name).and_then(|cell| cell.value.as_ref()?.number()).is_some_and(|n| n != 0.0);
    let draws = |row: &Row| !row.del && !matches!(row.row_type.as_deref(), None | Some("MoveTo" | "RelMoveTo"));
    !section.del && !set("NoShow") && !set("NoLine") && section.rows.iter().any(|row| draws(row))
}

/// A row as the geometry crate takes it, a cell it does not hold as 0. `None` for a line with no ends (`InfiniteLine`) and for a row of a type nobody lists.
fn geom_row(row: &Row) -> Option<GeomRow> {
    let number = |name: &str| row.cells.get(name).and_then(|cell| cell.value.as_ref()?.number()).unwrap_or(0.0);
    let text = |name: &str| row.cells.get(name).and_then(|cell| cell.value.as_ref().map(Value::text).or_else(|| cell.formula.text()));
    let (x, y, a, b, c, d) = (number("X"), number("Y"), number("A"), number("B"), number("C"), number("D"));
    Some(match row.row_type.as_deref()? {
        "MoveTo" => GeomRow::MoveTo { x, y },
        "RelMoveTo" => GeomRow::RelMoveTo { x, y },
        "LineTo" => GeomRow::LineTo { x, y },
        "RelLineTo" => GeomRow::RelLineTo { x, y },
        "ArcTo" => GeomRow::ArcTo { x, y, bow: a },
        "EllipticalArcTo" => GeomRow::EllipticalArcTo { x, y, mid_x: a, mid_y: b, angle: c, ratio: d },
        "RelEllipticalArcTo" => GeomRow::RelEllipticalArcTo { x, y, mid_x: a, mid_y: b, angle: c, ratio: d },
        "PolylineTo" => GeomRow::PolylineTo { x, y, polyline: text("A").and_then(|t| Polyline::from_text(t).ok()) },
        "NURBSTo" => GeomRow::NurbsTo {
            x,
            y,
            second_last_knot: a,
            last_weight: b,
            first_knot: c,
            first_weight: d,
            nurbs: text("E").and_then(|t| Nurbs::from_text(t).ok()),
        },
        "SplineStart" => GeomRow::SplineStart { x, y, second_knot: a, first_knot: b, last_knot: c, degree: d },
        "SplineKnot" => GeomRow::SplineKnot { x, y, knot: a },
        "RelCubBezTo" => GeomRow::RelCubBezTo { x, y, c1_x: a, c1_y: b, c2_x: c, c2_y: d },
        "RelQuadBezTo" => GeomRow::RelQuadBezTo { x, y, c_x: a, c_y: b },
        "Ellipse" => GeomRow::Ellipse { x, y, first_x: a, first_y: b, second_x: c, second_y: d },
        _ => return None,
    })
}

#[cfg(test)]
#[path = "../../../../../../../unit-tests/crates/odg/src/write/splice/shapes/route/drawn_path/tests.rs"]
mod tests;
