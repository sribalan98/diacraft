use diacraft_color::Rgba;
use kurbo::Shape as _;

use super::*;
use crate::frames::par::record::Recorder;
use crate::painting::target::Paint;

fn black() -> Paint {
    Paint::Solid(Rgba::BLACK)
}

#[test]
fn the_ink_of_a_fill_and_a_round_stroke_is_their_box_and_half_the_width() {
    let mut recorder = Recorder::new(1, 1, Affine::IDENTITY);
    let square = Rect::new(10.0, 10.0, 20.0, 20.0).to_path(0.1);
    recorder.fill(&square, &black(), false);
    assert_eq!(ink_bounds(&recorder.finish().nodes, Affine::scale(2.0)), Some(Rect::new(20.0, 20.0, 40.0, 40.0)));
    let mut recorder = Recorder::new(1, 1, Affine::IDENTITY);
    recorder.stroke(&square, &Stroke::new(4.0).with_join(Join::Round).with_caps(Cap::Round), &black());
    assert_eq!(ink_bounds(&recorder.finish().nodes, Affine::IDENTITY), Some(Rect::new(8.0, 8.0, 22.0, 22.0)));
    assert_eq!(ink_bounds(&[], Affine::IDENTITY), None);
}

#[test]
fn a_blur_as_pixels_is_half_covered_at_the_edge_and_blurs_in_what_lies_past_the_pixels() {
    // A square from -10 to 10 each way, blurred by 2, seen in 10 by 1 pixels from x = 5: pixel 5 is at the right edge.
    let mut recorder = Recorder::new(1, 1, Affine::IDENTITY);
    recorder.fill(&Rect::new(-10.0, -10.0, 10.0, 10.0).to_path(0.1), &black(), false);
    let nodes = recorder.finish().nodes;
    let pixels = blurred_pixels(&nodes, 2.0, Affine::translate((-5.0, 0.0)), 10, 1);
    let alpha: Vec<u8> = pixels.data_as_u8_slice().chunks(4).map(|p| p[3]).collect();
    assert!(alpha[0] > 240, "5 inside the edge, with what is left of the pixels blurred in: {alpha:?}");
    assert!((i32::from(alpha[4]) + i32::from(alpha[5]) - 255).abs() < 16, "half covered at the edge: {alpha:?}");
    assert!(alpha[9] < 16, "{alpha:?}");
}
