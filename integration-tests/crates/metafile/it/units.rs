//! The units the size of a font and the width of a pen are given in.

use diacraft_metafile::{Drawn, parse};

use crate::build::*;
use crate::inspect::*;

#[test]
fn an_em_in_points_is_measured_by_the_header_resolution() {
    // `DrawDriverString`: one black "a" at (10, 20), Unicode, no matrix. At 96 dots an inch 12 points are 16 pixels.
    let mut d = u32s(&[argb(0, 0, 0, 255), 1, 0, 1]);
    d.extend(u16s(&[u16::from(b'a'), 0]));
    d.extend(f32s(&[10.0, 20.0]));
    let draw = p(0x4036, 0x8000, &d);
    for (em, unit) in [(16.0, 0), (16.0, 2), (12.0, 3)] {
        let pic = parse(&emf(&[hp(), c(&[font_object(em, unit), draw.clone()])])).unwrap();
        let size = pic.items.iter().find_map(|i| if let Drawn::Text(t) = &i.drawn { Some(t.size * t.basis[0]) } else { None });
        let size = size.unwrap_or_else(|| panic!("unit {unit}: a text item: {:?}", pic.report));
        assert!(near(size, 16.0), "an em of {em} in unit {unit}: {size} pixels");
    }
}

#[test]
fn a_pen_width_in_points_is_measured_by_the_header_resolution() {
    // `DrawPath` of path 1 with pen 0. A pen of 3 points is 4 pixels wide at 96 dots an inch.
    let path = p(0x4008, 0x0301, &path_data(&[[10.0, 10.0], [30.0, 10.0], [30.0, 30.0]]));
    let draw = p(0x4015, 0x0001, &u32s(&[0]));
    for (width, unit) in [(4.0f32, 0u32), (4.0, 2), (3.0, 3)] {
        let mut d = u32s(&[0xDBC0_1002, 0, 0, unit]);
        d.extend(f32s(&[width]));
        d.extend(u32s(&[0xDBC0_1002, 0, argb(0, 0, 0, 255)]));
        let pic = parse(&emf(&[hp(), c(&[path.clone(), p(0x4008, 0x0200, &d), draw.clone()])])).unwrap();
        let drawn = pic.items.iter().find_map(|i| if let Drawn::Path(q) = &i.drawn { q.stroke.as_ref().map(|s| s.width) } else { None });
        let drawn = drawn.unwrap_or_else(|| panic!("unit {unit}: a stroke: {:?}", pic.report));
        assert!(near(drawn, 4.0), "a width of {width} in unit {unit}: {drawn} pixels");
    }
}

#[test]
fn a_size_in_points_does_not_follow_the_page_scale() {
    // The page is in pixels at scale 2 (`SetPageTransform`): a world unit is 2 pixels, and a point is still 4/3 pixels at 96 dots an inch.
    let page = p(0x4030, 2, &f32s(&[2.0]));
    let mut text = u32s(&[argb(0, 0, 0, 255), 1, 0, 1]);
    text.extend(u16s(&[u16::from(b'a'), 0]));
    text.extend(f32s(&[10.0, 20.0]));
    let draw = p(0x4036, 0x8000, &text);
    for (em, unit, want) in [(16.0, 0, 32.0), (12.0, 3, 16.0)] {
        let pic = parse(&emf(&[hp(), c(&[page.clone(), font_object(em, unit), draw.clone()])])).unwrap();
        let size = pic.items.iter().find_map(|i| if let Drawn::Text(t) = &i.drawn { Some(t.size * t.basis[0]) } else { None });
        let size = size.unwrap_or_else(|| panic!("unit {unit}: a text item: {:?}", pic.report));
        assert!(near(size, want), "an em of {em} in unit {unit}: {size} pixels, not {want}");
    }
    let path = p(0x4008, 0x0301, &path_data(&[[10.0, 10.0], [30.0, 10.0], [30.0, 30.0]]));
    let draw = p(0x4015, 0x0001, &u32s(&[0]));
    for (width, unit, want) in [(4.0f32, 0u32, 8.0), (3.0, 3, 4.0)] {
        let mut d = u32s(&[0xDBC0_1002, 0, 0, unit]);
        d.extend(f32s(&[width]));
        d.extend(u32s(&[0xDBC0_1002, 0, argb(0, 0, 0, 255)]));
        let pic = parse(&emf(&[hp(), c(&[page.clone(), path.clone(), p(0x4008, 0x0200, &d), draw.clone()])])).unwrap();
        let drawn = pic.items.iter().find_map(|i| if let Drawn::Path(q) = &i.drawn { q.stroke.as_ref().map(|s| s.width) } else { None });
        let drawn = drawn.unwrap_or_else(|| panic!("unit {unit}: a stroke: {:?}", pic.report));
        assert!(near(drawn, want), "a width of {width} in unit {unit}: {drawn} pixels, not {want}");
    }
}
