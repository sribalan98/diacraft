use std::sync::Arc;

use super::merge;
use crate::canvas::Canvas;
use crate::clip;
use crate::limits::Budget;
use crate::model::{BitmapItem, Detail, Drawn, Font, HAlign, Image, Item, Kind, Picture, Placement, Report, TextItem, VAlign};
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
