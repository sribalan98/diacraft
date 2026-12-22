use diacraft_color::Rgba;
use kurbo::Point;

use super::*;
use crate::painting::target::GradientKind;

#[test]
fn a_paint_keeps_its_geometry_and_alpha_and_every_colour_becomes_its_luma() {
    assert_eq!(gray_paint(&Paint::Solid(Rgba::rgba(255, 0, 0, 128))), Paint::Solid(Rgba::rgba(76, 76, 76, 128)));
    let kind = GradientKind::Linear { start: Point::new(0.0, 0.0), end: Point::new(1.0, 0.0) };
    let stops = vec![GradientStop { offset: 0.0, color: Rgba::rgb(0, 0, 255) }, GradientStop { offset: 0.7, color: Rgba::rgba(0, 255, 0, 10) }];
    let Paint::Gradient(g) = gray_paint(&Paint::Gradient(Gradient { kind, stops })) else { panic!("a gradient stays one") };
    assert_eq!(g.kind, kind);
    assert_eq!(
        g.stops,
        vec![GradientStop { offset: 0.0, color: Rgba::rgb(29, 29, 29) }, GradientStop { offset: 0.7, color: Rgba::rgba(150, 150, 150, 10) }]
    );
}

#[test]
fn a_picture_is_turned_pixel_by_pixel_and_the_original_is_left_alone() {
    let mut image = Pixmap::new(2, 1);
    image.data_as_u8_slice_mut().copy_from_slice(&[200, 0, 0, 200, 0, 0, 100, 100]);
    let grey = gray_pixmap(&image);
    // 0.299 * 200 = 59.8, rounded 60, under its alpha 200; 0.114 * 100 = 11.4, rounded 11.
    assert_eq!(grey.data_as_u8_slice(), &[60, 60, 60, 200, 11, 11, 11, 100]);
    assert_eq!(image.data_as_u8_slice(), &[200, 0, 0, 200, 0, 0, 100, 100]);
    assert_eq!((grey.width(), grey.height()), (2, 1));
}
