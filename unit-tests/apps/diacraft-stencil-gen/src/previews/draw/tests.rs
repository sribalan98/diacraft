use diacraft_render::{Rendered, Skipped};

use super::*;

/// A frame that drew all but what `kind` counts.
fn frame_without(kind: SkipKind) -> Rendered {
    Rendered { rgba_premul: Vec::new(), width: 0, height: 0, skipped: vec![Skipped { kind, count: 1, first: "shape 1".to_owned() }] }
}

#[test]
fn a_picture_that_lost_a_shape_to_a_bug_in_drawing_it_is_not_written() {
    assert!(whole(&frame_without(SkipKind::Guide), "the picture").is_ok(), "a guide is never drawn");
    assert!(whole(&frame_without(SkipKind::Recovered), "the picture").is_err(), "the frame met a bug");
    let lost = whole(&frame_without(SkipKind::ShapeFailed), "the picture");
    assert!(lost.is_err(), "a shape is missing from the picture and nothing says so");
}
