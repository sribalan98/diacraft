//! Convert to Group of a metafile picture: that the group shows what the picture showed, what the bitmaps of one become, a page with a drawing scale, and hostile files.
//! The vectors are in `metafile_convert.rs`.

use diacraft_engine::Session;
use diacraft_render::{Rendered, View};
use serde_json::json;

use crate::draw::group::metafile_convert::{
    convert, group_id, insert_at, inserted, members_of, near, notes, number, polygon, red_brush, refused, shape_of, v30_emf,
};
use crate::draw::shapes::edit::doc;
use crate::emf_build::*;
use crate::support::native_common::Dir;
use crate::{blank_session, check_session, run};

const PX_PER_INCH: f64 = 60.0;

fn drawn(s: &Session) -> Rendered {
    let view = View::fit_page(doc(s), 1, PX_PER_INCH).unwrap();
    crate::support::untimed::renderer().render(doc(s), 1, &view)
}

/// The share of the pixels that differ clearly between two drawings of one page, of those with ink in either.
#[expect(clippy::cast_precision_loss, reason = "the test's pixel counts are below a million, exact in f64")]
fn apart(a: &Rendered, b: &Rendered) -> f64 {
    let pixels = |r: &Rendered| r.rgba_premul.as_chunks::<4>().0.iter().map(|p| [p[0], p[1], p[2]]).collect::<Vec<_>>();
    let (a, b) = (pixels(a), pixels(b));
    assert_eq!(a.len(), b.len());
    let far = |x: &[u8; 3], y: &[u8; 3]| x.iter().zip(y).any(|(x, y)| x.abs_diff(*y) > 60);
    let inked = a.iter().zip(&b).filter(|(x, y)| **x != [255; 3] || **y != [255; 3]).count();
    let differ = a.iter().zip(&b).filter(|(x, y)| far(x, y)).count();
    differ as f64 / inked.max(1) as f64
}

/// [`keeps_its_look`] for a picture of `bytes`, 2 inches wide and 1 tall.
#[track_caller]
fn shows_the_same(what: &str, bytes: &[u8], angle: f64, most: f64) {
    let (s, _dir, id) = inserted(bytes);
    keeps_its_look(what, s, id, angle, most);
}

/// Converts the picture `id` of `s`, turned by `angle` degrees, and holds the page to what it showed before, but for `most` of its ink.
#[track_caller]
fn keeps_its_look(what: &str, mut s: Session, id: u32, angle: f64, most: f64) {
    if angle != 0.0 {
        run(&mut s, "shape.rotate", json!({"ids": [id], "angle": angle}));
    }
    let before = drawn(&s);
    let answer = convert(&mut s, &[id]);
    check_session(&s).unwrap();
    let off = apart(&before, &drawn(&s));
    assert!(off <= most, "{what}: {off} of the ink differs, {answer}");
}

/// Four pixels, all different: which way round a picture is shows.
fn four() -> (Vec<u8>, Vec<u8>) {
    dib_24(2, 2, &[[255, 0, 0], [0, 255, 0], [0, 0, 255], [255, 255, 0]])
}

/// An EMF+ file that draws a PNG of `four` into the parallelogram of three corners, from the source rectangle `src`.
fn placed(src: [f32; 4], corners: [f32; 6]) -> Vec<u8> {
    let mut png = Vec::new();
    {
        let mut encoder = png::Encoder::new(&mut png, 2, 2);
        encoder.set_color(png::ColorType::Rgb);
        let mut writer = encoder.write_header().unwrap();
        writer.write_image_data(&[255, 0, 0, 0, 255, 0, 0, 0, 255, 255, 255, 0]).unwrap();
    }
    // An image object (type 5) that is a bitmap (1), compressed (type 1 after its size, stride and pixel format).
    let mut object = u32s(&[0xDBC0_1002, 1, 0, 0, 0, 0, 1]);
    object.extend(&png);
    let mut draw = u32s(&[0xFFFF_FFFF, 2]);
    draw.extend(f32s(&src));
    draw.extend(u32s(&[3]));
    draw.extend(f32s(&corners));
    emf(&[hp(), c(&[p(0x4008, 0x0501, &object), p(0x401B, 0x0001, &draw), p(0x4002, 0, &[])])])
}

#[test]
fn the_group_shows_what_the_picture_showed() {
    shows_the_same("a fill and a line", &v30_emf(), 0.0, 0.02);
    shows_the_same("turned", &v30_emf(), 30.0, 0.03);
    let mut cut = red_brush();
    cut.extend([r(30, &i32s(&[0, 0, 40, 40])), r(42, &i32s(&[10, 0, 70, 40]))]);
    shows_the_same("an ellipse cut in half", &emf(&cut), 0.0, 0.02);
    shows_the_same("a bitmap", &emf(&[stretch_dibits([10, 5, 40, 30], &four(), 0x00CC_0020)]), 0.0, 0.03);
}

#[test]
fn a_bitmap_is_placed_by_its_three_corners() {
    let whole = [0.0, 0.0, 2.0, 2.0];
    for (what, corners) in [
        ("upright", [10.0, 5.0, 50.0, 5.0, 10.0, 35.0]),
        ("mirrored across", [50.0, 5.0, 10.0, 5.0, 50.0, 35.0]),
        ("mirrored down", [10.0, 35.0, 50.0, 35.0, 10.0, 5.0]),
        ("turned half round", [50.0, 35.0, 10.0, 35.0, 50.0, 5.0]),
        ("turned a quarter", [50.0, 5.0, 50.0, 35.0, 10.0, 5.0]),
        ("turned a quarter and mirrored", [10.0, 5.0, 10.0, 35.0, 50.0, 5.0]),
        ("turned a little", [20.0, 4.0, 44.0, 11.0, 13.0, 28.0]),
    ] {
        shows_the_same(what, &placed(whole, corners), 0.0, 0.05);
    }
    shows_the_same("its right half", &placed([1.0, 0.0, 1.0, 2.0], [10.0, 5.0, 50.0, 5.0, 10.0, 35.0]), 0.0, 0.05);
    shows_the_same("its lower half", &placed([0.0, 1.0, 2.0, 1.0], [10.0, 5.0, 50.0, 5.0, 10.0, 35.0]), 0.0, 0.05);
}

#[test]
fn a_slanted_bitmap_is_upright_in_its_box_and_counted() {
    let (_, members, answer) = members_of(&placed([0.0, 0.0, 2.0, 2.0], [20.0, 0.0, 60.0, 0.0, 10.0, 40.0]));
    near("as wide as its box", number(&members[0], "Width"), 50.0 / 40.0);
    near("as tall", number(&members[0], "Height"), 1.0);
    assert_eq!(notes(&answer), ["a slanted picture is drawn upright (1)"]);
}

#[test]
fn a_bitmap_that_does_not_decode_makes_no_shape_and_is_counted() {
    let mut object = u32s(&[0xDBC0_1002, 1, 0, 0, 0, 0, 1]);
    object.extend([
        0x89, b'P', b'N', b'G', 0x0D, 0x0A, 0x1A, 0x0A, 0, 0, 0, 13, b'I', b'H', b'D', b'R', 0, 0, 0, 2, 0, 0, 0, 2, 8, 2, 0, 0, 0, 9, 9, 9, 9,
    ]);
    let mut draw = u32s(&[0xFFFF_FFFF, 2]);
    draw.extend(f32s(&[0.0, 0.0, 2.0, 2.0]));
    draw.extend(u32s(&[3]));
    draw.extend(f32s(&[0.0, 0.0, 40.0, 0.0, 0.0, 40.0]));
    let bytes = emf(&[
        hp(),
        c(&[p(0x4008, 0x0501, &object), p(0x401B, 0x0001, &draw)]),
        plus_fill_rect(argb(0, 0, 255, 255), [0.0, 0.0, 10.0, 10.0]),
        c(&[p(0x4002, 0, &[])]),
    ]);
    let (_, members, answer) = members_of(&bytes);
    assert_eq!(members.len(), 1, "{answer}");
    assert_eq!(notes(&answer), ["a picture that cannot be read was left out (1)"]);
}

#[test]
fn items_that_draw_one_bitmap_share_one_picture() {
    let draw = |x: f32| {
        let mut d = u32s(&[0xFFFF_FFFF, 2]);
        d.extend(f32s(&[0.0, 0.0, 2.0, 2.0]));
        d.extend(u32s(&[3]));
        d.extend(f32s(&[x, 0.0, x + 20.0, 0.0, x, 20.0]));
        p(0x401B, 0x0001, &d)
    };
    let one = placed([0.0, 0.0, 2.0, 2.0], [0.0, 0.0, 20.0, 0.0, 0.0, 20.0]);
    // The image's record out of that file, with two draws after it.
    let mut png_object = one[one.windows(4).position(|w| w == [0x08, 0x40, 0x01, 0x05]).unwrap()..].to_vec();
    let size = u32::from_le_bytes(png_object[4..8].try_into().unwrap()) as usize;
    png_object.truncate(size);
    let bytes = emf(&[hp(), c(&[png_object, draw(0.0), draw(40.0), p(0x4002, 0, &[])])]);
    let (_, members, _) = members_of(&bytes);
    let media = |n: usize| members[n].foreign.as_ref().unwrap().picture.clone().unwrap();
    assert_eq!(members.len(), 2);
    assert!(std::sync::Arc::ptr_eq(&media(0), &media(1)));
}

#[test]
fn on_a_page_with_a_drawing_scale_the_shapes_stand_where_the_picture_showed_them_and_lines_and_letters_keep_their_size_on_paper() {
    let dir = Dir::new();
    let mut s = blank_session();
    run(&mut s, "page.scale", json!({"page": 1, "preset": "arch_1_4"}));
    let mut records = red_brush();
    records.extend([r(18, &u32s(&[1])), r(22, &u32s(&[24])), font_record(1, -8, "Arial", 0, 0), r(37, &u32s(&[1]))]);
    records.extend([polygon(&[[10, 10], [50, 10], [50, 30], [10, 30]]), text_record([20, 20], "Hi", &[5, 3], 0)]);
    let id = insert_at(&mut s, &dir, "scaled.emf", &emf(&records), (4.0, 5.0));
    let box_width = number(&shape_of(doc(&s), id), "Width");
    let before = drawn(&s);
    let answer = convert(&mut s, &[id]);
    let group = shape_of(doc(&s), group_id(&answer, 0));
    near("half the picture", number(group.children.get(0).unwrap(), "Width"), box_width / 2.0);
    let label = group.children.get(1).unwrap();
    let k = box_width / 2.0;
    assert!(k > 40.0, "the page has a scale: {k}");
    near("the baseline", number(label, "PinY") - number(label, "LocPinY") + number(label, "Height") / 4.0, 0.5 * k);
    assert!(apart(&before, &drawn(&s)) < 0.2, "{answer}");
}

#[test]
fn a_hostile_file_is_held_to_the_budgets() {
    // One polygon of 100,001 sides: past the segments of a call.
    let points: Vec<[i32; 2]> = (0..100_001).map(|i| [i % 80, i / 80 % 40]).collect();
    let mut records = red_brush();
    records.push(polygon(&points));
    let (mut s, dir, id) = inserted(&emf(&records));
    let words = refused(&mut s, &[id]);
    assert!(words.contains("path segments between them") && words.contains("100000"), "{words}");
    // Two pictures share the budget.
    let mut half = red_brush();
    half.extend((0..6_000).map(|_| polygon(&[[10, 10], [50, 10], [50, 30]])));
    let one = insert_at(&mut s, &dir, "one.emf", &emf(&half), (3.0, 3.0));
    let two = insert_at(&mut s, &dir, "two.emf", &emf(&half), (6.0, 3.0));
    let words = refused(&mut s, &[one, two]);
    assert!(words.contains("12000 shapes") && words.contains("10000"), "{words}");
    // Letters past the most of a call.
    let long = "m".repeat(4_000);
    let mut letters = vec![font_record(1, -8, "Arial", 0, 0), r(37, &u32s(&[1]))];
    letters.extend((0..26).map(|_| text_record([0, 0], &long, &[], 0)));
    let id = insert_at(&mut s, &dir, "letters.emf", &emf(&letters), (6.0, 6.0));
    let words = refused(&mut s, &[id]);
    assert!(words.contains("104000 characters of text") && words.contains("100000"), "{words}");
}

#[test]
fn coordinates_far_outside_the_frame_are_cut_away_or_left_out() {
    let far = i32::MAX / 2;
    let mut records = red_brush();
    records.push(polygon(&[[-far, -far], [far, -far], [far, far], [-far, far]]));
    let (_, members, answer) = members_of(&emf(&records));
    near("cut to the frame", number(&members[0], "Width"), 2.0);
    near("cut to the frame", number(&members[0], "Height"), 1.0);
    assert_eq!(members.len(), 1, "{answer}");
}

/// The EMF DiaCraft puts on the clipboard for a small diagram: two filled shapes with words and a connector between them.
pub(crate) fn written_by_diacraft() -> Vec<u8> {
    diacraft_engine::measure::use_bundled_fonts();
    let mut s = blank_session();
    let drop =
        |s: &mut Session, master: &str, x: f64, y: f64| run(s, "shape.drop", json!({"master": master, "page": 1, "x": x, "y": y}))["id"].clone();
    let (first, second) = (drop(&mut s, "rectangle", 2.0, 6.0), drop(&mut s, "ellipse", 5.0, 4.0));
    run(&mut s, "shape.set_text", json!({"id": first, "text": "Start here"}));
    run(&mut s, "shape.set_text", json!({"id": second, "text": "End"}));
    run(&mut s, "shape.format", json!({"ids": [first], "fill": "#FFD966"}));
    run(&mut s, "shape.format", json!({"ids": [second], "fill": "#9FC5E8"}));
    run(&mut s, "connector.add", json!({"from": {"id": first}, "to": {"id": second}}));
    run(&mut s, "edit.copy", json!({}));
    let budget = diacraft_engine::draw::PictureBudget {
        deadline: std::time::Instant::now() + std::time::Duration::from_secs(120),
        max_bytes: 64 * 1024 * 1024,
    };
    s.clipboard_picture().expect("the copy has pictures").emf(&budget).unwrap()
}

#[test]
fn a_picture_diacraft_wrote_converts_to_shapes_with_its_words_and_looks_the_same() {
    let bytes = written_by_diacraft();
    let (_, members, answer) = members_of(&bytes);
    let words: Vec<String> = members
        .iter()
        .filter_map(|m| m.text.as_ref())
        .map(|t| t.parts.iter().filter_map(|p| if let diacraft_doc::TextPart::Chars(c) = p { Some(&**c) } else { None }).collect())
        .collect();
    assert_eq!(words.concat().replace(' ', ""), "StarthereEnd", "{answer}");
    // At the proportions of its frame, which a person inserts it at.
    let dir = Dir::new();
    let mut s = blank_session();
    let path = dir.path("diagram.emf");
    std::fs::write(&path, &bytes).unwrap();
    let id = u32::try_from(run(&mut s, "insert.picture", json!({"path": path}))["id"].as_u64().unwrap()).unwrap();
    keeps_its_look("a small diagram", s, id, 0.0, 0.1);
}
