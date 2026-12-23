//! The mitre limit of the lines a file draws.

use diacraft_metafile::{Drawn, parse};

use crate::build::*;
use crate::inspect::*;

/// The mitre limit of the one line `records` draw.
fn mitre_limit_of(record: Vec<u8>) -> f64 {
    let pen = r(38, &[u32s(&[1, 0]), i32s(&[4, 0]), u32s(&[0x0000_00FF])].concat());
    let line = r(4, &[i32s(&[0, 0, 50, 30]), u32s(&[3]), i32s(&[0, 0, 50, 0, 50, 30])].concat());
    let pic = parse(&emf(&[record, pen, r(37, &u32s(&[1])), line])).unwrap();
    let stroke = pic.items.iter().find_map(|i| if let Drawn::Path(p) = &i.drawn { p.stroke.clone() } else { None });
    stroke.expect("a stroked line").miter_limit
}

#[test]
fn a_mitre_limit_is_read_whether_a_float_or_an_integer_holds_it() {
    // GDI's own recorder stores the limit as a 32-bit float; the record's description calls it an integer (MS-EMF 2.3.11.21 and its note).
    let float = mitre_limit_of(r(58, &f32s(&[4.0])));
    assert!(near(float, 4.0), "a limit of 4.0 stored as a float: {float}");
    let integer = mitre_limit_of(r(58, &u32s(&[4])));
    assert!(near(integer, 4.0), "a limit of 4 stored as an integer: {integer}");
}

/// The stroke of the line (a right angle) after `records`, drawn by its black geometric pen 4 wide with flat caps and mitred joins.
fn stroke_after(records: &[Vec<u8>]) -> diacraft_metafile::Stroke {
    let pen = r(95, &u32s(&[1, 0, 0, 0, 0, 0x0001_2200, 4, 0, 0, 0, 0]));
    let line = r(4, &[i32s(&[0, 0, 79, 39]), u32s(&[3]), i32s(&[10, 30, 30, 10, 50, 30])].concat());
    let all = [&[pen, r(37, &u32s(&[1]))], records, &[line]].concat();
    let pic = parse(&emf(&all)).unwrap();
    let stroke = pic.items.iter().find_map(|i| if let Drawn::Path(p) = &i.drawn { p.stroke.clone() } else { None });
    stroke.expect("a stroked line")
}

#[test]
fn a_mitre_limit_under_the_corners_length_is_kept_whichever_form_holds_it() {
    // The corner's miter is 1.414 widths long, so a limit of 1.25 or of 1 bevels it.
    let float = stroke_after(&[r(58, &f32s(&[1.25]))]);
    assert!(near(float.miter_limit, 1.25) && near(float.width, 4.0), "{float:?}");
    assert_eq!(float.join, diacraft_metafile::Join::Miter);
    assert!(near(stroke_after(&[r(58, &u32s(&[1]))]).miter_limit, 1.0));
}

#[test]
fn a_mitre_limit_that_no_form_gives_leaves_the_old_one() {
    // Zero, a float under 1, a negative float, infinity, not a number and an integer over 65,535 each leave the limit.
    for bits in [0, 0.5f32.to_bits(), (-4.0f32).to_bits(), 0x7F80_0000, 0x7FC0_0000, 65_536] {
        let stroke = stroke_after(&[r(58, &f32s(&[1.25])), r(58, &u32s(&[bits]))]);
        assert!(near(stroke.miter_limit, 1.25), "after the bits {bits:#010x}: {}", stroke.miter_limit);
    }
    for ten in [u32s(&[10]), f32s(&[10.0])] {
        let stroke = stroke_after(&[r(58, &f32s(&[1.25])), r(58, &ten)]);
        assert!(near(stroke.miter_limit, 10.0), "a limit of 10: {}", stroke.miter_limit);
    }
}
