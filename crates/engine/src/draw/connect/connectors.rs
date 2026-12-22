//! Connectors: one-dimensional shapes glued at their ends, with a right-angle route (`docs/commands/connectors.md`, "What a connector holds" and
//! "Glue").
//!
//! A connector made here has no master and the cells the specification prints for a new one,
//! with `ObjType` 2 and `GlueType` 2 of its own. Its begin is at (0, `LocPinY`) of its own frame and its end
//! at (`Width`, `LocPinY`); a point of the page reaches the frame by [`Pose::down`]. An end glued to a point holds `PAR(PNT(...))` in both its cells
//! and has a `Connect` row; one glued to a shape with no point is glued to the whole of it
//! ([`EndGlue::Whole`]; `walkglue.rs`; `glue.rs`). The route is `Geometry` rows of constants, worked out by
//! [`plan_route`] and written by [`write_planned`] after each recalculation; a connector of a file, with no `User.DiaCraftRoute`, is routed again
//! only when a command moves a glued end and its route is not fixed.

mod end_glue;
mod planned;
mod which;

pub use end_glue::EndGlue;
pub use which::Which;

pub(crate) use planned::Planned;
use std::collections::{BTreeSet, HashMap, HashSet};
use std::sync::Arc;

use diacraft_doc::{
    Cell, CellAddr, CellEdit, CellName, CellWrite, Connect, Connects, Document, Links, Owner, Row, RowKey, Rows, Section, SectionKey, Shape,
    ShapeRef, ShapeType, SheetRef, Value, WriteOrigin,
};
use diacraft_geom::GeomRow;

use crate::draw::read::{GluedPoints, Pose, Reader};
use crate::draw::reroute::{MAX_CROSSING_POINT_ROWS, MAX_CROSSING_ROWS, Reroute, ToRoute};
use crate::draw::route::{Axis, Dir, P, Turn, distance_squared, zleg_end};
use crate::draw::route_clear;
use crate::draw::rows;
use crate::draw::rows::cubic;
use crate::draw::settle::{has_error, settle};
use crate::draw::shapes::page_stats;
use crate::draw::style::{self, PathStyle};
use crate::draw::{Problem, checked, page_mut, require_page, require_shape, shape_mut, write_cells};
use crate::stencil::number_text;

/// How many connection points of a shape are looked at when a connector picks the nearest.
const MAX_CANDIDATES: usize = 256;

/// The `ToPart` of a connection point's row: 100 plus its `IX`.
pub(in crate::draw) const TO_PART_BASE: u32 = 100;

/// The cells a moved frame writes ([`frame_writes`]).
const FRAME_CELLS: [&str; 9] = ["BeginX", "BeginY", "EndX", "EndY", "PinX", "PinY", "Width", "LocPinX", "Angle"];

/// Where one end of a connector goes.
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum End {
    /// Glued to a shape: at the connection point with this `IX`, or at the one nearest the other end when there is none given; a shape with no connection point is glued to as a whole
    /// And a `point` named on it is refused.
    Shape { id: u32, point: Option<u32> },
    /// Free, at this place on the page.
    Point { x: f64, y: f64 },
    /// Glued to a one-dimensional shape (a connector or a line) at the point of its path nearest this place on the page, by point glue to the connection point it has there or one added
    /// for the end (`connector_glue.rs`).
    Along { id: u32, x: f64, y: f64 },
}

/// What an edit of a connector made: its `ID`, and where each end is glued, if it is.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ConnectorInfo {
    pub id: u32,
    pub begin: Option<EndGlue>,
    pub end: Option<EndGlue>,
}

/// An end worked out: where it is, and what it is glued to.
#[derive(Debug, Clone, Copy, PartialEq)]
struct Anchor {
    glue: Option<EndGlue>,
    at: P,
    /// The way a connector leaves it, snapped to an axis (its side of the shape).
    side: Option<Dir>,
    /// Whether a connector other than the one being made already holds this connection point.
    taken: bool,
    /// An end let go on a connector or a line at a place that has no connection point yet: where the row that is added for it goes, in the frame of the shape. The
    /// glue's index is not known until the row is added ([`with_row`]).
    new_row: Option<P>,
}

/// An end of a connector an importer makes: what it is glued to, and where it is on the page.
#[derive(Debug, Clone, Copy, PartialEq)]
pub(crate) struct ImportedEnd {
    pub(crate) glue: EndGlue,
    pub(crate) at: P,
}

/// What [`reglue_all`] did: how many connectors were glued again, and how many were left as they are because a shape they go to has no connection points to glue to, its layers allow
/// no glue, or its points are past what the call reads.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub(in crate::draw) struct Reglued {
    pub glued: usize,
    pub skipped: usize,
}

/// A connector to glue again by [`reglue_all`]: where it is, and the shapes its begin and its end go to.
pub(in crate::draw) struct Reglue {
    pub id: u32,
    pub at: ShapeRef,
    pub from: u32,
    pub to: u32,
    /// The side of the begin's shape the connector leaves by, and of the end's shape it comes in by, when the layout says so (an org chart's: out of the manager along the flow, into the
    /// report from the side it is set off). Taken only if both shapes have a connection point facing that way: else the pair is the nearest.
    pub sides: Option<(Dir, Dir)>,
}

/// The points of the connection points that connectors hold, kept so that taking one connector's points and giving it others touches only its own (at most two) and not every shape's:
/// how many connectors hold each point of each shape, and which points each connector holds. Built by one pass over the page's `Connect` rows.
#[derive(Default)]
struct Held {
    count: HashMap<(u32, u32), u32>,
    by_connector: HashMap<u32, Vec<(u32, u32)>>,
}

/// What a route needs to know of one end of a connector: the way it leaves, whether it is glued to a point that faces no way and stands on
/// its shape's box, and the box of the shape it is glued to (in the frame of the connector's parent, where the end cells are).
pub(in crate::draw) struct EndFacts {
    pub(in crate::draw) dir: Option<Dir>,
    pub(in crate::draw) outline_point: bool,
    pub(in crate::draw) quad: Option<route_clear::Quad>,
    /// The end is glued to the whole of its shape (`ToPart` 3): a way past other shapes may leave from the middle of any side of the shape's box (item 5).
    pub(in crate::draw) whole: bool,
}

/// A route written: its points on the page, and the pose of the connector that carries it.
pub(crate) struct Routed {
    pub points: Vec<P>,
    pub pose: Pose,
    /// Whether the connector is one DiaCraft made (it has `User.DiaCraftRoute`), as against one a file holds.
    pub ours: bool,
}

/// A connector [`reglue_all`] chose points for: the new anchor of its begin and of its end (`None` leaves an end as it is: a layout glues both), and whether its route was edited by hand.
type Chosen<'a> = (&'a Reglue, [Option<Anchor>; 2], bool);

impl Held {
    fn of_rows(doc: &Document, page: u32) -> Held {
        let mut held = Held::default();
        if let Some(p) = doc.page(page) {
            for c in p.connects.iter() {
                if let Some(index) = c.to_part.and_then(|part| part.checked_sub(TO_PART_BASE)) {
                    held.add(c.from_sheet, c.to_sheet, index);
                }
            }
        }
        held
    }

    fn add(&mut self, connector: u32, shape: u32, index: u32) {
        *self.count.entry((shape, index)).or_insert(0) += 1;
        self.by_connector.entry(connector).or_default().push((shape, index));
    }

    /// Takes every point `connector` holds off.
    fn release(&mut self, connector: u32) {
        for key in self.by_connector.remove(&connector).unwrap_or_default() {
            if let Some(n) = self.count.get_mut(&key) {
                *n = n.saturating_sub(1);
            }
        }
    }

    /// Whether a connector other than `connector` holds point `index` of `shape`.
    fn held_by_another(&self, shape: u32, index: u32, connector: u32) -> bool {
        let own = self.by_connector.get(&connector).map_or(0, |held| held.iter().filter(|key| **key == (shape, index)).count());
        self.count.get(&(shape, index)).is_some_and(|n| (*n as usize) > own)
    }
}

/// The connection points of shape `id` that a connector other than `except` is glued to.
fn taken_points(doc: &Document, page: u32, id: u32, except: Option<u32>) -> HashSet<u32> {
    let Some(p) = doc.page(page) else { return HashSet::new() };
    p.connects.iter().filter(|c| c.to_sheet == id && Some(c.from_sheet) != except).filter_map(|c| c.to_part?.checked_sub(TO_PART_BASE)).collect()
}

/// The places an end can be: one for a free end or a named point, all the points of a shape otherwise, and for a shape that has none the one place on its box that is the whole
/// of it ([`whole_anchor`]). `except` is the connector being moved, whose own place does not count as taken. `other` is the connector's other end, which a place on a box faces.
fn candidates(reader: &Reader<'_>, page: u32, end: &End, except: Option<u32>, other: &End) -> Result<Vec<Anchor>, Problem> {
    match *end {
        End::Point { x, y } => Ok(vec![Anchor { glue: None, at: (checked("x", x)?, checked("y", y)?), side: None, taken: false, new_row: None }]),
        End::Shape { id, point } => {
            let at = reader.find(page, id).ok_or_else(|| Problem::bad(format!("page {page} has no shape {id}")))?;
            let taken = taken_points(reader.doc(), page, id, except);
            shape_anchors(reader, page, (id, &at), &taken, point, other, except)
        }
        End::Along { id, x, y } => {
            let at = reader.find(page, id).ok_or_else(|| Problem::bad(format!("page {page} has no shape {id}")))?;
            // A shape whose layers allow no glue is glued to by no new end, a place on it too.
            if let Some(layer) = crate::draw::layers::glue_barred(reader.worked(), page, &at) {
                return Err(Problem::bad(crate::draw::layers::glue_words(id, &layer)));
            }
            along_anchors(reader, page, (id, &at), Some((checked("x", x)?, checked("y", y)?)), except)
        }
    }
}

/// The one anchor of a place on the connector or line `shape.0` (at `shape.1`), nearest `toward` on its path: the connection point it has there, or the row to be added for it
/// ([`crate::draw::connector_glue::spot`]).
fn along_anchors(reader: &Reader<'_>, page: u32, shape: (u32, &ShapeRef), toward: Option<P>, except: Option<u32>) -> Result<Vec<Anchor>, Problem> {
    let (id, at) = shape;
    let spot = crate::draw::connector_glue::spot(reader, page, id, at, toward, except)?;
    // The index of a row that is not there yet is made when it is added ([`with_row`]).
    let index = spot.index.unwrap_or(u32::MAX);
    Ok(vec![Anchor {
        glue: Some(EndGlue::Point { shape: id, index }),
        at: spot.at,
        side: None,
        taken: false,
        new_row: spot.index.is_none().then_some(spot.local),
    }])
}

/// The anchor with its row added, when it is for a place that had none ([`Anchor::new_row`]): the row is appended to the shape's own `Connection` section (or an old one within a millionth
/// of an inch is taken) and the glue names it.
fn with_row(doc: &mut Document, page: u32, anchor: Anchor) -> Result<Anchor, Problem> {
    let (Some(local), Some(EndGlue::Point { shape, .. })) = (anchor.new_row, anchor.glue) else { return Ok(anchor) };
    let index = crate::draw::connector_glue::point_at(doc, page, shape, anchor.at, local)?;
    Ok(Anchor { glue: Some(EndGlue::Point { shape, index }), new_row: None, ..anchor })
}

/// A place to face for the end of a shape that has no connection point: where the connector's other end is when it is free, the middle of the other shape's box otherwise
/// (the pair: the outline point nearest the middle of the other shape's box). `None` for a shape that is not there or has no box.
fn aim(reader: &Reader<'_>, page: u32, other: &End) -> Option<P> {
    let place = match *other {
        End::Point { x, y } => (x, y),
        End::Shape { id, .. } => {
            let corners = reader.corners(&reader.find(page, id)?);
            ((corners[0].0 + corners[2].0) / 2.0, (corners[0].1 + corners[2].1) / 2.0)
        }
        End::Along { x, y, .. } => (x, y),
    };
    (place.0.is_finite() && place.1.is_finite()).then_some(place)
}

/// The end glued to the whole of shape `id`, which has no connection point: the point of the outline the shape draws nearest what the end faces (`aim`), or
/// nearest its own middle when there is nothing to face. This is the place the end is made at; the engine puts it again where the placing rule of its connector says once the connector is
/// there (`glue::place_new_ends`) and whenever the shape changes. The way a route leaves it is the normal of the side of the shape's box that place is nearest.
fn whole_anchor(reader: &Reader<'_>, id: u32, at: &ShapeRef, aim: Option<P>) -> Result<Anchor, Problem> {
    let corners = reader.corners(at);
    let middle = ((corners[0].0 + corners[2].0) / 2.0, (corners[0].1 + corners[2].1) / 2.0);
    let toward = aim.unwrap_or(middle);
    let no_box = || Problem::failed(format!("shape {id} has no box to glue to"));
    let (place, out) = crate::draw::glue::whole_place(reader, at, toward).ok_or_else(no_box)?;
    if !(place.0.is_finite() && place.1.is_finite()) {
        return Err(no_box());
    }
    Ok(Anchor { glue: Some(EndGlue::Whole { shape: id }), at: place, side: Dir::from_vector(out.0, out.1), taken: false, new_row: None })
}

/// The anchors of the connection points of shape `shape.0`, which is at `shape.1`: all of them, or the one `point` names. `taken` are the points other connectors hold. A shape that
/// has no connection point is glued to as a whole (`ToPart` 3, [`whole_anchor`]), facing `other`, unless a point was named: no point is then glued to, in words.
fn shape_anchors(
    reader: &Reader<'_>,
    page: u32,
    shape: (u32, &ShapeRef),
    taken: &HashSet<u32>,
    point: Option<u32>,
    other: &End,
    except: Option<u32>,
) -> Result<Vec<Anchor>, Problem> {
    let (id, at) = shape;
    // A shape whose layers allow no glue is glued to by no new end: refused in words, whatever else the end asks.
    if let Some(layer) = crate::draw::layers::glue_barred(reader.worked(), page, at) {
        return Err(Problem::bad(crate::draw::layers::glue_words(id, &layer)));
    }
    let points = reader.connection_points(at);
    if points.is_empty() {
        if let Some(wanted) = point {
            return Err(Problem::bad(format!("shape {id} has no connection point {wanted}")));
        }
        // A connector or a line has no box to glue to as a whole, and glue to the whole of one is never made: the end is glued at the point of its path nearest what
        // it faces, a point added there.
        if reader.is_one_d(&diacraft_doc::SheetRef::Shape(at.clone())) {
            return along_anchors(reader, page, (id, at), aim(reader, page, other), except);
        }
        return Ok(vec![whole_anchor(reader, id, at, aim(reader, page, other))?]);
    }
    let anchor = |p: &crate::draw::read::ConnectionPoint| Anchor {
        glue: Some(EndGlue::Point { shape: id, index: p.index }),
        at: (p.x, p.y),
        side: Dir::from_vector(p.dir_x, p.dir_y),
        taken: taken.contains(&p.index),
        new_row: None,
    };
    match point {
        None => Ok(points.iter().take(MAX_CANDIDATES).map(anchor).collect()),
        Some(wanted) => points
            .iter()
            .find(|p| p.index == wanted)
            .map(|p| vec![anchor(p)])
            .ok_or_else(|| Problem::bad(format!("shape {id} has no connection point {wanted}"))),
    }
}

/// The nearest pair, one from each list: the first of equals. Two ends on one shape do not take the same point while there is a choice.
fn nearest_pair(a: &[Anchor], b: &[Anchor]) -> Option<(Anchor, Anchor)> {
    let mut best: Option<(f64, Anchor, Anchor)> = None;
    for pa in a {
        for pb in b {
            if pa.glue.is_some() && pa.glue == pb.glue && (a.len() > 1 || b.len() > 1) {
                continue;
            }
            let d = distance_squared(pa.at, pb.at);
            if best.is_none_or(|(least, _, _)| d < least) {
                best = Some((d, *pa, *pb));
            }
        }
    }
    best.map(|(_, x, y)| (x, y))
}

/// Our rule: a connection point that another connector already holds, picked as the nearest for an end whose point
/// was not named, is given up for the free point of `among` on the same side of the shape (the same way out) that is nearest `toward`, when there
/// is one: two connectors between the same shapes then leave by different points, side by side, and do not run on top of each other. With none
/// free on that side the nearest stays, shared; a point that was named is always the point.
fn spread(chosen: Anchor, among: &[Anchor], automatic: bool, toward: P) -> Anchor {
    if !automatic || !chosen.taken {
        return chosen;
    }
    let Some(side) = chosen.side else { return chosen };
    let mut best: Option<(f64, Anchor)> = None;
    for a in among.iter().filter(|a| !a.taken && a.side == Some(side)) {
        let d = distance_squared(a.at, toward);
        if best.is_none_or(|(least, _)| d < least) {
            best = Some((d, *a));
        }
    }
    best.map_or(chosen, |(_, a)| a)
}

/// Whether an end names a shape and not a connection point of it.
fn is_automatic(end: &End) -> bool {
    matches!(end, End::Shape { point: None, .. })
}

/// The formula both cells of an end glued to point `index` of shape `target` hold.
fn glue_formula(target: u32, index: u32) -> String {
    let n = u64::from(index) + 1;
    format!("PAR(PNT(Sheet.{target}!Connections.X{n},Sheet.{target}!Connections.Y{n}))")
}

pub(in crate::draw) fn length(n: f64) -> Cell {
    Cell::constant(Value::from_text(&number_text(n))).with_unit("IN")
}

fn formula_cell(formula: &str, value: f64) -> Cell {
    Cell::with_formula(formula, Some(Value::from_text(&number_text(value)))).with_unit("IN")
}

/// A length of the frame or of the text block worked out from the connector's ends, with the result its formula gives, every digit kept: the ends keep every digit, and so does a length
/// worked out from them. A recalculation writes a result only where it differs from the cached value by more than the tolerance of a comparison, so a length cached to nine places of a
/// drawing inch stayed so: on a page drawn 20 to 1 (1:0.05), where that rounding is twenty times as long on paper, a Dynamic connector's frame was 2.4 billionths of an
/// inch short on paper, past the billionth a length on paper may differ by.
fn exact_formula_cell(formula: &str, value: f64) -> Cell {
    let value = if value == 0.0 { 0.0 } else { value };
    Cell::with_formula(formula, Some(Value::from_number(value).unwrap_or_else(|| Value::from_text("0")))).with_unit("IN")
}

/// The two cells of the end `which`: the glue formula in both if glued to a point; for an end glued to the whole of a shape the `_WALKGLUE` formula of the end with the place the engine
/// put it at as its result (`walkglue.rs`: the application drops the glue of an end whose cells hold no glue formula); the place as constants, with all its digits, if the end
/// is free.
fn end_cells(which: Which, anchor: &Anchor) -> (Cell, Cell) {
    match anchor.glue {
        Some(EndGlue::Point { shape, index }) => {
            let formula = glue_formula(shape, index);
            (formula_cell(&formula, anchor.at.0), formula_cell(&formula, anchor.at.1))
        }
        Some(EndGlue::Whole { .. }) => (crate::draw::walkglue::end_cell(which, anchor.at.0), crate::draw::walkglue::end_cell(which, anchor.at.1)),
        // A free end keeps every digit of the place given: nine places moved a link's ends, and so its length, by up to a billionth of an inch, which a drawing scale beyond eight shows.
        None => (crate::draw::drop_scale::exact_length(anchor.at.0), crate::draw::drop_scale::exact_length(anchor.at.1)),
    }
}

fn put(cells: &mut std::collections::BTreeMap<CellName, Cell>, name: &str, cell: Cell) {
    cells.insert(CellName::new(name), cell);
}

/// The cells that put a connector's frame between its ends (the formulas the specification prints as the ones written on creation),
/// each with the result it has for ends at `begin` and `end` on the page. A connector that was made here has them; Change Shape gives them to a
/// connector that inherited them, so that its frame does not depend on the master it is swapped for (`change.rs`). The open of a draw.io arrow whose master is a line gives them to the
/// instance (`drawiofile/library.rs`).
pub(crate) fn frame_cells(begin: P, end: P) -> [(&'static str, Cell); 7] {
    let mid = ((begin.0 + end.0) / 2.0, (begin.1 + end.1) / 2.0);
    let width = distance_squared(begin, end).sqrt();
    let angle = (end.1 - begin.1).atan2(end.0 - begin.0);
    [
        ("PinX", formula_cell("(BeginX+EndX)/2", mid.0)),
        ("PinY", formula_cell("(BeginY+EndY)/2", mid.1)),
        ("Width", exact_formula_cell("SQRT((EndX-BeginX)^2+(EndY-BeginY)^2)", width)),
        ("Height", length(0.0)),
        ("LocPinX", exact_formula_cell("Width*0.5", width / 2.0)),
        ("LocPinY", formula_cell("Height*0.5", 0.0)),
        ("Angle", Cell::with_formula("ATAN2(EndY-BeginY,EndX-BeginX)", Some(Value::from_text(&number_text(angle))))),
    ]
}

/// A new connector between two anchors, with the route for them.
fn connector_shape(id: u32, begin: &Anchor, end: &Anchor) -> Shape {
    let mut sheet = diacraft_doc::Sheet { links: Links { line: Some(0), fill: Some(0), text: Some(0) }, ..diacraft_doc::Sheet::default() };
    let cells = &mut sheet.cells;
    let (bx, by) = end_cells(Which::Begin, begin);
    let (ex, ey) = end_cells(Which::End, end);
    put(cells, "BeginX", bx);
    put(cells, "BeginY", by);
    put(cells, "EndX", ex);
    put(cells, "EndY", ey);
    // The trigger of an end glued to the whole of a shape names the shape: the application keeps the glue of such an end only with it.
    for (which, anchor) in [(Which::Begin, begin), (Which::End, end)] {
        if let Some(EndGlue::Whole { shape }) = anchor.glue {
            put(cells, crate::draw::walkglue::trigger_name(which), crate::draw::walkglue::trigger_cell(shape));
        }
    }
    let width = distance_squared(begin.at, end.at).sqrt();
    for (name, cell) in frame_cells(begin.at, end.at) {
        put(cells, name, cell);
    }
    // The label sits at the middle of the connector (the formulas).
    put(cells, "TxtPinX", exact_formula_cell("Width*0.5", width / 2.0));
    put(cells, "TxtPinY", formula_cell("Height*0.5", 0.0));
    put(cells, "TxtLocPinX", exact_formula_cell("TxtWidth*0.5", width / 2.0));
    put(cells, "TxtLocPinY", formula_cell("TxtHeight*0.5", 0.0));
    put(cells, "TxtWidth", exact_formula_cell("Width*1", width));
    put(cells, "TxtHeight", formula_cell("Height*1", 0.0));
    // A solid arrowhead at the end (line end 4 of the numbered set) and nothing at the begin.
    put(cells, "EndArrow", Cell::constant(Value::from_text("4")));
    // **No Fill** (ours): the inside of a hollow line end takes the shape's fill, and a connector that DiaCraft makes is see-through until a
    // person picks a fill colour. The cell is the shape's own, so that the root style's solid white (which shapes need) and a theme's connector fill are left as they are. A one-dimensional master
    // carries the same cell (`ConnectorLook`), and its instance inherits it (`drop_connector` takes this one out).
    put(cells, "FillPattern", Cell::constant(Value::from_text("0")));
    // **A connector the VSDX application routes** (`routable.rs`): `ObjType` 2, the routable flag that makes a one-dimensional shape a connector to it,
    // and `GlueType` 2, dynamic glue allowed. Without them the application left the route as it was when a shape it was glued to moved.
    for (name, cell) in crate::draw::routable::new_cells() {
        put(cells, name, cell);
    }
    // **A connector DiaCraft makes may be split** by a shape dropped on it: its own `ShapeSplittable` 1, as a
    // connector master holds it, so that a drawing saved from DiaCraft splits wherever it is opened (`connector_split.rs`).
    put(cells, "ShapeSplittable", Cell::constant(Value::from_text("1")));
    // The marker of a route that is ours to rewrite.
    let mut user = Section::new("User", None);
    let mut marker = Row { name: Some(Arc::from("DiaCraftRoute")), ..Row::default() };
    put(&mut marker.cells, "Value", Cell::constant(Value::from_text("1")));
    user.rows.push(Arc::new(marker));
    sheet.sections.push(Arc::new(user));
    let mut geometry = Section::new("Geometry", Some(0));
    route_flags(&mut geometry);
    sheet.sections.push(Arc::new(geometry));
    let name: Arc<str> = Arc::from(format!("Connector.{id}"));
    Shape { name: Some(Arc::clone(&name)), name_u: Some(name), kind: ShapeType::Shape, sheet: Arc::new(sheet), ..Shape::new(id) }
}

/// The `Connect` row of the end `which` of connector `from`, glued as `glue` says: a point has `ToCell` `Connections.X<n>` and `ToPart` 100 plus its `IX`; the whole of a shape has
/// `ToCell` `PinX` and `ToPart` 3, as a file's does.
fn connect_row(from: u32, which: Which, glue: EndGlue) -> Connect {
    let (to, to_cell, to_part) = match glue {
        EndGlue::Point { shape, index } => (shape, format!("Connections.X{}", u64::from(index) + 1), TO_PART_BASE.saturating_add(index)),
        EndGlue::Whole { shape } => (shape, "PinX".to_owned(), crate::draw::glue::WHOLE_SHAPE),
    };
    Connect {
        from_sheet: from,
        from_cell: Some(Arc::from(which.x_cell())),
        from_part: Some(which.part_code()),
        to_sheet: to,
        to_cell: Some(Arc::from(to_cell)),
        to_part: Some(to_part),
        raw: diacraft_doc::RawAttrs::new(),
        ext: Default::default(),
        derived: false,
    }
}

/// The connector `id` between two glued ends and its two `Connect` rows, as [`add_connector`] makes one, for an importer that makes a whole page at once: nothing is looked up and nothing is
/// routed. Its `Geometry` section has its flags and no row: the importer writes the path the file has, or a first one for the routing to replace.
pub(crate) fn imported_connector(id: u32, begin: ImportedEnd, end: ImportedEnd) -> (Shape, [Connect; 2]) {
    let anchor = |end: ImportedEnd| Anchor { glue: Some(end.glue), at: end.at, side: None, taken: false, new_row: None };
    let shape = connector_shape(id, &anchor(begin), &anchor(end));
    (shape, [connect_row(id, Which::Begin, begin.glue), connect_row(id, Which::End, end.glue)])
}

/// [`imported_connector`] for ends that may be free: an end with no glue stays at its place on the page and has no `Connect` row.
pub(crate) fn imported_line(id: u32, begin: (Option<EndGlue>, P), end: (Option<EndGlue>, P)) -> (Shape, Vec<Connect>) {
    let anchor = |(glue, at)| Anchor { glue, at, side: None, taken: false, new_row: None };
    let rows = [(Which::Begin, begin.0), (Which::End, end.0)].into_iter().filter_map(|(which, glue)| Some(connect_row(id, which, glue?)));
    (connector_shape(id, &anchor(begin), &anchor(end)), rows.collect())
}

/// Makes the `Connect` rows of one end of a connector what `glue` says: none for a free end, one for a glued one.
pub(in crate::draw) fn set_glue(doc: &mut Document, page: u32, id: u32, which: Which, glue: Option<EndGlue>) -> Result<(), Problem> {
    let p = page_mut(doc, page).ok_or_else(|| Problem::failed("the page went away"))?;
    let is_this_end = |c: &Connect| c.from_sheet == id && matches!(c.from_cell.as_deref(), Some(n) if n == which.x_cell() || n == which.y_cell());
    let mut list: Vec<Connect> = p.connects.iter().filter(|c| !is_this_end(c)).cloned().collect();
    if let Some(glue) = glue {
        list.push(connect_row(id, which, glue));
    }
    p.connects = Connects::from_vec(list);
    // A shape a connector is glued to is placeable, so a route goes round it: a shape that reads none of `ObjType`'s 1, 2 and 4 gets a local 1, in
    // the same undo step as the glue.
    if let Some(glue) = glue {
        crate::draw::obstacle::make_placeable(doc, page, glue.shape())?;
    }
    Ok(())
}

/// Adds a connector from `from` to `to` on a page, glued at each end that names a shape (the nearest connection points where none is
/// named, ours: the pair of points, one on each shape, with the least distance between them), and routes it.
pub fn add_connector(doc: &mut Document, page: u32, from: &End, to: &End) -> Result<ConnectorInfo, Problem> {
    add_connector_above(doc, page, from, to, 0)
}

/// [`add_connector`] with an `ID` above `above` as well as above every `ID` on the page ([`crate::draw::drop_shape_above`] says why).
pub(crate) fn add_connector_above(doc: &mut Document, page: u32, from: &End, to: &End, above: u32) -> Result<ConnectorInfo, Problem> {
    let before = doc.clone();
    let info = attach_connector_above(doc, page, from, to, above)?;
    settle(doc, &before, page, &[info.id], &[])?;
    Ok(info)
}

/// [`add_connector`] without the recalculation and the route: the connector is there, glued, with its cached values as they were worked
/// out for its ends and no route rows. For a caller that adds many and then calls [`settle`] once, with a copy of the document from before
/// the first.
pub fn attach_connector(doc: &mut Document, page: u32, from: &End, to: &End) -> Result<ConnectorInfo, Problem> {
    attach_connector_above(doc, page, from, to, 0)
}

/// [`attach_connector`] with an `ID` above `above` as well as above every `ID` on the page.
pub(crate) fn attach_connector_above(doc: &mut Document, page: u32, from: &End, to: &End, above: u32) -> Result<ConnectorInfo, Problem> {
    require_page(doc, page)?;
    let (begin, end) = {
        let reader = Reader::new(doc);
        let (a, b) = (candidates(&reader, page, from, None, to)?, candidates(&reader, page, to, None, from)?);
        let (begin, end) = nearest_pair(&a, &b).ok_or_else(|| Problem::failed("no pair of connection points to join"))?;
        let begin = spread(begin, &a, is_automatic(from), end.at);
        let end = spread(end, &b, is_automatic(to), begin.at);
        (begin, end)
    };
    let (highest, count) = page_stats(doc, page).ok_or_else(|| Problem::bad(format!("there is no page {page}")))?;
    if count >= diacraft_doc::MAX_SHAPES_PER_PAGE {
        return Err(Problem::failed(format!("a page holds at most {} shapes", diacraft_doc::MAX_SHAPES_PER_PAGE)));
    }
    let id = highest.max(above).checked_add(1).ok_or_else(|| Problem::failed("no shape ids are left on the page"))?;
    // An end let go on a connector or a line at a place with no point adds its row first, so that the end's formula names it.
    let begin = with_row(doc, page, begin)?;
    let end = with_row(doc, page, end)?;
    page_mut(doc, page).ok_or_else(|| Problem::failed("the page went away"))?.push_shape(Arc::new(connector_shape(id, &begin, &end)));
    set_glue(doc, page, id, Which::Begin, begin.glue)?;
    set_glue(doc, page, id, Which::End, end.glue)?;
    // An end glued to the whole of a shape was made at the place nearest what it faces; the engine puts it where its rule says now that the connector is there, as it does
    // whenever the shape changes, so that the connector made and the connector moved agree (`glue::place_new_ends`).
    let whole: Vec<Which> = [(Which::Begin, begin.glue), (Which::End, end.glue)]
        .into_iter()
        .filter(|(_, glue)| matches!(glue, Some(EndGlue::Whole { .. })))
        .map(|(which, _)| which)
        .collect();
    if !whole.is_empty() {
        crate::draw::glue::place_new_ends(doc, page, id, &whole)?;
    }
    Ok(ConnectorInfo { id, begin: begin.glue, end: end.glue })
}

/// Where an end glued to connection point `point` of shape `id` stands, in drawing units on the page. Refused in words for a shape or a point that is not there, and for a shape whose layers
/// allow no glue: a caller that glues as it makes a shape asks first, and leaves an end that cannot be glued where it is.
pub(crate) fn glue_place(doc: &Document, page: u32, id: u32, point: u32) -> Result<P, Problem> {
    let reader = Reader::new(doc);
    let named = End::Shape { id, point: Some(point) };
    let found = candidates(&reader, page, &named, None, &named)?;
    found.first().map(|anchor| anchor.at).ok_or_else(|| Problem::bad(format!("shape {id} has no connection point {point}")))
}

/// Moves one end of a connector to `target`: glued to a shape, at the point named or the one nearest the other end, or free at a place.
pub(crate) fn reconnect_connector(doc: &mut Document, page: u32, id: u32, which: Which, target: &End) -> Result<ConnectorInfo, Problem> {
    let before = doc.clone();
    reconnect_unsettled(doc, page, id, which, target)?;
    settle(doc, &before, page, &[id], &[])?;
    Ok(info(doc, page, id))
}

/// [`reconnect_connector`] without the recalculation and the route: the end is glued where the shapes are as the cells hold them, and the caller settles once for all the
/// ends it moved (Change Shape glues the ends whose connection point the new master lacks).
pub(in crate::draw) fn reconnect_unsettled(doc: &mut Document, page: u32, id: u32, which: Which, target: &End) -> Result<(), Problem> {
    let at = require_shape(doc, page, id)?;
    // A line that takes glue of another line's end (a cause on a cause-and-effect diagram's spine) holds the end on its own line, at the point nearest where the end is.
    if let End::Shape { id: line, point: None } = *target
        && crate::draw::line_glue::takes_glue(doc, page, line)
        && Reader::new(doc).is_one_d(&SheetRef::Shape(at.clone()))
    {
        return crate::draw::line_glue::glue(doc, page, id, which, line);
    }
    let sheet = SheetRef::Shape(at);
    let (anchor, hand_edited) = {
        let reader = Reader::new(doc);
        if !reader.is_one_d(&sheet) {
            return Err(Problem::bad(format!("shape {id} is not a connector")));
        }
        let hand_edited = (reader.number(&sheet, "ConFixedCode") - crate::draw::hand::HAND_EDITED).abs() < 0.5;
        let (other_x, other_y) = match which {
            Which::Begin => ("EndX", "EndY"),
            Which::End => ("BeginX", "BeginY"),
        };
        let other = (reader.number(&sheet, other_x), reader.number(&sheet, other_y));
        let near = [Anchor { glue: None, at: other, side: None, taken: false, new_row: None }];
        // `{id}` with no `point` on a connector or a line that has no connection point is glued at the point of its path nearest where this end is now.
        let target = &match *target {
            End::Shape { id: line, point: None }
                if reader
                    .find(page, line)
                    .is_some_and(|at| reader.is_one_d(&SheetRef::Shape(at.clone())) && reader.connection_points(&at).is_empty()) =>
            {
                End::Along { id: line, x: reader.number(&sheet, which.x_cell()), y: reader.number(&sheet, which.y_cell()) }
            }
            unchanged => unchanged,
        };
        let among = candidates(&reader, page, target, Some(id), &End::Point { x: other.0, y: other.1 })?;
        let (anchor, _) = nearest_pair(&among, &near).ok_or_else(|| Problem::failed("no connection point to glue to"))?;
        (spread(anchor, &among, is_automatic(target), other), hand_edited)
    };
    let was_glued = {
        let glued = info(doc, page, id);
        match which {
            Which::Begin => glued.begin.is_some(),
            Which::End => glued.end.is_some(),
        }
    };
    write_end(doc, page, sheet, id, which, &anchor, hand_edited)?;
    // An end that was glued and is let go at a free place changes the other whole-glued end's place as gluing it to a shape does; an end that was free and stays free leaves the other end as the file had it.
    if anchor.glue.is_some() || was_glued {
        place_other_whole_end(doc, page, id, which)?;
    }
    Ok(())
}

/// Puts the end of connector `id` that is not `changed` where says, when it is glued to the whole of a shape: `changed` has just been glued, and the place of a
/// whole-shape end depends on the connector's other end. It was put against the far end that stood when it was glued itself, a dropped line's own, not the shape the connector now ends
/// on. The place is then the pair of places that `connector.add` makes in one step and that the next change to either shape leaves. An end glued to a point or free stays where it is.
fn place_other_whole_end(doc: &mut Document, page: u32, id: u32, changed: Which) -> Result<(), Problem> {
    let glued = info(doc, page, id);
    let (other, glue) = match changed {
        Which::Begin => (Which::End, glued.end),
        Which::End => (Which::Begin, glued.begin),
    };
    if matches!(glue, Some(EndGlue::Whole { .. })) {
        crate::draw::glue::place_new_ends(doc, page, id, &[other])?;
    }
    Ok(())
}

/// Glues the end `which` of connector `id` to the whole of shape `shape`, whatever connection points it has: the walking glue formulas, their trigger and the
/// `Connect` row of an end glued to a shape with none, placed on its box facing the connector's other end. A shape whose layers allow no glue
/// is refused, and a path edited by hand is undone. The caller settles.
pub(in crate::draw) fn glue_whole_unsettled(doc: &mut Document, page: u32, id: u32, which: Which, shape: u32) -> Result<(), Problem> {
    let sheet = SheetRef::Shape(require_shape(doc, page, id)?);
    let (anchor, hand_edited) = {
        let reader = Reader::new(doc);
        let at = reader.find(page, shape).ok_or_else(|| Problem::bad(format!("page {page} has no shape {shape}")))?;
        if let Some(layer) = crate::draw::layers::glue_barred(reader.worked(), page, &at) {
            return Err(Problem::bad(crate::draw::layers::glue_words(shape, &layer)));
        }
        let (x_cell, y_cell) = match which {
            Which::Begin => ("EndX", "EndY"),
            Which::End => ("BeginX", "BeginY"),
        };
        let other = End::Point { x: reader.number(&sheet, x_cell), y: reader.number(&sheet, y_cell) };
        let hand_edited = (reader.number(&sheet, "ConFixedCode") - crate::draw::hand::HAND_EDITED).abs() < 0.5;
        (whole_anchor(&reader, shape, &at, aim(&reader, page, &other))?, hand_edited)
    };
    write_end(doc, page, sheet, id, which, &anchor, hand_edited)?;
    place_other_whole_end(doc, page, id, which)?;
    Ok(())
}

/// Glues the end `which` of connector `id` as `glue` says, at `at` (drawing units on the page), with the cells and the `Connect` row that [`reconnect_unsettled`] writes for an end glued
/// that way, and lets it go free at `at` for `None`: for a caller that gives one connector's glue to another just as it was, a point as a point and the whole of a shape as the whole
/// of it (a split, `connector_split.rs`). The caller settles.
pub(in crate::draw) fn glue_end_as(doc: &mut Document, page: u32, id: u32, which: Which, glue: Option<EndGlue>, at: P) -> Result<(), Problem> {
    let sheet = SheetRef::Shape(require_shape(doc, page, id)?);
    write_end(doc, page, sheet, id, which, &Anchor { glue, at, side: None, taken: false, new_row: None }, false)
}

/// Writes the end `which` of connector `id` (at `sheet`) for `anchor`: its two cells, the trigger of an end glued to the whole of a shape, the `Connect` row, and the place of a whole-shape end.
fn write_end(doc: &mut Document, page: u32, sheet: SheetRef, id: u32, which: Which, anchor: &Anchor, hand_edited: bool) -> Result<(), Problem> {
    let anchor = with_row(doc, page, *anchor)?;
    let (x_cell, y_cell) = end_cells(which, &anchor);
    let mut writes = vec![
        (sheet.clone(), CellAddr::direct(which.x_cell()), CellEdit::Cell(x_cell)),
        (sheet.clone(), CellAddr::direct(which.y_cell()), CellEdit::Cell(y_cell)),
    ];
    // An end glued to the whole of a shape names it in its trigger. An end let go of, or glued to a point, leaves its trigger as it is, as the connectors of a file do.
    if let Some(EndGlue::Whole { shape }) = anchor.glue {
        writes.push((
            sheet.clone(),
            CellAddr::direct(crate::draw::walkglue::trigger_name(which)),
            CellEdit::Cell(crate::draw::walkglue::trigger_cell(shape)),
        ));
    }
    // A connector whose path was edited by hand and is glued to another shape takes the route of its new ends: the hand edit is undone.
    if hand_edited {
        writes.push((sheet, CellAddr::direct("ConFixedCode"), CellEdit::Value(Value::from_text("0"))));
    }
    write_cells(doc, writes)?;
    set_glue(doc, page, id, which, anchor.glue)?;
    // An end glued to the whole of a shape is put where the engine's rule says, as a new connector's is: only this end here (a caller that moves one end of a connector puts
    // the other end after it, `place_other_whole_end`).
    if matches!(anchor.glue, Some(EndGlue::Whole { .. })) {
        crate::draw::glue::place_new_ends(doc, page, id, &[which])?;
    }
    Ok(())
}

/// The anchors of a shape's connection points for [`reglue_all`], made once for the call: `None` for a shape that has none to glue to, whose layers allow no glue, or whose points are
/// past what the call reads.
fn reglue_anchors(
    reader: &Reader<'_>,
    page: u32,
    id: u32,
    at: &ShapeRef,
    points: &mut GluedPoints,
    made: &mut HashMap<u32, Option<Vec<Anchor>>>,
) -> Option<Vec<Anchor>> {
    if let Some(done) = made.get(&id) {
        return done.clone();
    }
    let barred = crate::draw::layers::glue_barred(reader.worked(), page, at).is_some();
    let anchors: Option<Vec<Anchor>> = if barred {
        None
    } else {
        let read = points.points(reader, id, at);
        (!read.is_empty()).then(|| {
            read.iter()
                .take(MAX_CANDIDATES)
                .map(|p| Anchor {
                    glue: Some(EndGlue::Point { shape: id, index: p.index }),
                    at: (p.x, p.y),
                    side: Dir::from_vector(p.dir_x, p.dir_y),
                    taken: false,
                    new_row: None,
                })
                .collect()
        })
    };
    made.insert(id, anchors.clone());
    anchors
}

/// Writes what [`reglue_all`] chose: the cells of the ends glued again, in one batch, with a hand edit of a route undone, and their `Connect` rows, in one rebuild.
fn put_glue(doc: &mut Document, page: u32, chosen: &[Chosen<'_>]) -> Result<(), Problem> {
    let mut writes: Vec<(SheetRef, CellAddr, CellEdit)> = Vec::new();
    for (plan, ends, hand_edited) in chosen {
        let sheet = SheetRef::Shape(plan.at.clone());
        for (which, anchor) in [Which::Begin, Which::End].into_iter().zip(ends) {
            let Some(anchor) = anchor else { continue };
            let (x, y) = end_cells(which, anchor);
            writes.push((sheet.clone(), CellAddr::direct(which.x_cell()), CellEdit::Cell(x)));
            writes.push((sheet.clone(), CellAddr::direct(which.y_cell()), CellEdit::Cell(y)));
        }
        if *hand_edited {
            writes.push((sheet, CellAddr::direct("ConFixedCode"), CellEdit::Value(Value::from_text("0"))));
        }
    }
    write_cells(doc, writes)?;
    // The rows of the ends glued again: the old ones go, the new ones follow the rest.
    let again: HashMap<u32, [bool; 2]> = chosen.iter().map(|(plan, ends, _)| (plan.id, ends.map(|end| end.is_some()))).collect();
    let is_old = |c: &Connect| {
        again.get(&c.from_sheet).is_some_and(|[begin, end]| match c.from_cell.as_deref() {
            Some("BeginX" | "BeginY") => *begin,
            Some("EndX" | "EndY") => *end,
            _ => false,
        })
    };
    let p = page_mut(doc, page).ok_or_else(|| Problem::failed("the page went away"))?;
    let mut list: Vec<Connect> = p.connects.iter().filter(|c| !is_old(c)).cloned().collect();
    for (plan, ends, _) in chosen {
        for (which, anchor) in [Which::Begin, Which::End].into_iter().zip(ends) {
            if let Some(glue) = anchor.and_then(|anchor| anchor.glue) {
                list.push(connect_row(plan.id, which, glue));
            }
        }
    }
    p.connects = Connects::from_vec(list);
    Ok(())
}

/// Our rule: the first of `anchors`, in their order, that stands at the middle of the side of the shape at `at` that faces `side` on the page: a point is chosen by
/// its place on the box, never by its row's number or the way it points (an org chart family's points have no direction, and two of them, `Top` and `Float`, stand at one
/// place: the first is taken). `None` when no point stands there, or the shape has no size.
fn at_middle(reader: &Reader<'_>, at: &ShapeRef, anchors: &[Anchor], side: Dir) -> Option<Anchor> {
    let [c0, c1, c2, c3] = reader.corners(at);
    let middle = |p: P, q: P| ((p.0 + q.0) * 0.5, (p.1 + q.1) * 0.5);
    let centre = middle(c0, c2);
    let way = side.vector();
    // How far the side whose middle is `p` faces `side`: its outward normal, which for a box is the way from the box's middle to the side's, along `side`.
    let facing = |p: &P| {
        let out = (p.0 - centre.0, p.1 - centre.1);
        let length = out.0.hypot(out.1);
        if length > 0.0 { crate::draw::route::dot(out, way) / length } else { 0.0 }
    };
    let target = [middle(c0, c1), middle(c1, c2), middle(c2, c3), middle(c3, c0)].into_iter().max_by(|p, q| facing(p).total_cmp(&facing(q)))?;
    let size = distance_squared(c0, c2).sqrt();
    if !(size.is_finite() && size > 0.0 && facing(&target) > 0.0) {
        return None;
    }
    let near = size * 1.0e-3;
    anchors.iter().find(|anchor| distance_squared(anchor.at, target) <= near * near).copied()
}

/// Glues both ends of each connector of `plans` again, the begin to its shape `from` and the end to its shape `to`, at the pair of connection points that face each other (
/// as a new connector between them is glued: a point another connector holds is given up for a free one on the same side). For a layout that moved the shapes
/// The cells of the shapes are the places they have now, and the caller settles once for all. A hand edit of a route is undone. → how many were glued again, and how many
/// were left as they are because a shape they go to has no connection point to glue to, its layers allow no glue, or its points are past what the call reads.
///
/// **What it costs** (counted, `relayout/glue_cost.rs`). One walk of the page finds the shapes. **The points of each shape are read once for the call**, within
/// [`MAX_CROSSING_POINT_ROWS`] rows for all of them ([`GluedPoints`], as the routing reads them), and a shape past that is skipped and counted, not read. The points the connectors hold
/// are indexed by shape and by connector ([`Held`]), so giving a connector other points touches its own and nothing else. One rebuild of the rows and one batch of cell writes put the
/// result in.
pub(in crate::draw) fn reglue_all(doc: &mut Document, page: u32, plans: &[Reglue]) -> Result<Reglued, Problem> {
    if plans.is_empty() {
        return Ok(Reglued::default());
    }
    let ids: HashSet<u32> = plans.iter().flat_map(|p| [p.from, p.to]).collect();
    let found = crate::draw::scan::scan(doc, page, &ids)?.found;
    let mut held = Held::of_rows(doc, page);
    let mut out = Reglued::default();
    let mut chosen: Vec<Chosen<'_>> = Vec::new();
    {
        let reader = Reader::new(doc);
        let mut points = GluedPoints::new(MAX_CROSSING_POINT_ROWS);
        let mut made: HashMap<u32, Option<Vec<Anchor>>> = HashMap::new();
        for plan in plans {
            let (Some(from_at), Some(to_at)) = (found.get(&plan.from), found.get(&plan.to)) else { continue };
            let a = reglue_anchors(&reader, page, plan.from, from_at, &mut points, &mut made);
            let b = reglue_anchors(&reader, page, plan.to, to_at, &mut points, &mut made);
            let (Some(mut a), Some(mut b)) = (a, b) else {
                out.skipped += 1;
                continue;
            };
            // The connector's own points do not count as held while it picks, and the others' do.
            for anchor in a.iter_mut().chain(b.iter_mut()) {
                anchor.taken = matches!(anchor.glue, Some(EndGlue::Point { shape, index }) if held.held_by_another(shape, index, plan.id));
            }
            // The sides a layout asked for: the point at the middle of each side, by its place on the box, when both shapes have one there; else the points
            // that face so, if both shapes have one.
            if let Some((out, into)) = plan.sides {
                if let (Some(pa), Some(pb)) = (at_middle(&reader, from_at, &a, out), at_middle(&reader, to_at, &b, into)) {
                    (a, b) = (vec![pa], vec![pb]);
                } else {
                    let (fa, fb): (Vec<Anchor>, Vec<Anchor>) =
                        (a.iter().filter(|x| x.side == Some(out)).copied().collect(), b.iter().filter(|x| x.side == Some(into)).copied().collect());
                    if !fa.is_empty() && !fb.is_empty() {
                        (a, b) = (fa, fb);
                    }
                }
            }
            let Some((begin, end)) = nearest_pair(&a, &b) else { continue };
            let (begin, end) = (spread(begin, &a, true, end.at), spread(end, &b, true, begin.at));
            let hand_edited = (reader.number(&SheetRef::Shape(plan.at.clone()), "ConFixedCode") - crate::draw::hand::HAND_EDITED).abs() < 0.5;
            let ends = [Some(begin), Some(end)];
            held.release(plan.id);
            for anchor in ends.iter().flatten() {
                if let Some(EndGlue::Point { shape, index }) = anchor.glue {
                    held.add(plan.id, shape, index);
                }
            }
            chosen.push((plan, ends, hand_edited));
        }
    }
    if chosen.is_empty() {
        return Ok(out);
    }
    put_glue(doc, page, &chosen)?;
    out.glued = chosen.len();
    // The shapes the ends are glued to are placeable (each once, found by the walk above).
    let targets: BTreeSet<u32> =
        chosen.iter().flat_map(|(_, ends, _)| ends.iter().flatten()).filter_map(|anchor| anchor.glue).map(EndGlue::shape).collect();
    let at: Vec<ShapeRef> = targets.iter().filter_map(|id| found.get(id).cloned()).collect();
    crate::draw::obstacle::make_all_placeable(doc, &at)?;
    Ok(out)
}

/// Lets go of one end of connector `id`: it stays where it is, as a free end (the two cells hold the place as constants), and the `Connect` rows of the end are gone.
/// For a caller that settles once for all the ends it moved.
pub(in crate::draw) fn release_end(doc: &mut Document, page: u32, id: u32, which: Which) -> Result<(), Problem> {
    let at = require_shape(doc, page, id)?;
    let sheet = SheetRef::Shape(at);
    let place = {
        let reader = Reader::new(doc);
        (reader.number(&sheet, which.x_cell()), reader.number(&sheet, which.y_cell()))
    };
    let writes = vec![
        (sheet.clone(), CellAddr::direct(which.x_cell()), CellEdit::Cell(length(checked("x", place.0)?))),
        (sheet, CellAddr::direct(which.y_cell()), CellEdit::Cell(length(checked("y", place.1)?))),
    ];
    write_cells(doc, writes)?;
    set_glue(doc, page, id, which, None)
}

/// Where the ends of connector `id` are glued, from the page's `Connect` rows.
pub fn connector_info(doc: &Document, page: u32, id: u32) -> ConnectorInfo {
    info(doc, page, id)
}

/// What a `Connect` row's `ToPart` says an end is glued to, on shape `shape`: the whole of it (`ToPart` 3), the connection point whose `IX` is the part less 100, or nothing a
/// connector's end is glued to by (any other part: a guide's, say).
fn glue_of_part(shape: u32, part: u32) -> Option<EndGlue> {
    if part == crate::draw::glue::WHOLE_SHAPE {
        return Some(EndGlue::Whole { shape });
    }
    Some(EndGlue::Point { shape, index: part.checked_sub(TO_PART_BASE)? })
}

/// Where the ends of connector `id` are glued, from the page's `Connect` rows: a connection point (`ToPart` 100 plus its `IX`) or the whole of a shape (`ToPart` 3).
fn info(doc: &Document, page: u32, id: u32) -> ConnectorInfo {
    let glue_of = |which: Which| {
        doc.page(page).and_then(|p| {
            p.connects
                .iter()
                .find(|c| c.from_sheet == id && c.from_cell.as_deref() == Some(which.x_cell()))
                .and_then(|c| glue_of_part(c.to_sheet, c.to_part?))
        })
    };
    ConnectorInfo { id, begin: glue_of(Which::Begin), end: glue_of(Which::End) }
}

/// Where the middle leg of a Z of a connector on page `page`, whose ends are `from` and `to`, crosses: only where both
/// ends are glued to points that face no way and stand on their boxes. The leg is half the page's space between shapes out of one end,
/// along y for a level leg and along x for an upright one, and [`zleg_end`] picks the end from the two boxes. `None` keeps the middle
/// (`crate::draw::route::route` also keeps it where the ends are too near for the turn, and gives a turn to no other shape of route).
fn z_turn(reader: &Reader<'_>, page: u32, from: &EndFacts, to: &EndFacts) -> Option<Turn> {
    if !(from.outline_point && to.outline_point) {
        return None;
    }
    let (way, begin_box, end_box) = (from.dir?, from.quad.as_ref()?, to.quad.as_ref()?);
    let (avenue_x, avenue_y) = crate::draw::routing::avenue_for_routes(reader, page);
    let (avenue, across) = if way.horizontal() { (avenue_x, Axis::Y) } else { (avenue_y, Axis::X) };
    Some(Turn { distance: avenue / 2.0, near: zleg_end(begin_box, end_box, across) })
}

/// Works out the route of connector `id`, at `at`, from where its ends are now: the `Geometry` section 0 rows it is to have (the caller has decided that it is to be
/// routed, [`crate::draw::reroute`]), **written by [`write_planned`]**, so that the routes of every connector an edit moved are worked out on one reading of the page
/// (a route reads the connector, the page's cells and the shapes its ends are glued to, which the routes of the others do not write). The glue of the
/// ends, the shapes they are glued to and those shapes' points come from `index` and `located`, read once for the call. An end whose glue did not work out (an `E` on
/// the cell) is an error for a connector of ours, which the edit that caused it takes back, and leaves a connector of a file alone (`None`), whose saved cells are not
/// ours to refuse an edit for. A connector of ours that holds `ConFixedCode` 3 is taken back to 0 (a route made again is no longer as a hand edit left it)
/// unless `next.check`: the route was made because a leg crossed a shape it is glued to, which is what 3 as a setting, on crossover, says to do.
pub(in crate::draw) fn plan_route(
    reader: &Reader<'_>,
    page: u32,
    next: &ToRoute,
    at: &ShapeRef,
    index: &mut crate::draw::reroute::EndIndex,
    located: &crate::draw::scan::Located,
    detours: Option<&mut crate::draw::obstacle_detour::ObstacleRouting<'_>>,
) -> Result<Option<Planned>, Problem> {
    let id = next.id;
    let sheet = SheetRef::Shape(at.clone());
    if ["BeginX", "BeginY", "EndX", "EndY", "PinX", "Width", "Angle"].iter().any(|name| has_error(reader, &sheet, name)) {
        return if reader.is_routed(&sheet) { Err(Problem::failed(format!("the ends of connector {id} could not be worked out"))) } else { Ok(None) };
    }
    let pose = reader.pose(&sheet);
    let (begin, end) =
        ((reader.number(&sheet, "BeginX"), reader.number(&sheet, "BeginY")), (reader.number(&sheet, "EndX"), reader.number(&sheet, "EndY")));
    let style = style::path_style(reader, page, &sheet);
    let ours = reader.is_routed(&sheet);
    // A connector of ours on the page may take a way past the other shapes; one of a file, or inside a group, takes the first route.
    let detours = detours.filter(|detours| ours && at.path.len() == 1 && detours.may_turn(id, style));
    // A right-angle route, and the polygon a curve is drawn through, leave each end the way its point faces and go round the shapes the ends are
    // glued to (rule 7); a Z between two points that face no way turns near one of them; a straight one is the two
    // ends joined.
    let (points, way, given_up) = match (style, detours) {
        (PathStyle::CentreToCentre, _) | (PathStyle::Straight, None) => (vec![begin, end], None, false),
        (_, detours) => {
            let (from, to) = index.end_facts(reader, located, at, id, begin, end);
            let first = if style == PathStyle::Straight {
                vec![begin, end]
            } else {
                route_clear::route_clear(begin, from.dir, end, to.dir, from.quad.as_ref(), to.quad.as_ref(), z_turn(reader, page, &from, &to))
            };
            let asked = crate::draw::obstacle_detour::Asked { id, style, path: &first, ends: [&from, &to], glued: index.targets(id), at };
            match detours.map(|detours| detours.try_route(reader, page, &asked)) {
                Some(crate::draw::obstacle_detour::Second::Past(way)) => (way.corners.clone(), Some(way), false),
                // Out of work and refused give the first try, and are said.
                Some(crate::draw::obstacle_detour::Second::GivenUp(_)) => (first, None, true),
                _ => (first, None, false),
            }
        }
    };
    // A way that leaves an end glued to the whole of its shape by another side moves that end there (item 5), and the connector's frame with it.
    let same = |a: P, b: P| (a.0 - b.0).abs() <= 1.0e-9 && (a.1 - b.1).abs() <= 1.0e-9;
    let (pose, frame) = match (way.as_ref(), points.first(), points.last()) {
        (Some(_), Some(&first), Some(&last)) if !same(first, begin) || !same(last, end) => {
            (pose_between(first, last, &pose), Some((sheet.clone(), [first, last])))
        }
        _ => (pose, None),
    };
    let local: Vec<P> = points.iter().map(|p| pose.down(*p)).collect();
    let control: Option<Vec<P>> = way.as_ref().and_then(|way| way.control.as_ref()).map(|control| control.iter().map(|p| pose.down(*p)).collect());
    if !local.iter().chain(control.iter().flatten()).all(|p| p.0.is_finite() && p.1.is_finite()) {
        return Ok(None);
    }
    let segs = match (style, &control) {
        (PathStyle::Curved, Some(control)) => rows::curve_through(control),
        (PathStyle::Curved, None) => rows::curve(&local),
        _ => rows::polyline(&local),
    };
    // A connector of ours that a command routes again is no longer as a hand edit left it.
    let hand_edited = ours && !next.check && (reader.number(&sheet, "ConFixedCode") - crate::draw::hand::HAND_EDITED).abs() < 0.5;
    let hold = (style == PathStyle::Straight && points.len() > 2).then(|| sheet.clone());
    Ok(Some(Planned {
        id,
        at: at.clone(),
        rows: rows::rows(&segs, false),
        inherited: inherited_rows(reader, at),
        routed: Routed { points, pose, ours },
        reset_code: hand_edited.then_some(sheet),
        hold,
        label_at: way.and_then(|way| way.label_at),
        given_up,
        frame,
    }))
}

/// The pose of a connector of ours whose ends are at `begin` and `end` on the page ([`frame_cells`]), its height and flips as in `was`.
fn pose_between(begin: P, end: P, was: &Pose) -> Pose {
    let width = distance_squared(begin, end).sqrt();
    let pin = ((begin.0 + end.0) / 2.0, (begin.1 + end.1) / 2.0);
    Pose { pin, loc: (width / 2.0, was.loc.1), angle: (end.1 - begin.1).atan2(end.0 - begin.0), flip_x: was.flip_x, flip_y: was.flip_y }
}

/// The cached values of the end cells and the frame of a connector of ours whose ends move to `begin` and `end` ([`frame_cells`]'s formulas stay), as an evaluation writes them.
fn frame_writes(sheet: &SheetRef, begin: P, end: P) -> Vec<(SheetRef, CellWrite)> {
    let width = distance_squared(begin, end).sqrt();
    let values = [
        begin.0,
        begin.1,
        end.0,
        end.1,
        (begin.0 + end.0) / 2.0,
        (begin.1 + end.1) / 2.0,
        width,
        width / 2.0,
        (end.1 - begin.1).atan2(end.0 - begin.0),
    ];
    FRAME_CELLS
        .iter()
        .zip(values)
        .map(|(name, value)| {
            let edit = CellEdit::Cached { value: Value::from_text(&number_text(value)), error: None, unit: None };
            (sheet.clone(), CellWrite { addr: CellAddr::direct(name), edit, origin: WriteOrigin::Evaluation })
        })
        .collect()
}

/// The corners of a curved connector's route from its `MoveTo` and `NURBSTo` rows, in the frame of its parent: the vertices [`rows::curve`] made the cubic from, read back
/// through [`cubic::route_of`]. `None` for rows that are not that pair of a degree-3 curve with weight 1, or whose control points are not the cubic of a route.
pub(in crate::draw) fn curved_route(reader: &Reader<'_>, sheet: &SheetRef, pose: &Pose) -> Option<Vec<P>> {
    let section = SectionKey::new("Geometry", Some(0));
    let effective = reader.resolver().effective_rows_within(sheet, &section, MAX_CROSSING_ROWS).and_then(Result::ok)?;
    let [first, second] = effective.as_slice() else { return None };
    if first.row_type.as_deref() != Some("MoveTo") || second.row_type.as_deref() != Some("NURBSTo") {
        return None;
    }
    let (read, _) = reader.worked().geom_rows(sheet, &section, std::slice::from_ref(second));
    let Some(GeomRow::NurbsTo { x, y, nurbs: Some(nurbs), .. }) = read.first() else { return None };
    if (nurbs.degree - 3.0).abs() > 1.0e-9 || nurbs.points.iter().any(|p| (p.weight - 1.0).abs() > 1.0e-9) {
        return None;
    }
    let start_row = reader.worked().row(sheet, &section, first);
    let start = (start_row.number("X")?, start_row.number("Y")?);
    let (sx, sy) =
        (if nurbs.x_is_share { reader.number(sheet, "Width") } else { 1.0 }, if nurbs.y_is_share { reader.number(sheet, "Height") } else { 1.0 });
    let middle = nurbs.points.iter().map(|p| (p.x * sx, p.y * sy));
    let control: Vec<P> = std::iter::once(start).chain(middle).chain(std::iter::once((*x, *y))).collect();
    let route = cubic::route_of(&control)?;
    let points: Vec<P> = route.into_iter().map(|p| pose.up(p)).collect();
    (points.len() >= 2 && points.iter().all(|p| p.0.is_finite() && p.1.is_finite())).then_some(points)
}

/// The route of connector `id`, at `at`, **followed square** to its ends: `corners` are the corners on the page that [`crate::draw::hand::follow_ends`] made, and the rows
/// are those corners in the connector's frame as it is now, constants with the last row's `X` as `Width*1` (as writes a route, so that the end of the route stays on the end
/// of the connector), drawn as the cubic of for a curved connector. The setting stays: a route followed is no hand edit undone, so `ConFixedCode` is not written.
/// Written by [`write_planned`] with the routes of the others. `None` for a connector whose end cells hold an error (a connector of a file whose saved cells are not ours to refuse an
/// edit for) or whose corners do not go through the frame.
pub(crate) fn plan_squared(reader: &Reader<'_>, id: u32, at: &ShapeRef, corners: Vec<P>) -> Option<Planned> {
    let sheet = SheetRef::Shape(at.clone());
    if ["BeginX", "BeginY", "EndX", "EndY", "PinX", "Width", "Angle"].iter().any(|name| has_error(reader, &sheet, name)) {
        return None;
    }
    let pose = reader.pose(&sheet);
    let local: Vec<P> = corners.iter().map(|p| pose.down(*p)).collect();
    if !local.iter().all(|p| p.0.is_finite() && p.1.is_finite()) {
        return None;
    }
    let curved = matches!(at.owner, Owner::Page(page) if style::path_style(reader, page, &sheet) == PathStyle::Curved);
    let segs = if curved { rows::curve(&local) } else { rows::polyline(&local) };
    let ours = reader.is_routed(&sheet);
    Some(Planned {
        id,
        at: at.clone(),
        rows: rows::rows(&segs, true),
        inherited: inherited_rows(reader, at),
        routed: Routed { points: corners, pose, ours },
        reset_code: None,
        label_at: None,
        given_up: false,
        hold: None,
        frame: None,
    })
}

/// Writes the routes [`plan_route`] worked out: each connector's `Geometry` section 0 rows, and one batch of the `ConFixedCode` cells taken back to 0 (a cell a `GUARD`
/// protects is an error, as for any drag).
pub(crate) fn write_planned(doc: &mut Document, page: u32, plans: &mut [Planned]) -> Result<(), Problem> {
    let mut resets = Vec::new();
    let mut framed = Vec::new();
    for plan in plans.iter_mut() {
        write_route(doc, page, &plan.at.path, std::mem::take(&mut plan.rows), &plan.inherited)?;
        if let Some((sheet, [begin, end])) = plan.frame.take() {
            framed.extend(frame_writes(&sheet, begin, end));
        }
        if let Some(sheet) = plan.reset_code.take() {
            resets.push((sheet, CellAddr::direct("ConFixedCode"), CellEdit::Value(Value::from_text("0"))));
        }
        if let Some(sheet) = plan.hold.take() {
            let code = Value::from_text(&Reroute::AsNeeded.code().to_string());
            resets.push((sheet, CellAddr::direct("ConFixedCode"), CellEdit::Value(code)));
        }
    }
    write_cells(doc, resets)?;
    if !framed.is_empty() {
        doc.write_batch(framed)?;
    }
    Ok(())
}

/// The `IX` of the `Geometry` section 0 rows a connector gets from its master: a route with fewer rows has to take the others away, or they
/// would stay in the merge. `None` when the connector's master has no such section.
pub(in crate::draw) fn inherited_rows(reader: &Reader<'_>, at: &ShapeRef) -> Option<Vec<u32>> {
    let step = reader.resolver().master_step(at).ok().flatten()?;
    let rows = reader.resolver().effective_rows(&SheetRef::Shape(step.shape), &SectionKey::new("Geometry", Some(0)))?;
    Some(rows.iter().filter_map(|row| if let RowKey::Ix(ix) = row.key { Some(ix) } else { None }).collect())
}

/// The flags of a `Geometry` section that is a route's own: open and unfilled.
fn route_flags(section: &mut Section) {
    for (flag, value) in [("NoFill", "1"), ("NoLine", "0"), ("NoShow", "0"), ("NoSnap", "0"), ("NoQuickDrag", "0")] {
        put(&mut section.cells, flag, Cell::constant(Value::from_text(value)));
    }
}

/// The rows a route's section holds: the rows, and a deleted row for each row the master gives the connector that the route does not use, so that
/// it does not stay in the merge.
pub(in crate::draw) fn route_section_rows(rows: Vec<Arc<Row>>, inherited: &Option<Vec<u32>>) -> Vec<Arc<Row>> {
    let count = rows.len();
    let mut out = rows;
    for ix in inherited.iter().flatten() {
        if usize::try_from(*ix).map_or(true, |n| n == 0 || n > count) {
            out.push(Arc::new(Row { ix: Some(*ix), del: true, ..Row::default() }));
        }
    }
    out
}

/// Puts the route in the connector's `Geometry` section 0: the rows are replaced, and the section's own cells (its flags) are kept as the connector
/// has them, or inherits them. A section nobody holds is made, with the flags of an open, unfilled line. The rows the master gives the connector
/// and the route does not use are deleted here, so that they do not stay in the merge.
pub(in crate::draw) fn write_route(
    doc: &mut Document,
    page: u32,
    path: &[u32],
    rows: Vec<Arc<Row>>,
    inherited: &Option<Vec<u32>>,
) -> Result<(), Problem> {
    write_section(doc, page, path, Some(0), rows, inherited)
}

/// [`write_route`] for the `Geometry` section `ix`: Reverse Ends writes every section of a shape's path (`reverse.rs`).
pub(in crate::draw) fn write_section(
    doc: &mut Document,
    page: u32,
    path: &[u32],
    ix: Option<u32>,
    rows: Vec<Arc<Row>>,
    inherited: &Option<Vec<u32>>,
) -> Result<(), Problem> {
    let shape = shape_mut(doc, page, path).ok_or_else(|| Problem::failed("the connector went away"))?;
    let mut counted = shape.counted_sheet();
    let sheet = &mut *counted.sheet;
    let at = sheet.sections.iter().position(|s| s.name.as_str() == "Geometry" && s.ix == ix);
    // The section held, but for its rows, which the route replaces: a copy of them would be a walk of each (ten thousand connectors sharing a route of
    // 4,000 rows, routed again, copied and let go of forty million pointers). **A section that holds an unknown node is copied whole**, since the rows it holds are what the nodes
    // are counted by, and `replace_rows` keeps each node after the row of the same number that it followed; a section that holds none is the cheap copy.
    let mut section = match at.and_then(|i| sheet.sections.get(i)) {
        Some(held) if !held.passthrough.is_empty() => Section::clone(held),
        Some(held) => Section {
            name: held.name.clone(),
            ix: held.ix,
            del: held.del,
            cells: held.cells.clone(),
            rows: Rows::new(),
            raw: held.raw.clone(),
            passthrough: held.passthrough.clone(),
            ext: held.ext.clone(),
        },
        None => Section::new("Geometry", ix),
    };
    if at.is_none() && inherited.is_none() {
        route_flags(&mut section);
    }
    section.replace_rows(Rows::from(route_section_rows(rows, inherited)));
    let section = Arc::new(section);
    match at.and_then(|i| counted.sheet.sections.get_mut(i)) {
        Some(slot) => *slot = section,
        None => {
            counted.push_section(section);
        }
    }
    Ok(())
}

#[cfg(test)]
#[path = "../../../../../unit-tests/crates/engine/src/draw/connect/connectors/tests.rs"]
mod tests;

#[cfg(kani)]
#[path = "../../../../../kani-tests/crates/engine/src/draw/connect/connectors/kani_proofs.rs"]
mod kani_proofs;
