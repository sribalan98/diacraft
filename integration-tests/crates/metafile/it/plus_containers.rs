//! What an EMF+ container keeps of the state it was opened under.

use diacraft_metafile::{Kind, parse};

use crate::build::*;
use crate::inspect::*;

/// `FillRects` of one blue rectangle, as a record.
fn blue(rect: [f32; 4]) -> Vec<u8> {
    let mut d = u32s(&[argb(0, 0, 255, 255), 1]);
    d.extend(f32s(&rect));
    p(0x400A, 0x8000, &d)
}

#[test]
fn a_container_keeps_the_transform_it_was_opened_under() {
    // The world is moved 40 right, a container is opened, and its own transform is reset: the reset takes it back to the container's start.
    let recs = [
        p(0x402D, 0, &f32s(&[40.0, 0.0])),
        p(0x4028, 0, &u32s(&[1])),
        p(0x402B, 0, &[]),
        blue([0.0, 0.0, 10.0, 10.0]),
        p(0x4029, 0, &u32s(&[1])),
        blue([20.0, 0.0, 10.0, 10.0]),
    ];
    let pic = parse(&emf(&[hp(), c(&recs)])).unwrap();
    assert_eq!(pic.kind, Kind::EmfPlus, "{:?}", pic.report);
    let f = fills(&pic);
    assert_eq!(f.len(), 2, "{f:?}");
    assert!(bbox_is(f[1].0, [60.0, 0.0, 70.0, 10.0]), "after the container the outer transform holds: {f:?}");
    assert!(bbox_is(f[0].0, [40.0, 0.0, 50.0, 10.0]), "inside it the outer transform is the base: {f:?}");
}

/// `SetClipRect` with the combine mode `mode` (0 replace, 1 intersect).
fn clip_rect(mode: u16, rect: [f32; 4]) -> Vec<u8> {
    p(0x4032, mode << 8, &f32s(&rect))
}

#[test]
fn a_clip_replaced_inside_a_container_stays_within_the_clip_it_was_opened_under() {
    let recs = [
        clip_rect(1, [0.0, 0.0, 50.0, 50.0]),
        p(0x4028, 0, &u32s(&[1])),
        clip_rect(0, [20.0, 0.0, 100.0, 100.0]),
        blue([0.0, 0.0, 100.0, 100.0]),
        p(0x4029, 0, &u32s(&[1])),
        blue([0.0, 0.0, 100.0, 100.0]),
    ];
    let pic = parse(&emf(&[hp(), c(&recs)])).unwrap();
    let ink = inks(&pic);
    assert_eq!(ink.len(), 2, "{ink:?}, {:?}", pic.report);
    let cut = |i: usize| clip_bbox(&pic, ink[i].clip).unwrap();
    assert!(bbox_is(cut(0), [20.0, 0.0, 50.0, 50.0]), "inside, the outer clip holds: {:?}", cut(0));
    assert!(bbox_is(cut(1), [0.0, 0.0, 50.0, 50.0]), "after, only the outer clip: {:?}", cut(1));
}

#[test]
fn a_container_opened_inside_another_keeps_both_transforms() {
    let moved = |x: f32| p(0x402D, 0, &f32s(&[x, 0.0]));
    let square = blue([0.0, 0.0, 5.0, 5.0]);
    let recs = [
        moved(10.0),
        p(0x4028, 0, &u32s(&[1])),
        moved(20.0),
        p(0x4028, 0, &u32s(&[2])),
        p(0x402B, 0, &[]),
        moved(4.0),
        square.clone(),
        p(0x4029, 0, &u32s(&[2])),
        square.clone(),
        p(0x4029, 0, &u32s(&[1])),
        square,
    ];
    let f = fills(&parse(&emf(&[hp(), c(&recs)])).unwrap());
    let lefts: Vec<f64> = f.iter().map(|(b, _)| b[0]).collect();
    assert_eq!(lefts.len(), 3, "{f:?}");
    assert!(near(lefts[0], 34.0) && near(lefts[1], 30.0) && near(lefts[2], 10.0), "{lefts:?}");
}

#[test]
fn a_restore_past_two_containers_leaves_neither_of_them() {
    let recs = [
        p(0x4025, 0, &u32s(&[1])),
        p(0x402D, 0, &f32s(&[10.0, 0.0])),
        clip_rect(1, [0.0, 0.0, 8.0, 8.0]),
        p(0x4028, 0, &u32s(&[2])),
        p(0x4028, 0, &u32s(&[3])),
        clip_rect(1, [0.0, 0.0, 2.0, 2.0]),
        p(0x4026, 0, &u32s(&[1])),
        blue([0.0, 0.0, 5.0, 5.0]),
    ];
    let pic = parse(&emf(&[hp(), c(&recs)])).unwrap();
    let ink = inks(&pic);
    assert_eq!(ink.len(), 1, "{ink:?}, {:?}", pic.report);
    assert!(bbox_is(ink[0].bbox, [0.0, 0.0, 5.0, 5.0]), "no container's transform is left: {ink:?}");
    assert_eq!(ink[0].clip, 0, "and no clip");
}
