use super::super::*;
use crate::read::elements::connectors::tests::*;

/// A way out of the frame as [`Place::page_direction`] puts it is read back by [`Place::local_direction`] as the same way.
#[test]
fn a_direction_placed_on_the_page_is_read_back_as_the_same_direction_of_the_frame() {
    for (place, _) in places() {
        for way in [(0.0, 1.0), (-1.0, 0.0), (0.0, -1.0), (1.0, 0.0), (0.6, -0.8)] {
            let page = place.page_direction(way);
            let back = place.local_direction(page);
            assert!(
                (back.0 - way.0).abs() < 1e-9 && (back.1 - way.1).abs() < 1e-9,
                "{place:?}: {way:?} went out as {page:?} and came back as {back:?}"
            );
        }
    }
}

/// A quarter turn gives the way out along an axis of the page exactly, so that the writer can say `left`, `right`, `up` or `down`; any other turn gives none of the four.
#[test]
fn a_quarter_turn_puts_the_way_out_on_an_axis_exactly() {
    let at = |degrees: f64, flip: (bool, bool)| Place { angle: degrees.to_radians(), flip, boxed: Boxed::Frame }.page_direction((0.0, 1.0));
    assert_eq!(at(90.0, (false, false)), (-1.0, 0.0), "up, turned a quarter counterclockwise, is left");
    assert_eq!(at(180.0, (false, false)), (0.0, -1.0));
    assert_eq!(at(270.0, (false, false)), (1.0, 0.0));
    assert_eq!(at(0.0, (false, true)), (0.0, -1.0), "mirrored top to bottom, up is down");
    let slant = at(30.0, (false, false));
    assert!(slant.0 != 0.0 && slant.1 != 0.0, "{slant:?}");
}

/// A box with no width or height has no place to say.
#[test]
fn a_frame_with_no_size_has_no_place() {
    let place = Place { angle: 0.5, flip: (false, false), boxed: Boxed::Frame };
    assert_eq!(place.page_share((0.0, 0.0), (0.0, 0.0)), None);
    assert_eq!(place.page_share((f64::NAN, 0.5), (2.0, 1.0)), None);
}
