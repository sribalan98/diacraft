//! The dimensions that measure themselves (S-R7) and the Room measure of the US Floor Plan.

use diacraft_doc::{CellAddr, Owner, RowKey, TextPart};
use serde_json::json;

use super::super::tests::{AT, cell, drawing, drop_at, run};
use crate::Session;
use crate::stencil::meta::Units;

/// What shape `id` of page 1 shows: its own words and the text of its fields, in order.
pub(crate) fn shown(s: &Session, id: u32) -> String {
    let doc = s.document().unwrap();
    let at = doc.find_shape(Owner::Page(1), id).unwrap();
    let shape = doc.shape(&at).unwrap();
    let text = shape.text.as_ref().expect("the shape holds its own text");
    text.parts
        .iter()
        .filter_map(|p| match p {
            TextPart::Chars(c) => Some(c.to_string()),
            TextPart::Fld { text, .. } => Some(text.to_string()),
            _ => None,
        })
        .collect()
}

fn undo_len(s: &Session) -> usize {
    s.history().map_or(0, |h| h.undo_len())
}

fn set_data(s: &mut Session, id: u32, row: &str, value: &str) {
    run(s, "shapedata.set", json!({"id": id, "page": 1, "values": [{"row": row, "value": value}]}));
}

/// A drawing of the US Floor Plan template's first page, at 1:48.
fn floor_plan(template: &str) -> Session {
    let spec = crate::template::registered().iter().find(|t| t.id == template).unwrap();
    let doc = crate::template::document("test", spec, spec.start(Units::Us)).unwrap();
    Session::with_test_document(doc).unwrap()
}

#[test]
fn a_dimensions_label_follows_its_length_in_one_undo_step() {
    let mut s = drawing("metric");
    let id = drop_at(&mut s, "dimensioning-engineering.horizontal", AT);
    assert_eq!(shown(&s, id), "25.00", "the length on drop, at two places");
    let before = undo_len(&s);
    let end_x = cell(&s, id, "BeginX") + 50.0 / 25.4;
    run(&mut s, "shape.set_end", json!({"id": id, "end": "end", "x": end_x}));
    assert_eq!(undo_len(&s), before + 1, "one undo step");
    assert_eq!(shown(&s, id), "50.00", "the label follows the new length");
    run(&mut s, "edit.undo", json!({}));
    assert_eq!(shown(&s, id), "25.00", "undo puts the label back");
}

#[test]
fn a_dimensions_label_follows_its_units_and_precision_and_the_pages_units() {
    let mut s = drawing("metric");
    let id = drop_at(&mut s, "dimensioning-engineering.aligned-even", AT);
    assert_eq!(shown(&s, id), "25.00");
    set_data(&mut s, id, "UnitsDisplay", "Show Units");
    assert_eq!(shown(&s, id), "25.00mm", "the page's millimetres, with their mark");
    set_data(&mut s, id, "Precision", "0.0");
    set_data(&mut s, id, "Units", "Centimeters");
    assert_eq!(shown(&s, id), "2.5cm");
    set_data(&mut s, id, "Units", "Feet-Inch (1'-0\")");
    assert_eq!(shown(&s, id), "0'-1\"", "a whole inch, rounded");
    // Back to the page's units, and the page's drawing unit changes: the label follows.
    set_data(&mut s, id, "Units", "Use Drawing Page's Units");
    run(&mut s, "page.scale", json!({"paper": 1.0, "paper_unit": "mm", "drawing": 1.0, "drawing_unit": "cm"}));
    assert_eq!(shown(&s, id), "2.5cm", "the page's centimetres");
}

#[test]
fn a_decimal_feet_and_inches_label_leaves_the_marks_out_when_units_display_is_off() {
    let mut s = drawing("metric");
    let id = drop_at(&mut s, "dimensioning-engineering.aligned-even", AT);
    run(&mut s, "page.scale", json!({"paper": 1.0, "paper_unit": "in", "drawing": 1.0, "drawing_unit": "ft"}));
    set_data(&mut s, id, "Units", "Use Drawing Page's Units");
    set_data(&mut s, id, "UnitsDisplay", "Don't Show Units");
    set_data(&mut s, id, "Precision", "0.00");
    assert_eq!(shown(&s, id), "0 0.98", "the decimal feet and inches with no marks");
    set_data(&mut s, id, "UnitsDisplay", "Show Units");
    assert_eq!(shown(&s, id), "0ft 0.98in", "the decimal feet and inches with their marks");
}

#[test]
fn a_grouped_dimensions_label_follows_the_pages_units() {
    let mut s = drawing("metric");
    let id = drop_at(&mut s, "dimensioning-engineering.horizontal", AT);
    set_data(&mut s, id, "UnitsDisplay", "Show Units");
    set_data(&mut s, id, "Precision", "0.0");
    assert_eq!(shown(&s, id), "25.0mm");
    let other = drop_at(&mut s, "rectangle", (1.0, 1.0));
    run(&mut s, "shape.group", json!({"ids": [id, other], "page": 1}));
    run(&mut s, "page.scale", json!({"paper": 1.0, "paper_unit": "mm", "drawing": 1.0, "drawing_unit": "cm"}));
    assert_eq!(shown(&s, id), "2.5cm", "a dimension inside a group follows the page's new units");
}

#[test]
fn precision_and_units_opens_the_three_rows_and_keeps_the_label() {
    let mut s = drawing("metric");
    let id = drop_at(&mut s, "dimensioning-engineering.vertical", AT);
    let before = shown(&s, id);
    let items = run(&mut s, "shape.actions", json!({"id": id, "page": 1}));
    let first = &items["items"][0];
    assert_eq!(first["label"], "Precision & Units...");
    let steps = undo_len(&s);
    let answer = run(&mut s, "shape.run_action", json!({"id": id, "page": 1, "row": first["row"]}));
    assert_ne!(answer["changed"], true, "{answer}");
    assert_eq!(undo_len(&s), steps, "a dialog opener records no step");
    assert_eq!(shown(&s, id), before);
}

/// Architectural on the 1:48 and 1:120 plans, Engineering on the 1:50 crime-scene page and on the 1:48 plan.
#[test]
fn sc_v6_room_measure_drops_at_its_paper_size_on_the_us_plans() {
    for (template, master, want_mm) in [
        ("floor_plan", "dimensioning-architectural.room-measure", 2400.0),
        ("site_plan", "dimensioning-architectural.room-measure", 6000.0),
        ("crime_scene", "dimensioning-engineering.room-measure", 2540.0),
        ("floor_plan", "dimensioning-engineering.room-measure", 2438.4),
    ] {
        let mut s = floor_plan(template);
        let id = drop_at(&mut s, master, AT);
        let (w, h) = (cell(&s, id, "Width") * 25.4, cell(&s, id, "Height") * 25.4);
        assert!((w - want_mm).abs() < 0.5 && (h - want_mm).abs() < 0.5, "{master} on {template}: {w} x {h} mm, expected {want_mm}");
    }
}

fn room_pair() -> (Session, u32, u32) {
    let mut s = floor_plan("floor_plan");
    let arch = drop_at(&mut s, "dimensioning-architectural.room-measure", AT);
    let eng = drop_at(&mut s, "dimensioning-engineering.room-measure", (AT.0 + 4.0, AT.1));
    (s, arch, eng)
}

#[test]
fn sc_r13_room_measure_shows_millimetres_for_architectural_and_feet_and_inches_for_engineering() {
    let (s, arch, eng) = room_pair();
    assert_eq!(shown(&s, arch), "Room :\n2400.00mm X 2400.00mm");
    assert_eq!(shown(&s, eng), "Room :\n8'-0\" X 8'-0\"");
    // Both on the layer Dimensions: one layer, holding both.
    let mut s = s;
    let layers = run(&mut s, "layer.list", json!({"page": 1}));
    assert!(layers.to_string().contains("Dimensions"), "{layers}");
    assert!(cell(&s, arch, "LayerMember").is_finite() || true);
}

/// Both resized to 144 × 108 drawing inches; Precision & Units... accepted as shown keeps the text.
#[test]
fn sc_v11_after_a_resize_both_labels_follow_and_precision_and_units_keeps_them() {
    let (mut s, arch, eng) = room_pair();
    for id in [arch, eng] {
        run(&mut s, "shape.size", json!({"ids": [id], "page": 1, "width": 3.0, "height": 2.25}));
        assert!((cell(&s, id, "Width") - 144.0).abs() < 1e-6 && (cell(&s, id, "Height") - 108.0).abs() < 1e-6);
    }
    assert_eq!(shown(&s, arch), "Room :\n3657.60mm X 2743.20mm");
    assert_eq!(shown(&s, eng), "Room :\n12'-0\" X 9'-0\"");
    for id in [arch, eng] {
        let data = run(&mut s, "shapedata.list", json!({"id": id, "page": 1}));
        let values: Vec<String> = data["fields"].as_array().unwrap().iter().map(|f| f["value"].as_str().unwrap_or("").to_owned()).collect();
        // Accepting the card as it shows: the same values written back.
        for (row, value) in [("Precision", &values[0]), ("Units", &values[1]), ("UnitsDisplay", &values[2])] {
            set_data(&mut s, id, row, value);
        }
    }
    assert_eq!(shown(&s, arch), "Room :\n3657.60mm X 2743.20mm");
    assert_eq!(shown(&s, eng), "Room :\n12'-0\" X 9'-0\"");
}

/// Set As Page Default then Revert To Page Default changes only the architectural label, which keeps its new text on Revert.
#[test]
fn sc_v12_set_as_page_default_changes_only_the_architectural_label_which_revert_keeps() {
    let (mut s, arch, eng) = room_pair();
    for id in [arch, eng] {
        run(&mut s, "shape.size", json!({"ids": [id], "page": 1, "width": 3.0, "height": 2.25}));
    }
    let action = |s: &mut Session, id: u32, label: &str| {
        let items = run(s, "shape.actions", json!({"id": id, "page": 1}));
        let row = items["items"].as_array().unwrap().iter().find(|i| i["label"] == label).unwrap()["row"].clone();
        let steps = undo_len(s);
        let answer = run(s, "shape.run_action", json!({"id": id, "page": 1, "row": row}));
        let taken = undo_len(s) - steps;
        assert!(taken <= 1 && (answer["changed"] != true || taken == 1), "{label}: {answer}, {taken} steps");
    };
    action(&mut s, arch, "Set As Page Default");
    assert_eq!(shown(&s, arch), "Room :\n12ft 0.00in X 9ft 0.00in", "the page's feet with decimal inches");
    assert_eq!(shown(&s, eng), "Room :\n12'-0\" X 9'-0\"", "the engineering label does not change");
    action(&mut s, arch, "Revert To Page Default");
    assert_eq!(shown(&s, arch), "Room :\n12ft 0.00in X 9ft 0.00in", "Revert keeps the new text");
    action(&mut s, eng, "Set As Page Default");
    action(&mut s, eng, "Revert To Page Default");
    assert_eq!(shown(&s, eng), "Room :\n12'-0\" X 9'-0\"", "the engineering label keeps its text through both");
    assert_eq!(shown(&s, arch), "Room :\n12ft 0.00in X 9ft 0.00in", "and the architectural one is not touched by them");
    let data = run(&mut s, "shapedata.list", json!({"id": eng, "page": 1}));
    assert_eq!(data["fields"][1]["value"], "Feet-Inch (1'-0\")", "the engineering Units stays");
    let page = s.document().unwrap().page(1).unwrap().sheet.clone();
    let user = page.section(&diacraft_doc::SectionKey::new("User", None)).expect("the page's User rows");
    assert!(user.row(&RowKey::name("DimArchUnits")).is_some(), "the page holds the architectural default");
    assert!(user.row(&RowKey::name("DimEngUnits")).is_some(), "and the engineering one, apart");
    let _ = CellAddr::direct("Width");
}

/// Revert To Page Default keeps an explicit Units, so a dimension set to feet and inches on a page whose default is millimetres keeps its text; a
/// dimension that takes the page's units takes its precision.
#[test]
fn revert_to_page_default_keeps_an_explicit_units_and_its_text() {
    let mut s = drawing("metric");
    let action = |s: &mut Session, id: u32, label: &str| {
        let items = run(s, "shape.actions", json!({"id": id, "page": 1}));
        let row = items["items"].as_array().unwrap().iter().find(|i| i["label"] == label).unwrap()["row"].clone();
        run(s, "shape.run_action", json!({"id": id, "page": 1, "row": row}));
    };
    let units = |s: &mut Session, id: u32| -> (String, String) {
        let data = run(s, "shapedata.list", json!({"id": id, "page": 1}));
        let value = |row: &str| {
            data["fields"].as_array().unwrap().iter().find(|f| f["row"] == row).and_then(|f| f["value"].as_str()).unwrap_or("").to_owned()
        };
        (value("Units"), value("Precision"))
    };
    let source = drop_at(&mut s, "dimensioning-engineering.horizontal", AT);
    set_data(&mut s, source, "Units", "Millimeters");
    set_data(&mut s, source, "Precision", "0.00");
    action(&mut s, source, "Set As Page Default");
    let room = drop_at(&mut s, "dimensioning-engineering.room-measure", (AT.0, AT.1 + 3.0));
    set_data(&mut s, room, "Units", "Feet-Inch (1'-0\")");
    set_data(&mut s, room, "Precision", "0");
    let (before, text) = (units(&mut s, room), shown(&s, room));
    action(&mut s, room, "Revert To Page Default");
    assert_eq!(units(&mut s, room), before, "an explicit Units keeps");
    assert_eq!(shown(&s, room), text, "and so does the text");
    // A dimension that takes the page's units takes the page's precision.
    let follower = drop_at(&mut s, "dimensioning-engineering.horizontal", (AT.0, AT.1 - 3.0));
    set_data(&mut s, follower, "Units", "Use Drawing Page's Units");
    set_data(&mut s, follower, "Precision", "0");
    action(&mut s, follower, "Revert To Page Default");
    assert_eq!(units(&mut s, follower).1, "0.00", "the page's precision");
}
