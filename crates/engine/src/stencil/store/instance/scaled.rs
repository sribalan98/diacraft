//! The layout of a master's drop for one scaling: its one shape, and its several top-level shapes in their joint box.

use diacraft_doc::{Master, Resolver, ShapeType};

use crate::draw::MAX_COORD;
use crate::draw::Problem;
use crate::draw::drop_scale::{Scaling, size_cells};
use crate::draw::worked::Worked;

use super::{Geometry, Layout, MAX_LISTED_MEMBERS, Member, centre_cells, descendants, geometry, is_one_d, number, page_box, top_sheet};

/// One top-level shape placed on the master's page: its position, whether it is a line, and its geometry.
type Placed = (usize, bool, Geometry);

/// The layout of a master of one shape: its ends or pin, its size, the exact cells beyond the range of eight, and how many shapes it holds.
pub(super) fn layout_one(
    master: &Master,
    only: usize,
    at: (f64, f64),
    scaling: &Scaling,
    res: &Resolver<'_>,
    worked: &Worked<'_>,
    note: Option<String>,
) -> Result<Option<Layout>, Problem> {
    let (x, y) = at;
    let shape = master.shapes.get(only).ok_or_else(|| Problem::failed("the master went away"))?;
    let sheet = top_sheet(master.id, only);
    let g = geometry(worked, &sheet);
    let ends = |name: &str| number(worked, &sheet, name);
    let (cells, line) = match (is_one_d(res, &sheet), (ends("BeginX"), ends("BeginY")), (ends("EndX"), ends("EndY"))) {
        (true, (Some(bx), Some(by)), (Some(ex), Some(ey))) => {
            let moved = if scaling.beyond() {
                // The master's length times the ratio, along its direction, centred on (x, y) (DROPSCALE-1D-1).
                let (Some(hx), Some(hy)) = (scaling.scale((ex - bx) / 2.0), scaling.scale((ey - by) / 2.0)) else { return Ok(None) };
                let moved = [x - hx, y - hy, x + hx, y + hy];
                if moved.iter().any(|v| !v.is_finite() || v.abs() > MAX_COORD) {
                    return Ok(None);
                }
                moved
            } else {
                // A line goes where the centre is: its ends are the master's, moved so that their middle is (x, y).
                let (dx, dy) = (x - (bx + ex) / 2.0, y - (by + ey) / 2.0);
                [bx + dx, by + dy, ex + dx, ey + dy]
            };
            (vec![("BeginX", moved[0]), ("BeginY", moved[1]), ("EndX", moved[2]), ("EndY", moved[3])], Some(moved))
        }
        _ => (centre_cells(&g, x, y), None),
    };
    let Some(exact) = size_cells(worked, &sheet, scaling, line.is_some()) else { return Ok(None) };
    let below = descendants(shape, MAX_LISTED_MEMBERS);
    Ok(Some(Layout {
        kind: shape.kind.clone(),
        cells,
        exact,
        factor: scaling.factor(),
        note,
        ends: line,
        members: Vec::new(),
        shapes: 1 + if below <= MAX_LISTED_MEMBERS { below } else { 0 },
    }))
}

/// The layout of a master of several top-level shapes: the joint box of the parts and a member for each.
pub(super) fn layout_many(
    master: &Master,
    many: &[usize],
    (x, y): (f64, f64),
    scaling: &Scaling,
    res: &Resolver<'_>,
    worked: &Worked<'_>,
    note: Option<String>,
) -> Result<Option<Layout>, Problem> {
    let mut placed = Vec::with_capacity(many.len());
    let ([left, bottom, width, height], below_all) = joint_box(master, many, res, worked, &mut placed);
    let below = many.len().saturating_add(below_all) <= MAX_LISTED_MEMBERS;
    let (cells, exact) = if scaling.beyond() {
        // The frame is the box times the ratio, the local pin its middle.
        let (Some(w), Some(h)) = (scaling.scale(width), scaling.scale(height)) else { return Ok(None) };
        (vec![("PinX", x), ("PinY", y)], vec![("Width", w), ("Height", h), ("LocPinX", w / 2.0), ("LocPinY", h / 2.0)])
    } else {
        (vec![("Width", width), ("Height", height), ("LocPinX", width / 2.0), ("LocPinY", height / 2.0), ("PinX", x), ("PinY", y)], Vec::new())
    };
    let mut members: Vec<Member> = Vec::with_capacity(placed.len());
    for (at, one_d, g) in placed {
        // The member's cells are its master's pin (or the ends of a line) in the frame of the group: the box's lower-left corner is
        // the origin.
        let sheet = top_sheet(master.id, at);
        let (mut cells, mut exact, mut ends) = (Vec::new(), Vec::new(), None);
        if one_d {
            let n = |name: &str| number(worked, &sheet, name).unwrap_or(0.0);
            let raw = [n("BeginX") - left, n("BeginY") - bottom, n("EndX") - left, n("EndY") - bottom];
            let names = ["BeginX", "BeginY", "EndX", "EndY"];
            let mut scaled = raw;
            if scaling.beyond() {
                for (slot, v) in scaled.iter_mut().zip(raw) {
                    let Some(v) = scaling.scale(v) else { return Ok(None) };
                    *slot = v;
                }
                exact = names.into_iter().zip(scaled).collect();
            } else {
                cells = names.into_iter().zip(scaled).collect();
            }
            ends = Some(scaled);
        } else {
            let pin = (g.pose.pin.0 - left, g.pose.pin.1 - bottom);
            if scaling.beyond() {
                let (Some(px), Some(py)) = (scaling.scale(pin.0), scaling.scale(pin.1)) else { return Ok(None) };
                exact = vec![("PinX", px), ("PinY", py)];
            } else {
                cells = vec![("PinX", pin.0), ("PinY", pin.1)];
            }
        }
        // The member that stands for a top-level shape is sized as the top-level shape is.
        let Some(sizes) = size_cells(worked, &sheet, scaling, one_d) else { return Ok(None) };
        exact.extend(sizes);
        members.push(Member { of: at, cells, exact, factor: scaling.factor(), ends, below });
    }
    Ok(Some(Layout {
        kind: ShapeType::Group,
        cells,
        exact,
        factor: scaling.factor(),
        note,
        ends: None,
        shapes: 1 + many.len() + if below { below_all } else { 0 },
        members,
    }))
}

/// The joint box of the members on the master's page: the placed top-level shapes, the box's left, bottom, width and height, and the shapes below them.
fn joint_box(master: &Master, many: &[usize], res: &Resolver<'_>, worked: &Worked<'_>, placed: &mut Vec<Placed>) -> ([f64; 4], usize) {
    let (mut left, mut bottom, mut right, mut top) = (f64::MAX, f64::MAX, f64::MIN, f64::MIN);
    let mut below_all = 0_usize;
    for at in many.iter().copied() {
        let sheet = top_sheet(master.id, at);
        let g = geometry(worked, &sheet);
        for (cx, cy) in page_box(&g) {
            left = left.min(cx);
            bottom = bottom.min(cy);
            right = right.max(cx);
            top = top.max(cy);
        }
        if let Some(shape) = master.shapes.get(at) {
            below_all = below_all.saturating_add(descendants(shape, MAX_LISTED_MEMBERS));
        }
        placed.push((at, is_one_d(res, &sheet), g));
    }
    let (width, height) = ((right - left).max(0.0), (top - bottom).max(0.0));
    ([left, bottom, width, height], below_all)
}
