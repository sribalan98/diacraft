//! Groups and their frames.
//!
//! A vertex with child vertices or connectors is a group of its children in file order, to the model's depth. **A member is measured in its group's frame**:
//! its `PinX` from the group's left side and its `PinY` from the group's bottom, in inches.
//!
//! **A turned group**: draw.io saves a group's children already turned, where the model's group transform turns its members. So a member's
//! centre is turned back about the group's centre by the group's `rotation`, and its `Angle` is −(its `rotation` − the group's), both from page rotations and not
//! from a chain, so that a group in a turned group is measured the same way. A group's flips mirror its own outline, and its members are measured unflipped.
//! **A collapsed container opens expanded**: its box is its `alternateBounds`, and its children, which draw.io hid, move with its corner.

use crate::read::geom::{PX_PER_IN, Pt, Rect};

/// What a member's frame needs of its group: its box on the page and its `rotation` in degrees.
#[derive(Debug, Clone, Copy, PartialEq)]
pub(in crate::model) struct Frame {
    pub(in crate::model) rect: Rect,
    pub(in crate::model) rotation: f64,
}

/// A point turned about the origin by `degrees` clockwise on the page (y down): the turn draw.io's `rotation` makes.
pub(in crate::model) fn turn(p: Pt, degrees: f64) -> Pt {
    if !degrees.is_finite() {
        return p;
    }
    // Exact for the quarter turns that real drawings make, where a sine of 10^-16 would put noise in every pin.
    let (sin, cos) = match degrees.rem_euclid(360.0) {
        0.0 => (0.0, 1.0),
        90.0 => (1.0, 0.0),
        180.0 => (0.0, -1.0),
        270.0 => (-1.0, 0.0),
        d => d.to_radians().sin_cos(),
    };
    Pt { x: p.x * cos - p.y * sin, y: p.x * sin + p.y * cos }
}

/// The pin of a member in its group's frame, in inches: from the group's left side across, and from the group's bottom up, of the member's centre turned back by the
/// group's rotation about the group's centre. With a group that is not turned this is the centre's distance from the left side and the bottom's from the centre's y.
pub(in crate::model) fn member_pin(group: &Frame, member: &Rect) -> (f64, f64) {
    frame_point(group, member.centre())
}

/// A place of the page (px) in the frame of a group, in inches: from the group's left side across, and from its bottom up, the place turned back by the group's rotation about the
/// group's centre. A connector's ends and the places of its label are measured so.
pub(in crate::model) fn frame_point(group: &Frame, p: Pt) -> (f64, f64) {
    let gc = group.rect.centre();
    let back = turn(Pt { x: p.x - gc.x, y: p.y - gc.y }, -group.rotation);
    ((group.rect.width * 0.5 + back.x) / PX_PER_IN, (group.rect.height * 0.5 - back.y) / PX_PER_IN)
}

/// The pin of a shape that is on the page's own layer, in inches: the model's y grows up from the bottom of the page of height `page_height` inches, whose corner (the
/// first tile's) is `origin` in px.
pub(in crate::model) fn page_pin(origin: Pt, page_height: f64, member: &Rect) -> (f64, f64) {
    page_point(origin, page_height, member.centre())
}

/// A place of the page (px) as the model has it, in inches: the pin of a shape's centre, for any place.
pub(in crate::model) fn page_point(origin: Pt, page_height: f64, p: Pt) -> (f64, f64) {
    ((p.x - origin.x) / PX_PER_IN, page_height - (p.y - origin.y) / PX_PER_IN)
}

#[cfg(test)]
#[path = "../../../../../unit-tests/crates/mxfile/src/model/drawing/groups/tests.rs"]
mod tests;
