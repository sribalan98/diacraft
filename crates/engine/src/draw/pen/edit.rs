//! The edits of the document the drawing tools make: a new shape with the path a tool drew (`shape.draw`), a path carried on from the end or the first vertex of a shape drawn before
//! (`continue`), and a path closed (`shape.close`). Every length here is in the page's **drawing units**; the commands (`cmd/drawing/draw_tools.rs`) turn paper inches into them at their edge.
//!
//! **A path is carried on by the shape's own frame.** The rows of the shape are read as the edits of its points read them (`vertices::read`), carried exactly (a row keeps its kind), the
//! new rows are put into the shape's own frame (the page's points through the pose, an arc's bow turned the other way in a mirrored frame), and the whole is written again as the
//! shares of its new box, as `shape.subtract` writes a shape's geometry. The pin is then moved so that nothing already drawn moves on the page. A shape that is not carried on is not
//! touched, and a refusal leaves the document as it was (the caller edits a copy).

use std::sync::Arc;

use diacraft_doc::{Cell, CellAddr, CellName, Document, MAX_SHAPES_PER_PAGE, Row, Rows, ShapeRef, SheetRef, Value};
use kurbo::Point;

use super::bounds::bounds;
use super::oned::{self, OneD};
use super::renumber::{follow_rows, settle_followed};
use super::reverse;
use super::vertices::{WRITTEN, binding_in, held_frame, held_refusal, read_drawn_on};
use super::{Drawn, P, Tool};
use crate::draw::shapeops::{CRow, Frame, closing_row_of, drawn_row_of, rel_row_of};
use crate::draw::{Pose, Problem, Reader, checked, page_mut, page_stats, require_page, require_shape, settle, shape_mut, write_length};
use crate::stencil::{self, DrawnFrame, drawn_line_shape, drawn_shape};

/// The most rows of an existing path that a path is carried on from.
pub(crate) const MAX_CONTINUED_ROWS: usize = 4_096;

/// What an edit made or changed, in drawing units.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) struct Made {
    /// The `ID` of the shape.
    pub id: u32,
    /// The size of its box.
    pub width: f64,
    pub height: f64,
    /// How many rows its path has now.
    pub rows: usize,
    /// Whether the path is closed.
    pub closed: bool,
}

/// The two places of a path the next stroke may be tied to, on the page, in the page's drawing units.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) struct Ends {
    /// Where the path ends.
    pub end: P,
    /// Where the path began.
    pub start: P,
}

/// The end of an open path a stroke goes on from.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub(crate) enum Side {
    /// The last vertex: the stroke is added after the path.
    #[default]
    End,
    /// The first vertex: the stroke is added before the path, and the stroke's far end is the path's new first vertex.
    Start,
}

/// What a path the edit reads from a shape is.
struct Existing {
    rows: Vec<CRow>,
    /// The `IX` of each row, as the section has it.
    numbers: Vec<u32>,
    /// The `IX` of its `Geometry` section.
    ix: Option<u32>,
    pose: Pose,
    /// `Width` and `Height`.
    size: (f64, f64),
    /// `LockCalcWH`: the box is kept.
    keep_frame: bool,
}

/// The ends of the open path of a shape, in paper inches on the page.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Vertices {
    /// The vertex the path goes on from.
    pub end: P,
    /// The first vertex: a stroke let go over it closes the path.
    pub start: P,
}

impl Ends {
    /// The vertex a stroke that goes on from `side` begins on, and the other one, which a stroke that closes the path ends on.
    pub(crate) fn from(self, side: Side) -> (P, P) {
        match side {
            Side::End => (self.end, self.start),
            Side::Start => (self.start, self.end),
        }
    }
}

impl Drawn {
    /// The same path with every length `k` times as long: paper inches to a page's drawing units.
    pub(crate) fn scaled(&self, k: f64) -> Result<Drawn, Problem> {
        let scale = |p: Point| Point::new(p.x * k, p.y * k);
        let rows = self
            .rows
            .iter()
            .map(|row| moved(row, &scale, &|b| b * k))
            .collect::<Option<Vec<_>>>()
            .ok_or_else(|| Problem::failed("a tool made a row it cannot scale"))?;
        let r = self.rect;
        Ok(Drawn { rows, closed: self.closed, rect: kurbo::Rect::new(r.x0 * k, r.y0 * k, r.x1 * k, r.y1 * k) })
    }
}

fn plain(n: f64) -> Cell {
    Cell::constant(Value::from_text(&stencil::number_text(n)))
}

fn at(p: Point) -> P {
    (p.x, p.y)
}

/// The row with every point carried by `point` and every bow by `bow`. `None` for a row the tools do not make.
fn moved(row: &CRow, point: &dyn Fn(Point) -> Point, bow: &dyn Fn(f64) -> f64) -> Option<CRow> {
    Some(match row {
        CRow::Move(p) => CRow::Move(point(*p)),
        CRow::Line(p) => CRow::Line(point(*p)),
        CRow::Arc { to, bow: b } => CRow::Arc { to: point(*to), bow: bow(*b) },
        CRow::Ellipse { centre, first, second } => CRow::Ellipse { centre: point(*centre), first: point(*first), second: point(*second) },
        CRow::Nurbs { to, knots, last_knot, degree, points } => CRow::Nurbs {
            to: point(*to),
            knots: *knots,
            last_knot: *last_knot,
            degree: *degree,
            points: points.iter().map(|(p, knot, weight)| (point(*p), *knot, *weight)).collect(),
        },
        _ => return None,
    })
}

/// The 1-D frame a drawn path takes, when it takes one: an open path of one segment, which the Line, Arc, Pencil and Freeform tools draw. A closed path (every
/// Rectangle and Ellipse among them) and a path of two or more segments are shapes with a box.
pub(crate) fn one_d_of(drawn: &Drawn) -> Option<OneD> {
    if drawn.closed {
        return None;
    }
    OneD::of(&drawn.rows, &Pose { pin: (0.0, 0.0), loc: (0.0, 0.0), angle: 0.0, flip_x: false, flip_y: false })
}

/// Adds the shape `drawn` to a page, drawn by `tool`: a shape with no master (`stencil/model/drawn.rs`), a 1-D shape for one open segment (
/// [`super::oned`]), else one whose path is the rows, as the shares of the box round them. Its `ID` is above `above` as well as above every `ID` on the page (the
/// session's high-water mark, as a dropped shape's is). A coordinate past the page's reach and a full page are refused.
pub(crate) fn add_drawn_shape_above(doc: &mut Document, page: u32, tool: Tool, drawn: &Drawn, above: u32) -> Result<Made, Problem> {
    let r = drawn.rect;
    for (name, value) in [("x", r.x0), ("y", r.y0), ("x", r.x1), ("y", r.y1)] {
        checked(name, value)?;
    }
    require_page(doc, page)?;
    let (highest, count) = page_stats(doc, page).ok_or_else(|| Problem::bad(format!("there is no page {page}")))?;
    if count >= MAX_SHAPES_PER_PAGE {
        return Err(Problem::failed(format!("a page holds at most {MAX_SHAPES_PER_PAGE} shapes")));
    }
    let id = highest.max(above).checked_add(1).ok_or_else(|| Problem::failed("no shape ids are left on the page"))?;
    let (shape, width, height) = match one_d_of(drawn) {
        Some(line) => {
            let mut path = stencil::flagged_section(0, false);
            for n in 0..line.rows.len() {
                let ix = u32::try_from(n + 1).unwrap_or(u32::MAX);
                path.append_row(line.row(n, ix, false).ok_or_else(|| Problem::failed("the path could not be drawn"))?);
            }
            (drawn_line_shape(id, line.cells(), path), line.length, line.height)
        }
        None => {
            let frame = Frame::of(r);
            let mut path = stencil::flagged_section(0, drawn.closed);
            // The Rectangle's rows are relative rows of plain numbers, and the Ellipse's one row is whole: no stroke comes back to its first vertex.
            let rows = if tool == Tool::Rectangle {
                relative_rows(&drawn.rows, &frame)
            } else {
                path_rows(&drawn.rows, &frame, 0, drawn.closed && tool != Tool::Ellipse)
            };
            for row in rows {
                path.rows.push(row);
            }
            let spec = DrawnFrame {
                pin: (frame.min.x + frame.width / 2.0, frame.min.y + frame.height / 2.0),
                width: frame.width,
                height: frame.height,
                sides: matches!(tool, Tool::Rectangle | Tool::Ellipse),
            };
            (drawn_shape(id, &spec, path), frame.width, frame.height)
        }
    };
    page_mut(doc, page).ok_or_else(|| Problem::failed("the page went away"))?.push_shape(Arc::new(shape));
    Ok(Made { id, width, height, rows: drawn.rows.len(), closed: drawn.closed })
}

/// The rows of a path as the shares of `frame`, numbered from 1, for the section `section`. With `closes`, a path that comes back to its first vertex ends in a closing row that holds
/// the references to the first row, so that it stays closed when the first row changes.
fn path_rows(rows: &[CRow], frame: &Frame, section: u32, closes: bool) -> Vec<Arc<Row>> {
    let ties_back = closes && comes_back(rows);
    let last = rows.len().saturating_sub(1);
    rows.iter()
        .enumerate()
        .map(|(i, row)| {
            let ix = u32::try_from(i + 1).unwrap_or(u32::MAX);
            if ties_back && i == last { closing_row_of(row, ix, frame, section, 1) } else { drawn_row_of(row, ix, frame) }
        })
        .collect()
}

/// The rows of the Rectangle tool: `RelMoveTo` and `RelLineTo` rows whose coordinates are plain numbers, the shares of `frame` (0 and 1 for the corners), the closing row holding no reference
/// to the first. A row that has no relative form is written as the other drawn rows are.
fn relative_rows(rows: &[CRow], frame: &Frame) -> Vec<Arc<Row>> {
    rows.iter()
        .enumerate()
        .map(|(i, row)| {
            let ix = u32::try_from(i + 1).unwrap_or(u32::MAX);
            rel_row_of(row, ix, frame).unwrap_or_else(|| drawn_row_of(row, ix, frame))
        })
        .collect()
}

/// Whether a path of three rows or more ends where it began: it has a closing row.
fn comes_back(rows: &[CRow]) -> bool {
    let (Some(first), Some(last)) = (rows.first().and_then(end_of), rows.last().and_then(end_of)) else { return false };
    rows.len() > 2 && (first.x - last.x).hypot(first.y - last.y) <= 1.0e-9
}

/// The point a row ends at, the pen after it; `None` for the row that is a whole path (`Ellipse`).
pub(super) fn end_of(row: &CRow) -> Option<Point> {
    match row {
        CRow::Move(p) | CRow::Line(p) => Some(*p),
        CRow::Arc { to, .. }
        | CRow::EllipticalArc { to, .. }
        | CRow::Cubic { to, .. }
        | CRow::Quad { to, .. }
        | CRow::Polyline { to, .. }
        | CRow::Nurbs { to, .. }
        | CRow::SplineStart { to, .. }
        | CRow::SplineKnot { to, .. } => Some(*to),
        CRow::Ellipse { .. } => None,
    }
}

/// Reads the one path of the shape `id` on a page, in its own frame: the shape must be on the page itself (not in a group), have no master, one `Geometry` section of a single run that
/// is open and ends at a vertex. It takes the edit as the edits of points do ([`read_drawn_on`]), and every row and its frame may be written, since each is ([`may_reshape`]).
fn read_existing(doc: &Document, page: u32, id: u32) -> Result<Existing, Problem> {
    let at = require_shape(doc, page, id)?;
    if at.path.len() != 1 {
        return Err(Problem::failed(format!("shape {id} is in a group: a path is carried on only for a shape on the page itself")));
    }
    let shape = doc.shape(&at).ok_or_else(|| Problem::failed("the shape went away"))?;
    if shape.master.is_some() {
        return Err(Problem::failed(format!("shape {id} is an instance of a master: a path is carried on only for a shape that has its own")));
    }
    let reader = Reader::new(doc);
    let sheet = SheetRef::Shape(at.clone());
    let res = reader.resolver();
    let keys = match res.effective_sections_within(&sheet, "Geometry", 8) {
        Some(Ok(keys)) => keys,
        Some(Err(n)) => return Err(Problem::failed(format!("shape {id} has {n} paths: a path is carried on only for a shape of one"))),
        None => return Err(Problem::failed(format!("shape {id} has no path"))),
    };
    let [key] = keys.as_slice() else {
        return Err(Problem::failed(format!("shape {id} has {} paths: a path is carried on only for a shape of one", keys.len())));
    };
    let held = res.rows_held(&sheet, key).unwrap_or(0);
    if held == 0 {
        return Err(Problem::failed(format!("shape {id} has no path")));
    }
    if held > MAX_CONTINUED_ROWS {
        return Err(Problem::failed(format!(
            "the path of shape {id} has {held} rows, and a path of more than {MAX_CONTINUED_ROWS} is not carried on"
        )));
    }
    let model = read_drawn_on(doc, page, id)?;
    model.require(0)?;
    let rows = model.sections.first().map(|sec| sec.rows.as_slice()).unwrap_or_default();
    if rows.iter().any(|vr| matches!(vr.row, CRow::Ellipse { .. })) {
        return Err(Problem::failed(format!("shape {id}: an ellipse has no end vertex to go on from")));
    }
    let moves = rows.iter().filter(|vr| matches!(vr.row, CRow::Move(_))).count();
    if !matches!(rows.first().map(|vr| &vr.row), Some(CRow::Move(_))) || moves != 1 {
        return Err(Problem::failed(format!("the path of shape {id} is not one run that begins with a move: it cannot be carried on")));
    }
    for vr in rows {
        model.require_free(0, vr, &WRITTEN)?;
    }
    may_reshape(doc, page, &at, model.keep_frame)?;
    let (rows, numbers) = rows.iter().map(|vr| (vr.row.clone(), vr.ix)).unzip();
    Ok(Existing { rows, numbers, ix: key.ix, pose: model.pose, size: model.size, keep_frame: model.keep_frame })
}

/// Refuses a shape whose frame may not be written as its path grows: a drawn line that may not be made two-dimensional ([`oned::may_become_two_d`]), else a box a `GUARD` holds,
/// unless the box is kept (`keeps_frame`) and none of its cells is written.
fn may_reshape(doc: &Document, page: u32, at: &ShapeRef, keeps_frame: bool) -> Result<(), Problem> {
    if oned::is_drawn_line_at(&Reader::new(doc), at) {
        oned::may_become_two_d(doc, page, at)
    } else if keeps_frame {
        Ok(())
    } else {
        oned::require_unguarded(doc, at, ["Width", "Height", "PinX", "PinY"])
    }
}

/// Refuses a close that would write `NoFill` over a `GUARD` or a formula of another cell in the section `ix`.
fn require_fill_free(doc: &Document, sheet: &SheetRef, ix: Option<u32>) -> Result<(), Problem> {
    let reader = Reader::new(doc);
    let found = reader.resolver().resolve(sheet, &CellAddr::in_section("Geometry", ix, "NoFill"));
    match found.as_ref().and_then(binding_in) {
        Some(how) => Err(held_refusal(&format!("Geometry{}.NoFill", ix.unwrap_or(0).saturating_add(1)), how)),
        None => Ok(()),
    }
}

/// Where the path begins and ends, in its own frame: an error in words when it has no end vertex to go on from (it is closed, or ends in no vertex).
fn ends_of(rows: &[CRow]) -> Result<(Point, Point), &'static str> {
    let (Some(start), Some(end)) = (rows.first().and_then(end_of), rows.last().and_then(end_of)) else {
        return Err("the path has no end vertex to go on from");
    };
    if rows.len() > 2 && (start.x - end.x).hypot(start.y - end.y) <= 1.0e-9 {
        return Err("the path is closed: it has no end vertex to go on from");
    }
    Ok((start, end))
}

/// The ends of the path of shape `id` if a path can be carried on from it (`shape.draw` with `continue`): the shape is on the page, has no master, and has one open path that ends in a vertex.
/// The window asks it when a drawing tool is pressed, to tell a stroke that goes on from one that begins.
pub fn continuable(doc: &Document, page: u32, id: u32) -> Option<Vertices> {
    let existing = read_existing(doc, page, id).ok()?;
    let (start, end) = ends_of(&existing.rows).ok()?;
    let k = crate::draw::units_per_inch(doc, page);
    let inches = |p: Point| {
        let q = existing.pose.up(at(p));
        (q.0 / k, q.1 / k)
    };
    Some(Vertices { end: inches(end), start: inches(start) })
}

/// Carries on the path of shape `id` (a shape with one open path, `read_existing`) from the vertex `side` names: `build` is given where the path ends and began, on the page, and gives the
/// rows to add, on the page, not counting the move to their start (the stroke begins on the vertex it goes on from, and the path is already there). From the end they follow the path;
/// **from the first vertex they come before it**, turned round (`reverse`), so that the stroke's far end is the path's new first point. With `close` the path is closed: `build` is to end
/// the rows on the other vertex, and the path takes the fill (`NoFill` 0). The shape's box grows to the new path and its pin moves so that what was drawn stays where it was. **A drawn
/// line (1-D) becomes 2-D with this second segment** ([`oned::make_two_d`]): its ends and their glue go, and the new box keeps the angle it had.
pub(crate) fn continue_shape(
    doc: &mut Document,
    page: u32,
    id: u32,
    side: Side,
    close: bool,
    build: impl FnOnce(Ends) -> Result<Vec<CRow>, Problem>,
) -> Result<Made, Problem> {
    let existing = read_existing(doc, page, id)?;
    let (start, end) = ends_of(&existing.rows).map_err(|why| Problem::failed(format!("{why} (shape {id})")))?;
    let pose = existing.pose;
    let added = build(Ends { end: pose.up(at(end)), start: pose.up(at(start)) })?;
    if added.is_empty() {
        return Err(Problem::bad("there is nothing to add to the path"));
    }
    // The new rows, in the shape's own frame: the page's points through the pose, and a bow to the other side where the frame is a mirror.
    let mirrored = pose.flip_x != pose.flip_y;
    let into_frame = |p: Point| {
        let q = pose.down(at(p));
        Point::new(q.0, q.1)
    };
    let flip = |b: f64| if mirrored { -b } else { b };
    let stroke = added
        .iter()
        .map(|row| moved(row, &into_frame, &flip))
        .collect::<Option<Vec<_>>>()
        .ok_or_else(|| Problem::failed("a tool made a row it cannot carry on with"))?;
    // A row of the path takes the number of its place in the new one: the stroke put before the path comes first.
    let before_path = match side {
        Side::Start => stroke.len(),
        Side::End => 0,
    };
    let renumbered: Vec<(u32, u32)> =
        existing.numbers.iter().enumerate().filter_map(|(at, old)| Some((*old, u32::try_from(before_path + at + 1).ok()?))).collect();
    let rows = joined(existing.rows, stroke, side, start)?;
    if rows.len() > MAX_CONTINUED_ROWS {
        return Err(Problem::failed(format!("the path would have more than {MAX_CONTINUED_ROWS} rows")));
    }
    let (first, last) = (rows.first().and_then(end_of), rows.last().and_then(end_of));
    let (Some(first), Some(last)) = (first, last) else { return Err(Problem::failed("the path has no end")) };
    let closed = close || (first.x - last.x).hypot(first.y - last.y) <= 1.0e-9;
    let rect = bounds(&rows).ok_or_else(|| Problem::failed("the path could not be drawn"))?;
    for value in [rect.x0, rect.y0, rect.x1, rect.y1] {
        checked("coordinate", value)?;
    }
    // With its size held (`LockCalcWH`) the shape keeps its box, and the rows are written as the shares of it, as an edit of its points writes them.
    let frame = if existing.keep_frame { held_frame(id, existing.size, rect)? } else { Frame::of(rect) };
    let written = path_rows(&rows, &frame, existing.ix.unwrap_or(0), closed);
    let at_shape = require_shape(doc, page, id)?;
    let sheet = SheetRef::Shape(at_shape.clone());
    if closed {
        require_fill_free(doc, &sheet, existing.ix)?;
    }
    let before = doc.clone();
    let followed = follow_rows(doc, &at_shape, existing.ix, &renumbered)?;
    let converting = oned::is_drawn_line_at(&Reader::new(doc), &at_shape);
    if converting {
        oned::make_two_d(doc, page, &at_shape)?;
    }
    {
        let shape = shape_mut(doc, page, &at_shape.path).ok_or_else(|| Problem::failed("the shape went away"))?;
        let cells = Arc::make_mut(&mut shape.sheet);
        let place = cells.sections.iter().position(|s| s.name.as_str() == "Geometry" && s.ix == existing.ix);
        let Some(held) = place.and_then(|p| cells.sections.get_mut(p)) else {
            return Err(Problem::failed("the path went away"));
        };
        let mut section = (**held).clone();
        // The path's rows are made again from the shape's own: each unknown node among them stays after the row of the same number that it followed.
        section.replace_rows(Rows::from(written));
        if closed {
            section.put_cell(&CellName::new("NoFill"), plain(0.0))?;
        }
        *held = Arc::new(section);
    }
    if !existing.keep_frame {
        write_length(doc, &sheet, "Width", frame.width)?;
        write_length(doc, &sheet, "Height", frame.height)?;
    }
    settle_followed(doc, &before, page, id, &followed)?;
    // A box that is held and was one already does not move, and neither does its pin.
    if existing.keep_frame && !converting {
        return Ok(Made { id, width: frame.width, height: frame.height, rows: rows.len(), closed });
    }
    // The local pin follows the new size by its formula; the pin moves by what the box's corner and the local pin moved, so that nothing moves on the page.
    let loc_after = {
        let reader = Reader::new(doc);
        (reader.number(&sheet, "LocPinX"), reader.number(&sheet, "LocPinY"))
    };
    let by = pose.up_vector((frame.min.x + loc_after.0 - pose.loc.0, frame.min.y + loc_after.1 - pose.loc.1));
    let before_pin = doc.clone();
    write_length(doc, &sheet, "PinX", checked("x", pose.pin.0 + by.0)?)?;
    write_length(doc, &sheet, "PinY", checked("y", pose.pin.1 + by.1)?)?;
    settle(doc, &before_pin, page, &[id], &[])?;
    Ok(Made { id, width: frame.width, height: frame.height, rows: rows.len(), closed })
}

/// The path `path` with the `stroke` joined on at the vertex `side` names. A stroke that goes on from the first vertex begins on it (`start`) and is turned round to come before the path.
fn joined(mut path: Vec<CRow>, stroke: Vec<CRow>, side: Side, start: Point) -> Result<Vec<CRow>, Problem> {
    match side {
        Side::End => {
            path.extend(stroke);
            Ok(path)
        }
        Side::Start => {
            let mut rows = reverse::turned(start, &stroke)
                .ok_or_else(|| Problem::failed("that stroke cannot be put before the path: it is made of rows with no turned form"))?;
            rows.extend(path.into_iter().skip(1));
            Ok(rows)
        }
    }
}

/// Closes the open path of shape `id`: a straight segment from its end to its start, and the path takes the fill (`NoFill` 0). A path that is closed already is refused, and the
/// document is as it was.
pub(crate) fn close_shape(doc: &mut Document, page: u32, id: u32) -> Result<Made, Problem> {
    continue_shape(doc, page, id, Side::End, true, |ends| Ok(vec![CRow::Line(Point::new(ends.start.0, ends.start.1))]))
}
