//! Kani harnesses of the glue of a standard connector's ends: the page axis a glue point leaves its shape by, its number, and the better of two routes.

use super::{Route, better};

/// The tolerance of `odg_glue` (`EPS`).
const GLUE_EPS: f64 = 1.0e-9;

/// `better` of two routes given by whether each is across too narrow a gap, whether it passes near a shape, and its cost.
fn better_of(x: (bool, bool, f64), y: (bool, bool, f64)) -> Option<bool> {
    let route = |(narrow, near, cost): (bool, bool, f64)| Route { narrow, near, cost, ends: 0.0, across: None };
    better(&route(x), &route(y))
}

/// `draw::odg_glue::axes_of` and `id_of` (the page axis a standard glue point leaves its shape by, and LibreOffice's number of it) for **every** direction: none for a
/// direction that is not finite or of no length; else first a page axis, of one unit along `x` or along `y`, **along which the direction goes** (its part there has the axis's sign
/// and is not 0), along the larger part when they differ, and the other axis too only when the two parts are the same within the tolerance (at most three billionths of the larger, or
/// of an inch for a short one); and the number of each axis is its side: 0 up, 1 right, 2 down, 3 left, one number for each axis. Every direction has a number of the four.
/// **It holds for the largest parts too**: a direction whose two parts add up past the largest number (1.56E308 and 2.39E307) has a finite tolerance (the parts are halved
/// before they are added) and leaves by one axis, not both.
#[kani::proof]
fn a_glue_point_leaves_by_the_page_axis_its_direction_goes_along_and_both_only_on_a_diagonal() {
    use super::{axes_of, id_of};
    let v: (f64, f64) = (kani::any(), kani::any());
    let got = axes_of(v);
    let (ax, ay) = (v.0.abs(), v.1.abs());
    let unit = |a: (f64, f64)| (a.0.abs() == 1.0 && a.1 == 0.0) || (a.0 == 0.0 && a.1.abs() == 1.0);
    let goes = |a: (f64, f64)| a.0 * v.0 > 0.0 || a.1 * v.1 > 0.0;
    let side = |a: (f64, f64)| {
        if a.1 == 1.0 {
            0
        } else if a.0 == 1.0 {
            1
        } else if a.1 == -1.0 {
            2
        } else {
            3
        }
    };
    match got {
        [None, None] => {
            assert!(!(v.0.is_finite() && v.1.is_finite()) || ax + ay <= GLUE_EPS);
        }
        [Some(first), second] => {
            assert!(v.0.is_finite() && v.1.is_finite() && unit(first) && goes(first) && id_of(first) == side(first));
            match second {
                None => {
                    assert!(if first.0 != 0.0 { ax > ay } else { ay > ax });
                }
                Some(other) => {
                    let (hi, lo) = (ax.max(ay), ax.min(ay));
                    assert!(first.1 == 0.0 && other.0 == 0.0 && unit(other) && goes(other) && id_of(other) == side(other));
                    assert!(hi - lo <= 3.0 * GLUE_EPS * hi.max(1.0));
                }
            }
        }
        [None, Some(_)] => {
            assert!(false, "a second axis with no first");
        }
    }
    assert!(id_of(v) <= 3);
    // The shapes of the answer as booleans first: a `matches!` inside a cover is a cover for each way through the match, and the way that does not match never satisfies it.
    let (both, one) = (matches!(got, [Some(_), Some(_)]), matches!(got, [Some(_), None]));
    kani::cover!(both & (ax != ay), "a diagonal within the tolerance");
    kani::cover!(one & (ax > 1.0e300), "a long direction");
}

/// `draw::odg_glue::better` (which of two routes of a standard connector LibreOffice takes) for **every** two routes, each across too narrow a gap or not, near a shape or
/// not, and of any finite cost: one that is not across a narrow gap first, then one that keeps away from the shapes, then the cheaper by more than the tolerance; **never each better than the
/// other**, a route is never better or worse than itself, and when the order of the two is told both ways it is told the same way. (It is not told both ways always: the
/// tolerance is the first route's cost's, so in a window of about the tolerance squared one route is cheaper one way and as good the other, the second cover.)
#[kani::proof]
fn of_two_routes_the_one_across_no_narrow_gap_then_away_from_shapes_then_cheaper_is_better_and_never_both() {
    let (x, y): ((bool, bool, f64), (bool, bool, f64)) = (kani::any(), kani::any());
    // A route's cost is its length and its penalties, of finite points: an infinite cost would be a NaN under the code's difference, which Kani fails at.
    kani::assume(x.2.is_finite() && y.2.is_finite());
    let xy = better_of(x, y);
    let yx = better_of(y, x);
    if x.0 != y.0 {
        assert!(xy == Some(!x.0));
    } else if x.1 != y.1 {
        assert!(xy == Some(!x.1));
    } else if let Some(b) = xy {
        assert!(b == (x.2 < y.2) && x.2 != y.2);
    }
    assert!(!(xy == Some(true) && yx == Some(true)) && !(xy == Some(false) && yx == Some(false)));
    assert!(better_of(x, x).is_none());
    if let (Some(a), Some(b)) = (xy, yx) {
        assert!(a == !b);
    }
    kani::cover!((xy == Some(true)) & (x.0 == y.0) & (x.1 == y.1), "the cheaper of two alike");
    // The tolerance is the first route's (`EPS * (1 + |x.cost|)`), so two routes can be told apart one way and be as good the other, in a window of about EPS squared: harmless
    // (no route is ever better than one that is better than it), and the law above holds.
    kani::cover!(xy.is_some() & yx.is_none(), "two routes told apart one way and as good the other");
}
