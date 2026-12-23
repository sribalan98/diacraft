//! The sides of the page an end may take (S-R30), as draw.io gives them.
//!
//! * **Only two kinds of connector read a `portConstraint`**: `orthogonalEdgeStyle` with no waypoint, and `entityRelationEdgeStyle` with waypoints or without.
//! * **The sides are the page's.** No flip, group or `direction` turns them. With `portConstraintRotation=1` the shape's own `rotation` turns them, by quarter turns.
//! * **An entity-relation end** knows left and right alone.
//! * **The end lies** where a level or upright line from the shape's centre meets the outline on that side.

mod other;

use super::{Ctx, EAST, NORTH, SOUTH, Spec, Tgt, WEST, Which, port_sides};
use crate::model::connectors::perimeter::{self, Outline};
use crate::read::cells::Role;
use crate::read::geom::Pt;
use crate::style::{Key, Style};
pub(super) use other::Other;

/// The sides of the page an end at `shape` may take, as bits of [`port_sides`]; 0 for any. They are the shape's `portConstraint`, or `connector`'s when the shape has none, turned
/// by the shape's own `rotation` when it has `portConstraintRotation=1`.
pub(super) fn allowed(shape: &Style, connector: Option<&str>) -> u8 {
    let sides = shape.text(Key::PortConstraint).or(connector).map_or(0, port_sides);
    if shape.flag(Key::PortConstraintRotation) { turned(sides, quarters(shape.rotation())) } else { sides }
}

/// The quarter turns clockwise by which `rotation` (degrees clockwise) turns the sides: none up to 45 degrees either way, a half turn from 135, else one its way.
fn quarters(rotation: f64) -> u8 {
    let angle = rotation.rem_euclid(360.0);
    let angle = if angle > 180.0 { angle - 360.0 } else { angle };
    if angle.abs() <= 45.0 {
        0
    } else if angle.abs() >= 135.0 {
        2
    } else if angle > 0.0 {
        1
    } else {
        3
    }
}

/// `sides` after `quarters` quarter turns clockwise on the page.
fn turned(sides: u8, quarters: u8) -> u8 {
    (0..quarters).fold(sides, |now, _| {
        [(NORTH, EAST), (EAST, SOUTH), (SOUTH, WEST), (WEST, NORTH)].iter().filter(|(from, _)| now & from != 0).fold(0, |out, (_, to)| out | to)
    })
}

/// The side a port is met on by an entity-relation end: left in the left half of its parent, right in the right half. `None` for a shape that no shares of a parent's box place.
pub(super) fn port_half(cx: &Ctx<'_>, tgt: &Tgt<'_>) -> Option<u8> {
    let parent = tgt.cell.geometry.as_deref().filter(|g| g.relative).and(tgt.cell.parent)?;
    cx.graph.cell(parent).filter(|c| matches!(c.role, Role::Shape | Role::Port))?;
    let place = cx.walk.places.get(parent.index())?;
    Some(if tgt.xf.centre.x < place.rect.centre().x { WEST } else { EAST })
}

/// The side an entity-relation end takes: the left one for `west` and, for two opposite sides or none, when the other end lies wholly left of this shape (a port by the half
/// of its parent it is in, a source whose target is free never); else the right one.
pub(super) fn entity_relation(which: Which, spec: &Spec<'_>, tgt: &Tgt<'_>, other: &Other<'_, '_>) -> u8 {
    match spec.sides {
        WEST => WEST,
        sides if sides == 0 || sides == EAST | WEST => spec.port_half.unwrap_or_else(|| {
            let wholly_left = other.right_edge().is_some_and(|x| x < tgt.xf.upright_box().x);
            if wholly_left && !(which == Which::Source && other.free()) { WEST } else { EAST }
        }),
        _ => EAST,
    }
}

/// Where a level or upright line from `from`, the shape's centre or its routing centre, meets the outline on the side of the page `side`, in the shape's own box.
pub(super) fn point(tgt: &Tgt<'_>, outline: &Outline, side: u8, from: Pt) -> Pt {
    let (w, h) = (tgt.xf.w, tgt.xf.h);
    let (dx, dy) = match side {
        NORTH => (0.0, -1.0),
        SOUTH => (0.0, 1.0),
        EAST => (1.0, 0.0),
        _ => (-1.0, 0.0),
    };
    let (lx, ly) = tgt.xf.dir_to_local(dx, dy);
    let ray = || perimeter::crossing(outline, w, h, Pt { x: w * 0.5 + lx, y: h * 0.5 + ly });
    if (from.x - tgt.xf.centre.x).abs() < 1.0e-6 && (from.y - tgt.xf.centre.y).abs() < 1.0e-6 {
        return ray();
    }
    // A line off the centre is level or upright in the shape's box, as it is on the page after quarter turns.
    let start = tgt.xf.to_local(from);
    let level = lx.abs() > ly.abs();
    let at = if level { start.y.clamp(0.0, h.max(0.0)) } else { start.x.clamp(0.0, w.max(0.0)) };
    let met = perimeter::on_line(outline, w, h, level, at, if level { lx < 0.0 } else { ly < 0.0 });
    met.map_or_else(ray, |reached| if level { Pt { x: reached, y: at } } else { Pt { x: at, y: reached } })
}
