//! The end of a floating end on the bend next to it (S-R58 point 5).

use super::super::Tgt;
use crate::model::connectors::perimeter::{self, Outline};
use crate::read::geom::Pt;

/// Where the end of `tgt` lies, in the shape's own box, for the place `toward` of the page it aims at: a box's nearest point, on another outline the level or upright line
/// through `toward`, and on the line from the shape's centre when `toward` is within the box, no such line meets the shape, or the shape is turned by no quarter turn.
pub(super) fn end(tgt: &Tgt<'_>, outline: &Outline, toward: Pt) -> Pt {
    let (w, h) = (tgt.xf.w, tgt.xf.h);
    let local = tgt.xf.to_local(toward);
    let from_centre = || perimeter::crossing(outline, w, h, local);
    let turn = tgt.xf.rotation.rem_euclid(90.0);
    let within_across = (0.0..=w).contains(&local.x);
    let within_down = (0.0..=h).contains(&local.y);
    if !(turn < 1.0e-9 || turn > 90.0 - 1.0e-9) || (within_across && within_down) {
        return from_centre();
    }
    if let Outline::Rect = outline {
        return Pt { x: local.x.max(0.0).min(w), y: local.y.max(0.0).min(h) };
    }
    let on_line = if within_down {
        perimeter::on_line(outline, w, h, true, local.y, local.x < w * 0.5).map(|x| Pt { x, y: local.y })
    } else if within_across {
        perimeter::on_line(outline, w, h, false, local.x, local.y < h * 0.5).map(|y| Pt { x: local.x, y })
    } else {
        None
    };
    on_line.unwrap_or_else(from_centre)
}
