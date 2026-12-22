//! The reader of SVG into editable shapes: the composed sample, its size, order and positions, and edits and round trips of what it made.
//!
//! Every input is written here by hand. A drawing of 4 by 3 inches with a `viewBox` of 400 by 300 has 100 user units to the inch.

use diacraft_calc::{Budget, EvalOptions, OperandMode, recalc_all_with};
use diacraft_doc::ShapeType;
use serde_json::json;

use crate::read_support::*;

/// A session that holds what the reader made of `$svg`.
macro_rules! session_of {
    ($svg:expr) => {{
        let doc = ok($svg).document;
        let mut session = diacraft_testkit::fixtures::blank_session();
        session
            .edit("load", move |d| {
                *d = doc;
                Ok(())
            })
            .expect("loads");
        session
    }};
}

/// A rectangle, a path inside two nested groups that move and turn it, and a label.
fn sample() -> String {
    drawing(
        4.0,
        3.0,
        "<rect x=\"50\" y=\"40\" width=\"200\" height=\"100\" fill=\"#ff0000\" stroke=\"#0000ff\" stroke-width=\"2\"/>\
         <g transform=\"translate(200,150)\"><g transform=\"rotate(90)\">\
         <path d=\"M0 0 L100 0 L100 20 Z\" fill=\"#00ff00\"/></g></g>\
         <text x=\"50\" y=\"250\" font-family=\"Liberation Sans, sans-serif\" font-size=\"20\" fill=\"#008000\">Label &amp; more</text>",
    )
}

#[test]
fn the_sample_keeps_its_physical_size_and_the_order_it_was_painted_in() {
    let s = ok(&sample());
    close(s.size.0, 4.0, "the width");
    close(s.size.1, 3.0, "the height");
    let page = s.document.page(s.page).expect("the page");
    close(num(&page.sheet, "PageWidth"), 4.0, "PageWidth");
    close(num(&page.sheet, "PageHeight"), 3.0, "PageHeight");
    assert_eq!(s.ids.len(), 3, "a rectangle, a group and a label");
    let shapes = top(&s);
    assert_eq!(shapes.iter().map(|sh| sh.id).collect::<Vec<_>>(), s.ids, "the ids are the page's order, the back one first");
    assert_eq!(shapes[0].kind, ShapeType::Shape);
    assert_eq!(shapes[1].kind, ShapeType::Group);
    assert_eq!(shapes[2].kind, ShapeType::Shape);
    assert_eq!(s.notes, Vec::new(), "nothing is drawn differently");
    let mut ids: Vec<u32> = all_shapes(&s.document, s.page).iter().map(|sh| sh.id).collect();
    ids.sort_unstable();
    ids.dedup();
    assert_eq!(ids.len(), all_shapes(&s.document, s.page).len(), "no id is used twice");
    s.document.validate().expect("a valid model");
}

#[test]
fn a_rectangle_is_a_shape_with_its_measured_frame_and_paint() {
    let s = ok(&sample());
    let rect = top(&s)[0].clone();
    let sheet = &rect.sheet;
    close(num(sheet, "Width"), 2.0, "Width");
    close(num(sheet, "Height"), 1.0, "Height");
    close(num(sheet, "PinX"), 1.5, "PinX");
    close(num(sheet, "PinY"), 2.1, "PinY");
    close(num(sheet, "LocPinX"), 1.0, "LocPinX");
    close(num(sheet, "LocPinY"), 0.5, "LocPinY");
    assert_eq!(txt(sheet, "FillForegnd").to_ascii_uppercase(), "#FF0000");
    assert_eq!(txt(sheet, "LineColor").to_ascii_uppercase(), "#0000FF");
    close(num(sheet, "LineWeight"), 0.02, "LineWeight");
    close(num(sheet, "FillPattern"), 1.0, "FillPattern");
    close(num(sheet, "LinePattern"), 1.0, "LinePattern");
    // The path is the rectangle's own: its corners on the page.
    let ends = page_ends(&[&rect]);
    for want in [(0.5, 2.6), (2.5, 2.6), (2.5, 1.6), (0.5, 1.6)] {
        assert!(ends.iter().any(|p| near(p.0, want.0) && near(p.1, want.1)), "a corner at {want:?} among {ends:?}");
    }
}

#[test]
fn a_path_in_nested_groups_is_turned_and_placed_as_the_transforms_say() {
    let s = ok(&sample());
    let outer = top(&s)[1].clone();
    assert_eq!(outer.kind, ShapeType::Group);
    assert_eq!(outer.children.len(), 1, "the inner group stays");
    let inner = outer.children.get(0).expect("the inner group").clone();
    assert_eq!(inner.kind, ShapeType::Group);
    let path = inner.children.get(0).expect("the path").clone();
    assert_eq!(path.kind, ShapeType::Shape);
    // The frame is the path's own: turned a quarter, it is 1 by 0.2 inches in its own coordinates.
    close(num(&path.sheet, "Width"), 1.0, "Width");
    close(num(&path.sheet, "Height"), 0.2, "Height");
    close(num(&path.sheet, "Angle"), -std::f64::consts::FRAC_PI_2, "Angle");
    // translate(200,150) then rotate(90): (0,0) is (200,150), (100,0) is (200,250) and (100,20) is (180,250), in user units.
    let ends = page_ends(&[&outer, &inner, &path]);
    for want in [(2.0, 1.5), (2.0, 0.5), (1.8, 0.5)] {
        assert!(ends.iter().any(|p| near(p.0, want.0) && near(p.1, want.1)), "a point at {want:?} among {ends:?}");
    }
    assert_eq!(txt(&path.sheet, "FillForegnd").to_ascii_uppercase(), "#00FF00");
    close(num(&path.sheet, "LinePattern"), 0.0, "no stroke by default");
    // A group's frame holds its members.
    close(num(&outer.sheet, "Width"), 0.2, "the group's width");
    close(num(&outer.sheet, "Height"), 1.0, "the group's height");
    close(num(&outer.sheet, "PinX"), 1.9, "the group's PinX");
    close(num(&outer.sheet, "PinY"), 1.0, "the group's PinY");
}

#[test]
fn a_label_is_editable_text_on_its_baseline() {
    let s = ok(&sample());
    let label = top(&s)[2].clone();
    assert_eq!(text_of(&label), "Label & more");
    let sheet = &label.sheet;
    let size = row_num(sheet, "Character", 0, "Size").expect("a size");
    close(size, 0.2, "20 user units are 0.2 inches");
    assert_eq!(row_txt(sheet, "Character", 0, "Color").expect("a colour").to_ascii_uppercase(), "#008000");
    assert_eq!(row_txt(sheet, "Character", 0, "Font").as_deref(), Some("Liberation Sans"));
    close(row_num(sheet, "Paragraph", 0, "HorzAlign").expect("an alignment"), 0.0, "text-anchor start");
    // The first baseline sits three quarters down a line of 1.2 times the size, and the block's top is the box's top.
    let left = num(sheet, "PinX") - num(sheet, "LocPinX");
    let top_edge = num(sheet, "PinY") - num(sheet, "LocPinY") + num(sheet, "Height");
    close(left, 0.5, "the left edge is the anchor");
    close(top_edge, 0.5 + 0.75 * 1.2 * 0.2, "the baseline is at 250 user units");
    close(num(sheet, "VerticalAlign"), 0.0, "top aligned");
    close(num(sheet, "TopMargin"), 0.0, "no margin");
    close(num(sheet, "LeftMargin"), 0.0, "no margin");
    assert!(num(sheet, "Width") > 0.5, "wide enough that the line does not wrap: {}", num(sheet, "Width"));
    close(num(sheet, "FillPattern"), 0.0, "a text box paints nothing of its own");
    close(num(sheet, "LinePattern"), 0.0, "a text box paints no line");
}

#[test]
fn the_cached_values_are_what_the_formulas_give() {
    let s = ok(&sample());
    let report = recalc_all_with(&s.document, &Budget::default(), EvalOptions { operands: OperandMode::Live, ..EvalOptions::default() });
    assert!(report.differed.is_empty(), "{:?}", report.differed);
    assert!(report.unsupported.is_empty(), "{:?}", report.unsupported);
}

#[test]
fn resizing_and_editing_one_shape_leaves_the_others_as_they_were() {
    let mut session = session_of!(&sample());
    let before = session.document().expect("a document").clone();
    let page = before.pages.get(0).expect("the page").id;
    let ids: Vec<u32> = before.page(page).expect("the page").shapes.iter().map(|s| s.id).collect();
    session.execute("shape.resize", &json!({ "id": ids[0], "x": 0.25, "y": 0.5, "width": 3.0, "height": 2.0 })).expect("resizes");
    session.execute("shape.set_text", &json!({ "id": ids[2], "text": "Edited" })).expect("sets the text");
    let after = session.document().expect("a document");
    let shapes: Vec<_> = after.page(page).expect("the page").shapes.iter().cloned().collect();
    close(num(&shapes[0].sheet, "Width"), 3.0, "the new width");
    close(num(&shapes[0].sheet, "Height"), 2.0, "the new height");
    // The path of the resized rectangle follows its frame.
    let ends = page_ends(&[&shapes[0]]);
    for want in [(0.25, 0.5), (3.25, 0.5), (3.25, 2.5), (0.25, 2.5)] {
        assert!(ends.iter().any(|p| near(p.0, want.0) && near(p.1, want.1)), "a corner at {want:?} among {ends:?}");
    }
    assert_eq!(text_of(&shapes[2]), "Edited");
    assert_eq!(shapes[1], before.page(page).expect("the page").shapes.get(1).expect("the group").clone(), "the group is untouched");
}

#[test]
fn the_shapes_come_back_from_a_native_and_a_vsdx_file() {
    let dir = std::env::temp_dir().join(format!("diacraft-svg-read-{}", std::process::id()));
    std::fs::create_dir_all(&dir).expect("a folder");
    for ext in ["diacraft", "vsdx"] {
        let mut session = session_of!(&sample());
        let path = dir.join(format!("roundtrip.{ext}"));
        session.execute("file.save_as", &json!({ "path": path })).expect("saves");
        let mut open = diacraft_testkit::fixtures::blank_session();
        open.execute("file.open", &json!({ "path": path })).expect("opens");
        let doc = open.document().expect("a document");
        let page = doc.pages.get(0).expect("the page");
        assert_eq!(page.shapes.len(), 3, "{ext}");
        let shapes: Vec<_> = page.shapes.iter().cloned().collect();
        close(num(&shapes[0].sheet, "Width"), 2.0, "the rectangle's width");
        assert_eq!(text_of(&shapes[2]), "Label & more", "{ext}");
        assert_eq!(shapes[1].children.len(), 1, "{ext}: the group");
        let ends = page_ends(&[
            &shapes[1],
            shapes[1].children.get(0).expect("a group"),
            shapes[1].children.get(0).expect("a group").children.get(0).expect("a path"),
        ]);
        assert!(ends.iter().any(|p| near(p.0, 1.8) && near(p.1, 0.5)), "{ext}: {ends:?}");
    }
    std::fs::remove_dir_all(&dir).expect("removes");
}
