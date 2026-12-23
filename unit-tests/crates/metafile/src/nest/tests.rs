use std::sync::Arc;

use super::{merge, paint};
use crate::canvas::Canvas;
use crate::clip;
use crate::limits::Budget;
use crate::model::{
    BitmapItem, Detail, Drawn, Font, HAlign, Image, Item, Kind, LinearPaint, Paint, Picture, Placement, RadialPaint, Report, TextItem, VAlign,
};
use crate::xf::Xf;

fn picture(drawn: Drawn) -> Picture {
    Picture {
        kind: Kind::Emf,
        width: 80.0,
        height: 40.0,
        items: vec![Item { clip: 0, drawn }],
        clips: vec![Default::default()],
        report: Report::default(),
    }
}

#[test]
fn a_moved_bitmap_with_corners_that_are_not_finite_is_dropped_and_reported() {
    let mut budget = Budget::new();
    let mut outer = Canvas::new(&mut budget);
    let bitmap = BitmapItem { image: Image::Encoded(Arc::new(Vec::new())), src: None, quad: [[1.0e300, 1.0e300]; 3] };
    let inner = picture(Drawn::Bitmap(Box::new(bitmap)));
    let bound = clip::unbounded();
    assert!(merge(&mut outer, inner, &Xf::scale(1.0e10, 1.0e10), &bound, None));
    assert!(outer.items.is_empty(), "a bitmap whose moved corners are not finite is dropped");
    assert_eq!(outer.report.count(Detail::RecordSkipped), 1, "the drop is reported: {:?}", outer.report);
}

#[test]
fn a_moved_text_with_a_basis_that_is_not_finite_is_dropped_and_reported() {
    let mut budget = Budget::new();
    let mut outer = Canvas::new(&mut budget);
    let font = Font { family: Arc::from(""), bold: false, italic: false, underline: false, strike_out: false, symbol: false };
    let text = TextItem {
        text: "a".to_owned(),
        font,
        color: [0, 0, 0, 255],
        size: 10.0,
        cell: false,
        basis: [1.0e300, 0.0, 0.0, 1.0],
        placement: Placement::Flow { origin: [0.0, 0.0], h_align: HAlign::Left },
        v_align: VAlign::Baseline,
        background: None,
    };
    let inner = picture(Drawn::Text(Box::new(text)));
    let bound = clip::unbounded();
    assert!(merge(&mut outer, inner, &Xf::scale(1.0e10, 1.0e10), &bound, None));
    assert!(outer.items.is_empty(), "text whose moved basis is not finite is dropped");
    assert_eq!(outer.report.count(Detail::RecordSkipped), 1, "the drop is reported: {:?}", outer.report);
}

/// A scale that is not the same both ways, then a quarter turn and a shift: the stripes of a diagonal gradient stay stripes, and its new end
/// follows their slope, not the image of the old end.
#[test]
fn a_gradient_through_a_turn_and_a_scale_keeps_its_stripes_and_its_radii() {
    let xf = Xf::scale(2.0, 3.0).then(Xf::rotate_degrees(90.0)).then(Xf::translate(5.0, 7.0));
    let near = |got: [f64; 2], want: [f64; 2]| assert!((got[0] - want[0]).abs() < 1.0e-9 && (got[1] - want[1]).abs() < 1.0e-9, "{got:?} {want:?}");
    let stops: Arc<[(f64, [u8; 4])]> = Arc::from(vec![(0.0, [255, 0, 0, 255]), (1.0, [0, 0, 255, 255])]);
    let line = LinearPaint { start: [0.0, 0.0], end: [10.0, 10.0], stops: stops.clone() };
    let Paint::Linear(moved) = paint(&xf, &Paint::Linear(Arc::new(line))) else { panic!("a linear gradient stays one") };
    near(moved.start, [5.0, 7.0]);
    near(moved.end, [-175.0 / 13.0, 451.0 / 13.0]);
    assert_eq!(moved.stops, stops);
    let round = RadialPaint { center: [1.0, 2.0], basis: [1.0, 0.0, 0.0, 1.0], stops: stops.clone() };
    let Paint::Radial(moved) = paint(&xf, &Paint::Radial(Arc::new(round))) else { panic!("a radial gradient stays one") };
    near(moved.center, [-1.0, 9.0]);
    near([moved.basis[0], moved.basis[1]], [0.0, 2.0]);
    near([moved.basis[2], moved.basis[3]], [-3.0, 0.0]);
    assert_eq!(paint(&xf, &Paint::Solid([1, 2, 3, 4])), Paint::Solid([1, 2, 3, 4]));
}
