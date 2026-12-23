use super::super::tests::{circle, near, rectangle, triangle};
use super::*;

#[test]
fn the_nearest_place_of_an_outline_is_a_place_of_the_outline_and_none_for_a_box() {
    let b = ((0.0, 0.0), (2.0, 2.0));
    let (ring, wedge, square) = (circle(b), triangle(b), rectangle(b));
    // A circle: on the line to its middle, outside it and inside it.
    assert!(near(Edge::Paths(&ring).nearest((4.0, 5.0)).unwrap(), (1.6, 1.8)));
    assert!(near(Edge::Paths(&ring).nearest((1.5, 1.0)).unwrap(), (2.0, 1.0)));
    // A triangle: on its left edge where that is nearest, at its point and at its base.
    assert!(near(Edge::Paths(&wedge).nearest((-1.0, 1.0)).unwrap(), (0.2, 0.4)));
    assert!(near(Edge::Paths(&wedge).nearest((1.0, 5.0)).unwrap(), (1.0, 2.0)));
    assert!(near(Edge::Paths(&wedge).nearest((1.0, -3.0)).unwrap(), (1.0, 0.0)));
    // A box that is drawn gives the place of the box.
    assert!(near(Edge::Paths(&square).nearest((3.0, 1.5)).unwrap(), (2.0, 1.5)));
    // Nothing to look at: the box has no paths, an outline can have none, and a place that is no number is nowhere.
    assert_eq!(Edge::Box.nearest((1.0, 1.0)), None);
    assert_eq!(Edge::Paths(&[]).nearest((1.0, 1.0)), None);
    assert_eq!(Edge::Paths(&wedge).nearest((f64::NAN, 1.0)), None);
    assert_eq!(Edge::Paths(&wedge).nearest((1.0, f64::INFINITY)), None);
}
