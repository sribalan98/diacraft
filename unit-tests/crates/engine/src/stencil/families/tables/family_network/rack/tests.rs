//! The rack: the measured drops on the two Rack Diagram pages and on a blank page, the equipment seated on the
//! rails by its lower corners and moving with the rack, a page of another scale, and Hide U sizes.

use diacraft_doc::{CellAddr, RowKey};
use serde_json::json;

use super::super::tests::{MM, direct, drawing, drop_at, number, page, paper_size, run, user};
use crate::Session;
use crate::stencil::meta::Units;

/// A session on the first page of the Rack Diagram template in `units` (TN9: metric at 1:20, US at 1:12).
fn rack_diagram(units: Units) -> Session {
    let spec = crate::template::registered().iter().find(|t| t.id == "rack_diagram").expect("the Rack Diagram template");
    let doc = crate::template::document("test", spec, spec.start(units)).unwrap();
    Session::with_test_document(doc).unwrap()
}

fn prop(s: &Session, id: u32, row: &str) -> f64 {
    number(s, id, &CellAddr::in_row("Property", None, RowKey::name(row), "Value")).unwrap_or_else(|| panic!("shape {id} has no Prop.{row}"))
}

#[test]
fn sc_v7_server_drops_at_eight_units_on_each_rack_diagram() {
    // Metric 1:20: 482.6 x 355.6 mm of drawing, 24.13 x 17.78 mm on paper.
    let mut s = rack_diagram(Units::Metric);
    let id = drop_at(&mut s, "rack-equipment", "rack-equipment.server", 100.0, 100.0);
    assert_eq!(prop(&s, id, "UCount"), 8.0);
    assert!((direct(&s, id, "Width") * MM - 482.6).abs() < 0.01, "drawing width {} mm", direct(&s, id, "Width") * MM);
    assert!((direct(&s, id, "Height") * MM - 355.6).abs() < 0.01, "drawing height {} mm", direct(&s, id, "Height") * MM);
    let (w, h) = paper_size(&mut s, id);
    assert!((w * MM - 24.13).abs() < 0.01 && (h * MM - 17.78).abs() < 0.01, "paper {} x {} mm", w * MM, h * MM);
    assert!((prop(&s, id, "Height") * MM - 355.6).abs() < 0.01, "the Height row is the real height");
    // US 1:12: 19 x 14 in of drawing, about 1.58333 x 1.16667 in on paper.
    let mut s = rack_diagram(Units::Us);
    let id = drop_at(&mut s, "rack-equipment", "rack-equipment.server", 40.0, 40.0);
    assert_eq!(prop(&s, id, "UCount"), 8.0);
    assert!((direct(&s, id, "Width") - 19.0).abs() < 1e-6 && (direct(&s, id, "Height") - 14.0).abs() < 1e-6);
    let (w, h) = paper_size(&mut s, id);
    assert!((w - 19.0 / 12.0).abs() < 1e-4 && (h - 14.0 / 12.0).abs() < 1e-4, "paper {w} x {h} in");
}

#[test]
fn sc_v8_rack_drops_at_forty_two_units_on_each_rack_diagram() {
    let mut s = rack_diagram(Units::Metric);
    let id = drop_at(&mut s, "rack-equipment", "rack-equipment.rack", 100.0, 100.0);
    assert_eq!(prop(&s, id, "UCount"), 42.0);
    assert!((direct(&s, id, "Height") * MM - 1981.9).abs() < 0.01, "outside height {} mm", direct(&s, id, "Height") * MM);
    assert!((direct(&s, id, "Width") * MM - 533.4).abs() < 0.01);
    let (_, h) = paper_size(&mut s, id);
    assert!((h * MM - 99.095).abs() < 0.01, "paper height {} mm", h * MM);
    let mut s = rack_diagram(Units::Us);
    let id = drop_at(&mut s, "rack-equipment", "rack-equipment.rack", 40.0, 40.0);
    assert_eq!(prop(&s, id, "UCount"), 42.0);
    assert!((direct(&s, id, "Height") - 78.0).abs() < 1e-6, "outside height {} in", direct(&s, id, "Height"));
    assert!((direct(&s, id, "Width") - 21.0).abs() < 1e-6);
    let (_, h) = paper_size(&mut s, id);
    assert!((h - 6.5).abs() < 1e-4, "paper height {h} in");
    // Both pages read the same 482.6 mm between the holes.
    assert!((user(&s, id, "HoleWidthSpacing").unwrap() - 19.0).abs() < 1e-6);
}

#[test]
fn sc_v4_and_re_v1_a_blank_page_keeps_the_paper_size_one_unit_high() {
    let mut s = drawing("metric");
    let server = drop_at(&mut s, "rack-equipment", "rack-equipment.server", 4.0, 4.0);
    assert_eq!(prop(&s, server, "UCount"), 1.0);
    assert!((direct(&s, server, "Width") * MM - 24.13).abs() < 0.01, "{}", direct(&s, server, "Width") * MM);
    assert!((direct(&s, server, "Height") * MM - 2.2225).abs() < 0.001, "{}", direct(&s, server, "Height") * MM);
    assert!((user(&s, server, "OneUHeight").unwrap() * MM - 2.2225).abs() < 0.001);
    assert!((prop(&s, server, "Height") * MM - 44.45).abs() < 0.01, "the real height of one unit");
    let rack = drop_at(&mut s, "rack-equipment", "rack-equipment.rack", 2.0, 2.0);
    let (w, h) = paper_size(&mut s, rack);
    assert!((w * MM - 26.67).abs() < 0.01 && (h * MM - 7.97).abs() < 0.01, "{} x {} mm", w * MM, h * MM);
    assert!((prop(&s, rack, "Height") * MM - 159.45).abs() < 0.01);
    let raid = drop_at(&mut s, "rack-equipment", "rack-equipment.raid-array", 6.0, 6.0);
    assert_eq!(prop(&s, raid, "UCount"), 3.0);
    assert!((direct(&s, raid, "Height") * MM - 3.0 * 2.2225).abs() < 0.001);
}

#[test]
fn a_page_of_another_scale_follows_the_drop_rule() {
    // 1:200 is beyond the range of eight of 1:20: the paper size is kept (drop-scale R3), at the blank page's unit count.
    let mut s = drawing("metric");
    let page = page(&s);
    run(&mut s, "page.scale", json!({"page": page, "paper": 1.0, "paper_unit": "mm", "drawing": 200.0, "drawing_unit": "mm"}));
    let id = drop_at(&mut s, "rack-equipment", "rack-equipment.switch", 40.0, 40.0);
    let (w, _) = paper_size(&mut s, id);
    assert!((w * MM - 24.13).abs() < 0.01, "paper width {} mm", w * MM);
    assert_eq!(prop(&s, id, "UCount"), 1.0);
    // 1:50 is within it: the drawing size is kept, at the Rack Diagram's count.
    let mut s = drawing("metric");
    let page = super::super::tests::page(&s);
    run(&mut s, "page.scale", json!({"page": page, "paper": 1.0, "paper_unit": "mm", "drawing": 50.0, "drawing_unit": "mm"}));
    let id = drop_at(&mut s, "rack-equipment", "rack-equipment.switch", 40.0, 40.0);
    assert!((direct(&s, id, "Width") * MM - 482.6).abs() < 0.01, "drawing width {} mm", direct(&s, id, "Width") * MM);
    assert_eq!(prop(&s, id, "UCount"), 2.0);
}

#[test]
fn the_rack_holds_102_points_two_on_each_level_and_the_levels_past_its_units_at_its_top() {
    let mut s = rack_diagram(Units::Metric);
    let page = page(&s);
    let id = drop_at(&mut s, "rack-equipment", "rack-equipment.rack", 100.0, 100.0);
    let points = crate::draw::connection_points(s.document().unwrap(), page, id);
    assert_eq!(points.len(), 102);
    let base = points[0].y;
    let one_u = points[2].y - points[0].y;
    assert!((one_u * MM - 44.45).abs() < 0.01, "a unit apart: {} mm", one_u * MM);
    assert!((points[1].x - points[0].x - 19.0).abs() < 1e-6, "the rails 19 inches apart");
    assert!((points[84].y - base - 42.0 * one_u).abs() < 1e-6, "level 42 at the top of the 42nd unit");
    assert!((points[101].y - points[84].y).abs() < 1e-9, "the levels past the count at the top");
}

#[test]
fn a_server_dropped_onto_a_rack_glues_at_both_lower_corners_and_moves_with_it() {
    let mut s = rack_diagram(Units::Metric);
    let page = page(&s);
    let rack = drop_at(&mut s, "rack-equipment", "rack-equipment.rack", 100.0, 100.0);
    let server = drop_at(&mut s, "rack-equipment", "rack-equipment.server", 150.0, 60.0);
    // The 11th level: the base of unit 11, a pair of points on the rails.
    for (end, point) in [("begin", 20), ("end", 21)] {
        let answer = run(&mut s, "connector.reconnect", json!({"id": server, "end": end, "target": {"id": rack, "point": point}, "page": page}));
        assert_eq!(answer[end]["id"], rack, "{end}: {answer}");
    }
    let points = crate::draw::connection_points(s.document().unwrap(), page, rack);
    let begin = (direct(&s, server, "BeginX"), direct(&s, server, "BeginY"));
    let end = (direct(&s, server, "EndX"), direct(&s, server, "EndY"));
    assert!((begin.0 - points[20].x).abs() < 1e-6 && (begin.1 - points[20].y).abs() < 1e-6, "{begin:?}");
    assert!((end.0 - points[21].x).abs() < 1e-6 && (end.1 - points[21].y).abs() < 1e-6, "{end:?}");
    // The panel stands on its ends: its lower corners are the ends.
    assert_eq!(direct(&s, server, "LocPinY"), 0.0);
    let pin = (direct(&s, rack, "PinX"), direct(&s, rack, "PinY"));
    run(&mut s, "shape.move", json!({"ids": [rack], "dx": 1.0, "dy": 0.5, "page": page}));
    let shift = (direct(&s, rack, "PinX") - pin.0, direct(&s, rack, "PinY") - pin.1);
    assert!(shift.0 > 0.0 && shift.1 > 0.0, "the rack moved: {shift:?}");
    let moved = (direct(&s, server, "BeginX"), direct(&s, server, "BeginY"));
    assert!(
        (moved.0 - begin.0 - shift.0).abs() < 1e-6 && (moved.1 - begin.1 - shift.1).abs() < 1e-6,
        "{begin:?} to {moved:?}, the rack by {shift:?}"
    );
}

#[test]
fn hide_u_sizes_turns_the_unit_scale_off_in_one_undo_step() {
    let mut s = drawing("metric");
    let page = page(&s);
    for master in ["rack-equipment.rack", "rack-equipment.switch"] {
        let id = drop_at(&mut s, "rack-equipment", master, 4.0, 4.0);
        assert_eq!(user(&s, id, "ShowU"), Some(1.0), "{master}");
        let items = run(&mut s, "shape.actions", json!({"id": id, "page": page}));
        let labels: Vec<&str> = items["items"].as_array().unwrap().iter().map(|i| i["label"].as_str().unwrap()).collect();
        assert_eq!(labels, ["Hide U sizes", "Properties"], "{master}");
        let before = s.history().map_or(0, |h| h.undo_len());
        run(&mut s, "shape.run_action", json!({"id": id, "row": "ShowU", "page": page}));
        assert_eq!(user(&s, id, "ShowU"), Some(0.0), "{master}");
        assert_eq!(s.history().map_or(0, |h| h.undo_len()), before + 1, "{master}");
        run(&mut s, "edit.undo", json!({}));
        assert_eq!(user(&s, id, "ShowU"), Some(1.0), "{master}");
    }
}

#[test]
fn the_label_of_a_piece_of_equipment_stands_beside_its_panel_and_starts_at_its_left() {
    let mut s = drawing("metric");
    let spec = crate::stencil::builtin_stencil("rack-equipment").unwrap();
    for master in spec.masters().iter().filter(|m| m.is_fixed_1d() && !m.id.contains("dimension")) {
        let id = drop_at(&mut s, "rack-equipment", master.id, 4.0, 4.0);
        let start = direct(&s, id, "TxtPinX") - direct(&s, id, "TxtLocPinX");
        assert!(start >= direct(&s, id, "Width") - 1e-9, "{}: the block starts past the panel's right end: {start}", master.id);
        assert_eq!(direct(&s, id, "TxtLocPinX"), 0.0, "{}: its words start at its left", master.id);
    }
}
