//! **A group read in the axes of its turn**. A `draw:g` has no turn, so DiaCraft writes the members of a turned or flipped group at their pose on the
//! page and says the group's page turn and flips in its entry of the document file (`turn`), or in the pose of its face. This module puts the group back: the points the members take up on the page are
//! taken back by the inverse of the group's map, the group takes the turn, its frame and its pin, and each member is measured in that frame, its own turn and flips what is left of the page's.
//! The group is built in page terms first, so that a group round it can take it into its own frame in the same way (inner groups first).
mod axes;
mod carried;

use std::sync::Arc;

use diacraft_doc::{CellAddr, Section, Shape, Sheet};

use super::{Bounds, Built, FaceMark, Kindof, Reader, finish_member, number_of, put, units_of};
use crate::OdgError;
use crate::ext::member_positions::Positions;
use crate::index::PageShapes;
use crate::read::values::cells;
use crate::write::elements::groups::{KeptFrame, turn_of_sheet};
use crate::write::elements::own::{NO_TURN, PageTurn, wrap_turn};
use axes::Axes;
pub(super) use carried::Carried;

/// Where the group's turn comes from.
enum Source<'a> {
    /// Its entry of the document file, which keeps its frame and its turn.
    Entry(KeptFrame),
    /// Its face, which another program may have turned too.
    Face(&'a Built),
}

/// A group put on its turned frame: its size, the box it takes up on the page and its four points there.
pub(super) struct Placed {
    pub w: f64,
    pub h: f64,
    pub bounds: Bounds,
    pub corners: Box<Corners>,
}

/// The place of a turned group in the frame `Q` and its face say: the point `q` of the group's axes that its own origin is at, its size, its local pin, its pin on the page and the box of what it holds
/// in those axes.
struct Frame {
    q: (f64, f64),
    size: (f64, f64),
    loc: (f64, f64),
    pin: (f64, f64),
    holds: Bounds,
}

/// The four points a shape takes up on the page (inches, y up): the corners of a two-dimensional leaf's frame, a line's two ends twice over, or the four corners of a group's place.
pub(super) type Corners = [(f64, f64); 4];

/// The corners of the box `b`.
pub(super) fn box_corners(b: Bounds) -> Corners {
    [(b.x0, b.y0), (b.x1, b.y0), (b.x1, b.y1), (b.x0, b.y1)]
}

/// The box of the points.
fn box_of(points: &[(f64, f64)]) -> Option<Bounds> {
    let mut out: Option<Bounds> = None;
    for &(x, y) in points {
        let one = Bounds { x0: x, x1: x, y0: y, y1: y };
        out = Some(out.map_or(one, |all| all.union(one)));
    }
    out
}

/// The points a shape takes up where its box does not say them: for a group `group` (what its place gave), for a leaf the corners of its frame or a line's ends, and `None` where the
/// box's corners are them (a frame turned by a multiple of a quarter, a line along an axis).
pub(super) fn corners_of(
    kind: Kindof,
    group: Option<Box<Corners>>,
    sheet: &Sheet,
    line: Option<crate::read::elements::connectors::Line>,
) -> Option<Box<Corners>> {
    if kind == Kindof::Group { group } else { leaf_corners(sheet, line) }
}

fn leaf_corners(sheet: &Sheet, line: Option<crate::read::elements::connectors::Line>) -> Option<Box<Corners>> {
    if let Some(line) = line {
        let (b, e) = (line.begin, line.end);
        let slanted = (e.0 - b.0).abs() > NO_TURN && (e.1 - b.1).abs() > NO_TURN;
        return slanted.then(|| Box::new([b, e, b, e]));
    }
    let angle = number_of(sheet, "Angle").unwrap_or(0.0);
    if (angle * 2.0).sin().abs() <= 1e-12 {
        return None;
    }
    let (pin, w, h) = ((number_of(sheet, "PinX")?, number_of(sheet, "PinY")?), number_of(sheet, "Width")?, number_of(sheet, "Height")?);
    let (s, c) = angle.sin_cos();
    let corner = |u: f64, v: f64| (pin.0 + u * c - v * s, pin.1 + u * s + v * c);
    let (x, y) = (w / 2.0, h / 2.0);
    Some(Box::new([corner(-x, -y), corner(x, -y), corner(x, y), corner(-x, y)]))
}

/// The turn a group is read with, and where it comes from: the kept frame's `turn` (its entry's, or a flat drawing's style's), else a face that is turned or flipped (a face with a shear gives the group
/// its box alone).
fn source<'a>(kept: Option<KeptFrame>, face: Option<&'a (Built, FaceMark)>) -> Option<(PageTurn, Source<'a>)> {
    if let Some(kept) = kept
        && let Some(turn) = kept.turn
    {
        return Some((turn, Source::Entry(kept)));
    }
    let (face, _) = face.filter(|(face, _)| !face.sheared && turn_of_sheet(&face.shape.sheet) != [0.0; 3])?;
    let turn = PageTurn::NONE.then(&face.shape.sheet)?;
    Some((turn, Source::Face(face)))
}

/// **Puts a group that is turned or flipped on its frame**, `None` for a group that is not (its caller reads it as the upright box of its members, which a kept frame or a face may then
/// replace). An entry whose frame no longer fits the box of the members in its axes (another program moved, added or took away a member) warns `diacraft_group_frame_stale` and gives `None`.
pub(super) fn place(
    r: &mut Reader,
    kept: Option<KeptFrame>,
    face: Option<&(Built, FaceMark)>,
    (sheet, members, index, ordinal): (&mut Sheet, &mut [Built], &mut PageShapes, u32),
) -> Result<Option<Placed>, OdgError> {
    let Some((turn, source)) = source(kept, face) else { return Ok(None) };
    let axes = Axes::of(turn);
    // The box, in the group's axes, of the points the members take up on the page (the face is none of them).
    let q_box = box_of(&members.iter().flat_map(|m| m.points()).map(|p| axes.back(p)).collect::<Vec<_>>());
    let Some(frame) = frame_of(r, &axes, source, q_box)? else { return Ok(None) };
    let unit = members.first().map(|m| units_of(&m.shape.sheet)).or_else(|| face.map(|(face, _)| units_of(&face.shape.sheet)));
    for m in members.iter_mut() {
        move_member(r, m, &axes, frame.q, (index, ordinal))?;
    }
    put_frame(r, sheet, &frame, turn, unit.map_or((None, None), |u| (u.width, u.height)))?;
    let corners = box_corners(frame.holds).map(|p| axes.on_page(p));
    let bounds = box_of(&corners).unwrap_or(frame.holds);
    Ok(Some(Placed { w: frame.size.0, h: frame.size.1, bounds, corners: Box::new(corners) }))
}

fn frame_of(r: &mut Reader, axes: &Axes, source: Source<'_>, q_box: Option<Bounds>) -> Result<Option<Frame>, OdgError> {
    match source {
        Source::Entry(kept) => {
            let Some(holds) = q_box else { return Ok(None) };
            if !kept.fits((holds.x1 - holds.x0, holds.y1 - holds.y0)) {
                r.report.carry.stale = r.report.carry.stale.saturating_add(1);
                r.warn_counted("diacraft_group_frame_stale", 1, || {
                    "DiaCraft's frame of a group is left out where another program moved, resized, added or took away a member of the group: the group is read as the box of its members".to_owned()
                });
                return Ok(None);
            }
            let (x0, y0, _, _) = kept.members;
            let q = (holds.x0 - x0, holds.y0 - y0);
            let pin = axes.on_page((q.0 + kept.pin.0, q.1 + kept.pin.1));
            Ok(Some(Frame { q, size: kept.size, loc: kept.pin, pin, holds }))
        }
        Source::Face(face) => {
            let figure = &*face.shape.sheet;
            let number = |name: &str| number_of(figure, name).unwrap_or(0.0);
            let size = (number("Width"), number("Height"));
            let pin = (number("PinX"), number("PinY"));
            let loc = (size.0 * 0.5, size.1 * 0.5);
            let at = axes.back(pin);
            let face_box = box_of(&face.points().map(|p| axes.back(p)));
            let holds = match (q_box, face_box) {
                (Some(members), Some(face)) => members.union(face),
                (one, other) => one.or(other).unwrap_or(Bounds { x0: 0.0, x1: 0.0, y0: 0.0, y1: 0.0 }),
            };
            Ok(Some(Frame { q: (at.0 - loc.0, at.1 - loc.1), size, loc, pin, holds }))
        }
    }
}

/// The group's cells: its frame, its local pin (a pin at the middle by the formulas the box's is), its pin, its turn and its flips, as the page has them.
fn put_frame(
    r: &mut Reader,
    sheet: &mut Sheet,
    frame: &Frame,
    turn: PageTurn,
    (wu, hu): (Option<&'static str>, Option<&'static str>),
) -> Result<(), OdgError> {
    let ((w, h), (lx, ly)) = (frame.size, frame.loc);
    // "At the middle" is judged at the precision the frame was written with: the size and the pin are written as numbers of twelve places (a model's own may have nine), so half of one may be off the other by a digit.
    let tolerance = crate::write::elements::groups::tolerance(w.abs().max(h.abs()));
    let locx = if (lx - w * 0.5).abs() <= tolerance { r.forms.cell("Width*0.5", lx, wu) } else { cells::length(lx, wu) };
    let locy = if (ly - h * 0.5).abs() <= tolerance { r.forms.cell("Height*0.5", ly, hu) } else { cells::length(ly, hu) };
    for (name, cell) in [
        ("Width", cells::length(w, wu)),
        ("Height", cells::length(h, hu)),
        ("LocPinX", locx),
        ("LocPinY", locy),
        ("PinX", cells::length(frame.pin.0, wu)),
        ("PinY", cells::length(frame.pin.1, hu)),
    ] {
        put(r, sheet, name, cell)?;
    }
    if turn.angle.abs() > NO_TURN {
        put(r, sheet, "Angle", cells::angle(turn.angle))?;
    }
    let (flip_x, flip_y) = turn.mirrors();
    for (name, flipped) in [("FlipX", flip_x), ("FlipY", flip_y)] {
        if flipped {
            put(r, sheet, name, cells::plain(1.0))?;
        }
    }
    Ok(())
}

/// Takes the point of the page into the frame of the group.
fn into_frame(axes: &Axes, q: (f64, f64), p: (f64, f64)) -> (f64, f64) {
    let (u, v) = axes.back(p);
    (u - q.0, v - q.1)
}

/// Puts the member `m`, read on the page, in the frame of the group round it: its pin and ends, and for a two-dimensional shape or a group what is left of the page's turn and flips once the
/// group's are taken off. A line or a connector's route is mirrored once beside exactly one flip of the group (its frame is its ends, and a flip turns the route over across them). The places a
/// formula of the member holds are judged in this frame ([`finish_member`]).
fn move_member(r: &mut Reader, m: &mut Built, axes: &Axes, q: (f64, f64), (index, ordinal): (&mut PageShapes, u32)) -> Result<(), OdgError> {
    let one_d = m.shape.sheet.cells.contains_key("BeginX");
    take_places(&mut m.shape, axes, q);
    if one_d {
        turn_line(r, &mut m.shape, axes, m.carried)?;
    } else {
        take_turn(r, &mut m.shape, axes, m.carried)?;
    }
    if let Some(positions) = m.positions.take() {
        if positions.written.is_some() && !index.marked_groups.contains(&ordinal) {
            r.take_items(1)?;
            index.marked_groups.insert(ordinal);
        }
        let mut actual: Positions = positions.page;
        let points = [Some(positions.centre), positions.ends.map(|e| e[0]), positions.ends.map(|e| e[1])];
        for (k, point) in points.into_iter().enumerate() {
            let Some(point) = point else { continue };
            let (x, y) = into_frame(axes, q, point);
            for (at, value) in [(2 * k, x), (2 * k + 1, y)] {
                if let Some(slot) = actual.0.get_mut(at) {
                    *slot = slot.map(|_| value);
                }
            }
        }
        finish_member(r, m, &positions, actual, index)?;
        m.positions = Some(positions);
    }
    m.index_stale(index);
    Ok(())
}

/// The values of the pin and of the ends, taken into the frame of the group: the formulas stay.
fn take_places(shape: &mut Shape, axes: &Axes, q: (f64, f64)) {
    let sheet = Arc::make_mut(&mut shape.sheet);
    for (xn, yn) in [("PinX", "PinY"), ("BeginX", "BeginY"), ("EndX", "EndY")] {
        let (Some(x), Some(y)) = (number_of(sheet, xn), number_of(sheet, yn)) else { continue };
        let (u, v) = into_frame(axes, q, (x, y));
        for (name, value) in [(xn, u), (yn, v)] {
            if let Some(cell) = sheet.cells.get_mut(name) {
                cell.value = Some(cells::number(value));
            }
        }
    }
}

/// The turn and flips of a two-dimensional member or a member group in the group's frame: `gx gy (page turn - a)`, and the page flips with the group's. A turn the markup says is brought into
/// (-pi, pi]; one that DiaCraft's data says stays the number the model has (a half turn written the other way round, or more than a half turn).
fn take_turn(r: &mut Reader, shape: &mut Shape, axes: &Axes, carried: Carried) -> Result<(), OdgError> {
    let sheet = Arc::make_mut(&mut shape.sheet);
    let page = number_of(sheet, "Angle").unwrap_or(0.0);
    let (gx, gy) = axes.turn.flips;
    let own = gx * gy * (page - axes.turn.angle);
    let own = if carried.angle_stands { own } else { wrap_turn(own) };
    let own = if own.abs() <= NO_TURN { 0.0 } else { own };
    set_turn(r, sheet, "Angle", own, carried.angle, cells::angle)?;
    for (name, group, held) in [("FlipX", gx, carried.flip_x), ("FlipY", gy, carried.flip_y)] {
        let flipped = (number_of(sheet, name) == Some(1.0)) != (group < 0.0);
        set_turn(r, sheet, name, f64::from(u8::from(flipped)), held, cells::plain)?;
    }
    Ok(())
}

/// Puts `turn`, the angle a group holds in the group round it, on its sheet ([`KeptFrame::own_turn`]), where the angle it was read with is the same turn, some whole turns apart. A group that another
/// program turned keeps the angle it was read with.
pub(super) fn put_own_turn(r: &mut Reader, sheet: &mut Sheet, turn: f64) -> Result<(), OdgError> {
    let read = number_of(sheet, "Angle").unwrap_or(0.0);
    if wrap_turn(turn - read).abs() > NO_TURN {
        return Ok(());
    }
    set_turn(r, sheet, "Angle", turn, true, cells::angle)
}

/// Sets the turn or flip cell `name` to `value`: a cell DiaCraft's data holds takes the value; one the markup made goes when it is 0 (the reader makes these cells only when they are not 0).
fn set_turn(
    r: &mut Reader,
    sheet: &mut Sheet,
    name: &'static str,
    value: f64,
    held: bool,
    make: fn(f64) -> diacraft_doc::Cell,
) -> Result<(), OdgError> {
    match sheet.cells.get_mut(name) {
        Some(cell) if held || value != 0.0 => cell.value = Some(cells::number(value)),
        Some(_) => {
            sheet.remove_cell(&CellAddr::direct(name));
        }
        None if value != 0.0 => put(r, sheet, name, make(value))?,
        None => {}
    }
    Ok(())
}

/// The cached turn of a line in the group's frame, and its route turned over across its ends beside exactly one flip of the group (the route the markup gave: one DiaCraft's data holds is in the
/// line's own axes already).
fn turn_line(r: &mut Reader, shape: &mut Shape, axes: &Axes, carried: Carried) -> Result<(), OdgError> {
    let sheet = Arc::make_mut(&mut shape.sheet);
    // A dimension line says one flip by the order of its points (the bullet on flips, item 6): in a group with one flip the points are in the other order.
    if axes.mirrored() && super::is_dimension_line(sheet) {
        for (begin, end) in [("BeginX", "EndX"), ("BeginY", "EndY")] {
            let (b, e) = (sheet.cells.get(begin).and_then(|c| c.value.clone()), sheet.cells.get(end).and_then(|c| c.value.clone()));
            for (name, value) in [(begin, e), (end, b)] {
                if let Some(cell) = sheet.cells.get_mut(name) {
                    cell.value = value;
                }
            }
        }
    }
    if let (Some(bx), Some(by), Some(ex), Some(ey)) =
        (number_of(sheet, "BeginX"), number_of(sheet, "BeginY"), number_of(sheet, "EndX"), number_of(sheet, "EndY"))
    {
        let angle = (ey - by).atan2(ex - bx);
        if let Some(cell) = sheet.cells.get_mut("Angle")
            && angle.is_finite()
        {
            cell.value = Some(cells::number(angle));
        }
    }
    if !axes.mirrored() || carried.geometry {
        return Ok(());
    }
    for section in sheet.sections.iter_mut().filter(|s| s.name.as_str() == "Geometry") {
        r.take_items(section.rows.len())?;
        turn_over(r, Arc::make_mut(section));
    }
    Ok(())
}

/// The rows of a route (`MoveTo`, `LineTo` and the one cubic form of `NURBSTo` the reader makes) turned over across the line's x axis.
fn turn_over(r: &mut Reader, section: &mut Section) {
    for row in section.rows.iter_mut() {
        let curve = (row.row_type.as_deref() == Some("NURBSTo")).then(|| crate::write::splice::shapes::route::control_points(row)).flatten();
        let row = Arc::make_mut(row);
        if let Some(cell) = row.cells.get_mut("Y")
            && cell.formula.text().is_none()
            && let Some(y) = cell.value.as_ref().and_then(diacraft_doc::Value::number)
            && y != 0.0
        {
            cell.value = Some(cells::number(-y));
        }
        if let Some([x1, y1, x2, y2]) = curve
            && let Some(cell) = row.cells.get_mut("E")
        {
            let n = |v: f64| cells::number(v).text().to_owned();
            let text = format!("NURBS(1,3,1,1,{},{},0,1,{},{},0,1)", n(x1), n(-y1), n(x2), n(-y2));
            let unit = cell.unit.clone();
            *cell = r.forms.text_cell(&text, &text);
            cell.unit = unit;
        }
    }
}
