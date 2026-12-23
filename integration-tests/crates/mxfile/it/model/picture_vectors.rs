//! Pictures, background pages and page colours (S-R3 and S-R35 to S-R37).
//!
//! Every input is written by hand from the specification or built in code: the pictures are the smallest bytes of each format that say their own size, made here. Nothing a file names
//! is fetched: an address that is no data address is kept as text.

use std::sync::Arc;

use diacraft_doc::{Page, Shape, ShapeType};
use diacraft_mxfile::{Limits, Read, read};
use diacraft_testkit::mxfile as enc;
use proptest::prelude::*;

use crate::model::mapping_vectors::shapes_model::{S, close, read_cells, read_xml, top, vtx, warning};

const VECTORS: &str = include_str!("picture_vectors.tsv");

// ------------------------------------------------------------------------------------------------------------------------------------------------ the pictures

/// The first bytes of a PNG of `w` by `h` pixels with one grey pixel row of data, with the checksums right.
fn png(w: u32, h: u32) -> Vec<u8> {
    fn chunk(out: &mut Vec<u8>, kind: &[u8; 4], data: &[u8]) {
        out.extend_from_slice(&u32::try_from(data.len()).unwrap().to_be_bytes());
        out.extend_from_slice(kind);
        out.extend_from_slice(data);
        let mut crc = flate2::Crc::new();
        crc.update(kind);
        crc.update(data);
        out.extend_from_slice(&crc.sum().to_be_bytes());
    }
    let mut out = b"\x89PNG\r\n\x1a\n".to_vec();
    let mut header = Vec::new();
    header.extend_from_slice(&w.to_be_bytes());
    header.extend_from_slice(&h.to_be_bytes());
    header.extend_from_slice(&[8, 0, 0, 0, 0]);
    chunk(&mut out, b"IHDR", &header);
    chunk(&mut out, b"IDAT", &enc::deflate_zlib(&[0, 128], 9));
    chunk(&mut out, b"IEND", &[]);
    out
}

fn gif(w: u16, h: u16) -> Vec<u8> {
    let mut out = b"GIF89a".to_vec();
    out.extend_from_slice(&w.to_le_bytes());
    out.extend_from_slice(&h.to_le_bytes());
    out.extend_from_slice(&[0, 0, 0, b';']);
    out
}

fn jpeg(w: u16, h: u16) -> Vec<u8> {
    // SOI, an APP0 segment to be walked over, then the first frame header.
    let mut out = vec![0xFF, 0xD8, 0xFF, 0xE0, 0x00, 0x04, 0x00, 0x00, 0xFF, 0xC0, 0x00, 0x0B, 0x08];
    out.extend_from_slice(&h.to_be_bytes());
    out.extend_from_slice(&w.to_be_bytes());
    out.extend_from_slice(&[0x01, 0x01, 0x11, 0x00, 0xFF, 0xD9]);
    out
}

fn bmp(w: i32, h: i32) -> Vec<u8> {
    let mut out = b"BM".to_vec();
    out.extend_from_slice(&[0; 12]);
    out.extend_from_slice(&40u32.to_le_bytes());
    out.extend_from_slice(&w.to_le_bytes());
    out.extend_from_slice(&h.to_le_bytes());
    out.extend_from_slice(&[0; 28]);
    out
}

fn webp_vp8x(w: u32, h: u32) -> Vec<u8> {
    let mut out = b"RIFF\x16\0\0\0WEBPVP8X\x0a\0\0\0\0\0\0\0".to_vec();
    out.extend_from_slice(&(w - 1).to_le_bytes()[..3]);
    out.extend_from_slice(&(h - 1).to_le_bytes()[..3]);
    out
}

/// `image=data:image/<kind>,<Base64>`, the short form draw.io writes in a style.
fn data(kind: &str, bytes: &[u8]) -> String {
    format!("data:image/{kind},{}", enc::base64(bytes))
}

/// A vertex whose style has `address` as its picture, with `more` before it.
fn pictured(id: &str, more: &str, address: &str, x: f64, y: f64, w: f64, h: f64) -> String {
    vtx(id, "1", &enc::escape_attr(&format!("{more}image={address};")), x, y, w, h)
}

fn picture_of(shape: &Shape) -> &diacraft_doc::Media {
    shape.foreign.as_ref().and_then(|f| f.picture.as_deref()).unwrap_or_else(|| panic!("no picture in {shape:?}"))
}

fn media_arc(shape: &Shape) -> Arc<diacraft_doc::Media> {
    shape.foreign.as_ref().and_then(|f| f.picture.clone()).expect("a picture")
}

/// The rows of the `Hyperlink` section: `(row name, Address)`.
fn links(shape: &Shape) -> Vec<(String, String)> {
    shape
        .sheet
        .sections
        .iter()
        .filter(|s| s.name.as_str() == "Hyperlink")
        .flat_map(|s| s.rows.iter())
        .map(|row| {
            let address = row.cells.get("Address").and_then(|c| c.value.as_ref()).map(|v| v.text().to_owned()).unwrap_or_default();
            (row.name.as_deref().unwrap_or_default().to_owned(), address)
        })
        .collect()
}

/// A placeholder is a rectangle with no fill and a thin grey line.
fn assert_placeholder(shape: &Shape) {
    let s = S(shape);
    assert_eq!(shape.kind, ShapeType::Shape, "no picture is held, so the shape is no Foreign shape");
    assert!(shape.foreign.is_none());
    close(s.n("FillPattern"), 0.0, "no fill");
    close(s.n("LinePattern"), 1.0, "a line");
    let colour = s.t("LineColor").expect("a line colour");
    assert!(colour.len() == 7 && colour[1..3] == colour[3..5] && colour[3..5] == colour[5..7], "grey: {colour}");
    assert!(s.n("LineWeight") <= 0.0101, "thin");
    assert_eq!(s.geo().len(), 1, "the box");
}

fn ids(shapes: &[Arc<Shape>]) -> Vec<u32> {
    let mut stack: Vec<Arc<Shape>> = shapes.to_vec();
    let mut out = Vec::new();
    while let Some(shape) = stack.pop() {
        out.push(shape.id);
        stack.extend(shape.children.iter().cloned());
    }
    out.sort_unstable();
    out
}

#[test]
fn mapping_v18_a_data_picture_is_a_foreign_shape_and_a_path_is_a_placeholder_with_its_address() {
    let bytes = png(1, 1);
    let cells = [
        pictured("a", "shape=image;", &data("png", &bytes), 100.0, 100.0, 40.0, 40.0),
        pictured("b", "shape=image;", "img/lib/example/box.png", 200.0, 100.0, 40.0, 40.0),
    ]
    .concat();
    let read = read_cells(&cells);
    let shapes = top(&read);
    assert_eq!(shapes.len(), 2);
    assert_eq!(shapes[0].kind, ShapeType::Foreign);
    let media = picture_of(&shapes[0]);
    assert_eq!(&*media.bytes, &bytes[..], "the bytes as they are");
    assert_eq!(&*media.content_type, "image/png");
    assert_eq!(shapes[0].foreign.as_ref().and_then(|f| f.attr("ForeignType")), Some("Bitmap"));
    close(S(&shapes[0]).n("Width"), 0.4, "sized to the box");
    close(S(&shapes[0]).n("Height"), 0.4, "sized to the box");
    close(S(&shapes[0]).n("FillPattern"), 0.0, "nothing is painted round the picture");
    close(S(&shapes[0]).n("LinePattern"), 0.0, "nothing is painted round the picture");
    assert_eq!(S(&shapes[0]).geo().len(), 1, "the rectangle of its frame");
    assert!(links(&shapes[0]).is_empty(), "a data address is not kept as a link");
    assert_placeholder(&shapes[1]);
    assert_eq!(links(&shapes[1]), [("Row_1".to_owned(), "img/lib/example/box.png".to_owned())]);
    assert_eq!(warning(&read, "drawio_picture_not_embedded").0, 1);
    assert_eq!(warning(&read, "drawio_not_read_yet").0, 0, "nothing is left to a later task");
}

#[test]
fn style_v16_the_short_base64_form_the_bare_svg_and_a_web_address() {
    let svg = "<svg xmlns=\"http://www.w3.org/2000/svg\"/>";
    let cells = [
        pictured("a", "shape=image;", "data:image/png,iVBORw0KGgo=", 0.0, 0.0, 40.0, 40.0),
        pictured("b", "shape=image;", &format!("data:image/svg+xml,{svg}"), 100.0, 0.0, 40.0, 40.0),
        pictured("c", "shape=image;", "https://example.com/a.png", 200.0, 0.0, 40.0, 40.0),
    ]
    .concat();
    let read = read_cells(&cells);
    let shapes = top(&read);
    assert_eq!(&*picture_of(&shapes[0]).bytes, b"\x89PNG\r\n\x1a\n", "the signature alone, decoded");
    assert_eq!(&*picture_of(&shapes[0]).content_type, "image/png");
    assert_eq!(&*picture_of(&shapes[1]).bytes, svg.as_bytes());
    assert_eq!(&*picture_of(&shapes[1]).content_type, "image/svg+xml");
    assert_placeholder(&shapes[2]);
    assert_eq!(links(&shapes[2]), [("Row_1".to_owned(), "https://example.com/a.png".to_owned())]);
}

#[test]
fn s_r35_every_type_and_every_form_of_a_data_address_is_read_by_its_first_bytes() {
    let svg = "<svg xmlns=\"http://www.w3.org/2000/svg\" viewBox=\"0 0 20 10\"><rect width=\"20\" height=\"10\"/></svg>";
    let encoded = enc::uri_encode(svg);
    let cases: Vec<(String, &str, Vec<u8>)> = vec![
        (data("png", &png(2, 1)), "image/png", png(2, 1)),
        (data("jpeg", &jpeg(2, 1)), "image/jpeg", jpeg(2, 1)),
        (data("jpg", &jpeg(2, 1)), "image/jpeg", jpeg(2, 1)),
        (data("gif", &gif(2, 1)), "image/gif", gif(2, 1)),
        (data("bmp", &bmp(2, 1)), "image/bmp", bmp(2, 1)),
        (data("webp", &webp_vp8x(2, 1)), "image/webp", webp_vp8x(2, 1)),
        (format!("data:image/svg+xml,{encoded}"), "image/svg+xml", svg.as_bytes().to_vec()),
        (data("svg+xml", svg.as_bytes()), "image/svg+xml", svg.as_bytes().to_vec()),
    ];
    let cells: String =
        cases.iter().enumerate().map(|(i, (a, ..))| pictured(&format!("c{i}"), "shape=image;", a, 100.0 * i as f64, 0.0, 40.0, 40.0)).collect();
    let read = read_cells(&cells);
    assert_eq!(read.report.warnings.get("drawio_picture_unreadable"), None, "{:?}", read.report.warnings);
    for (shape, (address, kind, bytes)) in top(&read).iter().zip(&cases) {
        let media = picture_of(shape);
        assert_eq!(&*media.content_type, *kind, "{address}");
        assert_eq!(&*media.bytes, &bytes[..], "{address}");
    }
}

#[test]
fn a_def_value_may_be_the_long_form_and_a_def_is_decoded_once_and_shared() {
    let bytes = png(1, 1);
    let long = format!("data:image/png;base64,{}", enc::base64(&bytes));
    let model = |cells: &str| {
        format!(
            "<mxfile><diagram id=\"p\" name=\"P\"><mxGraphModel pageWidth=\"850\" pageHeight=\"1100\"><defs><def data=\"{long}\"/></defs><root><mxCell id=\"0\"/><mxCell id=\"1\" parent=\"0\"/>{cells}</root></mxGraphModel></diagram></mxfile>"
        )
    };
    // V21 of the style: two cells of `def(0)` share one picture, `def(5)` names none, and a value that is not exactly `def(<digits>)` is as written.
    let cells = [
        pictured("a", "shape=image;", "def(0)", 0.0, 0.0, 40.0, 40.0),
        pictured("b", "shape=image;", "def(0)", 100.0, 0.0, 40.0, 40.0),
        pictured("c", "shape=image;", "def(5)", 200.0, 0.0, 40.0, 40.0),
        pictured("d", "shape=image;", "def(0x1)", 300.0, 0.0, 40.0, 40.0),
        pictured("e", "shape=image;", "def( 0)", 400.0, 0.0, 40.0, 40.0),
    ]
    .concat();
    let read = read_xml(&model(&cells));
    let shapes = top(&read);
    assert_eq!(&*picture_of(&shapes[0]).bytes, &bytes[..]);
    assert!(Arc::ptr_eq(&media_arc(&shapes[0]), &media_arc(&shapes[1])), "one picture, held once");
    for (shape, value) in shapes.iter().skip(2).zip(["def(5)", "def(0x1)", "def( 0)"]) {
        assert_placeholder(shape);
        assert_eq!(links(shape), [("Row_1".to_owned(), value.to_owned())]);
    }
    // Decoded once however many cells name it: the characters walked are those of one.
    let one = read_xml(&model(&pictured("a", "shape=image;", "def(0)", 0.0, 0.0, 40.0, 40.0)));
    assert_eq!(read.report.work.base64_chars, one.report.work.base64_chars);
}

#[test]
fn one_address_in_a_hundred_cells_of_many_styles_is_decoded_once_and_held_once() {
    let address = data("png", &png(1, 1));
    let cells: String =
        (0..100).map(|i| pictured(&format!("c{i}"), &format!("shape=image;opacity={i};"), &address, 50.0 * f64::from(i), 0.0, 40.0, 40.0)).collect();
    let read = read_cells(&cells);
    let shapes = top(&read);
    let first = media_arc(&shapes[0]);
    assert!(shapes.iter().all(|s| Arc::ptr_eq(&media_arc(s), &first)));
    let one = read_cells(&pictured("c0", "shape=image;opacity=0;", &address, 0.0, 0.0, 40.0, 40.0));
    assert_eq!(read.report.work.base64_chars, one.report.work.base64_chars);
}

#[test]
fn image_aspect_keeps_the_ratio_by_the_picture_cells_unless_it_is_off() {
    let cells = [
        pictured("wide", "shape=image;", &data("png", &png(200, 100)), 0.0, 0.0, 100.0, 100.0),
        pictured("tall", "shape=image;", &data("jpeg", &jpeg(100, 200)), 200.0, 0.0, 100.0, 100.0),
        pictured("off", "shape=image;imageAspect=0;", &data("png", &png(200, 100)), 400.0, 0.0, 100.0, 100.0),
        pictured("unknown", "shape=image;", "data:image/png,iVBORw0KGgo=", 600.0, 0.0, 100.0, 100.0),
        pictured("svg", "shape=image;", "data:image/svg+xml,<svg width='50' height='25'/>", 800.0, 0.0, 100.0, 100.0),
    ]
    .concat();
    let read = read_cells(&cells);
    let shapes = top(&read);
    let crop = |i: usize| {
        let s = S(&shapes[i]);
        [s.n("ImgOffsetX"), s.n("ImgOffsetY"), s.n("ImgWidth"), s.n("ImgHeight")]
    };
    for (got, want) in crop(0).into_iter().zip([0.0, 0.25, 1.0, 0.5]) {
        close(got, want, "a wide picture in a square box: the whole width, centred");
    }
    for (got, want) in crop(1).into_iter().zip([0.25, 0.0, 0.5, 1.0]) {
        close(got, want, "a tall picture in a square box: the whole height, centred");
    }
    for i in [2, 3] {
        for (got, want) in crop(i).into_iter().zip([0.0, 0.0, 1.0, 1.0]) {
            close(got, want, "stretched: no crop");
        }
        let s = S(&shapes[i]);
        assert_eq!((s.f("ImgWidth"), s.f("ImgHeight")), (Some("Width*1".to_owned()), Some("Height*1".to_owned())));
    }
    for (got, want) in crop(4).into_iter().zip([0.0, 0.25, 1.0, 0.5]) {
        close(got, want, "an SVG says its size on its root");
    }
    // The crop follows a resize: it is written as formulas of the box.
    assert!(S(&shapes[0]).f("ImgWidth").is_some_and(|f| f.contains("Width") && f.contains("Height")));
}

#[test]
fn the_label_of_a_picture_is_the_shapes_text_below_it() {
    let cell = format!(
        "<mxCell id=\"a\" value=\"Logo\" style=\"image;image={};\" vertex=\"1\" parent=\"1\"><mxGeometry x=\"0\" y=\"0\" width=\"48\" height=\"48\" as=\"geometry\"/></mxCell>",
        data("png", &png(1, 1))
    );
    let read = read_cells(&cell);
    let shapes = top(&read);
    assert_eq!(shapes[0].kind, ShapeType::Foreign, "the named style `image` is `shape=image`");
    assert_eq!(crate::model::text_vectors::text(&shapes[0]), "Logo");
    close(S(&shapes[0]).n("TxtPinY"), -0.24, "below the box");
}

#[test]
fn an_image_on_a_label_shape_is_a_group_of_itself_and_one_picture() {
    let address = data("png", &png(1, 1));
    let cells = [
        pictured("a", "label;fillColor=#00ff00;", &address, 0.0, 0.0, 200.0, 100.0),
        pictured("b", "shape=label;imageAlign=right;imageVerticalAlign=top;imageWidth=20;imageHeight=10;", &address, 300.0, 0.0, 200.0, 100.0),
        pictured("c", "shape=label;imageAlign=center;imageVerticalAlign=bottom;", &address, 600.0, 0.0, 200.0, 100.0),
        pictured("d", "icon;", &address, 900.0, 0.0, 200.0, 100.0),
    ]
    .concat();
    let read = read_cells(&cells);
    let shapes = top(&read);
    assert_eq!(shapes.len(), 4);
    for group in &shapes {
        assert_eq!(group.kind, ShapeType::Group);
        assert!(group.foreign.is_none(), "the picture is a member's");
        assert_eq!(group.children.len(), 1);
        assert!(!S(group).geo().is_empty(), "the group keeps its own outline");
        let member = group.children.iter().next().unwrap();
        assert_eq!(member.kind, ShapeType::Foreign);
        close(S(member).n("FillPattern"), 0.0, "the picture paints no fill");
        close(S(member).n("LinePattern"), 0.0, "and no line");
    }
    close(S(&shapes[0]).n("FillPattern"), 1.0, "the group keeps its own fill");
    // (member width, member height, pin x, pin y) in the group's frame, the group 2 by 1 in.
    let want = [(0.42, 0.42, 0.21, 0.5), (0.2, 0.1, 1.9, 0.95), (0.42, 0.42, 1.0, 0.21), (0.48, 0.48, 1.0, 0.5)];
    for (group, (w, h, x, y)) in shapes.iter().zip(want) {
        let member = group.children.iter().next().unwrap();
        let m = S(member);
        close(m.n("Width"), w, "width");
        close(m.n("Height"), h, "height");
        close(m.n("PinX"), x, "across");
        close(m.n("PinY"), y, "up");
    }
    // The picture is one for them all, and every shape has an id of its own.
    assert!(
        shapes.windows(2).all(|p| Arc::ptr_eq(&media_arc(p[0].children.iter().next().unwrap()), &media_arc(p[1].children.iter().next().unwrap())))
    );
    let all = ids(&shapes);
    assert_eq!(all.len(), 8);
    assert!(all.windows(2).all(|p| p[0] != p[1]), "{all:?}");
}

#[test]
fn an_image_on_a_container_is_its_first_member_and_the_ids_stay_apart() {
    let address = data("png", &png(1, 1));
    let cells = format!(
        "{}{}{}",
        pictured("g", "shape=label;container=1;", &address, 0.0, 0.0, 200.0, 100.0),
        vtx("k", "g", "", 100.0, 10.0, 20.0, 20.0),
        vtx("z", "1", "", 400.0, 0.0, 20.0, 20.0)
    );
    let read = read_cells(&cells);
    let shapes = top(&read);
    let group = &shapes[0];
    let members: Vec<_> = group.children.iter().cloned().collect();
    assert_eq!(members.len(), 2);
    assert_eq!(members[0].kind, ShapeType::Foreign, "the picture is under what the container holds");
    let all = ids(&shapes);
    assert_eq!(all.len(), 4);
    assert!(all.windows(2).all(|p| p[0] != p[1]), "{all:?}");
}

#[test]
fn an_image_named_by_address_on_a_label_is_a_placeholder_member_with_the_address() {
    let cells = pictured("a", "shape=label;", "https://example.com/logo.png", 0.0, 0.0, 200.0, 100.0);
    let read = read_cells(&cells);
    let shapes = top(&read);
    assert_eq!(shapes[0].kind, ShapeType::Group);
    let member = shapes[0].children.iter().next().expect("the placeholder");
    assert_placeholder(member);
    close(S(member).n("Width"), 0.42, "the box the picture would be in");
    assert_eq!(links(member), [("Row_1".to_owned(), "https://example.com/logo.png".to_owned())]);
    assert_eq!(warning(&read, "drawio_picture_not_embedded").0, 1);
}

#[test]
fn a_hidden_cell_hides_its_picture_too() {
    let address = data("png", &png(1, 1));
    let cell = format!(
        "<mxCell id=\"a\" style=\"shape=label;image={address};\" vertex=\"1\" visible=\"0\" parent=\"1\"><mxGeometry width=\"100\" height=\"60\" as=\"geometry\"/></mxCell>"
    );
    let read = read_cells(&cell);
    let shapes = top(&read);
    let member = shapes[0].children.iter().next().expect("the picture");
    let geo = member.sheet.sections.iter().find(|s| s.name.as_str() == "Geometry").expect("a geometry");
    assert_eq!(geo.cells.get("NoShow").and_then(|c| c.value.as_ref()).and_then(diacraft_doc::Value::number), Some(1.0));
    // The renderer draws a picture whatever its geometry says: a hidden one has a box of no size.
    close(S(member).n("ImgWidth"), 0.0, "no picture is drawn");
    close(S(member).n("ImgHeight"), 0.0, "no picture is drawn");
}

#[test]
fn a_picture_named_by_address_keeps_it_beside_a_link_of_the_wrappers() {
    let cell = "<object id=\"o\" label=\"\" link=\"https://example.com/page\"><mxCell style=\"shape=image;image=https://example.com/a.png;\" vertex=\"1\" parent=\"1\"><mxGeometry width=\"40\" height=\"40\" as=\"geometry\"/></mxCell></object>";
    let read = read_cells(cell);
    let shapes = top(&read);
    assert_placeholder(&shapes[0]);
    assert_eq!(
        links(&shapes[0]),
        [("Row_1".to_owned(), "https://example.com/page".to_owned()), ("Row_2".to_owned(), "https://example.com/a.png".to_owned())]
    );
}

#[test]
fn an_address_that_could_open_a_file_or_run_a_script_is_not_kept_as_a_link() {
    let bad = [
        "javascript:alert(1)",
        "file:///etc/passwd",
        "/etc/passwd",
        "\\\\host\\share\\a.png",
        "C:/a.png",
        "//host/a.png",
        "../a.png",
        "ftp://host/a.png",
    ];
    let cells: String =
        bad.iter().enumerate().map(|(i, a)| pictured(&format!("c{i}"), "shape=image;", a, 50.0 * i as f64, 0.0, 40.0, 40.0)).collect();
    let read = read_cells(&cells);
    for (shape, address) in top(&read).iter().zip(bad) {
        assert_placeholder(shape);
        assert!(links(shape).is_empty(), "{address}: {:?}", links(shape));
    }
    assert_eq!(warning(&read, "drawio_picture_not_embedded").0, bad.len() as u64, "each is counted all the same");
}

// ------------------------------------------------------------------------------------------------------------------------------------------------ hostile pictures

#[test]
fn a_picture_that_is_not_what_it_says_is_dropped_and_counted() {
    let cases = [
        data("jpeg", &png(1, 1)),
        data("png", b"GIF89a\x01\0\x01\0"),
        "data:image/png,!!!!".to_owned(),
        "data:image/png,".to_owned(),
        "data:image/png".to_owned(),
        "data:image/tiff,SUkqAA==".to_owned(),
        "data:text/html,PGh0bWw+".to_owned(),
        "data:image/svg+xml,%3Csvg%ZZ".to_owned(),
        "data:image/svg+xml,PGh0bWw+".to_owned(),
        "data:image/webp,UklGRg==".to_owned(),
    ];
    let cells: String =
        cases.iter().enumerate().map(|(i, a)| pictured(&format!("c{i}"), "shape=image;", a, 50.0 * i as f64, 0.0, 40.0, 40.0)).collect();
    let read = read_cells(&cells);
    for (shape, address) in top(&read).iter().zip(&cases) {
        assert_placeholder(shape);
        assert!(links(shape).is_empty(), "{address}");
    }
    assert_eq!(warning(&read, "drawio_picture_unreadable").0, cases.len() as u64);
}

#[test]
fn a_picture_past_the_cap_of_one_or_of_the_file_is_a_placeholder_and_counted() {
    let (small, big) = (png(1, 1), png(1, 2));
    let mut bigger = big.clone();
    bigger.extend_from_slice(&[0; 100]);
    let limits = Limits { max_picture_bytes: bigger.len() - 1, ..Limits::default() };
    let xml = crate::model::mapping_vectors::shapes_model::model(
        "pageWidth=\"850\" pageHeight=\"1100\"",
        &[
            pictured("a", "shape=image;", &data("png", &small), 0.0, 0.0, 40.0, 40.0),
            pictured("b", "shape=image;", &data("png", &bigger), 100.0, 0.0, 40.0, 40.0),
        ]
        .concat(),
    );
    let read: Read = read(xml.as_bytes(), &limits).expect("read");
    let shapes = top(&read);
    assert_eq!(shapes[0].kind, ShapeType::Foreign);
    assert_placeholder(&shapes[1]);
    assert_eq!(warning(&read, "drawio_picture_too_large").0, 1);
    // Exactly the cap fits.
    let exact = Limits { max_picture_bytes: bigger.len(), ..Limits::default() };
    let read = diacraft_mxfile::read(xml.as_bytes(), &exact).expect("read");
    assert!(top(&read).iter().all(|s| s.kind == ShapeType::Foreign));
    // All of them together: the first fits, the second would pass the file's share, and the first is not read again for the second cell that names it.
    let total = Limits { max_media_bytes: (small.len() + big.len() - 1) as u64, ..Limits::default() };
    let xml = crate::model::mapping_vectors::shapes_model::model(
        "pageWidth=\"850\" pageHeight=\"1100\"",
        &[
            pictured("a", "shape=image;", &data("png", &small), 0.0, 0.0, 40.0, 40.0),
            pictured("b", "shape=image;", &data("png", &big), 100.0, 0.0, 40.0, 40.0),
            pictured("c", "shape=image;", &data("png", &small), 200.0, 0.0, 40.0, 40.0),
        ]
        .concat(),
    );
    let read = diacraft_mxfile::read(xml.as_bytes(), &total).expect("read");
    let shapes = top(&read);
    assert_eq!(shapes[0].kind, ShapeType::Foreign);
    assert_placeholder(&shapes[1]);
    assert_eq!(shapes[2].kind, ShapeType::Foreign);
    assert_eq!(warning(&read, "drawio_picture_too_large").0, 1);
}

#[test]
fn a_picture_whose_header_claims_more_pixels_than_a_picture_may_is_not_kept() {
    let huge = png(100_000, 100_000);
    let cells = pictured("a", "shape=image;", &data("png", &huge), 0.0, 0.0, 40.0, 40.0);
    let read = read_cells(&cells);
    assert_placeholder(&top(&read)[0]);
    assert_eq!(warning(&read, "drawio_picture_too_large").0, 1);
}

#[test]
fn a_header_cut_short_anywhere_is_read_or_dropped_and_never_a_crash() {
    for (kind, bytes) in [("png", png(3, 4)), ("jpeg", jpeg(3, 4)), ("gif", gif(3, 4)), ("bmp", bmp(3, 4)), ("webp", webp_vp8x(3, 4))] {
        for n in 0..=bytes.len() {
            let cells = pictured("a", "shape=image;", &data(kind, &bytes[..n]), 0.0, 0.0, 40.0, 40.0);
            let read = read_cells(&cells);
            assert_eq!(top(&read).len(), 1, "{kind} {n}");
        }
    }
    for svg in ["<svg", "<svg ", "<svg viewBox=\"0 0", "<svg width=\"1e999\" height=\"-1\"/>", "<svg viewBox='a b c d'/>", "<svg viewBox='0 0 0 0'/>"]
    {
        let cells = pictured("a", "shape=image;", &format!("data:image/svg+xml,{svg}"), 0.0, 0.0, 40.0, 40.0);
        assert_eq!(top(&read_cells(&cells)).len(), 1, "{svg}");
    }
}

/// A file of pages, each `(id, name, model settings, cells)`.
fn pages(list: &[(&str, &str, &str, &str)]) -> String {
    let body: String = list
        .iter()
        .map(|(id, name, settings, cells)| {
            format!("<diagram id=\"{id}\" name=\"{name}\"><mxGraphModel {settings}><root><mxCell id=\"0\"/><mxCell id=\"1\" parent=\"0\"/>{cells}</root></mxGraphModel></diagram>")
        })
        .collect();
    format!("<mxfile>{body}</mxfile>")
}

fn pages_tsv(case: &str) -> String {
    let body: String = diacraft_testkit_base::tsv::rows(VECTORS)
        .into_iter()
        .filter(|r| r.get("case") == case)
        .map(|r| {
            let (id, name, settings, cells) = (r.get("id"), r.get("name"), r.get("settings"), r.get("cells"));
            format!("<diagram id=\"{id}\" name=\"{name}\"><mxGraphModel {settings}><root><mxCell id=\"0\"/><mxCell id=\"1\" parent=\"0\"/>{cells}</root></mxGraphModel></diagram>")
        })
        .collect();
    format!("<mxfile>{body}</mxfile>")
}

/// `backgroundImage` naming `src`.
fn behind(src: &str) -> String {
    format!("backgroundImage=\"{{&quot;src&quot;:&quot;{src}&quot;}}\"")
}

fn page(read: &Read, i: usize) -> &Page {
    read.doc.pages.get(i).unwrap_or_else(|| panic!("no page {i}"))
}

fn cell(sheet: &diacraft_doc::Sheet, name: &str) -> Option<f64> {
    sheet.cells.get(name).and_then(|c| c.value.as_ref()).and_then(diacraft_doc::Value::number)
}

#[test]
fn mapping_v19_a_page_link_makes_the_page_named_a_background_page() {
    let read = read_xml(&pages(&[("a", "A", &behind("data:page/id,b"), ""), ("b", "B", "", "")]));
    assert_eq!(read.doc.pages.len(), 2);
    assert!(!page(&read, 0).background);
    assert!(page(&read, 1).background);
    assert_eq!(page(&read, 0).back_page, Some(page(&read, 1).id));
    assert_eq!(page(&read, 1).back_page, None);
    assert_eq!(warning(&read, "drawio_not_read_yet").0, 0);
}

#[test]
fn a_chain_that_loops_gets_no_back_page_and_a_page_naming_itself_neither() {
    let read = read_xml(&pages_tsv("a_chain_that_loops_gets_no_back_page_and_a_page_naming_itself_neither"));
    assert_eq!((page(&read, 0).back_page, page(&read, 1).back_page, page(&read, 2).back_page), (None, None, None));
    assert_eq!(page(&read, 3).back_page, Some(page(&read, 0).id), "D leads into the loop and ends at A, which has none");
    assert!(page(&read, 0).background && page(&read, 1).background && page(&read, 2).background);
    assert!(!page(&read, 3).background);
    assert!(warning(&read, "drawio_background_link_dropped").0 > 0);
}

#[test]
fn a_chain_of_backgrounds_is_kept_and_a_link_to_no_page_or_to_a_picture_is_lost_and_counted() {
    let read = read_xml(&pages_tsv("a_chain_of_backgrounds_is_kept_and_a_link_to_no_page_or_to_a_picture_is_lost_and_counted"));
    assert_eq!(page(&read, 0).back_page, Some(page(&read, 1).id));
    assert_eq!(page(&read, 1).back_page, Some(page(&read, 2).id));
    assert!(page(&read, 1).background && page(&read, 2).background);
    for i in [3, 4, 5] {
        assert_eq!(page(&read, i).back_page, None);
        assert!(!page(&read, i).background);
    }
    assert_eq!(read.doc.pages.len(), 6, "no page is added");
    assert_eq!(warning(&read, "drawio_background_link_dropped").0, 1);
    assert_eq!(warning(&read, "drawio_page_picture_dropped").0, 2);
}

#[test]
fn a_page_colour_is_a_shared_background_page_with_one_rectangle() {
    let red = "pageWidth=\"850\" pageHeight=\"1100\" background=\"#ff0000\"";
    let read = read_xml(&pages(&[("a", "A", red, ""), ("b", "B", red, ""), ("c", "C", "background=\"#00ff00\"", "")]));
    assert_eq!(read.doc.pages.len(), 5, "one page for each colour");
    assert_eq!(read.report.pages, 5, "the report counts the drawing's pages");
    let (red_page, green_page) = (page(&read, 3), page(&read, 4));
    assert_eq!(&*red_page.name, "Background colour");
    assert_eq!(&*green_page.name, "Background colour (2)");
    assert!(red_page.background && green_page.background);
    assert_eq!(red_page.back_page, None);
    assert_eq!(page(&read, 0).back_page, Some(red_page.id));
    assert_eq!(page(&read, 1).back_page, Some(red_page.id), "shared by every page of the colour");
    assert_eq!(page(&read, 2).back_page, Some(green_page.id));
    close(cell(&red_page.sheet, "PageWidth").unwrap(), 8.5, "the page's size");
    close(cell(&red_page.sheet, "PageHeight").unwrap(), 11.0, "the page's size");
    assert_eq!(red_page.shapes.len(), 1);
    let rect = red_page.shapes.get(0).unwrap();
    let s = S(rect);
    close(s.n("Width"), 8.5, "the size of the page");
    close(s.n("Height"), 11.0, "the size of the page");
    close(s.n("PinX"), 4.25, "its middle");
    close(s.n("PinY"), 5.5, "its middle");
    assert_eq!(s.t("FillForegnd").as_deref(), Some("#FF0000"));
    close(s.n("FillPattern"), 1.0, "filled");
    close(s.n("LinePattern"), 0.0, "no line");
    close(s.n("LockSelect"), 1.0, "not selected by a click");
    for name in ["PinX", "PinY", "Width", "Height"] {
        assert!(s.f(name).is_some_and(|f| f.contains("ThePage!Page")), "{name} follows the page");
    }
    assert_eq!(s.geo().len(), 1);
    assert_eq!(warning(&read, "drawio_page_colour_dropped").0, 0);
}

#[test]
fn white_and_none_are_no_colour_and_a_page_with_a_background_page_keeps_it_and_drops_the_colour() {
    let read = read_xml(&pages_tsv("white_and_none_are_no_colour_and_a_page_with_a_background_page_keeps_it_and_drops_the_colour"));
    assert_eq!(read.doc.pages.len(), 6);
    assert_eq!(page(&read, 3).back_page, Some(page(&read, 4).id));
    assert_eq!(warning(&read, "drawio_page_colour_dropped").0, 1, "the page with its own background page");
    assert_eq!(warning(&read, "drawio_attribute_unreadable").0, 1, "a value that is no colour is not read, and said");
}

#[test]
fn a_background_page_with_a_colour_of_its_own_gets_the_colour_behind_it() {
    let read = read_xml(&pages(&[("a", "A", &behind("data:page/id,b"), ""), ("b", "B", "background=\"#ff0000\"", "")]));
    assert_eq!(read.doc.pages.len(), 3);
    assert_eq!(page(&read, 1).back_page, Some(page(&read, 2).id));
    assert!(page(&read, 2).background);
}

#[test]
fn the_made_page_takes_a_free_name_and_the_cap_of_pages_drops_the_colour() {
    let read = read_xml(&pages(&[("a", "Background colour", "background=\"#ff0000\"", "")]));
    assert_eq!(read.doc.pages.len(), 2);
    assert_eq!(&*page(&read, 1).name, "Background colour (2)");
    let limits = Limits { max_pages: 2, ..Limits::default() };
    let xml = pages(&[("a", "A", "background=\"#ff0000\"", ""), ("b", "B", "background=\"#00ff00\"", "")]);
    let read = diacraft_mxfile::read(xml.as_bytes(), &limits).expect("read");
    assert_eq!(read.doc.pages.len(), 2, "no page past the cap");
    assert_eq!(warning(&read, "drawio_page_colour_dropped").0, 2);
}

// ------------------------------------------------------------------------------------------------------------------------------------------------ the composed vectors

#[test]
fn mapping_v22_two_pages_of_a_colour_share_one_background_page_and_a_page_with_its_own_keeps_it() {
    let read = read_xml(&pages_tsv("mapping_v22_two_pages_of_a_colour_share_one_background_page_and_a_page_with_its_own_keeps_it"));
    assert_eq!(read.doc.pages.len(), 6, "one more page, after the file's");
    let made = page(&read, 5);
    assert_eq!(&*made.name, "Background colour");
    assert!(made.background && made.back_page.is_none());
    assert_eq!(made.shapes.len(), 1);
    let rect = made.shapes.get(0).unwrap();
    assert!(rect.text.is_none(), "no text");
    let s = S(rect);
    close(s.n("Width"), 8.5, "width");
    close(s.n("Height"), 11.0, "height");
    close(s.n("PinX"), 4.25, "pin x");
    close(s.n("PinY"), 5.5, "pin y");
    assert_eq!(s.t("FillForegnd").as_deref(), Some("#FFCC00"));
    close(s.n("FillPattern"), 1.0, "filled");
    close(s.n("LinePattern"), 0.0, "no line");
    close(s.n("LockSelect"), 1.0, "locked");
    assert_eq!(page(&read, 0).back_page, Some(made.id));
    assert_eq!(page(&read, 4).back_page, Some(made.id));
    assert_eq!(page(&read, 2).back_page, None, "white is no colour");
    assert_eq!(page(&read, 3).back_page, Some(page(&read, 1).id));
    assert!(page(&read, 1).background);
    assert_eq!(warning(&read, "drawio_page_colour_dropped").0, 1, "D's green");
}

#[test]
fn mapping_v23_an_image_on_a_label_shape_is_a_group_with_one_member_flush_with_its_side() {
    let bytes = png(1, 1);
    let cell = |style: &str| {
        format!(
            "<mxCell id=\"a\" value=\"A\" style=\"shape=label;image={};{style}\" vertex=\"1\" parent=\"1\"><mxGeometry width=\"100\" height=\"40\" as=\"geometry\"/></mxCell>",
            data("png", &bytes)
        )
    };
    let read = read_cells(&cell("imageWidth=20;imageHeight=10;imageAlign=left;imageVerticalAlign=middle;"));
    let shapes = top(&read);
    assert_eq!(shapes.len(), 1);
    let group = &shapes[0];
    assert_eq!(group.kind, ShapeType::Group);
    close(S(group).n("Width"), 1.0, "width");
    close(S(group).n("Height"), 0.4, "height");
    assert_eq!(crate::model::text_vectors::text(group), "A");
    assert!(!S(group).geo().is_empty(), "the box is its own outline");
    let members: Vec<_> = group.children.iter().cloned().collect();
    assert_eq!(members.len(), 1);
    assert_eq!(members[0].kind, ShapeType::Foreign);
    assert_eq!(&*picture_of(&members[0]).bytes, &bytes[..]);
    let m = S(&members[0]);
    close(m.n("Width"), 0.2, "width");
    close(m.n("Height"), 0.1, "height");
    close(m.n("PinX"), 0.1, "flush with the left side");
    close(m.n("PinY"), 0.2, "in the middle");
    let read = read_cells(&cell(""));
    let member = top(&read)[0].children.iter().next().unwrap().clone();
    close(S(&member).n("Width"), 0.42, "42 px unless said");
    close(S(&member).n("Height"), 0.42, "42 px unless said");
}

// ------------------------------------------------------------------------------------------------------------------------------------------------ the key of a stand-in's icon

/// A stand-in keeps the icon a library shape names and **the key that named it**, so that a writer writes it back under the same key.
#[test]
fn a_stand_ins_icon_is_kept_with_the_key_it_came_from() {
    let cells: String = ["resIcon", "prIcon", "grIcon"]
        .iter()
        .enumerate()
        .map(|(i, key)| vtx(&format!("c{i}"), "1", &format!("shape=mxgraph.x.y;{key}=mxgraph.x.{i};"), 100.0 * i as f64, 0.0, 40.0, 40.0))
        .collect();
    let read = read_cells(&format!("{cells}{}", vtx("n", "1", "shape=mxgraph.x.y;", 400.0, 0.0, 40.0, 40.0)));
    let shapes = top(&read);
    for (i, key) in ["resIcon", "prIcon", "grIcon"].iter().enumerate() {
        let user = S(&shapes[i]).user();
        assert_eq!(user.get("drawio_icon").map(String::as_str), Some(format!("mxgraph.x.{i}").as_str()));
        assert_eq!(user.get("drawio_icon_key").map(String::as_str), Some(*key));
    }
    assert_eq!(S(&shapes[3]).user().get("drawio_icon_key"), None, "no icon, no row");
}

// ------------------------------------------------------------------------------------------------------------------------------------------------ any bytes

proptest! {
    /// Bytes of any kind said to be a picture of any kind are read as one or dropped, and never a crash: the header walks of the size are held to what the bytes are.
    #[test]
    fn any_bytes_said_to_be_a_picture_are_read_or_dropped(
        kind in 0..6usize,
        head in prop::collection::vec(any::<u8>(), 0..64),
        tail in prop::collection::vec(prop_oneof![Just(0xFFu8), Just(0xC0), Just(0x00), Just(b'<'), Just(b'"'), any::<u8>()], 0..200),
    ) {
        let (name, magic): (&str, &[u8]) = [
            ("png", &b"\x89PNG\r\n\x1a\n"[..]),
            ("jpeg", &[0xFF, 0xD8][..]),
            ("gif", &b"GIF89a"[..]),
            ("bmp", &b"BM"[..]),
            ("webp", &b"RIFF\0\0\0\0WEBPVP8X"[..]),
            ("svg+xml", &b"<svg "[..]),
        ][kind];
        let bytes = [magic, &head, &tail].concat();
        let read = read_cells(&pictured("a", "shape=image;", &data(name, &bytes), 0.0, 0.0, 40.0, 40.0));
        prop_assert_eq!(top(&read).len(), 1);
    }
}
