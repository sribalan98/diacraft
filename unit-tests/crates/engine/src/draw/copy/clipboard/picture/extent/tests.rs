use diacraft_color::Rgba;
use kurbo::{Cap, Line};

use super::*;

fn black() -> Paint {
    Paint::Solid(Rgba::BLACK)
}

fn square(x: f64, y: f64, side: f64) -> BezPath {
    Rect::new(x, y, x + side, y + side).to_path(0.001)
}

#[test]
fn a_masked_layer_is_measured_by_its_content_and_not_by_its_mask() {
    // A glow's content reaches past its shape, and its mask paints nothing: the picture of a copied shape must hold the one and not the other.
    let mut e = Extent::new();
    assert!(e.can_mask(), "a glow is measured, not left out");
    let layer = diacraft_render::Layer { area: Rect::new(0.0, 0.0, 10.0, 10.0), reach: 0.0, outside: true, opacity: 1.0 };
    assert_eq!(e.layer_pixels(&layer), Some(0), "nothing is held for it");
    e.push_mask(&layer);
    e.fill(&square(5.0, 5.0, 1.0), &black(), false);
    e.mask_content();
    assert_eq!(e.whole_pixels(), None, "the mask paints nothing");
    e.fill(&square(1.0, 1.0, 1.0), &black(), false);
    e.pop_mask();
    assert_eq!(e.whole_pixels(), Some([95.0, -193.0, 193.0, -95.0]));
}

#[test]
fn a_moved_drawing_is_measured_where_it_is_moved_to_and_no_farther_than_its_layer() {
    // A reflection: the copy is mirrored below y = 1 and shows only as far down as its layer's area.
    let mut e = Extent::new();
    let layer = diacraft_render::Layer { area: Rect::new(0.0, 0.5, 10.0, 1.0), reach: 0.0, outside: false, opacity: 1.0 };
    e.push_mask(&layer);
    e.mask_content();
    e.push_transform(Affine::new([1.0, 0.0, 0.0, -1.0, 0.0, 2.0]));
    e.fill(&square(1.0, 1.0, 1.0), &black(), false);
    e.pop_transform();
    e.pop_mask();
    assert_eq!(e.whole_pixels(), Some([95.0, -97.0, 193.0, -47.0]));
    // Unmoved again afterwards.
    e.fill(&square(1.0, 1.0, 1.0), &black(), false);
    assert_eq!(e.whole_pixels(), Some([95.0, -193.0, 193.0, -47.0]));
    // A drawing cut short inside a layer and a transform leaves neither in force.
    let mark = e.mark();
    e.push_mask(&layer);
    e.mask_content();
    e.push_transform(Affine::translate((50.0, 0.0)));
    e.fill(&square(1.0, 0.5, 0.5), &black(), false);
    e.rewind(mark);
    assert_eq!(e.whole_pixels(), Some([95.0, -193.0, 193.0, -47.0]), "the layer cut short is dropped");
    e.fill(&square(1.0, 1.0, 1.0), &black(), false);
    assert_eq!(e.whole_pixels(), Some([95.0, -193.0, 193.0, -47.0]), "and nothing is moved");
}

#[test]
fn the_box_is_of_what_is_painted_in_whole_pixels_with_a_margin() {
    let mut e = Extent::new();
    assert_eq!(e.whole_pixels(), None, "nothing painted");
    e.fill(&square(1.0, 1.0, 1.0), &Paint::Solid(Rgba { r: 0, g: 0, b: 0, a: 0 }), false);
    assert_eq!(e.whole_pixels(), None, "a clear paint leaves no mark");
    e.fill(&square(1.0, 1.0, 1.0), &black(), false);
    // x from 96 to 192, y down from -192 to -96, and a pixel on each side.
    assert_eq!(e.whole_pixels(), Some([95.0, -193.0, 193.0, -95.0]));
    // A stroke reaches half its width past its path, its round caps (kurbo's default) past its ends.
    let mut e = Extent::new();
    e.stroke(&Line::new((1.0, 1.0), (2.0, 1.0)).to_path(0.001), &Stroke::new(0.5), &black());
    assert_eq!(e.whole_pixels(), Some([71.0, -121.0, 217.0, -71.0]));
}

#[test]
fn ink_a_clip_that_is_no_rectangle_takes_away_does_not_widen_the_box() {
    let mut triangle = BezPath::new();
    triangle.move_to((0.0, 0.0));
    triangle.line_to((2.0, 0.0));
    triangle.line_to((0.0, 2.0));
    triangle.close_path();
    let mut e = Extent::new();
    e.push_clip(&triangle);
    e.fill(&square(1.25, 1.25, 0.5), &black(), false);
    assert_eq!(e.whole_pixels(), None, "in the box of the triangle and outside it");
    // The part of this square inside the triangle runs from 0.5 to 1.5 in, both ways.
    e.fill(&square(0.5, 0.5, 1.5), &black(), false);
    assert_eq!(e.whole_pixels(), Some([47.0, -145.0, 145.0, -47.0]));
}

#[test]
fn a_clip_past_its_points_holds_no_more_subpaths_than_points() {
    let mut path = BezPath::new();
    for n in 0..5_000 {
        path.move_to((f64::from(n), 0.0));
    }
    let (subpaths, past) = subpaths_of(&path);
    assert!(past && outline_of(&path).is_empty());
    assert!(subpaths.len() <= MAX_CLIP_POINTS, "{} subpaths held", subpaths.len());
}

#[test]
fn a_clip_cuts_the_box_and_a_blur_widens_it() {
    let mut e = Extent::new();
    e.push_clip(&square(0.0, 0.0, 1.0));
    e.fill(&square(0.5, 0.5, 10.0), &black(), false);
    assert_eq!(e.whole_pixels(), Some([47.0, -97.0, 97.0, -47.0]), "cut to the clip");
    e.push_clip(&square(5.0, 5.0, 1.0));
    e.fill(&square(0.0, 0.0, 10.0), &black(), false);
    assert_eq!(e.whole_pixels(), Some([47.0, -97.0, 97.0, -47.0]), "two clips that do not meet leave nothing");
    e.rewind(0);
    e.blurred(0.1, |e| e.fill(&square(2.0, 2.0, 1.0), &black(), false));
    let [left, top, right, bottom] = e.whole_pixels().unwrap();
    // Three deviations of 0.1 in past the square at 2 to 3 in, beside the first square.
    assert!((left - 47.0).abs() <= 1.0 && (right - (3.3 * 96.0 + 1.0)).abs() <= 1.0, "{left} {right}");
    assert!((top - -(3.3 * 96.0 + 1.0)).abs() <= 1.0 && (bottom - -47.0).abs() <= 1.0, "{top} {bottom}");
    // A path that is no number marks nothing.
    let mut e = Extent::new();
    e.fill(&square(f64::NAN, 0.0, 1.0), &black(), false);
    assert_eq!(e.whole_pixels(), None);
}

#[test]
fn a_subpath_that_goes_nowhere_does_not_grow_the_picture() {
    let pen = Stroke::new(0.5).with_caps(Cap::Round);
    let mut path = BezPath::new();
    path.move_to((1.0, 1.0));
    path.line_to((2.0, 1.0));
    let mut alone = Extent::new();
    alone.stroke(&path, &pen, &black());
    path.move_to((5.0, 5.0));
    path.line_to((5.0, 5.0));
    path.move_to((0.0, 4.0));
    path.close_path();
    let mut with = Extent::new();
    with.stroke(&path, &pen, &black());
    assert_eq!(with.whole_pixels(), alone.whole_pixels());
}
