use diacraft_color::Rgba;

use super::*;
use crate::painting::effects::bevel::Shading;
use crate::painting::effects::three_d::{rotation, view_of};

pub(super) fn look(turn: [[f64; 3]; 3], (front, back, lift): (f64, f64, f64)) -> SolidLook {
    SolidLook {
        m: view_of(&turn, None),
        turn,
        shear: (0.0, 0.0),
        front,
        back,
        lift,
        color: Rgba::WHITE,
        eye: Some(0.5),
        keep_text_flat: false,
        top: None,
        bottom: None,
        shading: Shading::stand_in(),
        lit_face: false,
        contour: None,
        turned: true,
    }
}

#[test]
fn a_warped_path_has_its_points_where_the_plane_puts_them() {
    let look = look(rotation(0.5, 0.0, 0.0), (0.0, 0.0, 0.0));
    let camera = Camera::new(&look, 0.4, 1.0).unwrap();
    let pin = Point::new(0.0, 0.0);
    let homography = camera.homography(pin, 0.0);
    let mut square = BezPath::new();
    push_polygon(&mut square, &[Point::new(-0.5, -0.5), Point::new(0.5, -0.5), Point::new(0.5, 0.5), Point::new(-0.5, 0.5)]);
    let warped = homography.warp(&square).unwrap();
    let at = |u: f64, v: f64| homography.apply(Point::new(u, v));
    let corners = [at(-0.5, -0.5), at(0.5, -0.5), at(0.5, 0.5), at(-0.5, 0.5)];
    let mut found = Vec::new();
    for el in warped.elements() {
        if let PathEl::MoveTo(p) | PathEl::LineTo(p) = el {
            found.push(*p);
        }
    }
    for corner in corners {
        assert!(found.iter().any(|p| p.distance(corner) < 1.0e-9), "{corner:?} in {found:?}");
    }
}
