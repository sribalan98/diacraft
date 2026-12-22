//! Kani proof that every point of a line has a place on the page ([`Place::page_share`]), for **every** turn, mirror and finite length above 0.
//!
//! The stub of [`Place::sin_cos`] (`turn`, in `connectors/kani_proofs.rs`) gives the sine and the cosine the harness chose: any two numbers the real
//! one can give. The harnesses there prove where on the page that place is, for level, upright and slanted lines.

use super::super::kani_proofs::{a_line, set_turn};

/// A sine or a cosine as [`Place::sin_cos`] can give it: 0, or a number from -1 to 1 that is not within twelve places of 0.
fn any_share_of_a_turn() -> f64 {
    let v: f64 = kani::any();
    kani::assume(v == 0.0 || (v.abs() >= 1.0e-12 && v.abs() <= 1.0));
    v
}

/// [`Place::page_share`] of a line, for **every** turn and mirror, every finite length above 0 and every point from its begin to its end: there is a place, and its share is 0 along an axis the
/// line has no length on.
#[kani::proof]
#[kani::stub(crate::read::elements::connectors::Place::sin_cos, super::super::kani_proofs::turn)]
fn a_point_of_a_line_has_a_place_on_the_page_at_every_turn() {
    let (sin, cos) = (any_share_of_a_turn(), any_share_of_a_turn());
    set_turn(sin, cos);
    let (w, x): (f64, f64) = (kani::any(), kani::any());
    kani::assume(w.is_finite() && w > 0.0 && x >= 0.0 && x <= w);
    let got = a_line().page_share((x, 0.0), (w, 0.0));
    assert!(got.is_some());
    if let Some((across, down)) = got {
        assert!(cos != 0.0 || across == 0.0);
        assert!(sin != 0.0 || down == 0.0);
    }
    kani::cover!((cos == 0.0) & (sin == 1.0), "an upright line");
    kani::cover!((cos != 0.0) & (sin != 0.0), "a slanted line");
}
