//! The cubic of a curved connector in the engine's routes: the line it draws, and the route it was made from. Its control points and knots are
//! `diacraft_geom::cubic`'s.

pub(crate) use diacraft_geom::cubic::{control_points, knots};

use diacraft_geom::NurbsCurve;
use diacraft_geom::cubic::{SAME, on_leg, vertices};
use diacraft_geom::kurbo::Point;

use crate::draw::route::{P, distance};

/// The straight pieces that stand for each span of the curve.
const PIECES: u32 = 8;

/// The control points a cubic is written with: three points double the middle one, since a cubic needs four.
pub(crate) fn polygon(control: &[P]) -> Vec<P> {
    match *control {
        [a, middle, b] => vec![a, middle, middle, b],
        _ => control.to_vec(),
    }
}

/// The line the cubic on `control` draws, as straight pieces. Points that give no cubic (two, or a route of no length) are joined as they are.
pub(crate) fn sample(control: &[P]) -> Vec<P> {
    let control = polygon(control);
    let knots = knots(&control);
    let points = control.iter().map(|&(x, y)| Point::new(x, y)).collect();
    let Ok(curve) = NurbsCurve::new(3.0, points, vec![1.0; control.len()], &knots) else { return control };
    let mut out: Vec<P> = control.first().copied().into_iter().collect();
    for span in knots.windows(2) {
        let &[from, to] = span else { continue };
        if to <= from {
            continue;
        }
        for piece in 1..=PIECES {
            let at = curve.eval(from + (to - from) * f64::from(piece) / f64::from(PIECES));
            out.push((at.x, at.y));
        }
    }
    out
}

/// The line a curved connector draws along the right-angle `route`, as straight pieces: the picture of the Layout and Routing tab draws the connector the page would.
pub fn curved_line(route: &[P]) -> Vec<P> {
    sample(&control_points(route))
}

/// The route `control` was made from, when it is the control points gives that route. A copy in a format whose curves are drawn through the route's own points takes it.
pub(crate) fn route_of(control: &[P]) -> Option<Vec<P>> {
    let route = vertices(control);
    let made = control_points(&route);
    (made.len() == control.len() && made.iter().zip(control).all(|(a, b)| distance(*a, *b) < SAME)).then_some(route)
}

/// Whether the curve on `control` is the straight line from its first point to its last: every control point lies on it, none behind the one before.
pub(crate) fn is_straight(control: &[P]) -> bool {
    let (Some(&a), Some(&b)) = (control.first(), control.last()) else { return false };
    let mut before = a;
    control.iter().all(|&p| {
        let ok = on_leg(a, b, p) && distance(a, p) + SAME >= distance(a, before);
        before = p;
        ok
    })
}

#[cfg(test)]
#[path = "../../../../../../unit-tests/crates/engine/src/draw/route/rows/cubic/tests.rs"]
mod tests;
