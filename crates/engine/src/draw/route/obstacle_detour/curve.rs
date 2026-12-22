//! The curve of a connector that passes a shape: the corners of its way held close enough that the curve stays off the shape.
//!
//! A curved connector is the cubic of along the corners of its way (`draw/route/rows/cubic.rs`), which cuts a corner, the more the longer its legs, and a long leg takes it into the
//! shape it goes round. Control points added on the legs, at the same distance from each corner, keep the curve on the legs up to there.

use super::Field;
use crate::draw::route::P;
use crate::draw::rows::cubic;

/// How far from a corner the curve may leave its legs, in clearances, the widest first.
const HOLDS: [f64; 5] = [7.0, 4.0, 2.0, 1.0, 0.5];

/// The clearance a hold is measured by when the page has none, in drawing units.
const LEAST: f64 = 0.01;

/// The control points of a curve along `corners` that meets no obstacle, or `None` when the corners alone give one.
pub(super) fn control(field: &mut Field<'_, '_>, corners: &[P]) -> Option<Vec<P>> {
    if corners.len() < 3 || !field.meets(&drawn_along(corners)) {
        return None;
    }
    let clearance = field.clearance().max(LEAST);
    let mut closest = Vec::new();
    for hold in HOLDS {
        closest = held(corners, hold * clearance);
        if !field.meets(&drawn(&closest)) {
            break;
        }
    }
    Some(closest)
}

/// `corners` with control points on their legs, so that the curve leaves a leg no more than `within` from its corner.
pub(super) fn held(corners: &[P], within: f64) -> Vec<P> {
    let last = corners.len().saturating_sub(1);
    let mut out: Vec<P> = Vec::with_capacity(corners.len().saturating_mul(3));
    for (at, leg) in corners.windows(2).enumerate() {
        let &[a, b] = leg else { continue };
        let length = (b.0 - a.0).hypot(b.1 - a.1);
        let on = |share: f64| (a.0 + (b.0 - a.0) * share, a.1 + (b.1 - a.1) * share);
        out.push(a);
        // A leg at an end holds one corner, and the curve leaves it from the end itself.
        let is_end_leg = at == 0 || at + 1 == last;
        let natural = if is_end_leg { length } else { length / 2.0 };
        if natural <= within / 2.0 || length <= 0.0 {
            continue;
        }
        let share = (within / length).min(0.5);
        match (at == 0, at + 1 == last) {
            (true, true) => {}
            (true, false) => out.push(on(1.0 - share)),
            (false, true) => out.push(on(share)),
            (false, false) if share < 0.5 => out.extend([on(share), on(1.0 - share)]),
            (false, false) => out.push(on(0.5)),
        }
    }
    out.extend(corners.last());
    out
}

/// The curve a connector draws along `corners`, as straight pieces.
pub(super) fn drawn_along(corners: &[P]) -> Vec<P> {
    cubic::curved_line(corners)
}

/// The curve that the control points `control` draw, as straight pieces.
pub(super) fn drawn(control: &[P]) -> Vec<P> {
    cubic::sample(control)
}

#[cfg(test)]
#[path = "../../../../../../unit-tests/crates/engine/src/draw/route/obstacle_detour/curve/tests.rs"]
mod tests;
