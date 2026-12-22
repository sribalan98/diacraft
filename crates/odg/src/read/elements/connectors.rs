//! Connectors and glue: `draw:connector`'s ends, the glue formulas and
//! `Connect` rows of an attached end, the route as `Geometry`, and a shape's own `draw:glue-point` elements as `Connection` rows.
//!
//! An end names a shape by `draw:start-shape` or `draw:end-shape` (the shape's `xml:id`, else its `draw:id`) and may name one of its glue points; an
//! end that names a shape the page does not model is free, with a warning. A named glue point is point glue (`ToPart` 100 plus the row, `Connections`
//! in the end cells' formulas, as `connector.add` writes it), and a named shape with no point is whole-shape glue (`ToPart` 3, plain values placed
//! later). The fixed map turns a glue id into a row ([`glue_row`], [`glue_row_beside`]), and a `draw:glue-point` given as lengths is
//! placed in the page's axes from the box the shape takes up ([`Place`]). **Cost**: an end is one lookup in the page's map of ids, and nothing
//! follows a chain of connectors glued to connectors; a `Connect` row is charged as an item before it is kept, the route's commands to the page's
//! budget, and a glue point's row as a row.
mod extent;
mod line;
mod linear;
mod place;
mod placed;
mod points;

use std::collections::{HashMap, HashSet};
use std::sync::Arc;

use diacraft_doc::{Cell, CellName, Connect, RawAttrs, Row, Section};
use diacraft_sort::SharedSort as _;

use super::geometry::{self, Budget, ViewBox};
use super::shapes::{Units, row};
use crate::error::OdgError;
use crate::read::values::cells::{self, Forms};
use crate::read::values::names::{Attrs, Names, Ns};
use crate::read::values::units::{self};
use crate::read::{Reader, cost};
pub(crate) use extent::Extent;
pub(crate) use line::Line;
pub(crate) use linear::Linear;
pub(crate) use place::Place;
pub(crate) use placed::Placed;

/// The ids of glue points that name a row: below the rows a section holds. A larger id names no row.
const MOST_ID: usize = diacraft_doc::MAX_ROWS_PER_SECTION;

/// A coordinate of `svg:d`: hundredths of a millimetre.
const HUNDREDTHS_PER_INCH: f64 = 2540.0;

/// What an end is attached to: the shape's `ID` and, for point glue, the `Connection` row.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) struct Glue {
    pub target: u32,
    pub row: Option<u32>,
}

/// Which end of a connector.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Which {
    Begin,
    End,
}

/// What the page knows of its shapes when a connector is read: the `ID` of each shape that has an `xml:id` or a `draw:id`, for the
/// shapes it models.
#[derive(Default)]
pub(crate) struct Ids<'t> {
    pub by_name: HashMap<&'t str, u32>,
    /// The shapes whose standard glue points 1 and 3 are rows 1 and 3 ([`glue_row_beside`]).
    pub flipped: HashSet<u32>,
    /// The shapes whose rows start at 0 with their first listed glue point (`diacraft:glue="own"`): glue id 4 + *r* is row *r*, and a standard point is
    /// no row of theirs.
    pub own: HashSet<u32>,
    /// The groups whose entry in DiaCraft's document file says which standard glue id each of their first four rows is on (item 5): an end that names id *i* of
    /// such a group is glued to the row that holds *i*.
    pub sides: HashMap<u32, [u32; 4]>,
    /// The shapes whose elements say no flips of their own and whose standard points are named by place ([`Placed`]).
    pub placed: HashMap<u32, Placed>,
}

/// A glue point's value: a percentage (of the frame, from its centre), or a length.
enum Pos {
    Percent(f64),
    Length(units::Length),
}

/// The box LibreOffice measures a shape's glue points in.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) enum Boxed {
    /// The box of the shape's frame as turned on the page: a custom shape's, a rectangle's.
    Frame,
    /// The box of a whole ellipse as turned on the page (its own extent, tighter than its frame's when it is turned).
    Ellipse,
    /// The box of the outline the shape draws, on the page: a polygon's, a polyline's, a path's, its curves' own extent and not their control points'.
    /// LibreOffice puts the four standard glue points at the middles of its sides too, numbered on the page (0 top, 1 right, 2 bottom, 3 left, whatever the turn
    /// and the flips), each leaving the box outwards.
    Outline(Extent),
    /// The box of a `draw:line`'s two ends on the page: LibreOffice 26.8.3.1 places a line's `draw:glue-point` there, in the page's axes, whatever way the line runs, and so a way out is the
    /// page's own direction (a black box). The line runs along the frame's `Width`; an upright box has no width and a level one no height.
    Line,
    /// Not measured: the shape's own frame, turning and flipping with it (an arc, a caption).
    Own,
}

/// Which side a `draw:align` names along one axis.
enum Side {
    Start,
    Middle,
    End,
}

/// The row of the `Connection` section a glue id is: the four standard points in the order of DiaCraft's basic
/// shapes (top, left, bottom, right), which ODF numbers top, right, bottom, left; any other id is its own row.
fn glue_row(id: u32) -> u32 {
    match id {
        0 => 0,
        1 => 3,
        2 => 2,
        3 => 1,
        n => n,
    }
}

/// The row a glue id is on a shape whose standard glue points are numbered across its frame the other way round (`flipped`: a shape with exactly one flip,
/// `read::shapes::glue_flipped`): LibreOffice's points 1 and 3 are the right and left sides' middles of the frame as it draws it, which beside one flip are the
/// model's rows 1 and 3 (its own left and right, mirrored). Every other id, and every id of a shape that is not `flipped`, is [`glue_row`]'s. Its own inverse
/// with [`glue_row`]'s: the writer uses it both ways.
pub(crate) fn glue_row_beside(id: u32, flipped: bool) -> u32 {
    match id {
        1 | 3 if flipped => id,
        n => glue_row(n),
    }
}

/// The formula both cells of an end glued to row `row` of shape `target` hold (what `connector.add` writes).
pub(crate) fn glue_formula(target: u32, row: u32) -> String {
    let n = u64::from(row) + 1;
    format!("PAR(PNT(Sheet.{target}!Connections.X{n},Sheet.{target}!Connections.Y{n}))")
}

/// The row a glue id names on a shape whose rows start at 0 with its first listed point (`diacraft:glue="own"`): id 4 + *r* is row *r*; a standard
/// point (0 to 3) is no row. The writer names row *r* by id *r* + 4, the inverse.
pub(crate) fn own_glue_row(id: u32) -> Option<u32> {
    id.checked_sub(4)
}

/// The end `which` of a connector: what `draw:start-shape` (or `end`) and the glue point it names attach it to. The attributes are taken.
/// A shape the page does not model, or an end with an empty name, is free (a warning for a name nothing has).
pub(crate) fn end_of(r: &mut Reader, attrs: &mut Attrs<'_>, which: Which, ids: &Ids<'_>) -> Option<Glue> {
    let (shape, point) = match which {
        Which::Begin => ("start-shape", "start-glue-point"),
        Which::End => ("end-shape", "end-glue-point"),
    };
    let name = attrs.take(Ns::Draw, shape);
    let point = attrs.take(Ns::Draw, point);
    let name = name.filter(|n| !n.is_empty())?;
    // One lookup in the page's map, hashing the end's own attribute (a name of the connector's, not a style's).
    r.report.work.name_lookups = r.report.work.name_lookups.saturating_add(1);
    r.name_bytes(name.len());
    let Some(target) = ids.by_name.get(name).copied() else {
        r.warn("glue_target_missing", || "a connector names a shape that is not on the page; that end is free".to_owned());
        return None;
    };
    // A glue point is a row of a `Connection` section, and no section holds more rows than `MAX_ROWS_PER_SECTION`: an id past that names no
    // point, and `ToPart` (100 plus the row) would saturate at the largest number. The end is glued to the whole shape instead, with a warning.
    let id = point.and_then(units::integer).and_then(|n| u32::try_from(n).ok());
    let row = match id {
        // A frame's point past the four standard ones is its own `draw:glue-point`, a row like any shape's ([`glue_points`]).
        Some(n) if (n as usize) < MOST_ID && ids.own.contains(&target) => match own_glue_row(n) {
            Some(row) => Some(row),
            None => {
                r.warn("glue_point_id", || {
                    "a connector names a standard glue point of a shape whose connection points DiaCraft wrote as its own; that end is glued to the whole shape".to_owned()
                });
                None
            }
        },
        // A group whose rows are on the four sides in an order of their own: the id is the side, and its row is the one on that side.
        Some(n) if n < 4 && ids.sides.contains_key(&target) => {
            ids.sides.get(&target).and_then(|sides| sides.iter().position(|id| *id == n)).and_then(|row| u32::try_from(row).ok())
        }
        Some(n) if (n as usize) < MOST_ID => Some(match ids.placed.get(&target) {
            Some(placed) if n < 4 => placed.row(n),
            _ => glue_row_beside(n, ids.flipped.contains(&target)),
        }),
        Some(_) => {
            r.warn("glue_point_id", || {
                "a connector names a glue point past the rows a shape can hold; that end is glued to the whole shape".to_owned()
            });
            None
        }
        None => None,
    };
    Some(Glue { target, row })
}

/// The route cells a connector's `draw:type` gives: `ShapeRouteStyle` and `ConLineRouteExt`. The attribute is taken.
pub(crate) fn route_cells(attrs: &mut Attrs<'_>) -> [(&'static str, Cell); 2] {
    let (style, ext) = match attrs.take(Ns::Draw, "type") {
        None | Some("standard") => (1.0, 1.0),
        Some("line" | "lines") => (2.0, 1.0),
        Some("curve") => (1.0, 2.0),
        // A type the standard does not define reads as the default.
        Some(_) => (1.0, 1.0),
    };
    [("ShapeRouteStyle", cells::plain(style)), ("ConLineRouteExt", cells::plain(ext))]
}

/// A `Connect` row of an attached end: the connector `from`, the end `which`, the shape and the glue.
pub(crate) fn connect(from: u32, which: Which, glue: Glue) -> Connect {
    let (cell, part) = match which {
        Which::Begin => ("BeginX", 9),
        Which::End => ("EndX", 12),
    };
    let (to_cell, to_part) = match glue.row {
        Some(row) => (format!("Connections.X{}", u64::from(row) + 1), 100u32.saturating_add(row)),
        None => ("PinX".to_owned(), 3),
    };
    Connect {
        from_sheet: from,
        from_cell: Some(Arc::from(cell)),
        from_part: Some(part),
        to_sheet: glue.target,
        to_cell: Some(Arc::from(to_cell)),
        to_part: Some(to_part),
        raw: RawAttrs::new(),
        ext: Default::default(),
        derived: false,
    }
}

/// The marker section `User.DiaCraftRoute`: a route DiaCraft may route again.
pub(crate) fn route_marker() -> Section {
    let mut user = Section::new("User", None);
    let mut marker = Row { name: Some(Arc::from("DiaCraftRoute")), ..Row::default() };
    marker.cells.insert(CellName::new("Value"), cells::plain(1.0));
    user.rows.push(Arc::new(marker));
    user
}

/// The `Geometry` section through the points of a connector's `svg:d`: `MoveTo` at the
/// start, `LineTo` for each straight segment, a `NURBSTo` of degree 3 for each cubic one (a quadratic is raised to a cubic, an arc is its
/// chord), as lengths in the connector's own frame, with the view box ignored. `None` when the connector has no readable path: the caller
/// gives the route DiaCraft's router makes, which this reader does not have, as the straight segment of a line.
pub(crate) fn route(r: &mut Reader, attrs: &mut Attrs<'_>, line: &Line, page_height: f64, budget: &mut Budget) -> Result<Option<Section>, OdgError> {
    let Some(text) = attrs.peek(Ns::Svg, "d") else { return Ok(None) };
    // The path is read by the shapes' parser in a unit box, so a share is the coordinate itself and `1 - y` the other.
    let unit_box = ViewBox { left: 0.0, top: 0.0, width: 1.0, height: 1.0 };
    let parsed = match geometry::path(text, &unit_box, (1.0, 1.0), budget)? {
        Ok(parsed) => parsed,
        Err(_) => {
            r.warn("geometry_unreadable", || "a connector's path data breaks the syntax; its route is a straight segment".to_owned());
            return Ok(None);
        }
    };
    attrs.take(Ns::Svg, "d");
    attrs.take(Ns::Svg, "viewBox");
    let unit = line.unit;
    let to_page = |sx: f64, sy: f64| (sx / HUNDREDTHS_PER_INCH, page_height - (1.0 - sy) / HUNDREDTHS_PER_INCH);
    let mut section = Section::new("Geometry", Some(0));
    let mut pen = (0.0, 0.0);
    let mut count = 0usize;
    for sub in parsed {
        for g in sub.rows {
            count += 1;
            if count > diacraft_doc::MAX_ROWS_PER_SECTION {
                return Err(OdgError::TooComplex { what: "rows in one subpath", max: diacraft_doc::MAX_ROWS_PER_SECTION as u64 });
            }
            let ix = u32::try_from(count).unwrap_or(u32::MAX);
            let frame = |sx: f64, sy: f64| line.to_frame(to_page(sx, sy));
            let (made, end) = match g {
                geometry::Row::RelMoveTo(sx, sy) | geometry::Row::RelLineTo(sx, sy) | geometry::Row::RelEllipticalArcTo { x: sx, y: sy, .. } => {
                    let ty = if matches!(g, geometry::Row::RelMoveTo(..)) { "MoveTo" } else { "LineTo" };
                    let (u, v) = frame(sx, sy);
                    (row(ix, Some(ty), vec![("X", cells::length(u, unit)), ("Y", cells::length(v, unit))]), (sx, sy))
                }
                geometry::Row::RelCubBezTo { x, y, a, b, c, d } => (nurbs(r, ix, unit, frame(x, y), frame(a, b), frame(c, d)), (x, y)),
                geometry::Row::RelQuadBezTo { x, y, a, b } => {
                    // A quadratic with control q from p0 to p is the cubic with controls p0 + 2/3 (q - p0) and p + 2/3 (q - p).
                    let (q, p) = ((a, b), (x, y));
                    let c1 = (pen.0 + 2.0 / 3.0 * (q.0 - pen.0), pen.1 + 2.0 / 3.0 * (q.1 - pen.1));
                    let c2 = (p.0 + 2.0 / 3.0 * (q.0 - p.0), p.1 + 2.0 / 3.0 * (q.1 - p.1));
                    (nurbs(r, ix, unit, frame(p.0, p.1), frame(c1.0, c1.1), frame(c2.0, c2.1)), p)
                }
            };
            r.take_items(cost::ROW)?;
            r.take_cells(made.cells.len())?;
            section.rows.push(made);
            pen = end;
        }
    }
    r.take_items(cost::SECTION)?;
    Ok(Some(section))
}

/// A `NURBSTo` of degree 3 holding one cubic exactly: `A` 0, `B` 1, `C` 0, `D` 1 and `E` the constructor
/// with the two control points as lengths.
fn nurbs(r: &mut Reader, ix: u32, unit: Option<&'static str>, end: (f64, f64), c1: (f64, f64), c2: (f64, f64)) -> Arc<Row> {
    let n = |v: f64| cells::number(v).text().to_owned();
    let text = format!("NURBS(1,3,1,1,{},{},0,1,{},{},0,1)", n(c1.0), n(c1.1), n(c2.0), n(c2.1));
    let mut e = r.forms.text_cell(&text, &text);
    e.unit = Some(Arc::from("NURBS"));
    row(
        ix,
        Some("NURBSTo"),
        vec![
            ("X", cells::length(end.0, unit)),
            ("Y", cells::length(end.1, unit)),
            ("A", cells::plain(0.0)),
            ("B", cells::plain(1.0)),
            ("C", cells::plain(0.0)),
            ("D", cells::plain(1.0)),
            ("E", e),
        ],
    )
}

/// A shape's `draw:glue-point` children as `Connection` rows: the row `IX` is the element's `draw:id`, its
/// position by percentage, by length from the centre (LibreOffice's own form), or by `draw:align`, and its escape direction. A point
/// whose id is 0 to 3 (the standard points'), has none or is past the rows a section holds, or that repeats an earlier element's, or
/// takes the id of one of the `listed` points the shape's own `draw:glue-points` give (rows 4 on), is not made a row (a warning): the rows of
/// a `Connection` section have one `IX` each.
///
/// **A frame's points are rows too** (a `draw:frame`, holding a text box, a picture or an object): a connector end glued to a glue point of a
/// shape follows that point when the shape moves, whatever kind of point it is, so a frame's `draw:glue-point` is a row, placed as a custom shape's is (`place`'s
/// [`Boxed::Frame`]: LibreOffice 26.8.2.2 ends a connector named to one there, turned 0 and 30 degrees, text frames and picture frames alike, every end within 0.001 cm), and
/// an end that names it is glued to it. **Whatever the order of the frame's children**: LibreOffice drops a frame's `draw:glue-point` that comes before the text box or the
/// picture (the standard puts it after them) and glues a connector that names one to the frame as a whole; here the order is not looked at, and the
/// point is a row. With no row, such an end would be whole-shape glue, which nothing moves with the frame (a move would leave it behind).
pub(crate) fn glue_points<'t>(
    r: &mut Reader,
    names: &mut Names<'t>,
    el: &'t diacraft_container::xml::El,
    size: (f64, f64),
    u: Units,
    listed: usize,
    place: Place,
) -> Result<Vec<Arc<Row>>, OdgError> {
    let mut found: Vec<(u32, Arc<Row>)> = Vec::new();
    let mut seen: HashSet<u32> = HashSet::new();
    for child in el.elements() {
        let mark = names.enter(child);
        if names.is(child, Ns::Draw, "glue-point") {
            let attrs = names.attrs(child);
            r.saw_attrs(attrs.len());
            if found.len() >= diacraft_doc::MAX_ROWS_PER_SECTION.saturating_sub(4) {
                names.leave(mark);
                return Err(OdgError::TooComplex { what: "glue points in one shape", max: diacraft_doc::MAX_ROWS_PER_SECTION as u64 });
            }
            match attrs.peek(Ns::Draw, "id").and_then(units::integer).and_then(|n| u32::try_from(n).ok()) {
                Some(id) if id >= 4 && (id as usize) < MOST_ID => {
                    if (id as usize) < 4usize.saturating_add(listed) {
                        r.warn("glue_point_id", || "a draw:glue-point has the id of a listed glue point; it is kept and makes no row".to_owned());
                    } else if seen.insert(id) {
                        let made = glue_point_row(r, &attrs, id, size, u, place)?;
                        found.push((id, made));
                    } else {
                        r.warn("glue_point_repeated", || "a draw:glue-point repeats an earlier one's id; it is kept and makes no row".to_owned());
                    }
                }
                _ => r.warn("glue_point_id", || {
                    "a draw:glue-point has no usable id (4 up to the rows a section holds); it is kept and makes no row".to_owned()
                }),
            }
        }
        names.leave(mark);
    }
    found.shared_sort_by_key(|(id, _)| *id);
    Ok(found.into_iter().map(|(_, row)| row).collect())
}

fn pos(text: Option<&str>) -> Option<Pos> {
    let text = text?;
    units::percent(text).map(Pos::Percent).or_else(|| units::length(text).map(Pos::Length))
}

/// The box on the page about the pin of the outline that `sections` draw (shares of the frame, y up, `geometry::path`'s and `geometry::poly`'s rows) on a shape of `size`
/// turned by `angle` and flipped by `flip`: the extremes along each page axis among the ends of the rows and the places where a curve turns back along that
/// axis, each a point of the outline as a sum of the shape's size. `None` for an outline with an elliptical arc (its extent is not worked out here: the shape keeps the
/// frame's reading) or with no row. The work is a few steps for each row, which the path's budget has already paid for.
pub(crate) fn outline_extent(sections: &[super::geometry::Section], angle: f64, flip: (bool, bool), size: (f64, f64)) -> Option<Extent> {
    use super::geometry::Row as G;
    let place = Place { angle, flip, boxed: Boxed::Own };
    let mut best: Option<[(f64, Linear); 4]> = None;
    for section in sections {
        let mut pen = (0.0, 0.0);
        for row in &section.rows {
            match *row {
                G::RelMoveTo(x, y) | G::RelLineTo(x, y) => {
                    points::take_point(place, flip, size, &mut best, (x, y));
                    pen = (x, y);
                }
                G::RelCubBezTo { x, y, a, b, c, d } => {
                    let pts = [pen, (a, b), (c, d), (x, y)];
                    let cubic = |t: f64| {
                        let u = 1.0 - t;
                        let k = [u * u * u, 3.0 * t * u * u, 3.0 * t * t * u, t * t * t];
                        (pts.iter().zip(k).map(|(p, k)| p.0 * k).sum::<f64>(), pts.iter().zip(k).map(|(p, k)| p.1 * k).sum::<f64>())
                    };
                    let v = pts.map(|p| points::values(place, flip, size, p));
                    for axis in [0usize, 1] {
                        let q = v.map(|p| if axis == 0 { p.0 } else { p.1 });
                        let (d0, d1, d2) = (q[1] - q[0], q[2] - q[1], q[3] - q[2]);
                        for t in quadratic_roots(d0 - 2.0 * d1 + d2, 2.0 * (d1 - d0), d0) {
                            points::take_point(place, flip, size, &mut best, cubic(t));
                        }
                    }
                    points::take_point(place, flip, size, &mut best, (x, y));
                    pen = (x, y);
                }
                G::RelQuadBezTo { x, y, a, b } => {
                    let pts = [pen, (a, b), (x, y)];
                    let quad = |t: f64| {
                        let u = 1.0 - t;
                        let k = [u * u, 2.0 * t * u, t * t];
                        (pts.iter().zip(k).map(|(p, k)| p.0 * k).sum::<f64>(), pts.iter().zip(k).map(|(p, k)| p.1 * k).sum::<f64>())
                    };
                    let v = pts.map(|p| points::values(place, flip, size, p));
                    for axis in [0usize, 1] {
                        let q = v.map(|p| if axis == 0 { p.0 } else { p.1 });
                        let den = q[0] - 2.0 * q[1] + q[2];
                        if den != 0.0 {
                            let t = (q[0] - q[1]) / den;
                            if t > 0.0 && t < 1.0 {
                                points::take_point(place, flip, size, &mut best, quad(t));
                            }
                        }
                    }
                    points::take_point(place, flip, size, &mut best, (x, y));
                    pen = (x, y);
                }
                G::RelEllipticalArcTo { .. } => return None,
            }
        }
    }
    let [left, right, bottom, top] = best?;
    Some(Extent { left: left.1, right: right.1, bottom: bottom.1, top: top.1 })
}

/// The roots in (0, 1) of `a t² + b t + c` (a linear one when `a` is 0), at most two.
fn quadratic_roots(a: f64, b: f64, c: f64) -> Vec<f64> {
    let inside = |t: f64| t.is_finite() && t > 0.0 && t < 1.0;
    if a.abs() < 1e-15 {
        if b == 0.0 {
            return Vec::new();
        }
        return [-c / b].into_iter().filter(|t| inside(*t)).collect();
    }
    let disc = b * b - 4.0 * a * c;
    if disc.is_nan() || disc < 0.0 {
        return Vec::new();
    }
    let r = disc.sqrt();
    [(-b + r) / (2.0 * a), (-b - r) / (2.0 * a)].into_iter().filter(|t| inside(*t)).collect()
}

/// The four standard `Connection` rows of a shape whose glue points LibreOffice puts on the box of its outline (`Boxed::Outline`) when that box is not the square frame's
/// in the order (top, left, bottom, right: ODF ids 0, 3, 2, 1), each at the middle of a side of the box on the page and leaving it outwards on the page,
/// taken back through the shape's turn and flips; `X` and `Y` sums of the shape's size. `None` for any other shape, whose rows are those of R15.
pub(crate) fn outline_standard_rows(forms: &mut Forms, place: Place, size: (f64, f64), u: Units) -> Option<Section> {
    if !matches!(place.boxed, Boxed::Outline(_)) || place.is_own() {
        return None;
    }
    let e = place.extent(size);
    let sides = [
        ((e.mid_x(), e.top), (0.0, 1.0)),
        ((e.left, e.mid_y()), (-1.0, 0.0)),
        ((e.mid_x(), e.bottom), (0.0, -1.0)),
        ((e.right, e.mid_y()), (1.0, 0.0)),
    ];
    let mut section = Section::new("Connection", None);
    for (ix, ((x, y), dir)) in sides.into_iter().enumerate() {
        let (lx, ly) = place.local(x, y);
        let (dx, dy) = place.local_direction(dir);
        section.rows.push(row(
            u32::try_from(ix).unwrap_or(u32::MAX),
            None,
            vec![
                ("X", lx.cell(forms, size, u.width)),
                ("Y", ly.cell(forms, size, u.height)),
                ("DirX", cells::plain(dx)),
                ("DirY", cells::plain(dy)),
                ("Type", cells::plain(0.0)),
            ],
        ));
    }
    Some(section)
}

/// Where a `draw:glue-point` given as lengths is in the shape's own frame, for a shape whose frame is turned or flipped on the page or whose box is not its frame
/// (`place`, [`Place`]): `xy` the two lengths (inches), `align` the sides of `draw:align` (`None` for LibreOffice's own form, shares of the box from its centre in hundredths
/// of a millimetre per hundredth of a percent). Gives the row's `X` and `Y` as sums of the shape's size, measured from its frame's bottom left (y up).
fn placed(place: Place, size: (f64, f64), xy: (f64, f64), align: Option<(Side, Side)>) -> (Linear, Linear) {
    let e = place.extent(size);
    let (bw, bh) = (e.right.plus(e.left.times(-1.0)), e.top.plus(e.bottom.times(-1.0)));
    let along_x = |side: &Side| match side {
        Side::Start => e.left,
        Side::Middle => e.mid_x(),
        Side::End => e.right,
    };
    // `draw:align`'s top is the box's top, which is up the page.
    let along_y = |side: &Side| match side {
        Side::Start => e.top,
        Side::Middle => e.mid_y(),
        Side::End => e.bottom,
    };
    // The point about the pin on the page, x right and y up.
    let (ox, oy) = match align {
        None => (e.mid_x().plus(bw.times(xy.0 / 10_000.0)), e.mid_y().plus(bh.times(-xy.1 / 10_000.0))),
        Some((ax, ay)) => (along_x(&ax).plus(Linear { c: xy.0, ..Linear::ZERO }), along_y(&ay).plus(Linear { c: -xy.1, ..Linear::ZERO })),
    };
    place.local(ox, oy)
}

/// The row of one `draw:glue-point`.
fn glue_point_row(r: &mut Reader, attrs: &Attrs<'_>, id: u32, size: (f64, f64), u: Units, place: Place) -> Result<Arc<Row>, OdgError> {
    let (w, h) = size;
    let n = |v: f64| cells::number(v).text().to_owned();
    let (px, py) = (pos(attrs.peek(Ns::Svg, "x")), pos(attrs.peek(Ns::Svg, "y")));
    let align = attrs.peek(Ns::Draw, "align");
    let mut cells_out: Vec<(&'static str, Cell)> = Vec::new();
    match (px, py, align) {
        // A length on a shape turned or flipped on the page, or on one whose outline's box is not its frame: in the page's axes, from the shape's box ([`Place`]).
        (Some(Pos::Length(x)), Some(Pos::Length(y)), align) if !place.is_own() => {
            let (xy, sides) = match align {
                None => ((x.inches * HUNDREDTHS_PER_INCH, y.inches * HUNDREDTHS_PER_INCH), None),
                Some(word) => ((x.inches, y.inches), Some(aligned(word))),
            };
            let (gx, gy) = placed(place, size, xy, sides);
            cells_out.push(("X", gx.cell(&mut r.forms, size, u.width)));
            cells_out.push(("Y", gy.cell(&mut r.forms, size, u.height)));
        }
        (Some(Pos::Percent(x)), Some(Pos::Percent(y)), _) => {
            cells_out.push(("X", r.forms.cell(&format!("Width*(0.5+{}/100)", n(x)), w * (0.5 + x / 100.0), u.width)));
            cells_out.push(("Y", r.forms.cell(&format!("Height*(0.5-{}/100)", n(y)), h * (0.5 - y / 100.0), u.height)));
        }
        (Some(Pos::Length(x)), Some(Pos::Length(y)), None) => {
            // LibreOffice's own form: the length in hundredths of a millimetre is the share in hundredths of a percent, in any unit.
            let (lx, ly) = (x.inches * HUNDREDTHS_PER_INCH, y.inches * HUNDREDTHS_PER_INCH);
            cells_out.push(("X", r.forms.cell(&format!("Width*(0.5+{}/10000)", n(lx)), w * (0.5 + lx / 10_000.0), u.width)));
            cells_out.push(("Y", r.forms.cell(&format!("Height*(0.5-{}/10000)", n(ly)), h * (0.5 - ly / 10_000.0), u.height)));
        }
        (Some(Pos::Length(x)), Some(Pos::Length(y)), Some(align)) => {
            let (ax, ay) = aligned(align);
            let (dx, dy) = (x.inches, y.inches);
            let unit_text = |v: f64| format!("{} in", n(v));
            let x_cell = match ax {
                Side::Start => cells::length(dx, x.unit.word()),
                Side::Middle => r.forms.cell(&format!("Width*0.5+{}", unit_text(dx)), w * 0.5 + dx, u.width),
                Side::End => r.forms.cell(&format!("Width+{}", unit_text(dx)), w + dx, u.width),
            };
            let y_cell = match ay {
                Side::Start => r.forms.cell(&format!("Height-{}", unit_text(dy)), h - dy, u.height),
                Side::Middle => r.forms.cell(&format!("Height*0.5-{}", unit_text(dy)), h * 0.5 - dy, u.height),
                Side::End => cells::length(-dy, y.unit.word()),
            };
            cells_out.push(("X", x_cell));
            cells_out.push(("Y", y_cell));
        }
        _ => {
            r.warn("glue_point_position", || "a draw:glue-point's position cannot be read; it is placed at the centre".to_owned());
            cells_out.push(("X", r.forms.cell("Width*0.5", w * 0.5, u.width)));
            cells_out.push(("Y", r.forms.cell("Height*0.5", h * 0.5, u.height)));
        }
    }
    if let Some((dx, dy)) = points::glue_direction(attrs, place) {
        cells_out.push(("DirX", cells::plain(dx)));
        cells_out.push(("DirY", cells::plain(dy)));
    }
    r.take_items(cost::ROW)?;
    r.take_cells(cells_out.len())?;
    let mut made = row(id, None, cells_out);
    points::hold_glue_point(r, attrs, &mut made)?;
    Ok(made)
}

/// The rows of a sheet's `Connection` section that a `draw:glue-point` of the markup made, each with the element held beside it (Glue), as the markup gave them: what
/// [`restore_held_glue`] gives back to the rows DiaCraft's data carried in their place.
pub(crate) fn markup_glue_rows(sheet: &diacraft_doc::Sheet) -> Vec<Arc<Row>> {
    let glue = |row: &Arc<Row>| row.ext.get().and_then(|e| e.odf.held.as_ref()).is_some_and(|h| h.group == diacraft_doc::HeldGroup::Glue);
    sheet
        .sections
        .iter()
        .filter(|s| s.name.as_str() == "Connection" && s.ix.is_none())
        .flat_map(|s| s.rows.iter())
        .filter(|row| glue(row))
        .cloned()
        .collect()
}

/// **A `Connection` row DiaCraft's data carried keeps the element of the glue point it is**. A shape whose rows the writer could not say by the markup alone carries its
/// whole `Connection` section in the shape's style (a custom shape whose geometry lists glue points of its own, beside a `draw:glue-point` child of its own, carries both: the model's rows 4 on
/// are the geometry's, and the writer cannot tell by the markup that they are unchanged), and the section replaces the one the markup gave, so the rows read from it lose the element each
/// `draw:glue-point` is held by. The element is still in the file, and the row is what the element gives: **a carried row with the `IX` of one of the `markup` rows and the cells whose stamp the
/// markup row's element holds is that glue point**, and is given its element again, as it was held. A row whose cells changed since the markup gave it (a point moved in DiaCraft's session)
/// has another stamp, and is left as it is. Each is charged before it is given, as the held element of a row the reader makes is.
pub(crate) fn restore_held_glue(r: &mut Reader, sheet: &mut diacraft_doc::Sheet, markup: &[Arc<Row>]) -> Result<(), OdgError> {
    if markup.is_empty() {
        return Ok(());
    }
    let by_ix: HashMap<u32, &diacraft_doc::Held> = markup.iter().filter_map(|row| Some((row.ix?, row.ext.get()?.odf.held.as_ref()?))).collect();
    let Some(section) = sheet.sections.iter_mut().find(|s| s.name.as_str() == "Connection" && s.ix.is_none()) else { return Ok(()) };
    let wanted: Vec<(usize, diacraft_doc::Held)> = section
        .rows
        .iter()
        .enumerate()
        .filter_map(|(at, row)| {
            let held = by_ix.get(&row.ix?)?;
            let free = row.ext.get().is_none_or(|e| e.odf.held.is_none());
            (free && held.stamp == Some(diacraft_doc::stamp_row(row))).then(|| (at, (*held).clone()))
        })
        .collect();
    if wanted.is_empty() {
        return Ok(());
    }
    let section = Arc::make_mut(section);
    for (at, held) in wanted {
        let (items, bytes) = held.attrs.iter().fold((0usize, 0usize), |(i, b), (k, v)| (i.saturating_add(2), b.saturating_add(k.len() + v.len())));
        r.take_items(cost::EXT_ROW.saturating_add(items))?;
        r.take_bytes(bytes)?;
        if let Some(row) = section.rows.get_mut(at) {
            Arc::make_mut(row).ext.make_mut().odf.held = Some(held);
        }
    }
    Ok(())
}

/// The sides `draw:align` names: along x (left, centre, right) and along y (top, centre, bottom).
fn aligned(word: &str) -> (Side, Side) {
    let x = if word.contains("left") {
        Side::Start
    } else if word.contains("right") {
        Side::End
    } else {
        Side::Middle
    };
    let y = if word.contains("top") {
        Side::Start
    } else if word.contains("bottom") {
        Side::End
    } else {
        Side::Middle
    };
    (x, y)
}

#[cfg(test)]
#[path = "../../../../../unit-tests/crates/odg/src/read/elements/connectors/tests.rs"]
mod tests;

#[cfg(kani)]
#[path = "../../../../../kani-tests/crates/odg/src/read/elements/connectors/kani_proofs.rs"]
mod kani_proofs;
