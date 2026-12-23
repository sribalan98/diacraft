//! Auto Size, Union, Subtract and Intersect of spaces and slabs.
//!
//! **The area of a shape** is what its shown `Geometry` sections fill, built by the renderer's own builder (`diacraft_geom::build_paths_bounded`) from its effective rows and carried
//! to the page through its pose, as the shape operations read it. **What is written** is the shape's new outline in its own frame, turned and flipped as it was: its box is the
//! outline's, its `PinX` and `PinY` the box's middle, `Width` and `Height` its size, and one `Geometry` section that fills for each ring of the outline, each row a share of
//! `Width` or `Height` so that a later resize follows (the master's sections are marked deleted, `Del`). Its data, its text and its master are kept.

use std::collections::{BTreeSet, HashMap};
use std::sync::Arc;

use craft_geom::{FillRule, PathData};
use craft_pathops::{PathfinderOp, Shape as PathShape, try_pathfinder_checked, try_unite_all_with};
use diacraft_doc::{Cell, CellAddr, CellEdit, CellName, Document, Row, Section, ShapeRef, SheetRef, Value};
use diacraft_geom::{Bound, rules};
use kurbo::{BezPath, PathEl, Point, Rect, Shape as _, Size};

use super::Kind;
use super::kinds::{kind_on_page, masters_of, on_page};
use super::walls::{Band, bands, stretched};
use crate::draw::{Problem, Reader, only_path, require_shape, shape_mut, write_cells};
use crate::stencil::number_text;

/// The precision handed to the path library, as the shape operations hand it.
const PRECISION: f64 = 1.0e-5;

/// The most `Geometry` sections, rows and path elements one shape's area is read from.
const MAX_SECTIONS: usize = 64;
const MAX_ROWS: usize = 4_096;
const MAX_ELEMENTS: usize = 65_536;

/// The most shapes one Union, Subtract or Intersect takes in.
const MAX_OTHERS: usize = 256;

/// An area smaller than this, in square inches of the drawing, is none.
const NO_AREA: f64 = 1.0e-9;

/// The tolerance a curve of an outline is flattened to.
const FLATTEN: f64 = 1.0e-4;

/// A filled section an area is not read from: its number (`Geometry1` is 1) and why. A change that replaces a shape's sections would take it away unread.
#[derive(Clone, Copy)]
struct Unread {
    section: u32,
    too_long: bool,
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum Op {
    Union,
    Subtract,
    Intersect,
}

impl Unread {
    /// The words that refuse `what` on shape `id` for this section.
    fn refusal(self, id: u32, what: &str) -> Problem {
        let why = if self.too_long { format!("has more than {MAX_ROWS} rows") } else { "has rows no outline is built from".to_owned() };
        Problem::failed(format!(
            "shape {id}: its section Geometry{} {why}, so an area is not read from it and {what} would lose it: nothing was changed",
            self.section
        ))
    }
}

/// The area the shape at `at` fills, on the page: its shown sections that fill, together; and the first of them that could not be read.
fn area_of(reader: &Reader<'_>, at: &ShapeRef) -> (Option<BezPath>, Option<Unread>) {
    let sheet = SheetRef::Shape(at.clone());
    let res = reader.resolver();
    let Some(Ok(keys)) = res.effective_sections_within(&sheet, "Geometry", MAX_SECTIONS) else { return (None, None) };
    let size = Size::new(reader.number(&sheet, "Width"), reader.number(&sheet, "Height"));
    let map = reader.pose(&sheet).to_affine();
    let flag = |ix: Option<u32>, name: &str| reader.addr_number(&sheet, &CellAddr::in_section("Geometry", ix, name)) != 0.0;
    let mut all = BezPath::new();
    let mut unread: Option<Unread> = None;
    for key in keys {
        if flag(key.ix, "NoShow") || flag(key.ix, "NoFill") {
            continue;
        }
        let section = key.ix.unwrap_or(0).saturating_add(1);
        let Some(raw) = res.rows_held(&sheet, &key).filter(|n| *n > 0) else { continue };
        if raw > MAX_ROWS {
            unread.get_or_insert(Unread { section, too_long: true });
            continue;
        }
        let Some(Ok(rows)) = res.effective_rows_within(&sheet, &key, raw) else {
            unread.get_or_insert(Unread { section, too_long: false });
            continue;
        };
        let (geom, _) = reader.worked().geom_rows(&sheet, &key, &rows);
        let bound = Bound { curve_work: 1 << 24, path_elements: MAX_ELEMENTS };
        let Ok(built) = diacraft_geom::build_paths_bounded(&geom, size, rules::FILL_RUN_JOIN, bound) else {
            unread.get_or_insert(Unread { section, too_long: false });
            continue;
        };
        let mut fill = built.fill;
        fill.apply_affine(map);
        all.extend(fill);
    }
    let finite = all.elements().iter().all(|el| match el {
        PathEl::MoveTo(p) | PathEl::LineTo(p) => p.is_finite(),
        PathEl::QuadTo(a, p) => a.is_finite() && p.is_finite(),
        PathEl::CurveTo(a, b, p) => a.is_finite() && b.is_finite() && p.is_finite(),
        PathEl::ClosePath => true,
    });
    ((finite && !all.elements().is_empty()).then_some(all), unread)
}

/// The rings of a path, flattened to straight sides: each a list of corners, its last not repeating its first.
fn rings(path: &BezPath) -> Vec<Vec<Point>> {
    let mut out: Vec<Vec<Point>> = Vec::new();
    let mut ring: Vec<Point> = Vec::new();
    kurbo::flatten(path.elements().iter().copied(), FLATTEN, |el| match el {
        PathEl::MoveTo(p) => {
            if ring.len() >= 3 {
                out.push(std::mem::take(&mut ring));
            }
            ring = vec![p];
        }
        PathEl::LineTo(p) => {
            if ring.last().is_none_or(|q| q.distance(p) > FLATTEN) {
                ring.push(p);
            }
        }
        PathEl::ClosePath => {
            if ring.len() >= 2 && ring.first().zip(ring.last()).is_some_and(|(a, b)| a.distance(*b) <= FLATTEN) {
                ring.pop();
            }
            if ring.len() >= 3 {
                out.push(std::mem::take(&mut ring));
            } else {
                ring.clear();
            }
        }
        _ => {}
    });
    if ring.len() >= 3 {
        out.push(ring);
    }
    out
}

fn length_formula(of: &str, share: f64, size: f64) -> Cell {
    let value = Value::from_text(&number_text(share * size));
    if share.abs() <= f64::EPSILON {
        Cell::constant(Value::from_text("0")).with_unit("IN")
    } else if (share - 1.0).abs() <= f64::EPSILON {
        Cell::with_formula(of, Some(value)).with_unit("IN")
    } else {
        Cell::with_formula(&format!("{of}*{}", super::walls::digits(share)), Some(value)).with_unit("IN")
    }
}

/// Gives the shape at `at` the outline `outline` (on the page), in its own frame turned and flipped as it is (the module's documentation).
fn reshape(doc: &mut Document, page: u32, at: &ShapeRef, outline: &BezPath) -> Result<(), Problem> {
    let sheet = SheetRef::Shape(at.clone());
    let pose = Reader::new(doc).pose(&sheet);
    let into = pose.to_affine().inverse();
    let local: Vec<Vec<Point>> = rings(outline).into_iter().map(|r| r.into_iter().map(|p| into * p).collect()).collect();
    let Some(bounds) = local.iter().flatten().fold(None::<Rect>, |b, p| Some(b.map_or_else(|| Rect::from_points(*p, *p), |b| b.union_pt(*p)))) else {
        return Err(Problem::failed("nothing would be left of the shape"));
    };
    let (width, height) = (bounds.width(), bounds.height());
    if width <= NO_AREA || height <= NO_AREA || local.len() > MAX_SECTIONS {
        return Err(Problem::failed("the outline has no area, or too many rings for a shape"));
    }
    let middle = bounds.center();
    // The middle of the new box in the old frame is the new pin, which is the old frame's point carried to the page.
    let pin = pose.up((middle.x, middle.y));
    let inherited: BTreeSet<u32> = {
        let master = doc.shape(at).and_then(|s| s.master).and_then(|m| doc.master(m));
        master
            .and_then(|m| m.shapes.get(0))
            .map(|top| top.sheet.sections.iter().filter(|s| s.name.as_str() == "Geometry" && !s.del).filter_map(|s| s.ix).collect())
            .unwrap_or_default()
    };
    let mut sections: Vec<Section> = inherited.iter().map(|ix| Section { del: true, ..Section::new("Geometry", Some(*ix)) }).collect();
    let mut free = (0..=u32::MAX).filter(|n| !inherited.contains(n));
    for ring in &local {
        let ix = free.next().unwrap_or(u32::MAX);
        let mut section = Section::new("Geometry", Some(ix));
        for flag in ["NoFill", "NoLine", "NoShow", "NoSnap", "NoQuickDrag"] {
            // (A new section: no node of a file stands among its cells.)
            let _ = section.put_cell(&CellName::new(flag), Cell::constant(Value::from_text("0")));
        }
        for (n, p) in ring.iter().chain(ring.first()).enumerate() {
            let kind = if n == 0 { "MoveTo" } else { "LineTo" };
            let mut row = Row { ix: Some(u32::try_from(n + 1).unwrap_or(u32::MAX)), row_type: Some(Arc::from(kind)), ..Row::default() };
            // (A new row: no node of a file stands among its cells.)
            let _ = row.put_cell(&CellName::new("X"), length_formula("Width", (p.x - bounds.x0) / width, width));
            let _ = row.put_cell(&CellName::new("Y"), length_formula("Height", (p.y - bounds.y0) / height, height));
            section.append_row(Arc::new(row));
        }
        sections.push(section);
    }
    let constant = |n: f64| CellEdit::Cell(Cell::constant(Value::from_text(&number_text(n))).with_unit("IN"));
    write_cells(
        doc,
        vec![
            (sheet.clone(), CellAddr::direct("PinX"), constant(pin.0)),
            (sheet.clone(), CellAddr::direct("PinY"), constant(pin.1)),
            (sheet.clone(), CellAddr::direct("Width"), constant(width)),
            (sheet.clone(), CellAddr::direct("Height"), constant(height)),
            (sheet.clone(), CellAddr::direct("LocPinX"), CellEdit::Cell(Cell::with_formula("Width*0.5", None).with_unit("IN"))),
            (sheet, CellAddr::direct("LocPinY"), CellEdit::Cell(Cell::with_formula("Height*0.5", None).with_unit("IN"))),
        ],
    )?;
    let shape = shape_mut(doc, page, &at.path).ok_or_else(|| Problem::failed("the shape went away"))?;
    let sheet = Arc::make_mut(&mut shape.sheet);
    sheet.remove_sections(|s| s.name.as_str() == "Geometry");
    for section in sections {
        sheet.insert_section(usize::MAX, Arc::new(section));
    }
    Ok(())
}

/// The shape `id`, which must be a space or a slab of ours, and its kind.
fn area_shape(doc: &Document, page: u32, id: u32) -> Result<(ShapeRef, Kind), Problem> {
    let at = require_shape(doc, page, id)?;
    match kind_on_page(doc, page, id) {
        Some(kind @ (Kind::Space | Kind::Slab)) => Ok((at, kind)),
        _ => Err(Problem::bad(format!("shape {id} is not a space or a slab of the floor plan stencils"))),
    }
}

/// Auto Size.
pub(super) fn auto_size(doc: &mut Document, page: u32, id: u32) -> Result<(), Problem> {
    let (at, _) = area_shape(doc, page, id)?;
    let masters = masters_of(doc);
    let mut walls: Vec<Band> = bands(doc, page, &masters);
    if walls.is_empty() {
        return Ok(());
    }
    stretched(&mut walls);
    let paths: Vec<PathData> = walls.iter().map(|wall| PathData::from_bezpath(&wall.path())).collect();
    let inputs: Vec<(&PathData, FillRule)> = paths.iter().map(|p| (p, FillRule::NonZero)).collect();
    let united =
        try_unite_all_with(&inputs, PRECISION).map_err(|_| Problem::failed("the walls round the space could not be put together"))?.to_bezpath();
    let pin = Reader::new(doc).pose(&SheetRef::Shape(at.clone())).pin;
    let pin = Point::new(pin.0, pin.1);
    if united.winding(pin) != 0 {
        return Ok(());
    }
    // The room is the smallest ring of the walls' outline round the pin.
    let room = rings(&united)
        .into_iter()
        .map(|ring| {
            let mut path = BezPath::new();
            for (n, p) in ring.iter().enumerate() {
                if n == 0 { path.move_to(*p) } else { path.line_to(*p) }
            }
            path.close_path();
            path
        })
        .filter(|ring| ring.winding(pin) != 0)
        .min_by(|a, b| a.area().abs().total_cmp(&b.area().abs()));
    match room {
        Some(room) => reshape(doc, page, &at, &room),
        None => Ok(()),
    }
}

/// The shapes of the page of the kind `kind` other than `id` whose area overlaps `area`, with their areas. One that overlaps and has a section not read refuses `what`.
fn overlapping(doc: &Document, page: u32, id: u32, kind: Kind, area: &BezPath, what: &str) -> Result<Vec<(u32, ShapeRef, BezPath)>, Problem> {
    let masters: HashMap<u32, Kind> = masters_of(doc);
    let reader = Reader::new(doc);
    let bounds = area.bounding_box();
    let mut out = Vec::new();
    for (at, shape, k) in on_page(doc, page, &masters) {
        if k != kind || shape.id == id || out.len() >= MAX_OTHERS {
            continue;
        }
        let (other, unread) = area_of(&reader, &at);
        let Some(other) = other else { continue };
        if bounds.intersect(other.bounding_box()).area() <= NO_AREA {
            continue;
        }
        let both = [filled(area, 0), filled(&other, 1)];
        let common = try_pathfinder_checked(PathfinderOp::Intersect, &both, PRECISION)
            .map(|made| made.iter().map(|s| s.path.to_bezpath().area().abs()).sum::<f64>());
        if common.is_ok_and(|a| a > NO_AREA) {
            if let Some(unread) = unread {
                return Err(unread.refusal(shape.id, what));
            }
            out.push((shape.id, at, other));
        }
    }
    Ok(out)
}

/// A shape's area as the path library takes it: the odd-crossings rule.
fn filled(path: &BezPath, key: u64) -> PathShape {
    PathShape::new(PathData::from_bezpath(path), FillRule::EvenOdd, key)
}

/// Union, Subtract or Intersect of the space `id` with the shapes of its kind that overlap it.
fn combine(doc: &mut Document, page: u32, id: u32, op: Op) -> Result<(), Problem> {
    let (at, kind) = area_shape(doc, page, id)?;
    let what = match op {
        Op::Union => "a Union",
        Op::Subtract => "a Subtract",
        Op::Intersect => "an Intersect",
    };
    let (area, unread) = area_of(&Reader::new(doc), &at);
    if let Some(unread) = unread {
        return Err(unread.refusal(id, what));
    }
    let area = area.ok_or_else(|| Problem::failed(format!("shape {id} fills no area")))?;
    let others = overlapping(doc, page, id, kind, &area, what)?;
    if others.is_empty() {
        return Ok(());
    }
    let refused = |_| Problem::failed("the path library could not combine the shapes");
    let outline = match op {
        Op::Union => {
            let paths: Vec<PathData> = std::iter::once(&area).chain(others.iter().map(|(_, _, p)| p)).map(PathData::from_bezpath).collect();
            let all: Vec<(&PathData, FillRule)> = paths.iter().map(|p| (p, FillRule::EvenOdd)).collect();
            try_unite_all_with(&all, PRECISION).map_err(refused)?.to_bezpath()
        }
        Op::Subtract => {
            let mut shapes = vec![filled(&area, 0)];
            shapes.extend(others.iter().map(|(_, _, p)| filled(p, 1)));
            only_path(try_pathfinder_checked(PathfinderOp::MinusFront, &shapes, PRECISION).map_err(refused)?)
        }
        Op::Intersect => {
            let mut shapes = vec![filled(&area, 0)];
            shapes.extend(others.iter().map(|(n, _, p)| filled(p, u64::from(*n))));
            only_path(try_pathfinder_checked(PathfinderOp::Intersect, &shapes, PRECISION).map_err(refused)?)
        }
    };
    if outline.area().abs() <= NO_AREA {
        return Err(Problem::failed(format!("nothing would be left of shape {id}")));
    }
    // A Union takes the others away: each is asked as `shape.delete` asks a shape, before the outline is written.
    if op == Op::Union {
        let taken: Vec<u32> = others.iter().map(|(n, _, _)| *n).collect();
        crate::draw::protect::refuse_deleting_locked(doc, page, &taken)?;
        crate::draw::layers::refuse_locked(doc, page, &taken)?;
        crate::draw::layers::refuse_locked_in_group(doc, page, &taken, "deleted")?;
    }
    reshape(doc, page, &at, &outline)?;
    if op == Op::Union {
        let gone: BTreeSet<u32> = others.iter().map(|(n, _, _)| *n).collect();
        let paths: Vec<Vec<u32>> = others.into_iter().map(|(_, at, _)| at.path).collect();
        crate::draw::shapes::delete_paths(doc, page, paths, &gone)?;
    }
    Ok(())
}

/// Union.
pub(super) fn union(doc: &mut Document, page: u32, id: u32) -> Result<(), Problem> {
    combine(doc, page, id, Op::Union)
}

/// Subtract.
pub(super) fn subtract(doc: &mut Document, page: u32, id: u32) -> Result<(), Problem> {
    combine(doc, page, id, Op::Subtract)
}

/// Intersect.
pub(super) fn intersect(doc: &mut Document, page: u32, id: u32) -> Result<(), Problem> {
    combine(doc, page, id, Op::Intersect)
}
