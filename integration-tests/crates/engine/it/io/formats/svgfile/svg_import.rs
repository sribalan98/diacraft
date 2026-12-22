//! An SVG as a picture (`insert.picture`, a dropped file, `file.open`, a copied file) and Convert to Group (`shape.convert_to_group`), through `Session::execute` as the control
//! channel, the CLI and MCP call them. The rows are (vectors
//!) and (vectors). Every file is built in code.

use std::io::Cursor;
use std::sync::Arc;

use diacraft_doc::{CellAddr, CellEdit, Document, Owner, SectionKey, Shape, ShapeType, SheetRef, TextPart, Value as CellValue, WriteOrigin};
use diacraft_engine::external::{self, Kind};
use diacraft_engine::{ClipboardOffer, DropKind, EngineError, Received, Session, drop_kind};
use diacraft_testkit::fixtures::landscape_session;
use diacraft_testkit::picture::{SVG_BLURRED, SVG_GROUPED, SVG_SHAPES, gzip, webp_2x2};
use serde_json::{Value, json};

use crate::draw::pictures::pictures::real_png;
use crate::draw::shapes::edit::doc;
use crate::support::native_common::Dir;
use crate::{check_session, run, snapshot};

const NS: &str = "http://www.w3.org/2000/svg";

fn file(dir: &Dir, name: &str, bytes: &[u8]) -> String {
    let path = dir.path(name);
    std::fs::write(&path, bytes).unwrap();
    path
}

fn insert(s: &mut Session, path: &str) -> Value {
    run(s, "insert.picture", json!({"path": path}))
}

fn id_of(answer: &Value) -> u32 {
    u32::try_from(answer["id"].as_u64().unwrap()).unwrap()
}

fn refused(s: &mut Session, id: &str, params: Value) -> String {
    let before = snapshot(s);
    let e = s.execute(id, &params).expect_err("the call is refused");
    let words = match &e {
        diacraft_engine::EngineError::BadParams { msg, .. } | diacraft_engine::EngineError::Failed { msg, .. } => msg.clone(),
        other => other.to_string(),
    };
    let after = snapshot(s);
    assert_eq!(
        (after.document, after.undo_steps, after.redo_steps),
        (before.document, before.undo_steps, before.redo_steps),
        "{words}: nothing changed"
    );
    words
}

fn shape_of(d: &Document, id: u32) -> Arc<Shape> {
    let at = d.find_shape(Owner::Page(1), id).expect("the shape");
    Arc::clone(d.shape(&at).expect("the shape"))
}

fn number(shape: &Shape, name: &str) -> f64 {
    shape.sheet.cells.get(name).and_then(|c| c.value.as_ref()).and_then(diacraft_doc::Value::number).unwrap_or_else(|| panic!("no {name}"))
}

fn text(shape: &Shape, name: &str) -> String {
    shape.sheet.cells.get(name).and_then(|c| c.value.as_ref()).map(|v| v.text().to_owned()).unwrap_or_default()
}

fn near(what: &str, a: f64, b: f64) {
    assert!((a - b).abs() < 1.0e-5, "{what}: {a} is not {b}");
}

/// The middle of the box of `member`, which is inside the chain of groups `groups` (the outermost first), on the page. No group here is turned or flipped.
fn middle_on_page(groups: &[&Shape], member: &Shape) -> (f64, f64) {
    let (mut x, mut y) = (0.0, 0.0);
    for group in groups {
        x += number(group, "PinX") - number(group, "LocPinX");
        y += number(group, "PinY") - number(group, "LocPinY");
    }
    (x + number(member, "PinX"), y + number(member, "PinY"))
}

fn media_of(shape: &Shape) -> Arc<diacraft_doc::Media> {
    Arc::clone(shape.foreign.as_ref().and_then(|f| f.picture.as_ref()).expect("a picture"))
}

fn picture_shapes(d: &Document) -> Vec<Arc<Shape>> {
    d.pages.iter().flat_map(|p| p.shapes.iter().cloned()).filter(|s| s.foreign.as_ref().is_some_and(|f| f.picture.is_some())).collect()
}

/// The stand-in PNG of `shape`'s picture, as straight RGBA with its width and height.
fn stand_in(d: &Document, shape: &Shape) -> (u32, u32, Vec<u8>) {
    let png = d.stand_ins.png(&media_of(shape)).expect("a stand-in PNG");
    let mut reader = png::Decoder::new(Cursor::new(png.bytes.as_ref())).read_info().unwrap();
    let mut out = vec![0; reader.output_buffer_size().unwrap()];
    let info = reader.next_frame(&mut out).unwrap();
    out.truncate(info.buffer_size());
    (info.width, info.height, out)
}

/// The pixel of a stand-in at the share (`x`, `y`) of its width and height, from the top left.
#[expect(clippy::cast_possible_truncation, clippy::cast_sign_loss, reason = "the pixel share is clamped to the picture's last cell")]
fn pixel(of: &(u32, u32, Vec<u8>), x: f64, y: f64) -> [u8; 4] {
    let (w, h, px) = of;
    let at = |share: f64, size: u32| ((share * f64::from(size)) as usize).min(size as usize - 1);
    let i = (at(y, *h) * *w as usize + at(x, *w)) * 4;
    [px[i], px[i + 1], px[i + 2], px[i + 3]]
}

#[test]
fn v21_an_svg_goes_in_as_one_picture_shape_with_its_bytes_and_a_stand_in() {
    let dir = Dir::new();
    // The name says PNG and the bytes say SVG: the bytes decide.
    let path = file(&dir, "a.png", SVG_SHAPES);
    let mut s = landscape_session();
    let steps = s.history().unwrap().undo_len();
    let made = insert(&mut s, &path);
    assert_eq!((made["format"].as_str(), made["drawn"].as_bool()), (Some("svg"), Some(true)), "{made}");
    assert!(made.get("note").is_none() && made.get("compressed").is_none(), "{made}");
    near("width", made["width"].as_f64().unwrap(), 400.0 / 96.0);
    near("height", made["height"].as_f64().unwrap(), 200.0 / 96.0);
    let id = id_of(&made);
    let d = doc(&s);
    let pic = shape_of(d, id);
    assert_eq!(pic.kind, ShapeType::Foreign);
    let foreign = pic.foreign.as_ref().unwrap();
    assert_eq!(foreign.attr("ForeignType"), Some("Bitmap"));
    let media = media_of(&pic);
    assert_eq!((media.bytes.as_ref(), &*media.content_type), (SVG_SHAPES, "image/svg+xml"), "the bytes are the file's, unchanged");
    near("PinX", number(&pic, "PinX"), 5.5);
    near("PinY", number(&pic, "PinY"), 4.25);
    let png = stand_in(d, &pic);
    assert_eq!(pixel(&png, 100.0 / 400.0, 50.0 / 200.0), [0x1F, 0x77, 0xB4, 255], "the rectangle's middle");
    assert_eq!(pixel(&png, 300.0 / 400.0, 50.0 / 200.0), [0xFF, 0x7F, 0x0E, 255], "the circle's middle");
    assert_eq!(s.history().unwrap().undo_len(), steps + 1);
    run(&mut s, "edit.undo", json!({}));
    assert!(doc(&s).find_shape(Owner::Page(1), id).is_none());
    run(&mut s, "edit.redo", json!({}));
    check_session(&s).unwrap();
    // The same file again: two shapes, one picture held once.
    let again = insert(&mut s, &path);
    assert_eq!(again["shared"], json!(true), "{again}");
    let shown = picture_shapes(doc(&s));
    assert_eq!(shown.len(), 2);
    assert!(Arc::ptr_eq(&media_of(&shown[0]), &media_of(&shown[1])));
}

#[test]
fn v22_the_size_is_the_svgs_on_paper_fitted_within_the_page() {
    let dir = Dir::new();
    let mut s = landscape_session();
    let one = |root: &str, body: &str| format!("<svg xmlns=\"{NS}\" {root}>{body}</svg>");
    let rect = r##"<rect x="10" y="10" width="100" height="50" fill="#123456"/>"##;
    let size = |s: &mut Session, name: &str, svg: &str| {
        let made = insert(s, &file(&dir, name, svg.as_bytes()));
        (made["width"].as_f64().unwrap(), made["height"].as_f64().unwrap(), made["drawn"].as_bool().unwrap())
    };
    let cases = [
        ("big.svg", one(r#"width="3000" height="2000""#, rect), 8.8, 5.866667),
        ("mm.svg", one(r#"width="50mm" height="20mm""#, rect), 1.968504, 0.787402),
        ("box.svg", one(r#"viewBox="0 0 400 200""#, rect), 4.166667, 2.083333),
        ("width.svg", one(r#"width="400" viewBox="0 0 400 100""#, rect), 4.166667, 1.041667),
        ("drawn.svg", one("", rect), 1.145833, 0.625),
    ];
    for (name, svg, w, h) in cases {
        let (width, height, drawn) = size(&mut s, name, &svg);
        near(name, width, w);
        near(name, height, h);
        assert!(drawn, "{name}");
    }
    // No size and no view box around what DiaCraft does not draw: 300 by 150 pixels, held as a placeholder.
    let blurred = one(
        "",
        r##"<defs><filter id="b"><feGaussianBlur stdDeviation="3"/></filter></defs><rect width="10" height="10" fill="#123456" filter="url(#b)"/>"##,
    );
    let (w, h, drawn) = size(&mut s, "blur.svg", &blurred);
    near("300", w, 3.125);
    near("150", h, 1.5625);
    assert!(!drawn);
    // A width alone keeps the proportions: the first file is the root of 3000 by 2000.
    let first = file(&dir, "first.svg", one(r#"width="3000" height="2000""#, rect).as_bytes());
    let made = run(&mut s, "insert.picture", json!({"path": first, "width": 2.0}));
    near("width", made["width"].as_f64().unwrap(), 2.0);
    near("height", made["height"].as_f64().unwrap(), 1.333333);
}

#[test]
fn v23_an_svgz_and_utf16_and_a_declaration_before_the_root_are_the_same_picture() {
    let dir = Dir::new();
    let mut s = landscape_session();
    let packed = insert(&mut s, &file(&dir, "a.svgz", &gzip(SVG_SHAPES)));
    assert_eq!(
        (packed["format"].as_str(), packed["compressed"].as_bool(), packed["drawn"].as_bool()),
        (Some("svg"), Some(true), Some(true)),
        "{packed}"
    );
    near("width", packed["width"].as_f64().unwrap(), 400.0 / 96.0);
    assert_eq!(packed["bytes"].as_u64(), Some(SVG_SHAPES.len() as u64), "the inflated bytes are held");
    let media = media_of(&shape_of(doc(&s), id_of(&packed)));
    assert_eq!((media.bytes.as_ref(), &*media.content_type), (SVG_SHAPES, "image/svg+xml"));
    let utf16: Vec<u8> = [0xFF, 0xFE].into_iter().chain(std::str::from_utf8(SVG_SHAPES).unwrap().encode_utf16().flat_map(u16::to_le_bytes)).collect();
    let wide = insert(&mut s, &file(&dir, "wide.svg", &utf16));
    near("width", wide["width"].as_f64().unwrap(), 400.0 / 96.0);
    near("height", wide["height"].as_f64().unwrap(), 200.0 / 96.0);
    let declared = [&br#"<?xml version="1.0"?><!-- a picture -->"#[..], SVG_SHAPES].concat();
    assert_eq!(insert(&mut s, &file(&dir, "declared.svg", &declared))["format"], json!("svg"));
}

#[test]
fn v24_what_is_refused_makes_nothing() {
    let dir = Dir::new();
    let mut s = landscape_session();
    let past = |n: usize| {
        let mut svg = format!("<svg xmlns=\"{NS}\" width=\"10\" height=\"10\">").into_bytes();
        svg.resize(n, b' ');
        svg.extend_from_slice(b"</svg>");
        svg
    };
    let words = |s: &mut Session, name: &str, bytes: &[u8]| refused(s, "insert.picture", json!({"path": file(&dir, name, bytes)}));
    let big = past(16 * 1024 * 1024 - 5);
    assert_eq!(big.len(), 16 * 1024 * 1024 + 1);
    assert!(words(&mut s, "big.svg", &big).contains("16 MiB"));
    let broken = format!("<svg xmlns=\"{NS}\" width=\"10\" height=\"10\"><rect");
    for other in [broken.as_bytes(), b"<html><body/></html>"] {
        let said = words(&mut s, "x.svg", other);
        assert!(said.contains("not a picture DiaCraft holds"), "{said}");
    }
    let nothing = format!("<svg xmlns=\"{NS}\" width=\"0\" height=\"10\"><rect width=\"1\" height=\"1\"/></svg>");
    assert!(words(&mut s, "zero.svg", nothing.as_bytes()).contains("no size"));
    // Two magic bytes of gzip and noise, and a stream cut in half.
    let mut noise = vec![0x1F, 0x8B];
    noise.extend_from_slice(&[0x5A; 200]);
    assert!(words(&mut s, "x.svgz", &noise).contains("SVGZ"));
    let whole = gzip(SVG_SHAPES);
    assert!(words(&mut s, "cut.svgz", &whole[..whole.len() / 2]).contains("SVGZ"));
    // A stream that inflates to 17 MiB of SVG.
    let said = words(&mut s, "bomb.svgz", &gzip(&past(17 * 1024 * 1024)));
    assert!(said.contains("16 MiB"), "{said}");
    let entity = format!("<!DOCTYPE svg [<!ENTITY a 'b'>]><svg xmlns=\"{NS}\" width=\"9\" height=\"9\"><rect width=\"5\" height=\"5\"/></svg>");
    assert!(words(&mut s, "entity.svg", entity.as_bytes()).contains("XML"));
}

#[test]
fn v25_what_dia_craft_does_not_draw_is_held_as_a_placeholder_with_a_note() {
    let dir = Dir::new();
    let mut s = landscape_session();
    let made = insert(&mut s, &file(&dir, "blur.svg", SVG_BLURRED));
    assert_eq!((made["drawn"].as_bool(), made["format"].as_str()), (Some(false), Some("svg")), "{made}");
    let note = made["note"].as_str().unwrap();
    assert!(note.contains("filter") && note.contains("placeholder"), "{note}");
    near("width", made["width"].as_f64().unwrap(), 200.0 / 96.0);
    near("height", made["height"].as_f64().unwrap(), 100.0 / 96.0);
    let d = doc(&s);
    let pic = shape_of(d, id_of(&made));
    assert_eq!(media_of(&pic).bytes.as_ref(), SVG_BLURRED, "the bytes are kept");
    let png = stand_in(d, &pic);
    assert_eq!(pixel(&png, 0.1, 0.5), [232, 232, 232, 255], "the placeholder's pale box");
    // A picture from elsewhere is held too, and nothing is fetched (the reader fetches nothing).
    let linked = format!("<svg xmlns=\"{NS}\" width=\"9\" height=\"9\"><image href=\"https://example.com/a.png\" width=\"5\" height=\"5\"/></svg>");
    let held = insert(&mut s, &file(&dir, "linked.svg", linked.as_bytes()));
    assert_eq!(held["drawn"], json!(false), "{held}");
    assert!(held["note"].as_str().unwrap().contains("pictures"), "{held}");
    // An SVG that draws nothing is held, and shows as an empty picture.
    let empty = format!("<svg xmlns=\"{NS}\" width=\"96\" height=\"96\"/>");
    let held = insert(&mut s, &file(&dir, "empty.svg", empty.as_bytes()));
    assert_eq!(held["drawn"], json!(false), "{held}");
    assert!(held["note"].as_str().unwrap().contains("nothing"), "{held}");
}

#[test]
fn v26_an_svg_picture_saves_to_odg_vsdx_and_diacraft() {
    let dir = Dir::new();
    let path = file(&dir, "a.svg", SVG_SHAPES);
    for name in ["out.odg", "out.vsdx", "out.diacraft"] {
        let mut s = landscape_session();
        let id = id_of(&insert(&mut s, &path));
        let size = (number(&shape_of(doc(&s), id), "Width"), number(&shape_of(doc(&s), id), "Height"));
        let out = dir.path(name);
        run(&mut s, "file.save_as", json!({"path": out}));
        let mut back = Session::isolated();
        run(&mut back, "file.open", json!({"path": out}));
        let shown = picture_shapes(doc(&back));
        assert_eq!(shown.len(), 1, "{name}");
        assert_eq!(media_of(&shown[0]).bytes.as_ref(), SVG_SHAPES, "{name}");
        near(name, number(&shown[0], "Width"), size.0);
        near(name, number(&shown[0], "Height"), size.1);
    }
}

#[test]
fn v28_open_of_an_svg_starts_a_new_drawing_with_one_picture() {
    let dir = Dir::new();
    let svg = file(&dir, "logo.svg", SVG_SHAPES);
    let packed = file(&dir, "Logo.SVGZ", &gzip(SVG_SHAPES));
    for (path, form, name) in [(&svg, "plain", "logo"), (&packed, "compressed", "Logo")] {
        let mut s = Session::isolated();
        let result = run(&mut s, "file.open", json!({"path": path}));
        let f = &result["file"];
        assert_eq!((f["variant"].as_str(), f["kind"].as_str(), f["form"].as_str()), (Some("svg"), Some("drawing"), Some(form)), "{result}");
        assert_eq!((f["new_from_import"].as_bool(), f["pages"].as_u64(), f["skipped_count"].as_u64()), (Some(true), Some(1), Some(0)), "{result}");
        // `bytes` is the size of the file, as for every drawing `file.open` reads.
        let size = std::fs::metadata(path).unwrap().len();
        assert_eq!((f["bytes"].as_u64(), f["warning_count"].as_u64(), f["diacraft"]["state"].as_str()), (Some(size), Some(0), Some("absent")));
        let d = doc(&s);
        assert_eq!(d.title.as_ref(), name);
        assert_eq!(d.pages.len(), 1);
        let shapes = picture_shapes(d);
        assert_eq!(shapes.len(), 1);
        near("width", number(&shapes[0], "Width"), 400.0 / 96.0);
        near("height", number(&shapes[0], "Height"), 200.0 / 96.0);
        let setup = diacraft_engine::draw::read_setup(d, d.pages.get(0).unwrap().id).unwrap();
        near("PinX", number(&shapes[0], "PinX"), setup.width / 2.0);
        near("PinY", number(&shapes[0], "PinY"), setup.height / 2.0);
        assert_eq!(media_of(&shapes[0]).bytes.as_ref(), SVG_SHAPES);
        assert!(d.stand_ins.png(&media_of(&shapes[0])).is_some(), "drawn at the open");
        let history = s.history().unwrap();
        assert_eq!((history.undo_len(), history.redo_len()), (0, 0));
        assert!(!s.is_dirty());
        assert!(s.source().is_none(), "no file and no bytes");
        let saved = refused(&mut s, "file.save", json!({}));
        assert!(!saved.is_empty());
    }
    // A broken one is refused in the words of Insert, Pictures, and the drawing that was open stays.
    let mut s = landscape_session();
    let broken = file(&dir, "broken.svg", format!("<svg xmlns=\"{NS}\" width=\"10\" height=\"10\"><rect").as_bytes());
    let words = refused(&mut s, "file.open", json!({"path": broken}));
    assert!(words.contains("not a picture DiaCraft holds"), "{words}");
}

/// The draw.io reader is asked before the SVG picture's, so an SVG that holds a diagram opens as the diagram.
#[test]
fn a_diagram_in_an_svg_opens_as_the_diagram_it_holds() {
    let dir = Dir::new();
    let diagram = diacraft_testkit::mxfile::mxfile(&[diacraft_testkit::mxfile::plain_page("Page-1", "")]);
    let escaped = diagram.replace('&', "&amp;").replace('<', "&lt;").replace('"', "&quot;");
    let svg = format!("<svg xmlns=\"{NS}\" width=\"10\" height=\"10\" content=\"{escaped}\"><rect width=\"5\" height=\"5\"/></svg>");
    let mut s = Session::isolated();
    let result = run(&mut s, "file.open", json!({"path": file(&dir, "a.drawio.svg", svg.as_bytes())}));
    assert_eq!((&result["file"]["variant"], &result["file"]["form"]), (&json!("drawio"), &json!("svg")), "{result}");
}

// ----: what a dropped file is -----------------------------------------------------------------------------------------------------------------------------------

#[test]
fn the_bytes_of_a_dropped_file_decide_what_it_is() {
    let dir = Dir::new();
    let kind = |name: &str, bytes: &[u8]| drop_kind(std::path::Path::new(&file(&dir, name, bytes))).unwrap();
    let diagram = diacraft_testkit::mxfile::mxfile(&[diacraft_testkit::mxfile::plain_page("Page-1", "")]);
    // A drawing file.open opens: whatever its name says.
    assert_eq!(kind("plan.png", diagram.as_bytes()), DropKind::Open);
    assert_eq!(kind("a.svgz", &gzip(diagram.as_bytes())), DropKind::Open, "a compressed draw.io file");
    assert_eq!(kind("a.vsdx", b"PK\x03\x04 any package"), DropKind::Open);
    // A picture Insert, Pictures takes.
    for (name, bytes) in [
        ("a.dat", SVG_SHAPES.to_vec()),
        ("a.svgz", gzip(SVG_SHAPES)),
        ("a.png", real_png(200, 100)),
        ("a.gif", b"GIF89a\x01\0\x01\0\0\0\0;".to_vec()),
    ] {
        assert_eq!(kind(name, &bytes), DropKind::Picture, "{name}");
    }
    // Anything else is an open, which says what it is not.
    assert_eq!(kind("notes.txt", b"words"), DropKind::Open);
    assert_eq!(kind("x.svgz", &gzip(b"not an svg")), DropKind::Open);
    assert!(drop_kind(std::path::Path::new(&dir.path("none.png"))).is_err(), "a file that is not there");
}

#[test]
fn v29_a_copied_svg_file_pastes_as_a_picture_and_svg_data_as_shapes() {
    let dir = Dir::new();
    for (name, bytes) in [("a.svg", SVG_SHAPES.to_vec()), ("a.svgz", gzip(SVG_SHAPES))] {
        let path = file(&dir, name, &bytes);
        let list = format!("file://{path}\n");
        let read = match external::read(Kind::UriList, list.as_bytes()) {
            Ok(external::Read::Content(content)) => Arc::from(content),
            other => panic!("{other:?}"),
        };
        let mut s = landscape_session();
        assert_eq!(s.receive_clipboard(ClipboardOffer::External(&read)).unwrap(), Received::External);
        let made = run(&mut s, "edit.paste_external", json!({}));
        assert_eq!(made["ids"].as_array().unwrap().len(), 1, "{made}");
        let shapes = picture_shapes(doc(&s));
        assert_eq!(shapes.len(), 1, "{name}");
        assert_eq!(media_of(&shapes[0]).bytes.as_ref(), SVG_SHAPES);
        assert!(doc(&s).stand_ins.png(&media_of(&shapes[0])).is_some());
        near("width", number(&shapes[0], "Width"), 400.0 / 96.0);
        assert!(doc(&s).page(1).unwrap().shapes.iter().all(|s| s.text.is_none()), "no text box");
    }
    // SVG data a program puts on the clipboard is shapes.
    let read = match external::read(Kind::Svg, SVG_SHAPES) {
        Ok(external::Read::Content(content)) => Arc::from(content),
        other => panic!("{other:?}"),
    };
    let mut s = landscape_session();
    s.receive_clipboard(ClipboardOffer::External(&read)).unwrap();
    run(&mut s, "edit.paste_external", json!({}));
    assert!(picture_shapes(doc(&s)).is_empty());
    assert_eq!(doc(&s).page(1).unwrap().shapes.len(), 2, "a rectangle and an ellipse");
}

fn converted(s: &mut Session, ids: &[u32]) -> Value {
    run(s, "shape.convert_to_group", json!({"ids": ids}))
}

fn group_of(answer: &Value) -> u32 {
    u32::try_from(answer["converted"][0]["group"].as_u64().unwrap()).unwrap()
}

/// The V30 picture on a page of 11 by 8.5 inches, and its `ID`.
fn v30(dir: &Dir) -> (Session, u32) {
    let mut s = landscape_session();
    let id = id_of(&insert(&mut s, &file(dir, "grouped.svg", SVG_GROUPED)));
    (s, id)
}

/// The members of the group: the inner group, its rectangle and circle, and the text.
fn parts(group: &Shape) -> (Arc<Shape>, Arc<Shape>, Arc<Shape>, Arc<Shape>) {
    let members: Vec<Arc<Shape>> = group.children.iter().cloned().collect();
    assert_eq!(members.len(), 2, "a group of two members and a text shape");
    let inner = Arc::clone(&members[0]);
    let words = Arc::clone(&members[1]);
    let two: Vec<Arc<Shape>> = inner.children.iter().cloned().collect();
    assert_eq!(two.len(), 2);
    (Arc::clone(&inner), Arc::clone(&two[0]), Arc::clone(&two[1]), words)
}

#[test]
fn v30_a_picture_becomes_a_group_of_the_svgs_shapes_where_the_picture_showed_them() {
    let dir = Dir::new();
    let (mut s, picture) = v30(&dir);
    let steps = s.history().unwrap().undo_len();
    let answer = converted(&mut s, &[picture]);
    assert_eq!(answer["page"], json!(1));
    assert_eq!(answer["converted"], json!([{"picture": picture, "group": group_of(&answer), "shapes": 4}]), "{answer}");
    assert_eq!(answer["skipped"], json!([]), "{answer}");
    assert_eq!(answer["notes"], json!([]), "{answer}");
    let g = group_of(&answer);
    let d = doc(&s);
    assert!(d.find_shape(Owner::Page(1), picture).is_none(), "the picture is gone");
    let group = shape_of(d, g);
    assert_eq!(group.kind, ShapeType::Group);
    assert!(g > picture, "an ID above every ID the page held");
    for (cell, value) in [("Width", 400.0 / 96.0), ("Height", 200.0 / 96.0), ("PinX", 5.5), ("PinY", 4.25)] {
        near(cell, number(&group, cell), value);
    }
    let (inner, rect, circle, words) = parts(&group);
    near("rect width", number(&rect, "Width"), 200.0 / 96.0);
    near("rect height", number(&rect, "Height"), 100.0 / 96.0);
    let middle = middle_on_page(&[&group, &inner], &rect);
    near("rect x", middle.0, 4.458333);
    near("rect y", middle.1, 4.770833);
    assert_eq!(text(&rect, "FillForegnd").to_ascii_uppercase(), "#1F77B4");
    near("circle width", number(&circle, "Width"), 80.0 / 96.0);
    near("circle height", number(&circle, "Height"), 80.0 / 96.0);
    let middle = middle_on_page(&[&group, &inner], &circle);
    near("circle x", middle.0, 6.541667);
    near("circle y", middle.1, 4.770833);
    assert_eq!(text(&circle, "FillForegnd").to_ascii_uppercase(), "#FF7F0E");
    let said: Option<String> =
        words.text.as_ref().map(|t| t.parts.iter().filter_map(|p| if let TextPart::Chars(c) = p { Some(&**c) } else { None }).collect());
    assert_eq!(said.as_deref(), Some("Hello"));
    let size = words.sheet.section(&SectionKey::new("Character", None)).and_then(|c| c.rows.first()).and_then(|r| r.cells.get("Size")).unwrap();
    near("18 pt", size.value.as_ref().unwrap().number().unwrap() * 72.0, 18.0);
    assert_eq!(s.history().unwrap().undo_len(), steps + 1, "one undo step");
    assert_eq!(s.history().unwrap().next_undo_label(), Some("Convert to Group"));
    check_session(&s).unwrap();
    run(&mut s, "edit.undo", json!({}));
    assert!(doc(&s).find_shape(Owner::Page(1), g).is_none(), "the group is gone");
    assert_eq!(media_of(&shape_of(doc(&s), picture)).bytes.as_ref(), SVG_GROUPED, "the picture is back with its ID");
    run(&mut s, "edit.redo", json!({}));
    assert!(doc(&s).find_shape(Owner::Page(1), g).is_some());
}

#[test]
fn v31_a_stretched_picture_gives_shapes_stretched_as_the_picture_showed_them() {
    let dir = Dir::new();
    let (mut s, picture) = v30(&dir);
    run(
        &mut s,
        "shape.resize",
        json!({"id": picture, "width": 800.0 / 96.0, "height": 200.0 / 96.0, "x": 5.5 - 400.0 / 96.0, "y": 4.25 - 100.0 / 96.0}),
    );
    near("pin", number(&shape_of(doc(&s), picture), "PinX"), 5.5);
    let answer = converted(&mut s, &[picture]);
    let d = doc(&s);
    let group = shape_of(d, group_of(&answer));
    for (cell, value) in [("Width", 800.0 / 96.0), ("Height", 200.0 / 96.0), ("PinX", 5.5), ("PinY", 4.25)] {
        near(cell, number(&group, cell), value);
    }
    let (inner, rect, circle, words) = parts(&group);
    near("rect width", number(&rect, "Width"), 4.166667);
    near("rect height", number(&rect, "Height"), 1.041667);
    let middle = middle_on_page(&[&group, &inner], &rect);
    near("rect x", middle.0, 3.416667);
    near("rect y", middle.1, 4.770833);
    near("circle width", number(&circle, "Width"), 1.666667);
    near("circle height", number(&circle, "Height"), 0.833333);
    let middle = middle_on_page(&[&group, &inner], &circle);
    near("circle x", middle.0, 7.583333);
    near("circle y", middle.1, 4.770833);
    let size = words.sheet.section(&SectionKey::new("Character", None)).and_then(|c| c.rows.first()).and_then(|r| r.cells.get("Size")).unwrap();
    near("18 pt still", size.value.as_ref().unwrap().number().unwrap() * 72.0, 18.0);
}

#[test]
fn v32_a_turned_picture_gives_a_group_turned_the_same_way() {
    let dir = Dir::new();
    let (mut s, picture) = v30(&dir);
    run(&mut s, "shape.rotate", json!({"ids": [picture], "angle": 30.0}));
    let answer = converted(&mut s, &[picture]);
    let d = doc(&s);
    let group = shape_of(d, group_of(&answer));
    near("angle", number(&group, "Angle").to_degrees(), 30.0);
    near("pin x", number(&group, "PinX"), 5.5);
    near("pin y", number(&group, "PinY"), 4.25);
    let (inner, rect, circle, _) = parts(&group);
    // In the group's own coordinates, the same as for the unturned picture.
    let own = |member: &Shape| {
        let x = number(&inner, "PinX") - number(&inner, "LocPinX") + number(member, "PinX");
        let y = number(&inner, "PinY") - number(&inner, "LocPinY") + number(member, "PinY");
        (x, y)
    };
    near("rect x", own(&rect).0, 1.041667);
    near("rect y", own(&rect).1, 1.5625);
    near("circle x", own(&circle).0, 3.125);
    near("circle y", own(&circle).1, 1.5625);
}

#[test]
fn v33_a_cropped_picture_gives_all_of_its_svg_and_says_so() {
    let dir = Dir::new();
    let (mut s, picture) = v30(&dir);
    // Cropped to its left half: the frame is half as wide, its left edge where it was, and the image box as it was.
    let width = 400.0 / 96.0;
    let left = 5.5 - width / 2.0;
    let page = json!({"page": 1, "id": picture});
    let set = |s: &mut Session, cell: &str, formula: &str| {
        run(s, "sheet.set_cell", json!({"page": page["page"], "id": page["id"], "cell": cell, "formula": formula}));
    };
    set(&mut s, "ImgWidth", &format!("{width}"));
    set(&mut s, "ImgOffsetX", "0");
    set(&mut s, "Width", &format!("{}", width / 2.0));
    set(&mut s, "PinX", &format!("{}", left + width / 4.0));
    let answer = converted(&mut s, &[picture]);
    let notes = answer["notes"].to_string();
    assert!(notes.contains("what the crop hid shows again"), "{notes}");
    let d = doc(&s);
    let group = shape_of(d, group_of(&answer));
    near("width", number(&group, "Width"), width / 2.0);
    near("left", number(&group, "PinX") - number(&group, "LocPinX"), left);
    let (inner, _, circle, _) = parts(&group);
    let middle = middle_on_page(&[&group, &inner], &circle);
    near("circle x", middle.0, 6.541667);
    near("circle y", middle.1, 4.770833);
    assert!(middle.0 > number(&group, "PinX") - number(&group, "LocPinX") + number(&group, "Width"), "outside the frame");
}

#[test]
fn v34_what_has_no_editable_form_is_refused_and_other_pictures_are_listed() {
    let dir = Dir::new();
    let mut s = landscape_session();
    let blurred = id_of(&insert(&mut s, &file(&dir, "blur.svg", SVG_BLURRED)));
    let words = refused(&mut s, "shape.convert_to_group", json!({"ids": [blurred]}));
    assert!(words.contains("cannot be converted") && words.contains("filter") && words.contains("stays a picture"), "{words}");
    let png = id_of(&insert(&mut s, &file(&dir, "a.png", &real_png(96, 96))));
    let words = refused(&mut s, "shape.convert_to_group", json!({"ids": [png]}));
    assert!(words.contains("is a PNG: Convert to Group converts only SVG, EMF and WMF pictures"), "{words}");
    let webp = id_of(&insert_webp(&mut s, &dir));
    let good = id_of(&insert(&mut s, &file(&dir, "grouped.svg", SVG_GROUPED)));
    let rect =
        u32::try_from(run(&mut s, "shape.draw", json!({"page": 1, "tool": "rectangle", "points": [[1.0, 1.0], [2.0, 2.0]]}))["id"].as_u64().unwrap())
            .unwrap();
    // A refusal of one refuses the call: the blurred picture beside the good one.
    let words = refused(&mut s, "shape.convert_to_group", json!({"ids": [good, blurred]}));
    assert!(words.contains("filter"), "{words}");
    // Left as they are and listed, when an SVG picture is converted.
    let steps = s.history().unwrap().undo_len();
    let answer = converted(&mut s, &[good, png, rect, webp]);
    assert_eq!(answer["converted"].as_array().unwrap().len(), 1, "{answer}");
    let skipped = answer["skipped"].as_array().unwrap();
    let said = |id: u32| skipped.iter().find(|k| k["id"] == json!(id)).map(|k| k["says"].as_str().unwrap().to_owned()).unwrap_or_default();
    assert!(said(png).contains("is a PNG: Convert to Group converts only SVG, EMF and WMF pictures"), "{answer}");
    assert!(said(rect).contains("is not a picture"), "{answer}");
    assert!(said(webp).contains("is a WebP"), "{answer}");
    assert_eq!(s.history().unwrap().undo_len(), steps + 1, "one undo step");
}

/// A WebP picture, which no command inserts: put on the page as a reader holds one.
fn insert_webp(s: &mut Session, dir: &Dir) -> Value {
    // A draw.io file carries a WebP: opened, copied and pasted into this drawing.
    use diacraft_testkit::mxfile::{base64, escape_attr, mxfile, plain_page};
    let style = format!("shape=image;imageAspect=0;image=data:image/webp,{}", base64(&webp_2x2()));
    let cell = format!(
        "<mxCell id=\"2\" value=\"\" style=\"{}\" vertex=\"1\" parent=\"1\"><mxGeometry x=\"100\" y=\"100\" width=\"100\" height=\"100\" as=\"geometry\"/></mxCell>",
        escape_attr(&style)
    );
    let path = dir.write("webp.drawio", mxfile(&[plain_page("Page-1", &cell)]).as_bytes());
    let mut other = Session::isolated();
    run(&mut other, "file.open", json!({"path": path}));
    let shown = picture_shapes(doc(&other));
    run(&mut other, "edit.copy", json!({"ids": [shown[0].id]}));
    let copy = other.clipboard().unwrap().to_fragment().unwrap();
    s.receive_clipboard(ClipboardOffer::Shapes(&copy)).unwrap();
    let pasted = run(s, "edit.paste", json!({}));
    json!({"id": pasted["ids"][0]})
}

#[test]
fn v34_a_locked_picture_is_passed_over_or_refused_alone() {
    let dir = Dir::new();
    let (mut s, picture) = v30(&dir);
    run(&mut s, "sheet.set_cell", json!({"page": 1, "id": picture, "cell": "LockDelete", "formula": "1"}));
    let words = refused(&mut s, "shape.convert_to_group", json!({"ids": [picture]}));
    // The words `shape.delete` gives such a shape.
    let delete = refused_delete(&mut s, picture);
    assert!(words.contains(&delete), "{words}: {delete}");
    // Beside one that converts: passed over and listed.
    let other = id_of(&insert(&mut s, &file(&dir, "two.svg", SVG_SHAPES)));
    let answer = converted(&mut s, &[picture, other]);
    assert_eq!(answer["converted"][0]["picture"], json!(other), "{answer}");
    assert!(answer["skipped"][0]["says"].as_str().unwrap().contains("locked against deletion"), "{answer}");
    // On a locked layer.
    let third = id_of(&insert(&mut s, &file(&dir, "three.svg", SVG_SHAPES)));
    run(&mut s, "layer.add", json!({"name": "Frozen"}));
    run(&mut s, "layer.assign", json!({"ids": [third], "layers": ["Frozen"]}));
    run(&mut s, "layer.set", json!({"layer": "Frozen", "lock": true}));
    let words = refused(&mut s, "shape.convert_to_group", json!({"ids": [third]}));
    assert!(words.contains("Frozen"), "{words}");
    let fourth = id_of(&insert(&mut s, &file(&dir, "four.svg", SVG_GROUPED)));
    let answer = converted(&mut s, &[third, fourth]);
    assert!(answer["skipped"][0]["says"].as_str().unwrap().contains("Frozen"), "{answer}");
    // Inside a group whose LockGroup is on.
    let (mut s, picture) = v30(&dir);
    let beside =
        u32::try_from(run(&mut s, "shape.draw", json!({"page": 1, "tool": "rectangle", "points": [[1.0, 1.0], [2.0, 2.0]]}))["id"].as_u64().unwrap())
            .unwrap();
    let group = id_of(&run(&mut s, "shape.group", json!({"ids": [picture, beside]})));
    run(&mut s, "sheet.set_cell", json!({"page": 1, "id": group, "cell": "LockGroup", "formula": "1"}));
    let words = refused(&mut s, "shape.convert_to_group", json!({"ids": [picture]}));
    assert!(words.contains("locked against changes to its members"), "{words}");
}

/// The words `shape.delete` gives a shape locked against deletion: its refusal, which a delete of that shape alone is.
fn refused_delete(s: &mut Session, id: u32) -> String {
    match s.execute("shape.delete", &json!({"ids": [id]})) {
        Err(diacraft_engine::EngineError::Failed { msg, .. } | diacraft_engine::EngineError::BadParams { msg, .. }) => msg,
        other => panic!("the delete is refused: {other:?}"),
    }
}

#[test]
fn a_picture_inside_a_group_gives_its_group_in_its_place_in_that_group() {
    let dir = Dir::new();
    let (mut s, picture) = v30(&dir);
    let beside =
        u32::try_from(run(&mut s, "shape.draw", json!({"page": 1, "tool": "rectangle", "points": [[1.0, 1.0], [2.0, 2.0]]}))["id"].as_u64().unwrap())
            .unwrap();
    let outer = id_of(&run(&mut s, "shape.group", json!({"ids": [picture, beside]})));
    let answer = converted(&mut s, &[picture]);
    let g = group_of(&answer);
    let d = doc(&s);
    let outer = shape_of(d, outer);
    let members: Vec<u32> = outer.children.iter().map(|c| c.id).collect();
    assert!(members.contains(&g) && !members.contains(&picture), "{members:?}");
    check_session(&s).unwrap();
}

#[test]
fn v35_what_the_picture_carried_goes_to_the_group() {
    let dir = Dir::new();
    let (mut s, picture) = v30(&dir);
    let after =
        u32::try_from(run(&mut s, "shape.draw", json!({"page": 1, "tool": "rectangle", "points": [[0.5, 0.5], [1.0, 1.0]]}))["id"].as_u64().unwrap())
            .unwrap();
    run(&mut s, "shapedata.define", json!({"id": picture, "fields": [{"name": "Owner", "label": "Owner"}]}));
    run(&mut s, "shapedata.set", json!({"id": picture, "row": "Owner", "value": "Ana"}));
    run(&mut s, "hyperlink.set", json!({"id": picture, "links": [{"address": "https://example.com"}]}));
    // The tooltip is a cell of the shape the catalogue of `sheet.set_cell` does not list: written as a file's reader writes it.
    s.edit("test", |d| {
        let sheet = SheetRef::Shape(d.find_shape(Owner::Page(1), picture).unwrap());
        d.write_cell(&sheet, &CellAddr::direct("Comment"), CellEdit::Value(CellValue::from_text("a tip")), WriteOrigin::Drawing)
            .map(|_| ())
            .map_err(|e| EngineError::Internal { cmd: "test".into(), msg: e.to_string() })
    })
    .unwrap();
    run(&mut s, "comment.add", json!({"id": picture, "text": "look"}));
    run(&mut s, "layer.add", json!({"name": "Art"}));
    run(&mut s, "layer.assign", json!({"ids": [picture], "layers": ["Art"]}));
    run(&mut s, "sheet.set_cell", json!({"page": 1, "id": picture, "cell": "LockMoveX", "formula": "1"}));
    let line = id_of(&run(&mut s, "connector.add", json!({"from": {"x": 1.0, "y": 7.0}, "to": {"id": picture}})));
    let reader =
        u32::try_from(run(&mut s, "shape.draw", json!({"page": 1, "tool": "rectangle", "points": [[8.0, 1.0], [9.0, 2.0]]}))["id"].as_u64().unwrap())
            .unwrap();
    run(&mut s, "sheet.set_cell", json!({"page": 1, "id": reader, "cell": "Width", "formula": format!("Sheet.{picture}!Width")}));
    let order = |s: &Session| doc(s).page(1).unwrap().shapes.iter().map(|x| x.id).collect::<Vec<_>>();
    let place = order(&s).iter().position(|i| *i == picture).unwrap();
    let layers = |s: &Session, id: u32| {
        let shape = shape_of(doc(s), id);
        text(&shape, "LayerMember")
    };
    let on = layers(&s, picture);
    let before = snapshot(&s);
    let answer = converted(&mut s, &[picture]);
    let g = group_of(&answer);
    let d = doc(&s);
    let group = shape_of(d, g);
    assert_eq!(order(&s)[place], g, "the picture's place in the stacking order");
    assert!(order(&s).contains(&after));
    assert_eq!(layers(&s, g), on, "its layers");
    let data = group.sheet.section(&SectionKey::new("Property", None)).expect("shape data");
    let owner = data.rows.iter().find(|r| r.name.as_deref() == Some("Owner")).expect("the Owner row");
    assert_eq!(owner.cells.get("Value").and_then(|c| c.value.as_ref()).map(|v| v.text().to_owned()), Some("Ana".to_owned()));
    let links = run(&mut s, "hyperlink.list", json!({"id": g}));
    assert_eq!(links["links"][0]["address"], json!("https://example.com"), "{links}");
    assert_eq!(text(&group, "Comment"), "a tip");
    assert_eq!(number(&group, "LockMoveX"), 1.0, "its protection cells");
    assert_eq!(doc(&s).comments.iter().filter(|c| c.page == 1 && c.shape == Some(g)).count(), 1, "its comment");
    let d = doc(&s);
    let glued: Vec<(u32, u32)> = d.page(1).unwrap().connects.iter().map(|c| (c.from_sheet, c.to_sheet)).collect();
    assert!(glued.contains(&(line, g)) && !glued.iter().any(|(_, to)| *to == picture), "{glued:?}");
    let width = shape_of(d, reader);
    let formula = width.sheet.cells.get("Width").and_then(|c| c.formula.text().map(str::to_owned)).unwrap();
    assert_eq!(formula, format!("Sheet.{g}!Width"));
    near("the value stays", number(&width, "Width"), 400.0 / 96.0);
    // The group moves, and the connector's end goes with it.
    let end = number(&shape_of(doc(&s), line), "EndX");
    run(&mut s, "sheet.set_cell", json!({"page": 1, "id": g, "cell": "LockMoveX", "formula": "0"}));
    run(&mut s, "shape.move", json!({"ids": [g], "dx": 1.0, "dy": 0.0}));
    near("the end follows", number(&shape_of(doc(&s), line), "EndX"), end + 1.0);
    run(&mut s, "edit.undo", json!({}));
    run(&mut s, "edit.undo", json!({}));
    run(&mut s, "edit.undo", json!({}));
    assert_eq!(snapshot(&s).document, before.document, "one undo gives all of it back");
}

#[test]
fn v36_an_svg_from_a_file_or_a_paste_converts_as_one_inserted() {
    let dir = Dir::new();
    // From a draw.io file.
    use diacraft_testkit::mxfile::{base64, escape_attr, mxfile, plain_page};
    let style = format!("shape=image;imageAspect=0;image=data:image/svg+xml,{}", base64(SVG_GROUPED));
    let cell = format!(
        "<mxCell id=\"2\" value=\"\" style=\"{}\" vertex=\"1\" parent=\"1\"><mxGeometry x=\"100\" y=\"100\" width=\"400\" height=\"200\" as=\"geometry\"/></mxCell>",
        escape_attr(&style)
    );
    let drawio = dir.write("art.drawio", mxfile(&[plain_page("Page-1", &cell)]).as_bytes());
    let mut s = Session::isolated();
    run(&mut s, "file.open", json!({"path": drawio}));
    let picture = picture_shapes(doc(&s))[0].id;
    let answer = converted(&mut s, &[picture]);
    assert_eq!(answer["converted"][0]["shapes"], json!(4), "{answer}");
    // From an .odg frame with an SVG first, saved here.
    let (mut s, _) = v30(&dir);
    let odg = dir.path("saved.odg");
    run(&mut s, "file.save_as", json!({"path": odg}));
    let mut back = Session::isolated();
    run(&mut back, "file.open", json!({"path": odg}));
    let picture = picture_shapes(doc(&back))[0].id;
    assert_eq!(converted(&mut back, &[picture])["converted"][0]["shapes"], json!(4));
    // From a paste of a copy.
    let (mut s, picture) = v30(&dir);
    run(&mut s, "edit.copy", json!({"ids": [picture]}));
    let pasted = run(&mut s, "edit.paste", json!({}));
    let copy = u32::try_from(pasted["ids"][0].as_u64().unwrap()).unwrap();
    assert_eq!(converted(&mut s, &[copy])["converted"][0]["shapes"], json!(4));
    // The picture stays held while another shape shows it, and goes when none does.
    assert!(doc(&s).page(1).unwrap().shapes.iter().any(|x| x.id == picture && x.foreign.is_some()));
}

fn squares(n: usize) -> Vec<u8> {
    let mut svg = format!("<svg xmlns=\"{NS}\" width=\"1000\" height=\"1000\">");
    for i in 0..n {
        let (x, y) = (i % 100 * 10, i / 100 * 10);
        svg.push_str(&format!("<rect x=\"{x}\" y=\"{y}\" width=\"5\" height=\"5\" fill=\"#123456\"/>"));
    }
    svg.push_str("</svg>");
    svg.into_bytes()
}

#[test]
fn v36_the_budget_of_the_call_is_shared_and_past_it_nothing_changes() {
    let dir = Dir::new();
    let mut s = landscape_session();
    let big = id_of(&insert(&mut s, &file(&dir, "big.svg", &squares(10_001))));
    let words = refused(&mut s, "shape.convert_to_group", json!({"ids": [big]}));
    assert!(words.contains("10000") && words.contains("shapes"), "{words}");
    let one = id_of(&insert(&mut s, &file(&dir, "one.svg", &squares(6_000))));
    let two = id_of(&run(&mut s, "insert.picture", json!({"path": file(&dir, "one.svg", &squares(6_000)), "x": 3.0, "y": 3.0})));
    let words = refused(&mut s, "shape.convert_to_group", json!({"ids": [one, two]}));
    assert!(words.contains("12000") && words.contains("10000"), "{words}");
}

#[test]
fn the_params_of_convert_to_group_are_checked() {
    let dir = Dir::new();
    let (mut s, picture) = v30(&dir);
    for params in [json!({}), json!({"ids": []}), json!({"ids": "one"}), json!({"ids": [9_999]}), json!({"ids": [picture], "page": 9_999})] {
        let words = refused(&mut s, "shape.convert_to_group", params.clone());
        assert!(!words.is_empty(), "{params}");
    }
}
