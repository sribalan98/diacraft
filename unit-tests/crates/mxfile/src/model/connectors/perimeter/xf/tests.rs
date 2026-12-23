use super::super::tests::{near, pt};
use super::*;

#[test]
fn a_point_of_the_box_goes_to_the_page_turned_and_comes_back() {
    let xf = Xf { centre: pt(250.0, 225.0), w: 100.0, h: 50.0, rotation: 90.0, flip: (false, false) };
    // The right middle (100, 25), 50 px right of the centre, is 50 px below it once the box is turned a quarter clockwise.
    assert!(near(xf.to_page(pt(100.0, 25.0)), pt(250.0, 275.0)));
    for flip in [(false, false), (true, false), (false, true), (true, true)] {
        let xf = Xf { flip, rotation: 33.0, ..xf };
        let p = pt(17.0, 9.0);
        let back = xf.to_local(xf.to_page(p));
        assert!((back.x - p.x).abs() < 1e-9 && (back.y - p.y).abs() < 1e-9, "{flip:?}: {back:?}");
    }
    let mirrored = Xf { centre: pt(0.0, 0.0), w: 10.0, h: 10.0, rotation: 0.0, flip: (true, false) };
    assert!(near(mirrored.to_page(pt(0.0, 0.0)), pt(5.0, -5.0)));
}
