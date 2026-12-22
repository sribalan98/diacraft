//! AutoConnect: a connected copy of a shape, or an instance of a master, dropped beside it in one command, and the join of a click or a drag to a
//! shape that is there.
//!
//! The rules are in `docs/commands/connectors.md`, "AutoConnect": the place, the gap and the glue,
//! the slide off a taken place, within [`MAX_SLIDES`] and [`MAX_OBSTACLES`], the nearest neighbour of a
//! click, by [`neighbour`], a drawn line joined by a loose end and a Raised Bed, which takes none.
//! [`autoconnect`] makes the shape by the caller's `make` (the functions `shape.duplicate` and `shape.drop` use) and
//! then moves it, so whatever size it comes out is the size it is placed by; the gap is [`DEFAULT_GAP`] where the page holds no `AvenueSize`.
//! [`autoconnect_join`] joins `from` to a shape that is there. One undo step: the shape, its move and the connector.

use std::collections::HashMap;

use diacraft_doc::Document;
use diacraft_sort::SharedSort as _;

use crate::draw::connector_glue::DrawnPath;
use crate::draw::connectors::{ConnectorInfo, End, attach_connector_above};
use crate::draw::garden::is_bed_at;
use crate::draw::pen::oned::is_drawn_line_at;
use crate::draw::read::Reader;
use crate::draw::route::{Dir, P};
use crate::draw::settle::settle;
use crate::draw::shapes::move_shapes;
use crate::draw::{Problem, require_page};

/// The gap between a shape and the one AutoConnect drops beside it, in inches of paper, where the page has no `AvenueSizeX` or `AvenueSizeY`.
pub(crate) const DEFAULT_GAP: f64 = 0.75;

/// How many places beside the first AutoConnect tries when the first is taken.
pub(crate) const MAX_SLIDES: usize = 8;

/// How many shapes of the page are looked at for a place that is taken, and for a neighbour.
const MAX_OBSTACLES: usize = 5_000;

/// How many `Connect` rows of the page are looked at to know whether two shapes are joined, and how many connectors that touch either shape are
/// kept for it: past either the shapes are taken as not joined, which a click answers with a copy.
const MAX_CONNECTS_LOOKED_AT: usize = 200_000;
const MAX_JOINED_KEPT: usize = 4_096;

/// How many rows of the `Connection` section a shape may hold to be a neighbour: the snap's own limit for the points it reads of the shapes round a pointer.
const MAX_POINT_ROWS: usize = 256;

/// What AutoConnect made.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct AutoConnected {
    /// The new shape's `ID`.
    pub shape: u32,
    pub connector: ConnectorInfo,
    /// Where the new shape's centre is, on the page.
    pub centre: P,
}

/// A box: left, bottom, right, top.
type Rect = (f64, f64, f64, f64);

/// Refuses a Raised Bed in words.
fn refuse_bed(reader: &Reader<'_>, id: u32, at: &diacraft_doc::ShapeRef) -> Result<(), Problem> {
    if is_bed_at(reader, at) {
        return Err(Problem::bad(format!("shape {id} is a Raised Bed, which no connector joins: AutoConnect takes no bed")));
    }
    Ok(())
}

fn bounds(corners: &[P; 4]) -> Rect {
    corners
        .iter()
        .fold((f64::INFINITY, f64::INFINITY, f64::NEG_INFINITY, f64::NEG_INFINITY), |b, p| (b.0.min(p.0), b.1.min(p.1), b.2.max(p.0), b.3.max(p.1)))
}

fn centre_of(b: Rect) -> P {
    ((b.0 + b.2) / 2.0, (b.1 + b.3) / 2.0)
}

/// Whether two boxes share an area.
fn overlap(a: Rect, b: Rect) -> bool {
    a.0 < b.2 - 1.0e-9 && b.0 < a.2 - 1.0e-9 && a.1 < b.3 - 1.0e-9 && b.1 < a.3 - 1.0e-9
}

/// The gap AutoConnect leaves on a page for an arrow `dir`, in drawing units.
fn gap(reader: &Reader<'_>, page: u32, dir: Dir) -> f64 {
    let sheet = diacraft_doc::SheetRef::Page(page);
    let cell = if dir.horizontal() { "AvenueSizeX" } else { "AvenueSizeY" };
    let held = reader.number(&sheet, cell);
    if held.is_finite() && held > 0.0 { held } else { DEFAULT_GAP * crate::draw::units_per_inch(reader.doc(), page) }
}

/// The centre a new shape of `size` has beside `source` on the arrow `dir`, `gap` away, and the perpendicular step to the next place.
fn centre_for(source: Rect, dir: Dir, gap: f64, size: (f64, f64), slide: f64) -> P {
    let c = centre_of(source);
    match dir {
        Dir::Right => (source.2 + gap + size.0 / 2.0, c.1 + slide),
        Dir::Left => (source.0 - gap - size.0 / 2.0, c.1 + slide),
        Dir::Up => (c.0 + slide, source.3 + gap + size.1 / 2.0),
        Dir::Down => (c.0 + slide, source.1 - gap - size.1 / 2.0),
    }
}

/// Where a shape of `size` would have its centre beside shape `from` on the arrow `dir`: the first place, before any slide. For a
/// window to draw the preview of what an arrow offers. `None` for a shape that is not there or is a connector.
pub fn autoconnect_centre(doc: &Document, page: u32, from: u32, dir: Dir, size: (f64, f64)) -> Option<P> {
    let reader = Reader::new(doc);
    let at = reader.find(page, from)?;
    if reader.is_one_d(&diacraft_doc::SheetRef::Shape(at.clone())) {
        return None;
    }
    let source = bounds(&reader.corners(&at));
    Some(centre_for(source, dir, gap(&reader, page, dir), size, 0.0))
}

/// The middle of the side of `r` that faces `out`.
fn side_of(r: Rect, out: Dir) -> P {
    let c = centre_of(r);
    match out {
        Dir::Right => (r.2, c.1),
        Dir::Left => (r.0, c.1),
        Dir::Up => (c.0, r.3),
        Dir::Down => (c.0, r.1),
    }
}

/// The connection point of shape `at` that faces `dir` and is nearest `near`: its `IX`.
fn facing(reader: &Reader<'_>, at: &diacraft_doc::ShapeRef, dir: Dir, near: P) -> Option<u32> {
    reader
        .connection_points(at)
        .into_iter()
        .filter(|p| Dir::from_vector(p.dir_x, p.dir_y) == Some(dir))
        .min_by(|a, b| {
            let d = |p: &crate::draw::read::ConnectionPoint| (p.x - near.0).powi(2) + (p.y - near.1).powi(2);
            d(a).total_cmp(&d(b))
        })
        .map(|p| p.index)
}

/// The boxes of the top-level shapes of the page other than the connectors, guides, the source and the new shape: what a place is taken by.
fn obstacles(reader: &Reader<'_>, doc: &Document, page: u32, except: [u32; 2]) -> Vec<Rect> {
    let Some(p) = doc.page(page) else { return Vec::new() };
    p.shapes
        .iter()
        .take(MAX_OBSTACLES)
        .enumerate()
        // A guide takes no place: it is an aid that holds `ShapePermeable*` 1, and its box, if a file gives it one, is not a shape.
        .filter(|(_, s)| !except.contains(&s.id) && s.kind != diacraft_doc::ShapeType::Guide)
        .filter_map(|(i, _)| {
            let at = diacraft_doc::ShapeRef { owner: diacraft_doc::Owner::Page(page), path: vec![u32::try_from(i).ok()?] };
            if reader.is_one_d(&diacraft_doc::SheetRef::Shape(at.clone())) {
                return None;
            }
            Some(bounds(&reader.corners(&at)))
        })
        .collect()
}

/// AutoConnect: makes a shape with `make` (given the source's centre, where it is made, and returning its `ID` and whether it stands where it was made), moves it beside shape `from` on the
/// arrow `dir`, and glues a connector from `from` to it. A shape that stands where it was made, a page-sized frame (its place `GUARD`ed), is
/// not moved, and the connector goes to it there. `above` is the session's `ID` floor.
#[expect(clippy::cast_precision_loss, reason = "n is at most MAX_SLIDES (8), exact in f64")]
pub fn autoconnect(
    doc: &mut Document,
    page: u32,
    from: u32,
    dir: Dir,
    above: u32,
    make: impl FnOnce(&mut Document, P) -> Result<(u32, bool), Problem>,
) -> Result<AutoConnected, Problem> {
    require_page(doc, page)?;
    let before = doc.clone();
    let (source, source_centre, gap) = {
        let reader = Reader::new(doc);
        let at = reader.find(page, from).ok_or_else(|| Problem::bad(format!("page {page} has no shape {from}")))?;
        if reader.is_one_d(&diacraft_doc::SheetRef::Shape(at.clone())) {
            return Err(Problem::bad(format!("shape {from} is a connector and has no AutoConnect arrows")));
        }
        refuse_bed(&reader, from, &at)?;
        let source = bounds(&reader.corners(&at));
        if !(source.0.is_finite() && source.1.is_finite() && source.2.is_finite() && source.3.is_finite()) {
            return Err(Problem::failed(format!("shape {from} has no box to place a shape beside")));
        }
        (source, centre_of(source), gap(&reader, page, dir))
    };
    let (shape, stands) = make(doc, source_centre)?;
    {
        // A bed dropped from a master on an arrow, or by a program that names one, is joined to nothing either. The edit is not kept.
        let reader = Reader::new(doc);
        let at = reader.find(page, shape).ok_or_else(|| Problem::failed("the shape that was made is not on the page"))?;
        if is_bed_at(&reader, &at) {
            return Err(Problem::bad("a Raised Bed is joined by no connector: AutoConnect makes none, drop it with shape.drop"));
        }
    }
    let (now, size, blocked) = {
        let reader = Reader::new(doc);
        let at = reader.find(page, shape).ok_or_else(|| Problem::failed("the shape that was made is not on the page"))?;
        let box_now = bounds(&reader.corners(&at));
        let blocked = obstacles(&reader, doc, page, [from, shape]);
        (centre_of(box_now), (box_now.2 - box_now.0, box_now.3 - box_now.1), blocked)
    };
    // The first free place along the perpendicular: this one, then a box and a gap to one side, to the other, and so on.
    let across = if dir.horizontal() { size.1 } else { size.0 };
    let step = across + gap;
    let free = |centre: P| {
        let mine = (centre.0 - size.0 / 2.0, centre.1 - size.1 / 2.0, centre.0 + size.0 / 2.0, centre.1 + size.1 / 2.0);
        !blocked.iter().any(|b| overlap(mine, *b))
    };
    let mut target = if stands { now } else { centre_for(source, dir, gap, size, 0.0) };
    if !stands && !free(target) {
        for n in 1..=MAX_SLIDES {
            let k = n.div_ceil(2) as f64;
            let next = centre_for(source, dir, gap, size, if n % 2 == 1 { step * k } else { -step * k });
            if free(next) {
                target = next;
                break;
            }
        }
    }
    if !(target.0.is_finite() && target.1.is_finite()) {
        return Err(Problem::failed("the place beside the shape is not a place on the page"));
    }
    if !stands {
        move_shapes(doc, page, &[shape], target.0 - now.0, target.1 - now.1)?;
    }
    let (begin, end) = {
        let reader = Reader::new(doc);
        let from_at = reader.find(page, from).ok_or_else(|| Problem::failed("the shape went away"))?;
        let to_at = reader.find(page, shape).ok_or_else(|| Problem::failed("the shape went away"))?;
        let (a, b) = (bounds(&reader.corners(&from_at)), bounds(&reader.corners(&to_at)));
        (facing(&reader, &from_at, dir, side_of(a, dir)), facing(&reader, &to_at, dir.opposite(), side_of(b, dir.opposite())))
    };
    let info = attach_connector_above(doc, page, &End::Shape { id: from, point: begin }, &End::Shape { id: shape, point: end }, above.max(shape))?;
    settle(doc, &before, page, &[info.id], &[])?;
    let centre = {
        let reader = Reader::new(doc);
        reader.find(page, shape).map_or(target, |at| centre_of(bounds(&reader.corners(&at))))
    };
    Ok(AutoConnected { shape, connector: info, centre })
}

/// Whether a box has finite sides.
fn is_finite(b: Rect) -> bool {
    b.0.is_finite() && b.1.is_finite() && b.2.is_finite() && b.3.is_finite()
}

/// How far the box `b` is beyond the side of `source` that faces `dir` (0 where it touches the side or the two overlap along the arrow), and how far its centre is from
/// the line through the middle of `source` along the arrow. `None` when `b` is not beyond that side at all, or shares no extent with `source` across it.
fn lane(source: Rect, b: Rect, dir: Dir) -> Option<(f64, f64)> {
    const EPS: f64 = 1.0e-9;
    let (beyond, overlap, offset) = match dir {
        Dir::Right => (b.0 - source.2, b.3.min(source.3) - b.1.max(source.1), (centre_of(b).1 - centre_of(source).1).abs()),
        Dir::Left => (source.0 - b.2, b.3.min(source.3) - b.1.max(source.1), (centre_of(b).1 - centre_of(source).1).abs()),
        Dir::Up => (b.1 - source.3, b.2.min(source.2) - b.0.max(source.0), (centre_of(b).0 - centre_of(source).0).abs()),
        Dir::Down => (source.1 - b.3, b.2.min(source.2) - b.0.max(source.0), (centre_of(b).0 - centre_of(source).0).abs()),
    };
    (beyond >= -EPS && overlap > EPS && beyond.is_finite() && offset.is_finite()).then(|| (beyond.max(0.0), offset))
}

/// Whether a connector of the page is glued to shape `a` at one end and shape `b` at the other.
fn joined(doc: &Document, page: u32, a: u32, b: u32) -> bool {
    let Some(p) = doc.page(page) else { return false };
    let mut touching: HashMap<u32, u8> = HashMap::new();
    for c in p.connects.iter().take(MAX_CONNECTS_LOOKED_AT) {
        let bit = if c.to_sheet == a {
            1
        } else if c.to_sheet == b {
            2
        } else {
            continue;
        };
        if !c.from_cell.as_deref().is_some_and(|name| matches!(name, "BeginX" | "BeginY" | "EndX" | "EndY")) {
            continue;
        }
        if touching.len() >= MAX_JOINED_KEPT && !touching.contains_key(&c.from_sheet) {
            continue;
        }
        let held = touching.entry(c.from_sheet).or_insert(0);
        *held |= bit;
        if *held == 3 {
            return true;
        }
    }
    false
}

/// The shape a click on the arrow `dir` of shape `from` joins on `page`: the nearest neighbour in that direction, or `None` when there is none, when
/// the nearest is joined to `from` already, or when `from` is not a shape of the page that has arrows (a connector, a shape that is not there). A shape whose layers allow no
/// glue is passed over, and so is one whose `Connection` section holds more rows than a call reads. A shape that has no connection point is a neighbour like
/// any other: the connector is glued to the whole of it.
pub fn neighbour(doc: &Document, page: u32, from: u32, dir: Dir) -> Option<u32> {
    let reader = Reader::new(doc);
    let at = reader.find(page, from)?;
    if reader.is_one_d(&diacraft_doc::SheetRef::Shape(at.clone())) || is_bed_at(&reader, &at) {
        return None;
    }
    let source = bounds(&reader.corners(&at));
    if !is_finite(source) {
        return None;
    }
    let p = doc.page(page)?;
    // A shape whose layers allow no glue is not offered: no connector is glued to it. The layers' standing costs a walk of the page only when a layer is not plain.
    let no_glue: std::collections::HashSet<u32> = crate::draw::layers::page_standing(doc, page)
        .map(|standing| standing.into_iter().filter(|(_, st)| st.no_glue).map(|(id, _)| id).collect())
        .unwrap_or_default();
    // The shapes in the lane, as (distance, offset across, ID, place in the page's list).
    let mut found: Vec<(f64, f64, u32, usize)> = Vec::new();
    for (i, s) in p.shapes.iter().take(MAX_OBSTACLES).enumerate() {
        if s.id == from || s.del || s.kind == diacraft_doc::ShapeType::Guide || no_glue.contains(&s.id) {
            continue;
        }
        let Some(path) = u32::try_from(i).ok() else { break };
        let candidate = diacraft_doc::ShapeRef { owner: diacraft_doc::Owner::Page(page), path: vec![path] };
        if reader.is_one_d(&diacraft_doc::SheetRef::Shape(candidate.clone())) {
            continue;
        }
        let b = bounds(&reader.corners(&candidate));
        if let Some((distance, offset)) = lane(source, b, dir) {
            found.push((distance, offset, s.id, i));
        }
    }
    found.shared_sort_by(|x, y| x.0.total_cmp(&y.0).then(x.1.total_cmp(&y.1)).then(x.2.cmp(&y.2)));
    // The nearest that a connector can be glued to: a shape with no connection point is glued to as a whole; one whose section is past what a call reads is passed over, and so is a bed.
    let nearest = found.into_iter().find(|(.., i)| {
        let candidate = diacraft_doc::ShapeRef { owner: diacraft_doc::Owner::Page(page), path: vec![u32::try_from(*i).unwrap_or(u32::MAX)] };
        !is_bed_at(&reader, &candidate) && reader.connection_points_within(&candidate, MAX_POINT_ROWS).is_some()
    })?;
    (!joined(doc, page, from, nearest.2)).then_some(nearest.2)
}

/// The end of a connector let go on the drawn line at `at`: free, at the place of the line's path nearest `toward` (drawing units on the page), with no point made on the line.
fn loose_on_line(reader: &Reader<'_>, page: u32, at: &diacraft_doc::ShapeRef, toward: P) -> Result<End, Problem> {
    let k = crate::draw::units_per_inch(reader.doc(), page);
    let path = DrawnPath::of(reader, at, k).ok_or_else(|| Problem::failed("the path of the line cannot be read, so no place on it is joined"))?;
    let (place, _) = path.nearest(toward).ok_or_else(|| Problem::failed("the line has no path"))?;
    Ok(End::Point { x: place.0, y: place.1 })
}

/// AutoConnect to a shape that is there: glues a connector from the connection point of shape `from` that faces the arrow `dir` to shape `to`, at its point `to_point` or
/// at the one nearest the other end, and moves nothing. **A drawn line `to` that names no point is joined by a loose end**: the connector ends at the
/// place of its path nearest `toward` (drawing units on the page; the arrow's side of `from` when none is given), and nothing is made on the line. `above` is the session's `ID` floor.
/// The result's `shape` is `to` and its `centre` the middle of `to`'s box.
pub(crate) fn autoconnect_join(
    doc: &mut Document,
    page: u32,
    from: u32,
    dir: Dir,
    to: (u32, Option<u32>),
    toward: Option<P>,
    above: u32,
) -> Result<AutoConnected, Problem> {
    require_page(doc, page)?;
    let (to, to_point) = to;
    if to == from {
        return Err(Problem::bad(format!("shape {from} cannot be joined to itself: `to` names another shape")));
    }
    let before = doc.clone();
    let (begin, target) = {
        let reader = Reader::new(doc);
        let from_at = reader.find(page, from).ok_or_else(|| Problem::bad(format!("page {page} has no shape {from}")))?;
        let to_at = reader.find(page, to).ok_or_else(|| Problem::bad(format!("page {page} has no shape {to}")))?;
        for (id, at) in [(from, &from_at), (to, &to_at)] {
            // A drawn line is joined too, by a loose end: every other one-dimensional shape is a connector, which AutoConnect does not join, and nothing is
            // joined from one.
            if reader.is_one_d(&diacraft_doc::SheetRef::Shape(at.clone())) && !(id == to && is_drawn_line_at(&reader, at)) {
                return Err(Problem::bad(format!("shape {id} is a connector: AutoConnect joins shapes")));
            }
            refuse_bed(&reader, id, at)?;
        }
        let source = bounds(&reader.corners(&from_at));
        if !is_finite(source) {
            return Err(Problem::failed(format!("shape {from} has no box to join from")));
        }
        let facing_point = side_of(source, dir);
        let target = if to_point.is_none() && is_drawn_line_at(&reader, &to_at) {
            let wanted = toward.filter(|p| p.0.is_finite() && p.1.is_finite()).unwrap_or(facing_point);
            loose_on_line(&reader, page, &to_at, wanted)?
        } else {
            End::Shape { id: to, point: to_point }
        };
        (facing(&reader, &from_at, dir, facing_point), target)
    };
    let info = attach_connector_above(doc, page, &End::Shape { id: from, point: begin }, &target, above)?;
    settle(doc, &before, page, &[info.id], &[])?;
    let centre = {
        let reader = Reader::new(doc);
        let at = reader.find(page, to).ok_or_else(|| Problem::failed("the shape went away"))?;
        centre_of(bounds(&reader.corners(&at)))
    };
    Ok(AutoConnected { shape: to, connector: info, centre })
}
