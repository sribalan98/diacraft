//! The fit of one shape's frame to what it draws (for a shape with paths, for a group): the box, the cells written so that nothing moves, and the
//! check that nothing did.
//!
//! The rows are written by the refit of Edit Points with no vertex moved (`pen/vertices`), a group's members are carried into the new frame as a group is refitted,
//! and the numbers that say where a connection point, a control handle or the text block is are moved with the frame's corner. A formula of its own
//! is never overwritten: the fit is made on a copy and kept only when every point lands where it must.

use diacraft_doc::{CellAddr, Document, ShapeRef, ShapeType, SheetRef, WriteOrigin};
use diacraft_units::{Quantity, Unit};
use kurbo::{PathEl, Point, Rect, Vec2};

use crate::draw::controls::{Keeps, write_axis};
use crate::draw::group::parent_points;
use crate::draw::lift::{Affine, Lift, lift};
use crate::draw::nested::{Tie, retie, ties_to};
use crate::draw::pen::bounds::{bounds, path_of};
use crate::draw::pen::vertices::{Model, holds_guard, holds_number, move_pin, read_paths, rewrite_rows};
use crate::draw::read::Reader;
use crate::draw::refit::{can_be_carried, glued_on};
use crate::draw::shapeops::{CRow, Frame};
use crate::draw::{MAX_COORD, MAX_OWN_POINT_ROWS, MAX_REFIT_MEMBERS, Problem, settle, write_length};

/// How near the frame a shape has must be to the box of what it draws to fit it already, and how near each point must land, in inches.
const NEAR: f64 = 1.0e-6;

/// What a fit came to.
pub(super) enum Fit {
    Fitted,
    Fits,
    /// Left as it was, for this reason.
    Left(String),
}

/// The handle a drag just let go: the cells the drag wrote, each with the behaviour that placed it, and where the handle is in the shape's frame.
pub(crate) struct Dragged {
    pub axes: Vec<(CellAddr, &'static str, Keeps)>,
    pub at: (f64, f64),
}

/// The ties of a member to its group's size, and of the shape to the group round it, as they were before anything was written.
struct Ties {
    members: Vec<Tie>,
    own: Vec<Tie>,
}

impl Ties {
    fn read(doc: &Document, id: u32, at: &ShapeRef, members: &[ShapeRef]) -> Ties {
        let own = parent_of(doc, at).map(|(parent, _)| ties_to(doc, parent, std::slice::from_ref(at))).unwrap_or_default();
        Ties { members: ties_to(doc, id, members), own }
    }
}

/// The members of the group at `at` that a fit reads and carries: those that are not deleted and not guides.
fn members_of(doc: &Document, at: &ShapeRef) -> Vec<ShapeRef> {
    let Some(shape) = doc.shape(at) else { return Vec::new() };
    shape
        .children
        .iter()
        .enumerate()
        .filter(|(_, member)| !member.del && member.kind != ShapeType::Guide)
        .filter_map(|(k, _)| u32::try_from(k).ok().map(|k| at.child(k)))
        .collect()
}

/// The box round what the shape draws, in its own frame: its `Geometry` sections, those with `NoShow` left out unless all have it, and for a group its members, by the
/// measure `shape.group` uses. `None` when there is nothing.
fn drawn_box(reader: &Reader<'_>, model: &Model, members: &[ShapeRef]) -> Option<Rect> {
    let all_hidden = model.sections.iter().all(|section| section.no_show);
    let paths = model
        .sections
        .iter()
        .filter(|section| all_hidden || !section.no_show)
        .filter_map(|section| bounds(&section.rows.iter().map(|vr| vr.row.clone()).collect::<Vec<CRow>>()));
    let held = members.iter().flat_map(|member| parent_points(reader, member)).map(|p| Rect::from_points(Point::new(p.0, p.1), Point::new(p.0, p.1)));
    paths.chain(held).reduce(|a, b| a.union(b))
}

/// Why the shape at `at`, whose paths are `model`, cannot be fitted at all, in words.
fn unfittable(doc: &Document, model: &Model, at: &ShapeRef, name: &str) -> Option<String> {
    if model.cut {
        return Some(format!("{name} has more rows of geometry than are read"));
    }
    if let Some(why) = model.sections.iter().find_map(|section| section.unkept.clone()) {
        return Some(why);
    }
    let is_group = doc.shape(at).is_some_and(|shape| shape.kind == ShapeType::Group);
    (model.sections.is_empty() && !is_group).then(|| format!("{name} has no path of its own and is no group, so there is no box to fit"))
}

/// The cell of the frame that a `GUARD` keeps, if one does.
fn guarded(doc: &Document, at: &ShapeRef) -> Option<&'static str> {
    let reader = Reader::new(doc);
    let sheet = SheetRef::Shape(at.clone());
    ["Width", "Height", "PinX", "PinY"]
        .into_iter()
        .find(|name| reader.resolver().resolve(&sheet, &CellAddr::direct(name)).is_some_and(|f| holds_guard(&f)))
}

/// The cells that hold a number and say where something is in the shape's frame: its text block's pin, and the places of its connection points and controls.
fn places(doc: &Document, at: &ShapeRef) -> Result<Vec<(CellAddr, bool)>, Problem> {
    let reader = Reader::new(doc);
    let res = reader.resolver();
    let sheet = SheetRef::Shape(at.clone());
    let mut found = Vec::new();
    for (name, along_x) in [("TxtPinX", true), ("TxtPinY", false)] {
        let addr = CellAddr::direct(name);
        if res.resolve(&sheet, &addr).is_some_and(|f| f.value.cell.is_some() && holds_number(&f)) {
            found.push((addr, along_x));
        }
    }
    for name in ["Connection", "Control"] {
        let Some(Ok(keys)) = res.effective_sections_within(&sheet, name, 1) else { continue };
        for key in keys {
            let Some(Ok(rows)) = res.effective_rows_within(&sheet, &key, MAX_OWN_POINT_ROWS) else {
                return Err(Problem::failed(format!("it has more than {MAX_OWN_POINT_ROWS} rows of connection points or controls")));
            };
            for row in &rows {
                for (cell, along_x) in [("X", true), ("Y", false), ("XDyn", true), ("YDyn", false)] {
                    let held = row.cells.iter().find(|(n, _)| n.as_str() == cell);
                    if held.is_some_and(|(_, f)| f.value.cell.is_some() && holds_number(f)) {
                        found.push((CellAddr::in_row(key.name.as_str(), key.ix, row.key.clone(), cell), along_x));
                    }
                }
            }
        }
    }
    Ok(found)
}

/// Moves every number that says where something is in the frame by `by`, so that it stays where it was on the page. A formula follows the box and is left.
fn carry_places(doc: &mut Document, at: &ShapeRef, by: Vec2) -> Result<(), Problem> {
    let sheet = SheetRef::Shape(at.clone());
    for (addr, along_x) in places(doc, at)? {
        let now = Reader::new(doc).addr_number(&sheet, &addr);
        let shift = if along_x { by.x } else { by.y };
        diacraft_calc::write_value(doc, &sheet, &addr, &Quantity::new(now + shift, Unit::Inch), WriteOrigin::Drawing)?;
    }
    Ok(())
}

/// A pin in the middle of the box stays in the middle: a local pin held as a number at half the old size is written at half the new.
fn keep_middle(doc: &mut Document, at: &ShapeRef, old: (f64, f64), new: (f64, f64)) -> Result<(), Problem> {
    let sheet = SheetRef::Shape(at.clone());
    for (name, was, now) in [("LocPinX", old.0, new.0), ("LocPinY", old.1, new.1)] {
        let middle = {
            let reader = Reader::new(doc);
            reader.resolver().resolve(&sheet, &CellAddr::direct(name)).is_some_and(|f| holds_number(&f))
                && (reader.number(&sheet, name) - was / 2.0).abs() <= NEAR
        };
        if middle {
            write_length(doc, &sheet, name, now / 2.0)?;
        }
    }
    Ok(())
}

/// The members carried into the new frame by `by`, or why they cannot be: a formula of a member's place is data.
fn carry_members(doc: &mut Document, page: u32, group_id: u32, members: &[ShapeRef], by: Vec2) -> Result<Option<String>, Problem> {
    let (glued, _) = glued_on(doc, page);
    let mut items = Vec::with_capacity(members.len());
    {
        let reader = Reader::new(doc);
        for at in members {
            let Some(member) = doc.shape(at) else { continue };
            if !can_be_carried(&reader, at, group_id, &glued, member.id) {
                return Ok(Some(format!("the place of member {} of shape {group_id} follows formulas, so its frame is left as it is", member.id)));
            }
            items.push(Lift { id: member.id, at: at.clone(), by: Affine::translation(by.x, by.y) });
        }
    }
    lift(doc, &items, &glued)?;
    Ok(None)
}

/// The group a shape is in, its `ID` and its size, when it is a member.
fn parent_of(doc: &Document, at: &ShapeRef) -> Option<(u32, ShapeRef)> {
    let (_, up) = at.path.split_last()?;
    if up.is_empty() {
        return None;
    }
    let parent = ShapeRef { owner: at.owner, path: up.to_vec() };
    doc.shape(&parent).map(|shape| (shape.id, parent))
}

/// Writes the fit on `doc`, a copy: the places, the members, the rows, the frame and the pin. → why it cannot be, when it cannot.
fn write(doc: &mut Document, model: &Model, members: &[ShapeRef], rect: Rect, dragged: Option<&Dragged>) -> Result<Option<String>, Problem> {
    let frame = Frame::of(rect);
    let at = model.at.clone();
    let sheet = SheetRef::Shape(at.clone());
    let by = Vec2::new(-frame.min.x, -frame.min.y);
    let moved = by.hypot() > NEAR;
    let before = doc.clone();
    let ties = Ties::read(doc, model.id, &at, members);
    if moved {
        carry_places(doc, &at, by)?;
        if let Some(why) = carry_members(doc, model.page, model.id, members, by)? {
            return Ok(Some(why));
        }
    }
    rewrite_rows(doc, model, &frame)?;
    write_length(doc, &sheet, "Width", frame.width)?;
    write_length(doc, &sheet, "Height", frame.height)?;
    keep_middle(doc, &at, model.size, (frame.width, frame.height))?;
    for (addr, size_cell, keeps) in dragged.map(|d| d.axes.as_slice()).unwrap_or_default() {
        let along = dragged.map_or((0.0, 0.0), |d| d.at);
        let now = if *size_cell == "Width" { along.0 + by.x } else { along.1 + by.y };
        write_axis(doc, &sheet, addr, *keeps, size_cell, now)?;
    }
    let size = {
        let reader = Reader::new(doc);
        (reader.number(&sheet, "Width"), reader.number(&sheet, "Height"))
    };
    retie(doc, model.id, &ties.members, size)?;
    settle(doc, &before, model.page, &[model.id], &[])?;
    move_pin(doc, model, &frame)?;
    if let Some((parent, parent_at)) = parent_of(doc, &at) {
        let extent = {
            let reader = Reader::new(doc);
            let sheet = SheetRef::Shape(parent_at);
            (reader.number(&sheet, "Width"), reader.number(&sheet, "Height"))
        };
        retie(doc, parent, &ties.own, extent)?;
    }
    Ok(None)
}

fn near_point(a: Point, b: Point) -> bool {
    (a.x - b.x).abs() <= NEAR && (a.y - b.y).abs() <= NEAR
}

/// Whether the path `now` is the path `was` carried by `by`, element for element.
fn carried(was: &[CRow], now: &[CRow], by: Vec2) -> bool {
    let (Some(was), Some(now)) = (path_of(was), path_of(now)) else { return false };
    let (was, now) = (was.elements(), now.elements());
    was.len() == now.len()
        && was.iter().zip(now).all(|pair| match pair {
            (PathEl::MoveTo(a), PathEl::MoveTo(b)) | (PathEl::LineTo(a), PathEl::LineTo(b)) => near_point(*a + by, *b),
            (PathEl::QuadTo(a, b), PathEl::QuadTo(c, d)) => near_point(*a + by, *c) && near_point(*b + by, *d),
            (PathEl::CurveTo(a, b, c), PathEl::CurveTo(d, e, f)) => near_point(*a + by, *d) && near_point(*b + by, *e) && near_point(*c + by, *f),
            (PathEl::ClosePath, PathEl::ClosePath) => true,
            _ => false,
        })
}

/// Whether everything landed where it must: the frame is the box, the drawing is where it was on the page, and so are the members.
fn landed(was: &Document, now: &Document, model: &Model, members: &[ShapeRef], frame: &Frame) -> bool {
    let after = read_paths(now, model.page, model.id, &model.at);
    let by = Vec2::new(-frame.min.x, -frame.min.y);
    if (after.size.0 - frame.width).abs() > NEAR || (after.size.1 - frame.height).abs() > NEAR || after.sections.len() != model.sections.len() {
        return false;
    }
    let corners = [(0.0, 0.0), (model.size.0, 0.0), (0.0, model.size.1)];
    if !corners.iter().all(|&(x, y)| {
        let (a, b) = (model.pose.up((x, y)), after.pose.up((x + by.x, y + by.y)));
        near_point(Point::new(a.0, a.1), Point::new(b.0, b.1))
    }) {
        return false;
    }
    let rows_of =
        |model: &Model, si: usize| model.sections.get(si).map(|s| s.rows.iter().map(|vr| vr.row.clone()).collect::<Vec<CRow>>()).unwrap_or_default();
    if !(0..model.sections.len()).all(|si| carried(&rows_of(model, si), &rows_of(&after, si), by)) {
        return false;
    }
    let (old, new) = (Reader::new(was), Reader::new(now));
    members.iter().all(|member| {
        let (was, now) = (parent_points(&old, member), parent_points(&new, member));
        was.len() == now.len() && was.iter().zip(&now).all(|(a, b)| near_point(Point::new(a.0 + by.x, a.1 + by.y), Point::new(b.0, b.1)))
    })
}

/// Fits the frame of the shape at `at` to what it draws. `dragged` is the control handle just let go, kept where it is. The document is changed only when the fit
/// is made.
pub(super) fn fit(doc: &mut Document, page: u32, id: u32, at: &ShapeRef, dragged: Option<&Dragged>) -> Result<Fit, Problem> {
    let name = crate::draw::protect::name_of(doc, at, id);
    let model = read_paths(doc, page, id, at);
    if let Some(why) = unfittable(doc, &model, at, &name) {
        return Ok(Fit::Left(why));
    }
    let members = members_of(doc, at);
    if members.len() > MAX_REFIT_MEMBERS {
        return Ok(Fit::Left(format!("{name} has more than {MAX_REFIT_MEMBERS} members")));
    }
    let Some(rect) = drawn_box(&Reader::new(doc), &model, &members) else { return Ok(Fit::Left(format!("{name} draws nothing to fit"))) };
    if ![rect.x0, rect.y0, rect.x1, rect.y1].iter().all(|v| v.is_finite() && v.abs() <= MAX_COORD) {
        return Ok(Fit::Left(format!("what {name} draws is past any page")));
    }
    let fits = rect.x0.abs() <= NEAR && rect.y0.abs() <= NEAR && (rect.x1 - model.size.0).abs() <= NEAR && (rect.y1 - model.size.1).abs() <= NEAR;
    if fits {
        return Ok(Fit::Fits);
    }
    if let Some(cell) = guarded(doc, at) {
        return Ok(Fit::Left(format!("`{cell}` of {name} holds GUARD, so its frame is left as it is")));
    }
    let mut trial = doc.clone();
    if let Some(why) = write(&mut trial, &model, &members, rect, dragged)? {
        return Ok(Fit::Left(why));
    }
    if !landed(doc, &trial, &model, &members, &Frame::of(rect)) {
        return Ok(Fit::Left(format!("some of the points of {name} follow formulas, which would move them: it is left as it is")));
    }
    *doc = trial;
    Ok(Fit::Fitted)
}
