//! Windows metafile records whose fields or object slots are easy to get wrong, built from MS-WMF's record layouts.

#![allow(
    clippy::cast_possible_truncation,
    clippy::cast_sign_loss,
    clippy::cast_precision_loss,
    reason = "test vectors write 16-bit WMF record fields (MS-WMF) from known small sizes"
)]

use diacraft_metafile::{Drawn, parse};

use crate::build::*;
use crate::inspect::*;

/// A standard WMF whose window is 200 by 100 units from (0, 0), so that a unit is a pixel of the frame, then `records`.
fn in_window(records: Vec<Vec<u8>>) -> Vec<u8> {
    let mut all = vec![w(0x020B, &i16s(&[0, 0])), w(0x020C, &i16s(&[100, 200]))];
    all.extend(records);
    wmf(&all)
}

/// `META_EXTTEXTOUT` (MS-WMF 2.3.3.5): y, x, the string's length, the options, the optional `Rect` object (left, top, right, bottom, in that
/// order: MS-WMF 2.2.2.18), the string padded to a word, then an advance for each character.
fn ext_text_out(y: i16, x: i16, options: u16, rect: [i16; 4], text: &str, advances: &[i16]) -> Vec<u8> {
    let mut params = i16s(&[y, x, text.len() as i16]);
    params.extend(u16s(&[options]));
    params.extend(i16s(&rect));
    let mut chars = text.as_bytes().to_vec();
    if !chars.len().is_multiple_of(2) {
        chars.push(0);
    }
    params.extend(chars);
    params.extend(i16s(advances));
    w(0x0A32, &params)
}

#[test]
fn the_rectangle_of_a_wmf_text_record_is_left_top_right_bottom() {
    // The background red, then "Hi" at (10, 50), opaque (0x2) and clipped (0x4) to the rectangle left 10, top 20, right 100, bottom 40.
    let red_back = w(0x0201, &u32s(&[0x0000_00FF]));
    let pic = parse(&in_window(vec![red_back, ext_text_out(50, 10, 0x0006, [10, 20, 100, 40], "Hi", &[5, 5])])).unwrap();
    let f = fills(&pic);
    assert_eq!(f.len(), 1, "the opaque rectangle is the one fill: {f:?}");
    assert!(bbox_is(f[0].0, [10.0, 20.0, 100.0, 40.0]), "the rectangle the record names is filled: {f:?}");
    assert_eq!(f[0].1, RED);
    let text_clip = pic.items.iter().find_map(|it| matches!(it.drawn, Drawn::Text(_)).then_some(it.clip)).unwrap();
    let clip = clip_bbox(&pic, text_clip).unwrap();
    assert!(bbox_is(clip, [10.0, 20.0, 100.0, 40.0]), "the text is clipped to the rectangle the record names: {clip:?}");
}

#[test]
fn a_wmf_pattern_brush_takes_its_object_slot() {
    // `META_CREATEPATTERNBRUSH` (0x01F9) makes an object (MS-WMF 2.3.4): it takes slot 0, so the red pen made next is in slot 1, which the
    // file selects. A pattern brush is not drawn with, but the numbers of the objects after it must not move.
    let pattern = w(0x01F9, &[0u8; 32]);
    let red_pen = w(0x02FA, &[u16s(&[0]), i16s(&[1, 0]), u32s(&[0x0000_00FF])].concat());
    let select = w(0x012D, &u16s(&[1]));
    let line = vec![w(0x0214, &i16s(&[10, 10])), w(0x0213, &i16s(&[10, 100]))];
    let mut records = vec![pattern, red_pen, select];
    records.extend(line);
    let pic = parse(&in_window(records)).unwrap();
    let ink = inks(&pic);
    assert_eq!(ink.len(), 1, "{ink:?}");
    assert_eq!(ink[0].stroke, Some(RED), "the line is drawn with the pen in slot 1: {ink:?}");
}
