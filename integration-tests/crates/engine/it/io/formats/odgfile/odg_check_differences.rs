//! What the check after a save says of a drawing whose every value came back: no difference.

use std::sync::Arc;

use diacraft_doc::{DefFamily, Document, Page, RawAttrs, RawNode};
use diacraft_engine::Session;
use diacraft_engine::check;
use serde_json::{Value, json};

use crate::io::check::save_check_misses::named;
use crate::support::native_common::opened;
use crate::support::odg_build::{Dir, Drawing, rect_on};
use crate::{blank_session, run};

/// A gradient of an opened `.odg` turned to another angle is what the session shows: the check of the save finds no difference.
#[test]
fn the_check_of_a_save_finds_no_difference_in_a_gradient_that_was_turned() {
    let dir = Dir::new();
    let mut s = blank_session();
    let id = drawn(&mut s, "rectangle", &[[1.0, 1.0], [3.0, 2.0]]);
    run(&mut s, "shape.gradient", json!({ "ids": [id], "kind": "linear", "angle": 45 }));
    let (_, mut file) = trip(&mut s, &dir, "a.odg");
    run(&mut file, "shape.gradient", json!({ "ids": [id], "angle": 90 }));
    let saved = run(&mut file, "file.save", json!({}));
    assert_eq!(named(&saved), Vec::<String>::new(), "{}", saved["checked"]);
}

/// A date in Shape Data is the same date in a `.vsdx` as in the `.odg` it came from: the check of the save finds no difference.
#[test]
fn the_check_of_a_save_finds_no_difference_in_a_date_field() {
    let dir = Dir::new();
    let mut s = blank_session();
    let id = drawn(&mut s, "rectangle", &[[1.0, 1.0], [3.0, 2.0]]);
    run(&mut s, "shapedata.define", json!({ "id": id, "fields": [{ "label": "When", "type": "date", "value": "2026-03-04" }] }));
    let (_, mut file) = trip(&mut s, &dir, "a.odg");
    let (saved, _) = trip(&mut file, &dir, "b.vsdx");
    assert_eq!(named(&saved), Vec::<String>::new(), "{}", saved["checked"]);
}

/// A gradient of DiaCraft's own that the file read back no longer holds, though a shape of it still names it, is told.
#[test]
fn a_definition_of_diacraft_that_a_shape_still_names_and_that_is_lost_is_told() {
    let name = "DiaCraft_20_gradient_20_0_20_0_20_ffffffp0_20_a6a6a6p1000";
    let definition = format!(
        r##"<draw:gradient draw:name="{name}" draw:style="linear" draw:start-color="#ffffff" draw:end-color="#a6a6a6" draw:angle="0deg" draw:border="0%"/>"##
    );
    let mut drawing = Drawing::new().common(&definition);
    drawing.auto.push_str(&format!(
        r##"<style:style style:name="gr3" style:family="graphic"><style:graphic-properties draw:fill="gradient" draw:fill-gradient-name="{name}" draw:stroke="solid"/></style:style>"##
    ));
    let bytes = drawing.page(&rect_on("gr3", "A", (2.0, 2.0, 4.0, 2.0), "")).bytes();
    let dir = Dir::new();
    let mut s = blank_session();
    run(&mut s, "file.open", json!({ "path": dir.write("a.odg", &bytes) }));
    run(&mut s, "shape.move", json!({ "ids": [1], "dx": 0.5, "dy": 0.25 }));
    let saved = check::seams::with_tamper(
        |doc| doc.ext.make_mut().odf.definitions.retain(|d| d.family != DefFamily::Gradient),
        || run(&mut s, "file.save", json!({})),
    );
    assert_eq!(named(&saved), vec!["gradients".to_owned()], "{}", saved["checked"]);
}

/// A drawing of another program whose master page holds a line and names its page layout `PM0`, with a custom shape whose handle is of the older form: saved as a new
/// `.odg`, which names its layouts anew and states the handle in the form of ODF 1.4 too, the check finds no difference.
#[test]
fn the_check_of_a_save_finds_no_difference_in_a_layout_named_anew_and_a_handle_stated_in_two_forms() {
    let dir = Dir::new();
    let mut s = blank_session();
    run(&mut s, "file.open", json!({ "path": dir.write("a.fodg", &foreign_flat()) }));
    let saved = run(&mut s, "file.save_as", json!({ "path": dir.path("b.odg") }));
    assert_eq!(named(&saved), Vec::<String>::new(), "{}", saved["checked"]);
}

/// Beside the two differences the check does not name: a layout the page lost and a handle that is not in the file are each told.
#[test]
fn a_layout_or_a_handle_that_is_lost_is_told() {
    type Plant = fn(&mut Document);
    let plants: [(&str, Plant, &str); 2] = [
        ("the layout", |doc| each_page(doc, |page| page.ext.make_mut().odf.layout = None), "masters"),
        ("the handle", |doc| each_page(doc, drop_handles), "kept-data"),
    ];
    for (what, plant, class) in plants {
        let dir = Dir::new();
        let mut s = blank_session();
        run(&mut s, "file.open", json!({ "path": dir.write("a.fodg", &foreign_flat()) }));
        let saved = check::seams::with_tamper(plant, || run(&mut s, "file.save_as", json!({ "path": dir.path("b.odg") })));
        assert_eq!(named(&saved), vec![class.to_owned()], "{what}: {}", saved["checked"]);
    }
}

/// A property of a page layout that no cell reads is in a flat drawing's own file after a save into it: a file read back without it is told.
#[test]
fn a_property_of_a_page_layout_that_is_lost_is_told() {
    let dir = Dir::new();
    let mut s = blank_session();
    let held = "style:footnote-max-height=\"0cm\" fo:margin-top=\"1cm\"";
    let flat = String::from_utf8(foreign_flat()).unwrap().replace("fo:margin-top=\"1cm\"", held);
    run(&mut s, "file.open", json!({ "path": dir.write("a.fodg", flat.as_bytes()) }));
    run(&mut s, "shape.move", json!({ "ids": [1], "dx": 0.5, "dy": 0.25 }));
    let lose = |doc: &mut Document| each_page(doc, |page| page.ext.make_mut().odf.layout_props = RawAttrs::new());
    let saved = check::seams::with_tamper(lose, || run(&mut s, "file.save", json!({})));
    assert_eq!(named(&saved), vec!["masters".to_owned()], "{}", saved["checked"]);
}

/// `change` made to every page of `doc`.
fn each_page(doc: &mut Document, change: fn(&mut Page)) {
    for at in 0..doc.pages.len() {
        if let Some(page) = doc.pages.get_mut(at) {
            change(Arc::make_mut(page));
        }
    }
}

/// Every `draw:handle` of the custom shapes of `page` taken out of the markup they keep.
fn drop_handles(page: &mut Page) {
    for at in 0..page.shapes.len() {
        let Some(shape) = page.shapes.get_mut(at) else { continue };
        let shape = Arc::make_mut(shape);
        if shape.ext.is_empty() {
            continue;
        }
        for placed in shape.ext.make_mut().odf.kept.kept.nodes_mut() {
            if let RawNode::Element(element) = &mut placed.node {
                element.children.retain(|child| !matches!(child, RawNode::Element(handle) if handle.name.ends_with(":handle")));
            }
        }
    }
}

/// The drawing of [`the_check_of_a_save_finds_no_difference_in_a_layout_named_anew_and_a_handle_stated_in_two_forms`], as one flat document.
fn foreign_flat() -> Vec<u8> {
    let handled = r#"<draw:custom-shape draw:style-name="gr1" draw:layer="layout" draw:name="H" svg:width="3cm" svg:height="2cm" svg:x="2cm" svg:y="2cm"><text:p/><draw:enhanced-geometry svg:viewBox="0 0 21600 21600" draw:type="non-primitive" draw:modifiers="5400" draw:enhanced-path="M $0 0 L 21600 0 21600 21600 0 21600 Z N"><draw:handle draw:handle-position="$0 top" draw:handle-range-x-minimum="0" draw:handle-range-x-maximum="10800"/></draw:enhanced-geometry></draw:custom-shape>"#;
    let flat = String::from_utf8(Drawing::new().page(handled).flat_bytes()).unwrap();
    let master = r#"<style:master-page style:name="Default" style:page-layout-name="PM0"><draw:line draw:style-name="gr1" draw:layer="backgroundobjects" svg:x1="1cm" svg:y1="1cm" svg:x2="5cm" svg:y2="1cm"><text:p/></draw:line></style:master-page>"#;
    flat.replace("PM1", "PM0").replace(r#"<style:master-page style:name="Default" style:page-layout-name="PM0"/>"#, master).into_bytes()
}

/// A copy of a shape with a shadow is saved whole, and the save counts no difference: the two styles hold the same attributes in another order.
#[test]
fn a_copy_of_a_shape_with_a_shadow_is_saved_with_no_difference_counted() {
    let dir = Dir::new();
    let mut s = blank_session();
    let id = drawn(&mut s, "rectangle", &[[1.0, 1.0], [3.0, 2.0]]);
    run(&mut s, "shape.shadow", json!({ "ids": [id], "preset": "bottom_right" }));
    let (_, mut file) = trip(&mut s, &dir, "a.odg");
    run(&mut file, "shape.duplicate", json!({ "ids": [id] }));
    let saved = run(&mut file, "file.save", json!({}));
    assert_eq!(named(&saved), Vec::<String>::new(), "{}", saved["checked"]);
}

/// A rounded rectangle and a callout of another program, flipped, kept as `.diacraft` and saved as `.odg`, which spells a flip otherwise: the check finds no difference.
#[test]
fn the_check_of_a_save_finds_no_difference_in_a_flip_that_the_file_spells_otherwise() {
    for axis in ["horizontal", "vertical"] {
        let dir = Dir::new();
        let mut s = flipped_and_kept(&dir, axis);
        let (saved, _) = trip(&mut s, &dir, "c.odg");
        assert_eq!(named(&saved), Vec::<String>::new(), "{axis}: {}", saved["checked"]);
    }
}

/// Beside that: a path that lost the corners and a callout point that is elsewhere are each told.
#[test]
fn a_flipped_outline_or_callout_point_that_is_not_the_drawings_is_told() {
    type Plant = fn(&mut Document);
    let plants: [(&str, Plant, &str); 2] = [
        ("the path", |doc| each_page(doc, |page| edit_kept(page, |kept| set_path(kept, "M 0 0 L 21600 0 21600 21600 0 21600 Z N"))), "geometry"),
        ("the point", |doc| each_page(doc, |page| edit_kept(page, |kept| set_point(kept, "0cm"))), "kept-data"),
    ];
    for (what, plant, class) in plants {
        let dir = Dir::new();
        let mut s = flipped_and_kept(&dir, "horizontal");
        let (saved, _) = check::seams::with_tamper(plant, || trip(&mut s, &dir, "c.odg"));
        assert_eq!(named(&saved), vec![class.to_owned()], "{what}: {}", saved["checked"]);
    }
}

/// A rounded rectangle and a callout of an `.odg`, both flipped across `axis`, saved as `b.diacraft` in `dir` and opened again.
fn flipped_and_kept(dir: &Dir, axis: &str) -> Session {
    let shapes = concat!(
        r#"<draw:rect draw:style-name="gr1" draw:name="A" draw:corner-radius="0.4cm" svg:x="2cm" svg:y="3cm" svg:width="6cm" svg:height="3cm"><text:p/></draw:rect>"#,
        r#"<draw:caption draw:style-name="gr1" draw:name="B" svg:x="10cm" svg:y="3cm" svg:width="6cm" svg:height="3cm" draw:caption-point-x="-1cm" draw:caption-point-y="4cm"><text:p/></draw:caption>"#
    );
    let mut s = blank_session();
    run(&mut s, "file.open", json!({ "path": dir.write("a.odg", &Drawing::new().page(shapes).bytes()) }));
    run(&mut s, "shape.flip", json!({ "ids": [1, 2], "axis": axis }));
    trip(&mut s, dir, "b.diacraft").1
}

/// `change` made to the markup each shape of `page` keeps.
fn edit_kept(page: &mut Page, change: impl Fn(&mut diacraft_doc::Kept)) {
    for at in 0..page.shapes.len() {
        let Some(shape) = page.shapes.get_mut(at) else { continue };
        let shape = Arc::make_mut(shape);
        if !shape.ext.is_empty() {
            change(&mut shape.ext.make_mut().odf.kept);
        }
    }
}

/// The path of the custom shapes' geometry set to `path`.
fn set_path(kept: &mut diacraft_doc::Kept, path: &str) {
    for placed in kept.kept.nodes_mut() {
        if let RawNode::Element(element) = &mut placed.node
            && &*element.name == "draw:enhanced-geometry"
        {
            element.attrs = with_value(&element.attrs, "draw:enhanced-path", path);
        }
    }
}

/// A callout's `draw:caption-point-x` set to `value`.
fn set_point(kept: &mut diacraft_doc::Kept, value: &str) {
    if kept.raw.get("draw:caption-point-x").is_some() {
        kept.raw = with_value(&kept.raw, "draw:caption-point-x", value);
    }
}

/// `attrs` with the attribute `name` holding `value`.
fn with_value(attrs: &RawAttrs, name: &str, value: &str) -> RawAttrs {
    RawAttrs::from_pairs(attrs.iter().map(|(n, v)| (n, if n == name { value } else { v })))
}

/// `s` saved as `name` in `dir`, and the file opened in a session of its own: the answer of the save, and that session.
fn trip(s: &mut Session, dir: &Dir, name: &str) -> (Value, Session) {
    let saved = run(s, "file.save_as", json!({ "path": dir.path(name) }));
    (saved, opened(&dir.path(name)))
}

/// A shape drawn with `tool` through `points` (inches) on page 1.
fn drawn(s: &mut Session, tool: &str, points: &[[f64; 2]]) -> u64 {
    run(s, "shape.draw", json!({ "page": 1, "tool": tool, "points": points }))["id"].as_u64().unwrap()
}
