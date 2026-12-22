use diacraft_doc::{Owner, SheetRef};

use crate::draw::arrange::Rect;
use crate::draw::read::Reader;

use super::super::tests::grouped;
use super::*;

fn rect_of(x0: f64, y0: f64, x1: f64, y1: f64) -> Rect {
    Rect { x0, y0, x1, y1 }
}

#[test]
fn a_box_that_the_members_have_off_the_origin_or_the_size_is_not_the_frame() {
    let (doc, _, group) = grouped(2);
    let at = doc.find_shape(Owner::Page(1), group).unwrap();
    let reader = Reader::new(&doc);
    let frame = Frame::of(&reader, &SheetRef::Shape(at));
    let (w, h) = frame.size;
    assert!(frame.is_the_box(&rect_of(0.0, 0.0, w, h)));
    for (name, off) in [
        ("x0", rect_of(0.5, 0.0, w, h)),
        ("y0", rect_of(0.0, 0.5, w, h)),
        ("x1", rect_of(0.0, 0.0, w + 0.5, h)),
        ("y1", rect_of(0.0, 0.0, w, h + 0.5)),
    ] {
        assert!(!frame.is_the_box(&off), "{name}");
    }
    // A millionth of an inch is the same box and two millionths are not.
    assert!(frame.is_the_box(&rect_of(0.0, 0.0, w + 0.5e-6, h)));
    assert!(!frame.is_the_box(&rect_of(0.0, 0.0, w + 2.0e-6, h)));
    assert!(frame.is_the_box(&rect_of(-0.5e-6, -0.5e-6, w, h)));
    assert!(!frame.is_the_box(&rect_of(-2.0e-6, 0.0, w, h)));
    assert!(!frame.is_the_box(&rect_of(0.0, -2.0e-6, w, h)));
}

#[test]
fn the_pin_of_a_frame_is_the_middle_of_its_box_or_it_is_not_the_box() {
    let (doc, _, group) = grouped(2);
    let at = doc.find_shape(Owner::Page(1), group).unwrap();
    let reader = Reader::new(&doc);
    let mut frame = Frame::of(&reader, &SheetRef::Shape(at));
    let on = rect_of(0.0, 0.0, frame.size.0, frame.size.1);
    assert!(frame.is_the_box(&on));
    frame.pose.loc.0 += 0.25;
    assert!(!frame.is_the_box(&on), "a local pin off the middle in x");
    frame.pose.loc.0 -= 0.25;
    frame.pose.loc.1 += 0.25;
    assert!(!frame.is_the_box(&on), "a local pin off the middle in y");
}
