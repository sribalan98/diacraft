//! Convert to Group of an EMF, EMF+ or WMF picture and of an object (`shape.convert_to_group`), through `Session::execute`: (
//! vectors) and (vectors). Every file is built in code.

use std::sync::Arc;

use diacraft_doc::{Document, Owner, SectionKey, Shape, ShapeType, TextPart};
use diacraft_engine::{EngineError, Session};
use diacraft_testkit::fixtures::landscape_session;
use diacraft_testkit::package::{DIR, OD, PageSpec, Pkg, VsdxBuilder};
use diacraft_testkit::picture::SVG_GROUPED;
use serde_json::{Value, json};

use crate::draw::pictures::pictures::real_png;
use crate::draw::shapes::edit::doc;
use crate::emf_build::*;
use crate::support::native_common::Dir;
use crate::{check_session, run, snapshot};

// ---- the records ------------------------------------------------------------------------------------------------------------------------------------------------------------

/// A red brush and no pen.
pub(crate) fn red_brush() -> Vec<Vec<u8>> {
    vec![r(39, &u32s(&[1, 0, 0x0000_00FF, 0])), r(37, &u32s(&[1])), r(37, &u32s(&[0x8000_0008]))]
}

/// A blue pen 4 units wide, selected.
pub(crate) fn blue_pen() -> Vec<Vec<u8>> {
    let mut pen = u32s(&[2, 0]);
    pen.extend(i32s(&[4, 0]));
    pen.extend(u32s(&[0x00FF_0000]));
    vec![r(38, &pen), r(37, &u32s(&[2]))]
}

pub(crate) fn polygon(points: &[[i32; 2]]) -> Vec<u8> {
    let mut f = i32s(&[0, 0, 79, 39]);
    f.extend(u32s(&[u32::try_from(points.len()).unwrap()]));
    f.extend(points.iter().flat_map(|p| i32s(p)));
    r(3, &f)
}

fn rectangle(x0: i32, y0: i32, x1: i32, y1: i32) -> Vec<u8> {
    polygon(&[[x0, y0], [x1, y0], [x1, y1], [x0, y1]])
}

/// The file of V30: a red polygon, and a blue line 4 units wide.
pub(crate) fn v30_emf() -> Vec<u8> {
    let mut records = red_brush();
    records.push(rectangle(10, 10, 50, 30));
    records.extend(blue_pen());
    records.extend([r(27, &i32s(&[60, 10])), r(54, &i32s(&[60, 30]))]);
    emf(&records)
}

// ---- the session ------------------------------------------------------------------------------------------------------------------------------------------------------------

pub(crate) fn insert_at(s: &mut Session, dir: &Dir, name: &str, bytes: &[u8], (x, y): (f64, f64)) -> u32 {
    let path = dir.path(name);
    std::fs::write(&path, bytes).unwrap();
    let answer = run(s, "insert.picture", json!({"path": path, "x": x, "y": y, "width": 2.0, "height": 1.0}));
    u32::try_from(answer["id"].as_u64().unwrap()).unwrap()
}

/// A picture 2 inches wide and 1 tall with its pin at (4, 5).
pub(crate) fn inserted(bytes: &[u8]) -> (Session, Dir, u32) {
    let dir = Dir::new();
    let mut s = landscape_session();
    let id = insert_at(&mut s, &dir, "picture.emf", bytes, (4.0, 5.0));
    (s, dir, id)
}

pub(crate) fn convert(s: &mut Session, ids: &[u32]) -> Value {
    run(s, "shape.convert_to_group", json!({"ids": ids}))
}

/// The words a call is refused in, with nothing changed.
pub(crate) fn refused(s: &mut Session, ids: &[u32]) -> String {
    let before = snapshot(s);
    let words = match s.execute("shape.convert_to_group", &json!({"ids": ids})).expect_err("the call is refused") {
        EngineError::BadParams { msg, .. } | EngineError::Failed { msg, .. } => msg,
        other => other.to_string(),
    };
    let after = snapshot(s);
    assert_eq!((after.document, after.undo_steps), (before.document, before.undo_steps), "{words}: nothing changed");
    words
}

pub(crate) fn shape_of(d: &Document, id: u32) -> Arc<Shape> {
    let at = d.find_shape(Owner::Page(1), id).expect("the shape");
    Arc::clone(d.shape(&at).expect("the shape"))
}

pub(crate) fn group_id(answer: &Value, n: usize) -> u32 {
    u32::try_from(answer["converted"][n]["group"].as_u64().expect("a group")).unwrap()
}

/// The group a picture of `bytes` becomes, its members from the back, and the answer.
pub(crate) fn members_of(bytes: &[u8]) -> (Arc<Shape>, Vec<Arc<Shape>>, Value) {
    let (mut s, _dir, id) = inserted(bytes);
    let answer = convert(&mut s, &[id]);
    check_session(&s).unwrap();
    let group = shape_of(doc(&s), group_id(&answer, 0));
    let members: Vec<Arc<Shape>> = group.children.iter().cloned().collect();
    assert_eq!(answer["converted"][0]["shapes"], json!(members.len()), "{answer}");
    (group, members, answer)
}

pub(crate) fn number(shape: &Shape, name: &str) -> f64 {
    shape.sheet.cells.get(name).and_then(|c| c.value.as_ref()).and_then(diacraft_doc::Value::number).unwrap_or_else(|| panic!("no {name}"))
}

fn text(shape: &Shape, name: &str) -> String {
    shape.sheet.cells.get(name).and_then(|c| c.value.as_ref()).map(|v| v.text().to_owned()).unwrap_or_default()
}

/// A cell of the first row of a text section.
fn lettered(shape: &Shape, section: &str, name: &str) -> String {
    let rows = shape.sheet.section(&SectionKey::new(section, None)).expect("the section");
    rows.rows.first().and_then(|r| r.cells.get(name)).and_then(|c| c.value.as_ref()).map(|v| v.text().to_owned()).unwrap_or_default()
}

fn words_of(shape: &Shape) -> Option<String> {
    let text = shape.text.as_ref()?;
    Some(text.parts.iter().filter_map(|p| if let TextPart::Chars(c) = p { Some(&**c) } else { None }).collect())
}

#[track_caller]
pub(crate) fn near(what: &str, a: f64, b: f64) {
    assert!((a - b).abs() < 1.0e-5, "{what}: {a} is not {b}");
}

/// The size and the pin of a shape.
#[track_caller]
fn stands(shape: &Shape, size: (f64, f64), pin: (f64, f64)) {
    for (cell, want) in [("Width", size.0), ("Height", size.1), ("PinX", pin.0), ("PinY", pin.1)] {
        near(cell, number(shape, cell), want);
    }
}

pub(crate) fn notes(answer: &Value) -> Vec<String> {
    answer["notes"].as_array().unwrap().iter().map(|n| n.as_str().unwrap().to_owned()).collect()
}

#[test]
fn v30_each_item_is_a_shape_in_order_with_its_fill_or_its_line() {
    let (group, members, answer) = members_of(&v30_emf());
    assert_eq!(group.kind, ShapeType::Group);
    stands(&group, (2.0, 1.0), (4.0, 5.0));
    assert_eq!(members.len(), 2);
    let (fill, line) = (&members[0], &members[1]);
    stands(fill, (1.0, 0.5), (0.75, 0.5));
    assert_eq!(text(fill, "FillForegnd"), "#FF0000");
    near("the fill's pattern", number(fill, "FillPattern"), 1.0);
    near("the fill has no line", number(fill, "LinePattern"), 0.0);
    near("the angle", number(fill, "Angle"), 0.0);
    stands(line, (0.0, 0.5), (1.5, 0.5));
    near("the weight", number(line, "LineWeight"), 0.1);
    assert_eq!(text(line, "LineColor"), "#0000FF");
    near("the line has no fill", number(line, "FillPattern"), 0.0);
    assert!(notes(&answer).is_empty(), "{answer}");
}

#[test]
fn v31_a_stretched_picture_stretches_the_shapes_and_not_the_line() {
    let (mut s, _dir, id) = inserted(&v30_emf());
    run(&mut s, "shape.resize", json!({"id": id, "width": 4.0, "height": 1.0, "x": 2.0, "y": 4.5}));
    let answer = convert(&mut s, &[id]);
    let group = shape_of(doc(&s), group_id(&answer, 0));
    stands(&group, (4.0, 1.0), (4.0, 5.0));
    stands(group.children.get(0).unwrap(), (2.0, 0.5), (1.5, 0.5));
    near("the weight", number(group.children.get(1).unwrap(), "LineWeight"), 0.1);
}

/// The text of V32: a font 8 units high, the baseline through (20, 20).
fn hi(transparent: bool) -> Vec<u8> {
    let mut records = vec![font_record(1, -8, "Arial", 0, 0), r(37, &u32s(&[1])), r(22, &u32s(&[24]))];
    if transparent {
        records.push(r(18, &u32s(&[1])));
    }
    records.push(text_record([20, 20], "Hi", &[5, 3], 0));
    emf(&records)
}

#[test]
fn v32_text_is_a_text_shape_on_its_baseline() {
    let (_, members, answer) = members_of(&hi(true));
    let [label] = members.as_slice() else { panic!("one shape: {answer}") };
    assert_eq!(words_of(label).as_deref(), Some("Hi"));
    assert_eq!(lettered(label, "Character", "Font"), "Arial");
    near("the size", lettered(label, "Character", "Size").parse().unwrap(), 0.2);
    near("the turn", number(label, "Angle"), 0.0);
    near("no fill", number(label, "FillPattern"), 0.0);
    near("no line", number(label, "LinePattern"), 0.0);
    // The baseline is three quarters down the line, whose height is 1.2 times the size.
    near("the baseline", number(label, "PinY") - number(label, "LocPinY") + number(label, "Height") / 4.0, 0.5);
    near("the start", number(label, "PinX") - number(label, "LocPinX"), 0.5);
    for margin in ["LeftMargin", "RightMargin", "TopMargin", "BottomMargin"] {
        near(margin, number(label, margin), 0.0);
    }
    // At least as wide as the advances say, whatever the face.
    assert!(number(label, "Width") > 5.0 / 40.0, "{}", number(label, "Width"));
    assert!(notes(&answer).iter().all(|n| n.starts_with("letters keep the font's own spacing")), "{answer}");
}

#[test]
fn the_background_of_text_is_a_rectangle_behind_it() {
    let (_, members, answer) = members_of(&hi(false));
    let [band, label] = members.as_slice() else { panic!("two shapes: {answer}") };
    assert_eq!((words_of(band), words_of(label).as_deref()), (None, Some("Hi")));
    assert_eq!(text(band, "FillForegnd"), "#FFFFFF");
    near("it starts with the text", number(band, "PinX") - number(band, "LocPinX"), 0.5);
    let (foot, head) = (number(band, "PinY") - number(band, "LocPinY"), number(band, "PinY") + number(band, "LocPinY"));
    assert!(foot < 0.5 && head > 0.6, "round the baseline: {foot} to {head}");
}

#[test]
fn v33_the_half_the_picture_shows_is_the_half_that_is_converted() {
    let mut records = vec![hp(), plus_fill_rect(argb(0, 0, 255, 255), [0.0, 0.0, 40.0, 40.0])];
    records.extend(gdi_red_right_half());
    records.push(c(&[p(0x4002, 0, &[])]));
    let (_, members, answer) = members_of(&emf(&records));
    let [only] = members.as_slice() else { panic!("one shape: {answer}") };
    stands(only, (1.0, 1.0), (0.5, 0.5));
    assert_eq!(text(only, "FillForegnd"), "#0000FF");
}

/// An EMF+ file that fills a path with brush 1 and draws it with pen 2, `between` the two.
fn fill_then_draw(between: &[Vec<u8>]) -> Vec<u8> {
    let path = path_data(&[[10.0, 10.0], [50.0, 10.0], [50.0, 30.0], [10.0, 30.0]]);
    let brush = u32s(&[0xDBC0_1002, 0, argb(0, 128, 0, 255)]);
    // A pen of object type 2: its version and type, then no optional data, the unit and the width, then its brush.
    let mut pen = u32s(&[0xDBC0_1002, 0, 0, 2]);
    pen.extend(f32s(&[2.0]));
    pen.extend(u32s(&[0xDBC0_1002, 0, argb(0, 0, 0, 255)]));
    let mut records = vec![p(0x4008, 0x0300, &path), p(0x4008, 0x0101, &brush), p(0x4008, 0x0202, &pen), p(0x4014, 0x0000, &u32s(&[1]))];
    records.extend_from_slice(between);
    records.push(p(0x4015, 0x0000, &u32s(&[2])));
    records.push(p(0x4002, 0, &[]));
    emf(&[hp(), c(&records)])
}

#[test]
fn v34_a_fill_and_the_line_drawn_round_it_at_once_are_one_shape() {
    let (_, members, answer) = members_of(&fill_then_draw(&[]));
    let [only] = members.as_slice() else { panic!("one shape: {answer}") };
    stands(only, (1.0, 0.5), (0.75, 0.5));
    assert_eq!((text(only, "FillForegnd").as_str(), text(only, "LineColor").as_str()), ("#008000", "#000000"));
    near("the weight", number(only, "LineWeight"), 0.05);
    let moved = p(0x402D, 0, &f32s(&[4.0, 0.0]));
    let (_, members, answer) = members_of(&fill_then_draw(&[moved]));
    assert_eq!(members.len(), 2, "{answer}");
}

#[test]
fn v35_a_clip_cuts_a_fill_and_is_counted_for_what_stays_whole() {
    let cut = r(30, &i32s(&[0, 0, 40, 40]));
    let whole = rectangle(0, 0, 80, 40);
    let mut records = red_brush();
    records.extend([cut.clone(), whole.clone()]);
    let (_, members, answer) = members_of(&emf(&records));
    stands(&members[0], (1.0, 1.0), (0.5, 0.5));
    assert!(notes(&answer).is_empty(), "{answer}");
    // With a line it is kept whole, and the clip is counted.
    let mut records = red_brush();
    records.extend(blue_pen());
    records.extend([cut.clone(), whole.clone()]);
    let (_, members, answer) = members_of(&emf(&records));
    stands(&members[0], (2.0, 1.0), (1.0, 0.5));
    assert_eq!(notes(&answer), ["a clip was dropped (1)"], "{answer}");
    // What the clip hides makes no shape and is not counted.
    let mut records = red_brush();
    records.extend([cut, rectangle(50, 10, 70, 30), rectangle(10, 10, 30, 30)]);
    let (_, members, answer) = members_of(&emf(&records));
    assert_eq!(members.len(), 1, "{answer}");
    stands(&members[0], (0.5, 0.5), (0.5, 0.5));
    assert!(notes(&answer).is_empty(), "{answer}");
}

#[test]
fn the_edge_of_the_frame_is_a_clip_of_every_item() {
    let mut records = red_brush();
    records.extend([rectangle(60, 10, 120, 30), rectangle(100, 0, 120, 20)]);
    let (_, members, answer) = members_of(&emf(&records));
    let [only] = members.as_slice() else { panic!("one shape: {answer}") };
    stands(only, (0.5, 0.5), (1.75, 0.5));
}

#[test]
fn v36_a_bitmap_is_a_picture_shape_holding_a_png() {
    let pixels = dib_24(2, 2, &[[255, 0, 0], [0, 255, 0], [0, 0, 255], [255, 255, 0]]);
    let (_, members, answer) = members_of(&emf(&[stretch_dibits([0, 0, 40, 40], &pixels, 0x00CC_0020)]));
    let [only] = members.as_slice() else { panic!("one shape: {answer}") };
    assert_eq!(only.kind, ShapeType::Foreign);
    stands(only, (1.0, 1.0), (0.5, 0.5));
    let foreign = only.foreign.as_ref().unwrap();
    assert_eq!(foreign.attr("ForeignType"), Some("Bitmap"));
    let media = foreign.picture.as_ref().unwrap();
    assert_eq!(&*media.content_type, "image/png");
    let mut reader = png::Decoder::new(std::io::Cursor::new(media.bytes.as_ref())).read_info().unwrap();
    let mut rgba = vec![0; reader.output_buffer_size().unwrap()];
    let info = reader.next_frame(&mut rgba).unwrap();
    assert_eq!((info.width, info.height), (2, 2));
    assert_eq!(rgba[..8], [255, 0, 0, 255, 0, 255, 0, 255], "the top row");
}

#[test]
fn v37_what_makes_nothing_or_too_much_is_refused_and_a_file_cut_short_is_converted() {
    let (mut s, _dir, id) = inserted(&emf(&[]));
    let words = refused(&mut s, &[id]);
    assert!(words.contains("cannot be converted: its metafile draws nothing"), "{words}");
    let mut records = red_brush();
    records.extend((0..10_001).map(|_| rectangle(10, 10, 50, 30)));
    let (mut s, _dir, id) = inserted(&emf(&records));
    let words = refused(&mut s, &[id]);
    assert!(words.contains("10001 shapes") && words.contains("10000"), "{words}");
    // Cut in the middle of the line's record.
    let mut records = red_brush();
    records.push(rectangle(10, 10, 50, 30));
    records.extend(blue_pen());
    records.extend([r(27, &i32s(&[60, 10])), r(54, &i32s(&[60, 30]))]);
    let whole = emf(&records);
    let cut = &whole[..whole.len() - end().len() - 8];
    let (_, members, answer) = members_of(cut);
    assert_eq!(members.len(), 1, "{answer}");
    assert_eq!(text(&members[0], "FillForegnd"), "#FF0000");
    assert_eq!(notes(&answer), ["the file is cut short (1)"], "{answer}");
}

#[test]
fn the_letters_of_a_symbol_font_and_glyph_indices_are_counted_and_make_no_shape() {
    let line = [r(18, &u32s(&[1])), r(22, &u32s(&[24]))];
    let mut records = line.to_vec();
    records.extend([font_record(1, -8, "Wingdings", 2, 0), r(37, &u32s(&[1])), text_record([10, 20], "ab", &[5, 5], 0)]);
    records.extend([font_record(2, -8, "Arial", 0, 0), r(37, &u32s(&[2])), text_record([10, 30], "cd", &[5, 5], 0x10)]);
    records.push(text_record([40, 30], "ok", &[5, 5], 0));
    let (_, members, answer) = members_of(&emf(&records));
    let [only] = members.as_slice() else { panic!("one shape: {answer}") };
    assert_eq!(words_of(only).as_deref(), Some("ok"));
    assert!(notes(&answer).contains(&"text with no letters to give was left out (2)".to_owned()), "{answer}");
}

#[test]
fn turned_text_turns_its_shape_and_letters_spread_out_are_counted() {
    let start = [r(18, &u32s(&[1])), r(22, &u32s(&[24])), font_record(1, -8, "Arial", 0, 900), r(37, &u32s(&[1]))];
    let turned: Vec<Vec<u8>> = start.iter().cloned().chain([text_record([40, 30], "Up", &[6, 5], 0)]).collect();
    let (_, members, answer) = members_of(&emf(&turned));
    near("a quarter turn", number(&members[0], "Angle"), std::f64::consts::FRAC_PI_2);
    assert!(!notes(&answer).iter().any(|n| n.contains("upright")), "{answer}");
    let spread: Vec<Vec<u8>> =
        [r(18, &u32s(&[1])), font_record(1, -8, "Arial", 0, 0), r(37, &u32s(&[1])), text_record([10, 10], "abc", &[20, 20, 5], 0)].to_vec();
    let (_, members, answer) = members_of(&emf(&spread));
    assert!(number(&members[0], "Width") >= 1.0, "as wide as the advances: {}", number(&members[0], "Width"));
    assert_eq!(notes(&answer), ["letters keep the font's own spacing (1)"], "{answer}");
}

#[test]
fn an_ellipse_is_one_row_and_a_taller_one_is_not_turned() {
    let mut records = red_brush();
    records.push(r(42, &i32s(&[30, 0, 50, 40])));
    let (_, members, _) = members_of(&emf(&records));
    stands(&members[0], (0.5, 1.0), (1.0, 0.5));
    near("the angle", number(&members[0], "Angle"), 0.0);
    let geometry = members[0].sheet.section(&SectionKey::new("Geometry", Some(0))).unwrap();
    assert_eq!(geometry.rows.iter().map(|r| r.row_type.as_deref().unwrap_or("")).collect::<Vec<_>>(), ["Ellipse"]);
}

#[test]
fn a_wmf_converts_as_an_emf_does() {
    let brush = w(0x02FC, &[u16s(&[0]), u32s(&[0x0000_FF00]), u16s(&[0])].concat());
    let no_pen = w(0x02FA, &[u16s(&[5]), i16s(&[0, 0]), u32s(&[0])].concat());
    let records = [
        w(0x020B, &i16s(&[0, 0])),
        w(0x020C, &i16s(&[100, 200])),
        brush,
        no_pen,
        w(0x012D, &u16s(&[0])),
        w(0x012D, &u16s(&[1])),
        w(0x0324, &[i16s(&[4]), i16s(&[0, 0, 100, 0, 100, 50, 0, 50])].concat()),
    ];
    let (_, members, answer) = members_of(&wmf(&records));
    let [only] = members.as_slice() else { panic!("one shape: {answer}") };
    stands(only, (1.0, 0.5), (0.5, 0.75));
    assert_eq!(text(only, "FillForegnd"), "#00FF00");
}

#[test]
fn v45_what_the_picture_carried_goes_to_the_group_in_one_step() {
    let (mut s, _dir, id) = inserted(&v30_emf());
    run(&mut s, "shape.rotate", json!({"ids": [id], "angle": 30.0}));
    run(&mut s, "shapedata.define", json!({"id": id, "fields": [{"name": "Owner", "label": "Owner"}]}));
    run(&mut s, "shapedata.set", json!({"id": id, "row": "Owner", "value": "Ana"}));
    let line = u32::try_from(run(&mut s, "connector.add", json!({"from": {"x": 1.0, "y": 7.0}, "to": {"id": id}}))["id"].as_u64().unwrap()).unwrap();
    let before = snapshot(&s);
    let answer = convert(&mut s, &[id]);
    let made = group_id(&answer, 0);
    let d = doc(&s);
    let group = shape_of(d, made);
    stands(&group, (2.0, 1.0), (4.0, 5.0));
    near("the turn", number(&group, "Angle").to_degrees(), 30.0);
    stands(group.children.get(0).unwrap(), (1.0, 0.5), (0.75, 0.5));
    stands(group.children.get(1).unwrap(), (0.0, 0.5), (1.5, 0.5));
    assert_eq!(lettered(&group, "Property", "Value"), "Ana");
    assert!(d.page(1).unwrap().connects.iter().any(|c| (c.from_sheet, c.to_sheet) == (line, made)), "the end is glued to the group");
    assert_eq!(s.history().unwrap().next_undo_label(), Some("Convert to Group"));
    run(&mut s, "edit.undo", json!({}));
    assert_eq!(snapshot(&s).document, before.document, "one undo gives all of it back");
}

#[test]
fn v45_a_cropped_picture_gives_all_of_its_metafile_and_says_so() {
    let (mut s, _dir, id) = inserted(&v30_emf());
    for (cell, formula) in [("ImgWidth", "2"), ("ImgOffsetX", "0"), ("Width", "1"), ("PinX", "3.5")] {
        run(&mut s, "sheet.set_cell", json!({"page": 1, "id": id, "cell": cell, "formula": formula}));
    }
    let answer = convert(&mut s, &[id]);
    let group = shape_of(doc(&s), group_id(&answer, 0));
    stands(&group, (1.0, 1.0), (3.5, 5.0));
    near("the line is outside the frame", number(group.children.get(1).unwrap(), "PinX"), 1.5);
    assert!(notes(&answer).iter().any(|n| n.contains("what the crop hid shows again")), "{answer}");
}

#[test]
fn v46_an_svg_and_an_emf_convert_together_and_a_png_is_left() {
    let (mut s, dir, emf) = inserted(&v30_emf());
    let svg = insert_at(&mut s, &dir, "grouped.svg", SVG_GROUPED, (7.0, 5.0));
    let png = insert_at(&mut s, &dir, "a.png", &real_png(96, 48), (4.0, 2.0));
    let words = refused(&mut s, &[png]);
    assert!(words.contains("is a PNG: Convert to Group converts only SVG, EMF and WMF pictures"), "{words}");
    let steps = s.history().unwrap().undo_len();
    let answer = convert(&mut s, &[svg, emf, png]);
    assert_eq!(answer["converted"].as_array().unwrap().len(), 2, "{answer}");
    assert_eq!(answer["skipped"][0]["id"], json!(png), "{answer}");
    assert!(
        answer["skipped"][0]["says"].as_str().unwrap().contains("is a PNG: Convert to Group converts only SVG, EMF and WMF pictures"),
        "{answer}"
    );
    assert_eq!(s.history().unwrap().undo_len(), steps + 1, "one undo step");
}

/// A `.vsdx` whose page holds an object that shows `picture`, a part named `image`.
fn with_object(picture: &[u8], image: &str, kind: &str) -> Vec<u8> {
    with_objects(picture, image, kind, 1)
}

/// A `.vsdx` whose page holds `count` objects (ids 8 and up) that name one part, which shows `picture`.
fn with_objects(picture: &[u8], image: &str, kind: &str, count: u32) -> Vec<u8> {
    with_objects_to(picture, image, kind, count, "../embeddings/oleObject1.bin", &format!("{DIR}/embeddings/oleObject1.bin"))
}

/// As [`with_objects`], with the relationship target and the part's name given.
fn with_objects_to(picture: &[u8], image: &str, kind: &str, count: u32, target: &str, object_part: &str) -> Vec<u8> {
    let object = r#"<Shape ID="8" Type="Foreign"><Cell N="PinX" V="4"/><Cell N="PinY" V="5"/><Cell N="Width" V="2"/><Cell N="Height" V="1"/><Cell N="LocPinX" V="1"/><Cell N="LocPinY" V="0.5"/><Cell N="ImgOffsetX" V="0"/><Cell N="ImgOffsetY" V="0"/><Cell N="ImgWidth" V="2"/><Cell N="ImgHeight" V="1"/><ForeignData ForeignType="Object" ObjectType="2"><Rel r:id="rId2"/></ForeignData></Shape>"#;
    let objects: String = (0..count).map(|n| object.replacen(r#"ID="8""#, &format!(r#"ID="{}""#, 8 + n), 1)).collect();
    let page = PageSpec::new(1, "Page-1").sheet(r#"<Cell N="PageWidth" V="11"/><Cell N="PageHeight" V="8.5"/>"#).shapes(&objects).rel(
        "rId2",
        &format!("{OD}oleObject"),
        target,
    );
    let parts = Pkg::new()
        .default_type(image.rsplit('.').next().unwrap(), kind)
        .part(object_part, "application/vnd.openxmlformats-officedocument.oleObject", crate::io::across::across::compound())
        .part_without_override(&format!("{DIR}/media/{image}"), picture)
        .rel(object_part, "rId1", &format!("{OD}image"), &format!("../media/{image}"));
    VsdxBuilder::new().page(page).with(parts).build()
}

fn opened(dir: &Dir, bytes: &[u8]) -> Session {
    let path = dir.path("object.vsdx");
    std::fs::write(&path, bytes).unwrap();
    let mut s = Session::isolated();
    run(&mut s, "file.open", json!({"path": path}));
    s
}

/// The parts of an object in a save of the drawing.
fn object_parts(s: &mut Session, dir: &Dir, name: &str) -> Vec<String> {
    let path = dir.path(name);
    run(s, "file.save_as", json!({"path": path}));
    let package = diacraft_opc::Package::read(&std::fs::read(&path).unwrap(), &diacraft_opc::Limits::default()).unwrap();
    package.parts().filter(|n| n.contains("embeddings")).map(str::to_owned).collect()
}

#[test]
fn v47_an_object_converts_by_the_picture_it_shows_and_goes_with_it() {
    let dir = Dir::new();
    let mut s = opened(&dir, &with_object(&v30_emf(), "image1.emf", "image/x-emf"));
    let answer = convert(&mut s, &[8]);
    let group = shape_of(doc(&s), group_id(&answer, 0));
    stands(&group, (2.0, 1.0), (4.0, 5.0));
    stands(group.children.get(0).unwrap(), (1.0, 0.5), (0.75, 0.5));
    let said = notes(&answer);
    assert!(said.iter().any(|n| n.starts_with("the object in ") && n.ends_with(" is gone: its picture became shapes")), "{answer}");
    assert_eq!(object_parts(&mut s, &dir, "without.vsdx"), Vec::<String>::new(), "a save holds no part of the object");
    run(&mut s, "edit.undo", json!({}));
    let held = object_parts(&mut s, &dir, "with.vsdx");
    assert!(held.iter().any(|n| n.ends_with(".bin")), "a save after the undo holds it again: {held:?}");
}

/// An escaped relationship target names the object's part as a plain target does: Convert to Group leaves the part, its content-type row and its relationship out of the drawing.
#[test]
fn an_object_whose_target_is_escaped_goes_as_a_plain_target_does() {
    let dir = Dir::new();
    let part = format!("{DIR}/embeddings/ole Object2.bin");
    let page = format!("{DIR}/pages/page1.xml");
    let mut s = opened(&dir, &with_objects_to(&v30_emf(), "image1.emf", "image/x-emf", 1, "../embeddings/ole%20Object2.bin", &part));
    convert(&mut s, &[8]);
    let d = doc(&s);
    assert!(!d.parts.iter().any(|p| p.name.as_ref() == part.as_str()), "the object's part is gone");
    let held = d.vsdx.as_ref().expect("the package rows");
    assert!(!held.rels.iter().any(|r| r.source.as_ref() == page.as_str() && &*r.id == "rId2"), "the object's relationship is gone");
    assert!(
        !held
            .content_types
            .iter()
            .any(|row| matches!(row, diacraft_doc::ContentTypeRow::Override { part: named, .. } if named.as_ref() == part.as_str())),
        "the object's content-type row is gone"
    );
    assert_eq!(object_parts(&mut s, &dir, "converted.vsdx"), Vec::<String>::new());
}

/// The conversion is saved, another EMF is put on the page and saved, which takes the relationship id and the part name the object had, and both are undone.
#[test]
fn an_object_that_undo_gives_back_after_saves_is_whole_in_the_next_file() {
    let dir = Dir::new();
    let mut s = opened(&dir, &with_object(&v30_emf(), "image1.emf", "image/x-emf"));
    let steps = s.history().unwrap().undo_len();
    convert(&mut s, &[8]);
    assert_eq!(object_parts(&mut s, &dir, "converted.vsdx"), Vec::<String>::new());
    insert_at(&mut s, &dir, "other.emf", &hi(true), (8.0, 2.0));
    assert_eq!(object_parts(&mut s, &dir, "other.vsdx"), Vec::<String>::new());
    while s.history().unwrap().undo_len() > steps {
        run(&mut s, "edit.undo", json!({}));
    }
    object_parts(&mut s, &dir, "back.vsdx");

    let mut again = Session::isolated();
    run(&mut again, "file.open", json!({"path": dir.path("back.vsdx")}));
    let shape = shape_of(doc(&again), 8);
    let foreign = shape.foreign.as_ref().unwrap();
    assert_eq!(foreign.attr("ForeignType"), Some("Object"));
    assert_eq!(foreign.picture.as_ref().map(|m| &*m.bytes), Some(v30_emf().as_slice()), "the object shows its own picture");
    let part = doc(&again).parts.iter().find(|p| p.name.ends_with("oleObject1.bin")).unwrap();
    assert_eq!(&*part.bytes, crate::io::across::across::compound().as_slice(), "the object's bytes are the file's");
    let answer = convert(&mut again, &[8]);
    assert_eq!(shape_of(doc(&again), group_id(&answer, 0)).children.len(), 2);
}

#[test]
fn an_object_converted_after_a_save_is_out_of_the_next_file_too() {
    let dir = Dir::new();
    let mut s = opened(&dir, &with_object(&v30_emf(), "image1.emf", "image/x-emf"));
    insert_at(&mut s, &dir, "other.emf", &hi(true), (8.0, 2.0));
    assert!(!object_parts(&mut s, &dir, "held.vsdx").is_empty(), "a save that leaves the object alone keeps its part");
    convert(&mut s, &[8]);
    assert_eq!(object_parts(&mut s, &dir, "converted.vsdx"), Vec::<String>::new());
}

#[test]
fn an_object_part_that_another_object_names_stays() {
    let dir = Dir::new();
    let mut s = opened(&dir, &with_objects(&v30_emf(), "image1.emf", "image/x-emf", 2));
    convert(&mut s, &[8]);
    let held = object_parts(&mut s, &dir, "shared.vsdx");
    assert!(held.iter().any(|n| n.ends_with(".bin")), "the other object still names the part: {held:?}");
}

#[test]
fn v47_an_object_that_shows_a_png_is_left_as_it_is() {
    let dir = Dir::new();
    let mut s = opened(&dir, &with_object(&real_png(96, 48), "image1.png", "image/png"));
    let words = refused(&mut s, &[8]);
    assert!(words.contains("the object in ") && words.contains("shows a PNG: Convert to Group converts only SVG, EMF and WMF pictures"), "{words}");
}
