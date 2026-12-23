//! The finisher of the Icons stencils: the master as a group of two members, the glyph and its outline form, with the picture as editable geometry,
//! its line, its locks and its caption.
//!
//! The rules are (S-R4 and each master's M4: the outline form holds the picture's closed shapes under the glyph's open
//! strokes and dots, and the group holds the size, the points, the caption, the two items, the `User` rows and `LockGroup`), (S-R7: one
//! factor fits the picture with half its stroke to the box, in relative rows, and the line is the picture's stroke at that scale with round ends),
//! (S-R4, S-R7: Solid Line and Monoline choose `User.Monoline`, which fills the closed shapes or not; a dot is a short line, [`POINT`])
//! and (S-R4: the caption is the group's own words). [`sections`] keeps the one-shape form, which the software icons draw.

use std::sync::Arc;

use diacraft_doc::{Cell, CellName, Row, Section, Shape, Value};
use diacraft_geom::kurbo::{CubicBez, Point, QuadBez, Rect, Shape as _};

use diacraft_doc::{Links, ShapeList, ShapeType, Sheet};

use super::art::{Glyph, Run, moved};
use crate::iconset::IconSeg;
use crate::stencil::group_master::{Factor, drop_factor};
use crate::stencil::{MASTER_SHAPE_ID, MAX_ROWS, MAX_SECTIONS, number_text, put};

/// Half the length of the line a dot is drawn as, in shares of the square.
const POINT: f64 = 5e-4;
/// The caption's block on the master's paper, in inches (S-R4).
const CAPTION: (f64, f64) = (1.0, 0.311);
/// Two points this close, as shares of the square, are one.
const SAME: f64 = 1e-9;
/// The fill of a closed shape of a one-shape master and of a group's outline form.
const FILL_ONE: &str = "IF(User.Monoline,1,0)";
const FILL_MEMBER: &str = "IF(Sheet.5!User.Monoline,1,0)";
/// The names of the two members, in the order they are drawn.
pub(super) const OUTLINE_FORM: &str = "Outline form";
pub(super) const GLYPH: &str = "Glyph";

/// How a glyph sits in a master's box: the share of the square at the box's lower left corner, the inches one share is, and the box.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(in crate::stencil) struct Fit {
    pub origin: (f64, f64),
    pub inches: f64,
    pub offset: (f64, f64),
    pub size: (f64, f64),
}

impl Fit {
    /// The fit of `glyph` in a box of `width` by `height` inches; `None` for a glyph that draws nothing or a box with no area.
    pub(in crate::stencil) fn of(glyph: &Glyph, (width, height): (f64, f64)) -> Option<Fit> {
        let bounds = bounds(&glyph.runs)?.inflate(glyph.stroke / 2.0, glyph.stroke / 2.0);
        if !(width > 0.0 && height > 0.0 && bounds.width() > 0.0 && bounds.height() > 0.0) {
            return None;
        }
        let inches = (width / bounds.width()).min(height / bounds.height());
        let offset = ((width - bounds.width() * inches) / 2.0, (height - bounds.height() * inches) / 2.0);
        Some(Fit { origin: (bounds.x0, bounds.y0), inches, offset, size: (width, height) })
    }

    /// A point of the square as a share of the box.
    pub(in crate::stencil) fn place(&self, (x, y): (f64, f64)) -> (f64, f64) {
        let (w, h) = self.size;
        ((self.offset.0 + (x - self.origin.0) * self.inches) / w, (self.offset.1 + (y - self.origin.1) * self.inches) / h)
    }
}

/// The box of the runs as they are drawn (curves by their own extent, not their control points), in shares of the square.
pub(in crate::stencil) fn bounds(runs: &[Run]) -> Option<Rect> {
    let mut all: Option<Rect> = None;
    for run in runs {
        let mut at = Point::new(run.start.0, run.start.1);
        for seg in &run.segs {
            let (piece, end) = match *seg {
                IconSeg::Line(x, y) => (Rect::from_points(at, Point::new(x, y)), Point::new(x, y)),
                IconSeg::Quad(a, b, x, y) => (QuadBez::new(at, Point::new(a, b), Point::new(x, y)).bounding_box(), Point::new(x, y)),
                IconSeg::Cubic(a, b, c, d, x, y) => {
                    (CubicBez::new(at, Point::new(a, b), Point::new(c, d), Point::new(x, y)).bounding_box(), Point::new(x, y))
                }
            };
            all = Some(all.map_or(piece, |r| r.union(piece)));
            at = end;
        }
    }
    all
}

/// The last point of a run.
fn end_of(run: &Run) -> (f64, f64) {
    match run.segs.last() {
        Some(IconSeg::Line(x, y) | IconSeg::Quad(_, _, x, y) | IconSeg::Cubic(_, _, _, _, x, y)) => (*x, *y),
        None => run.start,
    }
}

/// Whether a run comes back to where it started: a closed shape.
pub(in crate::stencil) fn closes(run: &Run) -> bool {
    let (x, y) = end_of(run);
    (x - run.start.0).abs() <= SAME && (y - run.start.1).abs() <= SAME
}

/// Whether a closed shape is no wider and no taller than the stroke, so the stroke draws it whole.
fn is_dot(run: &Run, stroke: f64) -> bool {
    bounds(std::slice::from_ref(run)).is_some_and(|b| b.width() <= stroke + SAME && b.height() <= stroke + SAME)
}

/// The point a dot is drawn as: a short line across its middle.
fn point_of(run: &Run) -> Option<Run> {
    let middle = bounds(std::slice::from_ref(run))?.center();
    Some(Run { start: (middle.x - POINT, middle.y), segs: vec![IconSeg::Line(middle.x + POINT, middle.y)] })
}

/// A number cell.
fn plain(n: f64) -> Cell {
    Cell::constant(Value::from_text(&number_text(n)))
}

/// A row of a section: its index, type and cells.
fn row(ix: usize, kind: &str, cells: &[(&'static str, f64)]) -> Arc<Row> {
    // A section holds at most `MAX_ROWS` rows.
    let ix = u32::try_from(ix).unwrap_or(u32::MAX);
    let cells = cells.iter().map(|&(name, value)| (CellName::new(name), plain(value))).collect();
    Arc::new(Row { ix: Some(ix), row_type: Some(Arc::from(kind)), cells, ..Row::default() })
}

/// The rows of one run placed in the box: a `RelMoveTo`, then a row for each segment, and a closing `RelLineTo` back to the start where a filled run
/// ends in a curve (`first` is the index of the first row). A quadratic curve is written as the cubic curve that is the same curve (its controls two
/// thirds of the way to the quadratic's), so that every reader of the shape draws it: the Shapes window's tile reads lines and cubic curves.
fn run_rows(run: &Run, fit: &Fit, first: usize, filled: bool) -> Vec<Arc<Row>> {
    let place = |p| fit.place(p);
    let (sx, sy) = place(run.start);
    let mut rows = vec![row(first, "RelMoveTo", &[("X", sx), ("Y", sy)])];
    let mut pen = (sx, sy);
    for seg in &run.segs {
        let at = first + rows.len();
        let (made, end) = match moved(*seg, place) {
            IconSeg::Line(x, y) => (row(at, "RelLineTo", &[("X", x), ("Y", y)]), (x, y)),
            IconSeg::Quad(a, b, x, y) => {
                let third = |from: f64, to: f64| from + (to - from) * 2.0 / 3.0;
                let cubic = [("X", x), ("Y", y), ("A", third(pen.0, a)), ("B", third(pen.1, b)), ("C", third(x, a)), ("D", third(y, b))];
                (row(at, "RelCubBezTo", &cubic), (x, y))
            }
            IconSeg::Cubic(a, b, c, d, x, y) => (row(at, "RelCubBezTo", &[("X", x), ("Y", y), ("A", a), ("B", b), ("C", c), ("D", d)]), (x, y)),
        };
        rows.push(made);
        pen = end;
    }
    // A filled path ends with a line on its start, exactly (the catalogue's rule).
    if filled && !matches!(run.segs.last(), Some(IconSeg::Line(..))) {
        let at = first + rows.len();
        rows.push(row(at, "RelLineTo", &[("X", sx), ("Y", sy)]));
    }
    rows
}

/// A `Geometry` section of `rows`, filled by the drawing mode's formula `fill` or never.
fn section(ix: usize, rows: Vec<Arc<Row>>, fill: Option<&str>) -> Section {
    let fill = fill.map_or_else(|| plain(1.0), |formula| Cell::with_formula(formula, None));
    let flags = [("NoFill", fill), ("NoLine", plain(0.0)), ("NoShow", plain(0.0)), ("NoSnap", plain(0.0)), ("NoQuickDrag", plain(0.0))];
    // A master holds at most `MAX_SECTIONS` sections.
    let ix = u32::try_from(ix).unwrap_or(u32::MAX);
    Section {
        cells: flags.into_iter().map(|(name, cell)| (CellName::new(name), cell)).collect(),
        rows: rows.into(),
        ..Section::new("Geometry", Some(ix))
    }
}

/// The runs of `glyph` in its two parts: the strokes that never fill, a dot as its point among them, and the closed shapes, each in the glyph's order.
fn parts(glyph: &Glyph) -> (Vec<Run>, Vec<Run>) {
    let dot = |run: &Run| closes(run) && is_dot(run, glyph.stroke);
    let points = glyph.runs.iter().filter(|run| dot(run)).filter_map(point_of);
    let strokes = glyph.runs.iter().filter(|run| !closes(run)).cloned().chain(points).collect();
    let shapes = glyph.runs.iter().filter(|run| closes(run) && !dot(run)).cloned().collect();
    (strokes, shapes)
}

/// The one never-filled section of `strokes`, as `Geometry` `ix`, within the rows left (a run past them is left out, with those after it).
fn stroke_section(strokes: &[Run], fit: &Fit, ix: usize, rows_left: &mut usize) -> Option<Section> {
    let mut rows = Vec::new();
    for run in strokes {
        let made = run_rows(run, fit, rows.len() + 1, false);
        if made.len() > *rows_left {
            break;
        }
        *rows_left -= made.len();
        rows.extend(made);
    }
    (!rows.is_empty()).then(|| section(ix, rows, None))
}

/// A section for each closed shape, from `Geometry` `first`, filled by `fill`, within the sections and rows left.
fn shape_sections(shapes: &[Run], fit: &Fit, first: usize, fill: &str, rows_left: &mut usize) -> Vec<Section> {
    let mut out = Vec::new();
    for run in shapes {
        let rows = run_rows(run, fit, 1, true);
        if first + out.len() >= MAX_SECTIONS || rows.len() > *rows_left {
            break;
        }
        *rows_left -= rows.len();
        out.push(section(first + out.len(), rows, Some(fill)));
    }
    out
}

/// The `Geometry` sections of `glyph` fitted to `fit` **on one shape**: the open strokes (and dots) first, in one section, then each closed shape in
/// its own, in the glyph's order, within the caps of a master (sections and rows past them are left out). Other families' one-shape icons draw it.
pub(in crate::stencil) fn sections(glyph: &Glyph, fit: &Fit) -> Vec<Section> {
    let (strokes, shapes) = parts(glyph);
    let mut rows_left = MAX_ROWS;
    let open: Vec<Section> = stroke_section(&strokes, fit, 0, &mut rows_left).into_iter().collect();
    let first = open.len();
    open.into_iter().chain(shape_sections(&shapes, fit, first, FILL_ONE, &mut rows_left)).collect()
}

/// A box that draws nothing (no line and no fill): the `Geometry` of a member with nothing to draw, which keeps it a shape with a path in every format.
fn unpainted_box() -> Section {
    let corners = [(0.0, 0.0), (1.0, 0.0), (1.0, 1.0), (0.0, 1.0), (0.0, 0.0)];
    let rows = corners
        .iter()
        .enumerate()
        .map(|(n, &(x, y))| row(n + 1, if n == 0 { "RelMoveTo" } else { "RelLineTo" }, &[("X", x), ("Y", y)]))
        .collect::<Vec<_>>();
    let flags = [("NoFill", plain(1.0)), ("NoLine", plain(1.0)), ("NoShow", plain(0.0)), ("NoSnap", plain(1.0)), ("NoQuickDrag", plain(1.0))];
    Section {
        cells: flags.into_iter().map(|(name, cell)| (CellName::new(name), cell)).collect(),
        rows: rows.into(),
        ..Section::new("Geometry", Some(0))
    }
}

/// The cells of the caption's block on the group: lengths follow the group's drop scale.
fn caption_cells() -> Vec<(&'static str, Cell)> {
    let factor = drop_factor(Factor::Shape);
    let block = [
        ("TxtPinX", "Width*0.5".to_owned()),
        ("TxtPinY", "0".to_owned()),
        ("TxtWidth", format!("{}*{factor}", number_text(CAPTION.0))),
        ("TxtHeight", format!("{}*{factor}", number_text(CAPTION.1))),
        ("TxtLocPinX", "TxtWidth*0.5".to_owned()),
        ("TxtLocPinY", "TxtHeight".to_owned()),
    ];
    block
        .into_iter()
        .map(|(name, formula)| (name, Cell::with_formula(&formula, None).with_unit("IN")))
        .chain(std::iter::once(("VerticalAlign", plain(0.0))))
        .collect()
}

/// A member of the group: its frame the group's box, held by `GUARD`, its line the picture's stroke and its sections (an unpainted box
/// where it has none). A member holds no text block: the words are the group's.
fn member(id: u32, name: &str, sections: Vec<Section>, weight: Cell) -> Shape {
    let group = format!("Sheet.{MASTER_SHAPE_ID}");
    let frame = [
        ("PinX", format!("GUARD({group}!Width*0.5)")),
        ("PinY", format!("GUARD({group}!Height*0.5)")),
        ("Width", format!("GUARD({group}!Width)")),
        ("Height", format!("GUARD({group}!Height)")),
        ("LocPinX", "Width*0.5".to_owned()),
        ("LocPinY", "Height*0.5".to_owned()),
    ];
    let flat = ["Angle", "FlipX", "FlipY", "ResizeMode", "LineCap"].map(|name| (name, plain(0.0)));
    let cells = frame
        .into_iter()
        .map(|(name, formula)| (name, Cell::with_formula(&formula, None).with_unit("IN")))
        .chain(flat)
        .chain(std::iter::once(("LineWeight", weight)))
        .map(|(name, cell)| (CellName::new(name), cell))
        .collect();
    let sections = if sections.is_empty() { vec![unpainted_box()] } else { sections };
    let sheet = Sheet {
        links: Links { line: Some(0), fill: Some(0), text: Some(0) },
        cells,
        sections: sections.into_iter().map(Arc::new).collect(),
        ..Sheet::default()
    };
    Shape { id, name: Some(Arc::from(name)), name_u: Some(Arc::from(name)), kind: ShapeType::Shape, sheet: Arc::new(sheet), ..Shape::new(id) }
}

/// Makes the master's `shape` of `size` inches the group of the glyph and its outline form with the picture of `glyph`, and writes the line, the
/// lock and the caption on the group. A glyph that draws nothing leaves the
/// shape as the catalogue built it.
pub(super) fn finish(glyph: &Glyph, size: (f64, f64), shape: &mut Shape) {
    let Some(fit) = Fit::of(glyph, size) else { return };
    crate::stencil::work::geometry();
    let (strokes, shapes) = parts(glyph);
    let mut rows_left = MAX_ROWS;
    let outline = shape_sections(&shapes, &fit, 0, FILL_MEMBER, &mut rows_left);
    let glyph_sections: Vec<Section> = stroke_section(&strokes, &fit, 0, &mut rows_left).into_iter().collect();
    let weight = Cell::constant(Value::from_text(&number_text(glyph.stroke * fit.inches))).with_unit("IN");
    let members = [
        member(MASTER_SHAPE_ID.saturating_add(1), OUTLINE_FORM, outline, weight.clone()),
        member(MASTER_SHAPE_ID.saturating_add(2), GLYPH, glyph_sections, weight.clone()),
    ];
    // The master's shape is made again as the group, its members made whole (nothing of a file is held in a master the catalogue builds).
    let built = std::mem::replace(shape, Shape::new(MASTER_SHAPE_ID));
    *shape = Shape { kind: ShapeType::Group, children: ShapeList::from_vec(members.into_iter().map(Arc::new).collect()), ..built };
    let sheet = Arc::make_mut(&mut shape.sheet);
    sheet.remove_sections(|s| s.name.as_str() == "Geometry");
    let cells = &mut sheet.cells;
    put(cells, "LineWeight", weight);
    put(cells, "LineCap", plain(0.0));
    put(cells, "LockGroup", plain(1.0));
    // The group holds the caption: it is the text edit target, so typing on it stays on it.
    for (name, cell) in caption_cells() {
        put(cells, name, cell);
    }
}
