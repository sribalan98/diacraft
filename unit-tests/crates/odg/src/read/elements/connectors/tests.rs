use super::*;

/// The turns, mirrors and boxes a shape of the file can have, with the sizes the checks use.
pub(super) fn places() -> Vec<(Place, (f64, f64))> {
    let mut out = Vec::new();
    for degrees in [0.0_f64, 30.0, 45.0, 90.0, 135.0, 180.0, 270.0, -60.0, 359.0] {
        for flip in [(false, false), (true, false), (false, true), (true, true)] {
            for boxed in [Boxed::Frame, Boxed::Ellipse] {
                for size in [(3.0, 2.0), (1.5, 4.0), (2.0, 2.0)] {
                    out.push((Place { angle: degrees.to_radians(), flip, boxed }, size));
                }
            }
        }
    }
    out
}

/// **The writer's place is read back as the point by the reader's own mapping**: a point of the shape's frame as [`Place::page_share`] puts it, written as LibreOffice's own
/// form (10 cm of a length for the whole box) and read by [`placed`], is the same point of the frame, for every turn, mirror and box.
#[test]
fn a_point_placed_on_the_page_is_read_back_as_the_same_point_of_the_frame() {
    for (place, size) in places() {
        for (x, y) in [(0.0, 0.0), (1.0, 0.0), (0.5, 1.0), (0.25, 0.75), (0.9, 0.1), (0.0, 0.5), (1.0, 1.0), (1.4, -0.2)] {
            let local = (x * size.0, y * size.1);
            let (sx, sy) = place.page_share(local, size).expect("a box with a size");
            let (gx, gy) = placed(place, size, (sx * 10_000.0, sy * 10_000.0), None);
            let (rx, ry) = (gx.at(size), gy.at(size));
            assert!(
                (rx - local.0).abs() < 1e-9 && (ry - local.1).abs() < 1e-9,
                "{place:?} {size:?}: ({x}, {y}) came back as ({rx}, {ry}) of {local:?}"
            );
        }
    }
}
