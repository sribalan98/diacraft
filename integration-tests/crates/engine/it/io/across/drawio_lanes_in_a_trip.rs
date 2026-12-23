//! A lane saved as a `.drawio` file is draw.io's own `swimlane`, its title in its header (vectors

use std::f64::consts::FRAC_PI_2;

use diacraft_doc::{CellAddr, Document, Owner, Resolver, SheetRef};
use diacraft_engine::draw::DrawioSave;
use diacraft_testkit::build::ShapeBuilder;
use diacraft_testkit::mxfile::{ROOT_CELLS, mxfile};

use crate::io::formats::drawiofile::drawio_save_shapes::{attr, boxed, cell, flag, key_of, letter, lines, one_page, reopen, save, style_of};

const HEADER: &[(f64, f64)] = &[(0.0, 0.0), (0.3, 0.0), (0.3, 1.5), (0.0, 1.5), (0.0, 0.0)];
const WHOLE: &[(f64, f64)] = &[(0.0, 0.0), (4.0, 0.0), (4.0, 1.5), (0.0, 1.5), (0.0, 0.0)];
const DIVIDER: &[(f64, f64)] = &[(0.3, 0.0), (0.3, 1.5)];

/// A vertex `id` of `parent` with `style`, the label `value` and the box (`x`, `y`, `w`, `h`).
fn vertex(id: &str, parent: &str, value: &str, style: &str, (x, y, w, h): (f64, f64, f64, f64)) -> String {
    format!(
        "<mxCell id=\"{id}\" value=\"{value}\" style=\"{style}\" vertex=\"1\" parent=\"{parent}\"><mxGeometry x=\"{x}\" y=\"{y}\" width=\"{w}\" height=\"{h}\" as=\"geometry\"/></mxCell>"
    )
}

/// The drawing of a draw.io file of one page holding `cells`.
fn opened(cells: &str) -> Document {
    let page = format!(
        "<diagram id=\"p\" name=\"Page-1\"><mxGraphModel page=\"1\" pageScale=\"1\" pageWidth=\"850\" pageHeight=\"1100\"><root>{ROOT_CELLS}{cells}</root></mxGraphModel></diagram>"
    );
    reopen(&mxfile(&[page]))
}

/// The number of times the save counted `class`.
fn counted(saved: &DrawioSave, class: &str) -> u64 {
    saved.written.notes.iter().find(|note| note.class == class).map_or(0, |note| note.count)
}

/// Saves and opens `doc` three times over, handing each saved file and the drawing it opens as to `check`.
fn saved_three_times(mut doc: Document, mut check: impl FnMut(u32, &str, &DrawioSave, &Document)) {
    for round in 1..=3 {
        let (xml, saved) = save(&doc);
        doc = reopen(&xml);
        check(round, &xml, &saved, &doc);
    }
}

/// The id of the first shape of `doc`, and of the first member of it.
fn first_and_member(doc: &Document) -> (u32, Option<u32>) {
    let page = doc.first_foreground_page().expect("a page");
    let shape = page.shapes.iter().next().expect("a shape");
    (shape.id, shape.children.iter().next().map(|member| member.id))
}

fn number(doc: &Document, id: u32, name: &str) -> f64 {
    let page = doc.first_foreground_page().expect("a page").id;
    let res = Resolver::new(doc);
    let sheet = SheetRef::Shape(doc.find_shape(Owner::Page(page), id).expect("the shape"));
    let found = res.resolve(&sheet, &CellAddr::direct(name));
    found.and_then(|f| f.value.cell.and_then(|c| c.value.as_ref()).and_then(|v| v.number())).unwrap_or(f64::NAN)
}

/// The value of the key `key` of the cell of shape `id`.
fn key(xml: &str, id: u32, key: &str) -> Option<String> {
    key_of(xml, &format!("s{id}"), key)
}

fn style(xml: &str, id: u32) -> String {
    style_of(xml, &format!("s{id}"))
}

/// A shape `w` by 1.5 in filled #DAE8FC with a line and the text "Sales", and the sections `sections`, each a polyline with whether it is filled.
fn shape_of(w: f64, sections: &[(&[(f64, f64)], bool)]) -> ShapeBuilder {
    let shape = boxed(1, 4.0, 5.0, w, 1.5).cell("FillForegnd", "#DAE8FC").text("Sales");
    sections.iter().enumerate().fold(shape, |shape, (section, &(points, filled))| {
        let section = u32::try_from(section).expect("a few sections");
        let shape = lines(shape, section, points);
        if filled { shape } else { flag(shape, section, "NoFill") }
    })
}

/// The text block of V86: turned a quarter, `across` in from the left, as long as the box is high.
fn turned_heading(shape: ShapeBuilder, across: f64, angle: f64) -> ShapeBuilder {
    let block = [("TxtAngle", angle), ("TxtPinX", across), ("TxtPinY", 0.75), ("TxtWidth", 1.5), ("TxtHeight", 0.3)];
    block.into_iter().chain([("TxtLocPinX", 0.75), ("TxtLocPinY", 0.15)]).fold(shape, |shape, (name, value)| shape.cell(name, &value.to_string()))
}

/// The style of the only shape of the drawing of `shape`, saved, and the file and its notes.
fn saved_alone(shape: ShapeBuilder) -> (String, String, DrawioSave) {
    let (xml, saved) = save(&one_page(letter().shape(shape)));
    (style(&xml, 1), xml, saved)
}

/// A heading at the left with a header, the box and a divider is `swimlane;horizontal=0;`, and opens with its header at the left.
#[test]
fn a_heading_at_the_left_of_a_box_is_a_swimlane_with_its_title_in_the_header() {
    let sections: [(&[(f64, f64)], bool); 3] = [(HEADER, true), (WHOLE, false), (DIVIDER, false)];
    let (style, xml, saved) = saved_alone(turned_heading(shape_of(4.0, &sections), 0.15, FRAC_PI_2));
    assert!(style.starts_with("swimlane;horizontal=0;startSize=30;"), "{style}");
    assert_eq!((key(&xml, 1, "fillColor").as_deref(), key(&xml, 1, "fontStyle").as_deref()), (Some("#DAE8FC"), Some("0")), "{style}");
    assert_eq!((key(&xml, 1, "swimlaneFillColor"), key(&xml, 1, "swimlaneLine"), key(&xml, 1, "labelPosition")), (None, None, None), "{style}");
    assert!(!style.contains("shape=stencil("), "{style}");
    assert_eq!(counted(&saved, "drawio_write_text_moved"), 0, "{:?}", saved.written.notes);
    let back = reopen(&xml);
    let (id, _) = first_and_member(&back);
    assert!((number(&back, id, "TxtAngle") - FRAC_PI_2).abs() < 1e-9, "read from bottom to top");
    assert!((number(&back, id, "TxtPinX") - 0.15).abs() < 1e-3, "in the header at the left: {}", number(&back, id, "TxtPinX"));
}

/// A filled box with a divider and no header section fills the body too, and with no divider nothing inside has a line.
#[test]
fn a_filled_body_and_a_lane_with_no_inner_line_are_said() {
    let (style, xml, _) = saved_alone(turned_heading(shape_of(4.0, &[(WHOLE, true), (DIVIDER, false)]), 0.15, FRAC_PI_2));
    assert!(style.starts_with("swimlane;horizontal=0;startSize=30;"), "{style}");
    assert_eq!(key(&xml, 1, "swimlaneFillColor").as_deref(), Some("#DAE8FC"), "{style}");
    assert_eq!(key(&xml, 1, "swimlaneLine"), None, "{style}");
    let (style, xml, _) = saved_alone(turned_heading(shape_of(4.0, &[(WHOLE, true)]), 0.15, FRAC_PI_2));
    assert!(style.starts_with("swimlane;horizontal=0;startSize=30;"), "{style}");
    assert_eq!((key(&xml, 1, "swimlaneFillColor").as_deref(), key(&xml, 1, "swimlaneLine").as_deref()), (Some("#DAE8FC"), Some("0")), "{style}");
}

/// A heading at the right of a shape that is no group, and an outline with one section more, are no lane.
#[test]
fn a_heading_at_the_far_side_of_a_shape_and_an_outline_with_one_section_more_are_no_lane() {
    let right_header: &[(f64, f64)] = &[(3.7, 0.0), (4.0, 0.0), (4.0, 1.5), (3.7, 1.5), (3.7, 0.0)];
    let right_divider: &[(f64, f64)] = &[(3.7, 0.0), (3.7, 1.5)];
    let middle: &[(f64, f64)] = &[(0.0, 0.75), (4.0, 0.75)];
    let shapes = [
        turned_heading(shape_of(4.0, &[(right_header, true), (WHOLE, false), (right_divider, false)]), 3.85, -FRAC_PI_2),
        turned_heading(shape_of(4.0, &[(HEADER, true), (WHOLE, false), (DIVIDER, false), (middle, false)]), 0.15, FRAC_PI_2),
    ];
    for shape in shapes {
        let (style, _, saved) = saved_alone(shape);
        assert!(style.contains("shape=stencil("), "{style}");
        assert_eq!(counted(&saved, "drawio_write_text_moved"), 1, "{style}");
    }
}

/// A heading at the top over a line is a swimlane, and a box whose text stands there with no line stays a box with margins.
#[test]
fn a_heading_at_the_top_is_a_swimlane_only_with_a_line_under_it() {
    let top = |divider: bool| {
        let whole: &[(f64, f64)] = &[(0.0, 0.0), (2.0, 0.0), (2.0, 1.5), (0.0, 1.5), (0.0, 0.0)];
        let line: &[(f64, f64)] = &[(0.0, 1.24), (2.0, 1.24)];
        let mut sections: Vec<(&[(f64, f64)], bool)> = vec![(whole, true)];
        if divider {
            sections.push((line, false));
        }
        let block = [("TxtPinX", 1.0), ("TxtPinY", 1.37), ("TxtWidth", 2.0), ("TxtHeight", 0.26), ("TxtLocPinX", 1.0), ("TxtLocPinY", 0.13)];
        block.into_iter().fold(shape_of(2.0, &sections), |shape, (name, value)| shape.cell(name, &value.to_string()))
    };
    let (style, xml, saved) = saved_alone(top(true));
    assert!(style.starts_with("swimlane;startSize=26;"), "{style}");
    assert_eq!(key(&xml, 1, "horizontal"), None, "{style}");
    assert_eq!(counted(&saved, "drawio_write_text_moved"), 0);
    let (style, xml, _) = saved_alone(top(false));
    assert!(style.starts_with("rounded=0;"), "{style}");
    let below: f64 = key(&xml, 1, "spacingBottom").and_then(|v| v.parse().ok()).unwrap_or_default();
    assert!((124.0..136.0).contains(&below), "{style}");
}

/// A `swimlane` of a file, opened and saved with no edit three times, is one again, its child where it was.
#[test]
fn a_swimlane_of_a_file_is_a_swimlane_again_three_times_over() {
    let cells = [
        vertex("s", "1", "Lane", "swimlane;horizontal=0;startSize=30;html=1;whiteSpace=wrap;fillColor=#dae8fc;", (100.0, 100.0, 400.0, 150.0)),
        vertex("c", "s", "", "rounded=0;", (50.0, 20.0, 60.0, 30.0)),
    ]
    .concat();
    saved_three_times(opened(&cells), |round, xml, saved, back| {
        let (lane, member) = first_and_member(back);
        let style = style(xml, lane);
        assert!(style.starts_with("swimlane;horizontal=0;startSize=30;"), "round {round}: {style}");
        assert_eq!(attr(cell(xml, &format!("s{lane}")), "value").as_deref(), Some("Lane"), "round {round}");
        assert_eq!(counted(saved, "drawio_write_text_moved"), 0, "round {round}");
        let held = cell(xml, &format!("s{}", member.expect("the child")));
        assert!(held.contains(r#"<mxGeometry x="50" y="20" width="60" height="30""#), "round {round}: {held}");
    });
}

/// A lane with a child and its heading at the bottom keeps `flipV` through three saves.
#[test]
fn a_lane_with_its_header_at_the_bottom_and_a_child_keeps_its_flip_three_times_over() {
    let cells = [
        vertex("s", "1", "Group lane", "swimlane;startSize=30;html=1;whiteSpace=wrap;flipV=1;", (100.0, 100.0, 300.0, 100.0)),
        vertex("c", "s", "", "rounded=0;", (120.0, 40.0, 60.0, 30.0)),
    ]
    .concat();
    saved_three_times(opened(&cells), |round, xml, saved, back| {
        let (lane, member) = first_and_member(back);
        let style = style(xml, lane);
        assert!(style.starts_with("swimlane;startSize=30;"), "round {round}: {style}");
        assert_eq!((key(xml, lane, "flipV").as_deref(), key(xml, lane, "horizontal")), (Some("1"), None), "round {round}: {style}");
        assert_eq!(counted(saved, "drawio_write_text_moved"), 0, "round {round}");
        let held = cell(xml, &format!("s{}", member.expect("the child")));
        assert!(held.contains(r#"<mxGeometry x="120" y="40" width="60" height="30""#) && !held.contains("flip"), "round {round}: {held}");
    });
}

/// A flipped lane with no child keeps its keys.
#[test]
fn a_flipped_swimlane_of_a_file_keeps_its_keys() {
    let cells = vertex("s", "1", "Up", "swimlane;startSize=20;horizontal=0;flipH=1;", (100.0, 100.0, 100.0, 60.0));
    saved_three_times(opened(&cells), |round, xml, saved, back| {
        let (lane, _) = first_and_member(back);
        let style = style(xml, lane);
        assert!(style.starts_with("swimlane;horizontal=0;startSize=20;"), "round {round}: {style}");
        assert_eq!(key(xml, lane, "flipH").as_deref(), Some("1"), "round {round}: {style}");
        assert_eq!(counted(saved, "drawio_write_text_moved"), 0, "round {round}");
    });
}

/// A title longer than its header comes back aligned as it was, not wrapped, and at the same place through three saves.
#[test]
fn a_title_longer_than_its_header_stays_where_it_was_through_three_saves() {
    let rows = [
        ("align=left;", "left", None, None),
        ("align=right;", "right", None, None),
        ("align=center;", "center", None, None),
        ("horizontal=0;align=left;", "left", None, Some("0")),
        ("horizontal=0;align=right;", "right", None, Some("0")),
        ("align=left;flipH=1;", "left", Some("flipH"), None),
        ("horizontal=0;align=left;flipV=1;", "left", Some("flipV"), Some("0")),
    ];
    for (keys, align, flip, horizontal) in rows {
        let style_in = format!("swimlane;startSize=30;html=1;{keys}");
        let title = "A title that is much longer than its short header";
        let doc = opened(&vertex("s", "1", title, &style_in, (100.0, 100.0, 100.0, 100.0)));
        let place = |doc: &Document| ["TxtPinX", "TxtPinY", "TxtLocPinX", "TxtWidth"].map(|name| number(doc, first_and_member(doc).0, name));
        let at = place(&doc);
        saved_three_times(doc, |round, xml, saved, back| {
            let (lane, _) = first_and_member(back);
            let style = style(xml, lane);
            assert!(style.starts_with("swimlane;") && key(xml, lane, "startSize").as_deref() == Some("30"), "{keys} round {round}: {style}");
            assert_eq!(key(xml, lane, "horizontal").as_deref(), horizontal, "{keys} round {round}: {style}");
            assert_eq!(key(xml, lane, "align").as_deref().unwrap_or("center"), align, "{keys} round {round}: {style}");
            if let Some(flip) = flip {
                assert_eq!(key(xml, lane, flip).as_deref(), Some("1"), "{keys} round {round}: {style}");
            }
            assert_eq!(key(xml, lane, "whiteSpace").as_deref(), Some("nowrap"), "{keys} round {round}: {style}");
            assert_eq!(counted(saved, "drawio_write_text_moved"), 0, "{keys} round {round}");
            let now = place(back);
            assert!(now.iter().zip(&at).all(|(a, b)| (a - b).abs() < 1e-3), "{keys} round {round}: the title at {now:?}, not {at:?}");
        });
    }
}
