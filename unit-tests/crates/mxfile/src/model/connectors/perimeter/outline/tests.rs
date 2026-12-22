use super::super::crossing;
use super::super::tests::{near, pt};
use super::*;

#[test]
fn a_ray_from_the_centre_meets_a_box_an_ellipse_and_a_polygon() {
    let rect = crossing(&Outline::Rect, 100.0, 50.0, pt(150.0, 25.0));
    assert!(near(rect, pt(100.0, 25.0)));
    let diag = crossing(&Outline::Rect, 100.0, 100.0, pt(200.0, 200.0));
    assert!(near(diag, pt(100.0, 100.0)));
    let disc = crossing(&Outline::Ellipse { rx: 50.0, ry: 50.0 }, 100.0, 100.0, pt(100.0, 100.0));
    let half = 50.0 * std::f64::consts::FRAC_1_SQRT_2;
    assert!(near(disc, pt(50.0 + half, 50.0 + half)));
    let rhombus = Outline::Poly(vec![pt(50.0, 0.0), pt(100.0, 50.0), pt(50.0, 100.0), pt(0.0, 50.0)]);
    assert!(near(crossing(&rhombus, 100.0, 100.0, pt(100.0, 100.0)), pt(75.0, 75.0)));
    // Nothing to aim at, or no box: the centre.
    assert!(near(crossing(&Outline::Rect, 100.0, 50.0, pt(50.0, 25.0)), pt(50.0, 25.0)));
    assert!(near(crossing(&Outline::Rect, 0.0, 0.0, pt(5.0, 5.0)), pt(0.0, 0.0)));
    assert!(near(crossing(&Outline::Rect, 100.0, 50.0, pt(f64::NAN, 1.0)), pt(50.0, 25.0)));
}
