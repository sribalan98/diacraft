use std::sync::Arc;

use diacraft_doc::{CellName, Section, Sheet};

use super::frame_shows::reconcile_route;
use super::{put, row};
use crate::package::percent_decode;
use crate::read::values::cells;
use crate::read::{Reader, cost};

/// A flat drawing of one page holding `shapes`.
fn flat_drawing(shapes: &str) -> Vec<u8> {
    format!(
        r#"<?xml version="1.0" encoding="UTF-8"?><office:document xmlns:office="urn:oasis:names:tc:opendocument:xmlns:office:1.0" xmlns:draw="urn:oasis:names:tc:opendocument:xmlns:drawing:1.0" xmlns:text="urn:oasis:names:tc:opendocument:xmlns:text:1.0" xmlns:svg="urn:oasis:names:tc:opendocument:xmlns:svg-compatible:1.0" xmlns:xlink="http://www.w3.org/1999/xlink" office:version="1.3" office:mimetype="application/vnd.oasis.opendocument.graphics"><office:body><office:drawing><draw:page draw:name="p">{shapes}</draw:page></office:drawing></office:body></office:document>"#
    )
    .into_bytes()
}

/// The row that says a text holds the frame of an object is charged as a section, a row and a cell are: the items a read takes for a text frame that holds
/// the frame of an object are those of the same text frame that holds the frame of a picture, and one section, one row and one cell more.
#[test]
fn the_marker_of_a_text_that_holds_an_object_is_charged_a_section_a_row_and_a_cell() {
    let text_frame = |nested: &str| {
        flat_drawing(&format!(
            r#"<draw:frame svg:x="1cm" svg:y="1cm" svg:width="6cm" svg:height="4cm"><draw:text-box><text:p>hello<draw:frame svg:width="2cm" svg:height="1cm">{nested}</draw:frame></text:p></draw:text-box></draw:frame>"#
        ))
    };
    let items = |bytes: Vec<u8>| crate::read(&bytes, &crate::Limits::default()).expect("reads").1.work.items;
    let (with_object, with_picture) =
        (items(text_frame(r#"<draw:object xlink:href="./Object 1"/>"#)), items(text_frame(r#"<draw:image xlink:href="p.png"/>"#)));
    assert_eq!(with_object - with_picture, (cost::SECTION + cost::ROW + crate::read::ITEMS_PER_CELL) as u64, "{with_object} against {with_picture}");
}

#[test]
fn percent_decoding_keeps_what_is_not_an_escape() {
    assert_eq!(percent_decode("./Object%201"), "./Object 1");
    assert_eq!(percent_decode("a%zz"), "a%zz");
    assert_eq!(percent_decode("%e2%9c%93"), "\u{2713}");
}

/// The most terms one transform may hold belongs to that transform alone: a page whose earlier shapes hold more than that between them still reads a later
/// rectangle's flipping transform, so a connector glued to its point 1 ends on the right of the frame as drawn.
#[test]
fn a_transform_after_many_others_still_flips_the_glue_points_of_its_shape() {
    let mut shapes = String::new();
    for i in 0..33 {
        shapes.push_str(&format!(
            r#"<draw:rect draw:id="r{i}" xml:id="r{i}" draw:name="r{i}" svg:width="1cm" svg:height="1cm" draw:transform="rotate (0) translate (1cm 1cm)"><text:p/></draw:rect>"#
        ));
    }
    shapes.push_str(
        r#"<draw:rect draw:id="f" xml:id="f" draw:name="f" svg:width="3cm" svg:height="1.5cm" draw:transform="scale (-1 1) translate (10cm 5cm)"><text:p/></draw:rect>"#,
    );
    shapes.push_str(
        r#"<draw:connector draw:name="c" draw:type="line" svg:x1="1cm" svg:y1="1cm" svg:x2="1cm" svg:y2="1cm" draw:end-shape="f" draw:end-glue-point="1"><text:p/></draw:connector>"#,
    );
    let (doc, _) = crate::read(&flat_drawing(&shapes), &crate::Limits::default()).expect("reads");
    let page = doc.pages.get(0).expect("a page");
    let connector = page.shapes.iter().find(|s| s.name.as_deref() == Some("c")).expect("the connector");
    let end = page.connects.iter().find(|k| k.from_sheet == connector.id && k.from_cell.as_deref() == Some("EndX")).expect("a glued end");
    assert_eq!(end.to_part, Some(101), "point 1 of a shape its transform flips is row 1, the drawn frame's right");
}

// Exercise the real cell decoder and Arc copy-on-write boundary that the array proof starts after.
#[test]
fn reconcile_bend_keeps_geometry_flags_and_checks_the_public_path() {
    let geometry = |mid: &str, end: &str, flags: u8, linear: bool| {
        let mut section = Section::new("Geometry", Some(0));
        for (bit, name) in ["NoFill", "NoLine", "NoShow", "NoSnap", "NoQuickDrag"].into_iter().enumerate() {
            let value = cells::text(if flags & (1 << bit) == 0 { "0" } else { "1" });
            assert!(section.put_cell(&CellName::new(name), value).unwrap().is_none());
        }
        let leg = if linear { "LineTo" } else { "ArcTo" };
        for (ix, kind, x, y) in [(1, "MoveTo", "0", "0"), (2, leg, mid, "1"), (3, "LineTo", mid, "2"), (4, "LineTo", end, "0")] {
            section.rows.push(row(ix, Some(kind), vec![("X", cells::text(x)), ("Y", cells::text(y))]));
        }
        Arc::new(section)
    };
    let limits = crate::Limits::default();
    for flags in 0..32 {
        let saved = geometry("1", "5", flags, true);
        for (has_path, style, ext, linear, replace) in [
            (true, "1", "1", true, true),
            (false, "1", "1", true, false),
            (true, "0", "1", true, false),
            (true, "1", "0", true, false),
            (true, "1", "1", false, false),
        ] {
            let public = geometry("2", "4", !flags, linear);
            let mut native = Sheet::default();
            let mut reader = Reader::new(&limits);
            for (name, value) in [("Width", "4"), ("ShapeRouteStyle", style), ("ConLineRouteExt", ext)] {
                put(&mut reader, &mut native, name, cells::text(value)).unwrap();
            }
            native.sections.push(public.clone());
            let mut tier2 = crate::ext::payload::Tier2 { sections: vec![saved.clone()], ..Default::default() };
            reconcile_route(&mut reader, (has_path, true, false), &mut native, &mut tier2).unwrap();
            assert_eq!(tier2.sections[0].cells, saved.cells);
            assert_eq!(native.sections[0].cells, public.cells);
            assert_eq!(tier2.sections[0].rows, if replace { &public } else { &saved }.rows);
            assert_eq!(native.sections[0].rows, if replace { &saved } else { &public }.rows);
        }
    }
}
