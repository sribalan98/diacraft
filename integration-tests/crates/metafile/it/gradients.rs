//! What the optional data of an EMF+ gradient brush draws, and what a picture says it left out.

use diacraft_metafile::{Detail, parse};

use crate::build::*;
use crate::inspect::*;

const EDGE: [u8; 4] = [0, 0, 255, 255];
const MIDDLE: [u8; 4] = [255, 0, 0, 255];

/// The data of a path gradient of (20, 10) to (60, 30), red in the middle and blue at the edge, with `flags` and the data they name.
fn path_gradient(flags: u32, optional: &[u8]) -> Vec<u8> {
    let mut d = u32s(&[0xDBC0_1002, 3, flags, 0, argb(255, 0, 0, 255)]);
    d.extend(f32s(&[40.0, 20.0]));
    d.extend(u32s(&[1, argb(0, 0, 255, 255), 4]));
    d.extend(f32s(&[20.0, 10.0, 60.0, 10.0, 60.0, 30.0, 20.0, 30.0]));
    d.extend_from_slice(optional);
    d
}

/// The data of a linear gradient across the same rectangle, red to blue.
fn linear_gradient(flags: u32, optional: &[u8]) -> Vec<u8> {
    let mut d = u32s(&[0xDBC0_1002, 4, flags, 0]);
    d.extend(f32s(&[20.0, 10.0, 40.0, 20.0]));
    d.extend(u32s(&[argb(255, 0, 0, 255), argb(0, 0, 255, 255), 0, 0]));
    d.extend_from_slice(optional);
    d
}

/// A count, the positions, then the factors of a blend.
fn blend(positions: &[f32], factors: &[f32]) -> Vec<u8> {
    [u32s(&[u32::try_from(positions.len()).unwrap()]), f32s(positions), f32s(factors)].concat()
}

fn focus_scales() -> Vec<u8> {
    [u32s(&[2]), f32s(&[0.5, 0.5])].concat()
}

/// Object 1: the brush of `data`.
fn brush(data: &[u8]) -> Vec<u8> {
    p(0x4008, 0x0101, data)
}

fn fill() -> Vec<u8> {
    plus_fill_with(1, [20.0, 10.0, 40.0, 20.0])
}

/// A line stroked with a pen whose brush is `data`: the path is object 2, the pen object 3.
fn stroke_with(data: &[u8]) -> Vec<u8> {
    let mut line = u32s(&[0xDBC0_1002, 2, 0]);
    line.extend(f32s(&[20.0, 10.0, 60.0, 30.0]));
    line.extend([0, 1]);
    let mut pen = u32s(&[0xDBC0_1002, 0, 0, 0]);
    pen.extend(f32s(&[1.0]));
    pen.extend_from_slice(data);
    [p(0x4008, 0x0302, &line), p(0x4008, 0x0203, &pen), p(0x4015, 0x0002, &u32s(&[3]))].concat()
}

fn stops_of(records: &[Vec<u8>]) -> Vec<(f64, [u8; 4])> {
    let pic = parse(&emf(&[hp(), c(records)])).unwrap();
    let r = radials(&pic);
    assert_eq!(r.len(), 1, "{:?}", pic.report);
    r[0].stops.to_vec()
}

#[test]
fn the_preset_colours_of_a_path_gradient_run_from_the_middle_to_the_edge() {
    // Positions run from the edge (0) to the middle (1): blue at the edge, green a quarter of the way in, red in the middle.
    let mut preset = [u32s(&[3]), f32s(&[0.0, 0.25, 1.0])].concat();
    preset.extend(u32s(&[argb(0, 0, 255, 255), argb(0, 255, 0, 255), argb(255, 0, 0, 255)]));
    let stops = stops_of(&[brush(&path_gradient(0x4, &preset)), fill()]);
    assert_eq!(stops, [(0.0, MIDDLE), (0.75, [0, 255, 0, 255]), (1.0, EDGE)]);
}

#[test]
fn the_blend_factors_of_a_path_gradient_are_the_share_of_the_middle_colour() {
    // No middle colour at the edge; all of it from a quarter of the way in.
    let stops = stops_of(&[brush(&path_gradient(0x8, &blend(&[0.0, 0.25, 1.0], &[0.0, 1.0, 1.0]))), fill()]);
    assert_eq!(stops, [(0.0, MIDDLE), (0.75, MIDDLE), (1.0, EDGE)]);
}

#[test]
fn what_a_gradient_is_drawn_without_is_told_once_for_a_picture() {
    let focus = path_gradient(0x40, &focus_scales());
    let vertical = linear_gradient(0x10, &blend(&[0.0, 1.0], &[0.0, 1.0]));
    let cases = [
        ("focus scales, two fills", vec![brush(&focus), fill(), fill()]),
        ("focus scales, a pen", vec![stroke_with(&focus)]),
        ("vertical factors, a fill", vec![brush(&vertical), fill()]),
        ("both, a fill each and a pen", vec![brush(&focus), fill(), brush(&vertical), fill(), stroke_with(&focus)]),
    ];
    for (what, records) in cases {
        let pic = parse(&emf(&[hp(), c(&records)])).unwrap();
        assert!(!pic.items.is_empty(), "{what}: {:?}", pic.report);
        assert_eq!(pic.report.count(Detail::RecordSkipped), 1, "{what}: {:?}", pic.report);
    }
}

#[test]
fn a_gradient_that_nothing_is_drawn_with_is_not_told() {
    let focus = path_gradient(0x40, &focus_scales());
    let solid = p(0x400A, 0x8000, &[u32s(&[argb(0, 0, 0, 255), 1]), f32s(&[0.0, 0.0, 10.0, 10.0])].concat());
    let pic = parse(&emf(&[hp(), c(&[brush(&focus), solid])])).unwrap();
    assert!(pic.report.is_empty(), "{:?}", pic.report);
}
