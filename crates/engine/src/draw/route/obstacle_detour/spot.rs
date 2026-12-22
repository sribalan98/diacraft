//! Where the label of a connector stands when the place its path gives would lie on a shape: the nearest place along the path that is clear.

use diacraft_route::{Point, Rect};

use super::{Field, P};
use crate::draw::label::Own;

/// How many places are tried on each side of the middle of the path.
const STEPS: u32 = 20;

/// Where a label may stand.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(super) enum Spot {
    /// Where the path puts it by itself.
    AsRouted,
    At(P),
    /// No place along the path is clear.
    None,
}

/// The place of `label` on the way along `corners`, which the connector draws as `drawn`. `kept` is a place a layout kept for it, tried first after its own.
pub(super) fn find(field: &mut Field<'_, '_>, corners: &[P], drawn: &[P], label: Own, kept: Option<P>) -> Spot {
    let Some(own) = label.place(corners) else { return Spot::AsRouted };
    if is_clear(field, own, label.size) {
        return Spot::AsRouted;
    }
    if let Some(kept) = kept.filter(|kept| is_clear(field, *kept, label.size)) {
        return Spot::At(kept);
    }
    // The middles of the inner legs, where a label sits best, then places at even steps from the middle out.
    let legs = corners.windows(2).skip(1).take(corners.len().saturating_sub(3));
    let mut middles: Vec<P> = legs.filter_map(|leg| Some(((leg.first()?.0 + leg.get(1)?.0) / 2.0, (leg.first()?.1 + leg.get(1)?.1) / 2.0))).collect();
    let from_own = |p: &P| (p.0 - own.0).hypot(p.1 - own.1);
    middles.sort_by(|a, b| from_own(a).total_cmp(&from_own(b)));
    let length: f64 = drawn.windows(2).map(leg_length).sum();
    let steps = (1..=STEPS).flat_map(|step| [0.5, -0.5].map(|half| 0.5 + half * f64::from(step) / f64::from(STEPS + 1)));
    for at in middles.into_iter().chain(steps.filter_map(|share| along(drawn, share * length))) {
        if is_clear(field, at, label.size) {
            return Spot::At(at);
        }
    }
    Spot::None
}

fn leg_length(leg: &[P]) -> f64 {
    let (Some(a), Some(b)) = (leg.first(), leg.get(1)) else { return 0.0 };
    (b.0 - a.0).hypot(b.1 - a.1)
}

/// The point of `path` at `distance` from its begin.
fn along(path: &[P], distance: f64) -> Option<P> {
    let mut walked = 0.0;
    for leg in path.windows(2) {
        let (length, &[a, b]) = (leg_length(leg), leg) else { continue };
        if length > 0.0 && walked + length >= distance {
            let share = ((distance - walked) / length).clamp(0.0, 1.0);
            return Some((a.0 + (b.0 - a.0) * share, a.1 + (b.1 - a.1) * share));
        }
        walked += length;
    }
    path.last().copied()
}

/// Whether a label of `size` with its middle at `at` lies on no obstacle.
fn is_clear(field: &mut Field<'_, '_>, at: P, size: P) -> bool {
    let half = (size.0 / 2.0, size.1 / 2.0);
    let label = Rect::of(Point::new(at.0 - half.0, at.1 - half.1), Point::new(at.0 + half.0, at.1 + half.1));
    let query = field.scene.obstacles().query(&label, field.work);
    let meets = |r: &Rect| r.x0 < label.x1 && r.x1 > label.x0 && r.y0 < label.y1 && r.y1 > label.y0;
    !query.cut && !query.hits.iter().any(|o| !field.exempt.contains(&o.id) && meets(&o.rect))
}

#[cfg(test)]
#[path = "../../../../../../unit-tests/crates/engine/src/draw/route/obstacle_detour/spot/tests.rs"]
mod tests;
