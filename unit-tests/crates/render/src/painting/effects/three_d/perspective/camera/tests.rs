use kurbo::Point;

use super::super::tests::look;
use super::*;
use crate::painting::effects::three_d::rotation;

#[test]
fn the_homography_of_the_front_plane_is_the_projection_of_its_points() {
    let look = look(rotation(0.4, -0.3, 0.2), (0.1, -0.2, 0.0));
    let camera = Camera::new(&look, 0.5, 1.2).unwrap();
    let pin = Point::new(2.0, 3.0);
    let homography = camera.homography(pin, look.front);
    for (u, v) in [(0.0, 0.0), (0.7, -0.4), (-0.9, 0.8), (1.1, 1.1)] {
        let by_point = camera.seen(camera.view(u, v, look.front)).unwrap();
        let got = homography.apply(Point::new(pin.x + u, pin.y + v));
        assert!((got.x - (pin.x + by_point.x)).abs() < 1.0e-9 && (got.y - (pin.y + by_point.y)).abs() < 1.0e-9, "{u} {v}: {got:?} {by_point:?}");
    }
}

#[test]
fn a_solid_that_comes_near_the_eye_cannot_be_seen_and_one_far_from_it_can() {
    let lifted = look(rotation(0.0, 0.0, 0.0), (100.0, 99.8, 100.0));
    assert!(Camera::new(&lifted, 0.5, 1.0).is_err(), "a lift of 100 inches toward the viewer");
    let fine = look(rotation(0.4, 0.2, 0.0), (0.2, -0.2, 0.0));
    assert!(Camera::new(&fine, 0.5, 1.0).is_ok());
    let mut hostile = look(rotation(0.4, 0.2, 0.0), (0.2, -0.2, 0.0));
    hostile.turn[1][1] = f64::NAN;
    assert!(Camera::new(&hostile, 0.5, 1.0).is_err(), "a turn that is not a number");
    let nothing = look(rotation(0.4, 0.2, 0.0), (0.0, 0.0, 0.0));
    assert!(Camera::new(&nothing, 0.5, 0.0).is_err(), "a frame with no size has no eye");
}
