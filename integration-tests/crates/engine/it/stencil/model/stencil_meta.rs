//! What a built-in master carries besides its figure, through the public commands. The Basic Flowchart's Decision is the one worked example:
//! a US and a metric size on drop, four connection points at the middles of its sides, seven typed Shape Data rows with
//! the specified Status choices, and three shortcut-menu rows, of which Properties shows and runs and the two resize rows are hidden on a fresh drop.
//! Every drawing here is built by DiaCraft or written by hand.
#![deny(clippy::cast_possible_truncation, clippy::cast_sign_loss, clippy::cast_precision_loss)]

use diacraft_testkit::package::{MasterSpec, PageSpec, VsdxBuilder, shape};
use serde_json::{Value, json};

use crate::stencil::store::stencil_open::{Dir, box_cells};
use crate::{blank_session, check_session, run, snapshot};
use diacraft_engine::Session;
// The helpers marked `pub(crate)` below are also what `stencil_pattern` walks the same master with.

/// The two sizes of a master (M5), in inches: 1 by 0.75 inches for the US file, and 25 by 15 millimetres for the metric one. Neither is the other rounded.
pub(crate) const US: (f64, f64) = (1.0, 0.75);
pub(crate) const METRIC: (f64, f64) = (25.0 / 25.4, 15.0 / 25.4);

/// The Shape Data rows of a master (M10) in order: the row name, the label, the number of the type and the format.
pub(crate) const ROWS: [(&str, &str, i64, &str); 7] = [
    ("Cost", "Cost", 7, ""),
    ("ProcessNumber", "Process Number", 2, ""),
    ("Owner", "Owner", 0, ""),
    ("Function", "Function", 0, ""),
    ("StartDate", "Start Date", 5, ""),
    ("EndDate", "End Date", 5, ""),
    ("Status", "Status", 4, ";Not Started;In Progress;Completed;Deferred;Waiting on Input"),
];

pub(crate) const STATUS_ITEMS: [&str; 5] = ["Not Started", "In Progress", "Completed", "Deferred", "Waiting on Input"];

// ------------------------------------------------------------------------------------------------------------------------- saved and read again

/// A shape of a drawing read again: the place of its page, its `ID` and the size it must have.
type Shown = (u32, u32, (f64, f64));

pub(crate) fn id_of(answer: &Value) -> u32 {
    u32::try_from(answer["id"].as_u64().unwrap()).unwrap()
}

/// Makes page `page` a metric page: 1 mm on paper to 1 mm of the drawing (`page.scale`), which is what says the units of a page.
pub(crate) fn make_metric(s: &mut Session, page: u32) {
    run(s, "page.scale", json!({"page": page, "paper": 1, "paper_unit": "mm", "drawing": 1, "drawing_unit": "mm"}));
}

pub(crate) fn drop_decision(s: &mut Session, page: u32, x: f64, y: f64) -> (u32, Value) {
    let answer = run(s, "shape.drop", json!({"master": "decision", "page": page, "x": x, "y": y}));
    (id_of(&answer), answer)
}

pub(crate) fn number(v: &Value) -> f64 {
    v.as_f64().or_else(|| v.as_str().and_then(|t| t.parse().ok())).unwrap_or_else(|| panic!("no number in {v}"))
}

/// A cell of shape `id` on page `page`, as `sheet.cell` answers it.
pub(crate) fn cell(s: &mut Session, page: u32, id: u32, name: &str) -> Value {
    run(s, "sheet.cell", json!({"id": id, "page": page, "cell": name}))
}

/// The number of a cell in inches: `sheet.cell` answers it in the unit the cell shows, which a metric master shows as millimetres.
pub(crate) fn cell_number(s: &mut Session, page: u32, id: u32, name: &str) -> f64 {
    let answer = cell(s, page, id, name);
    let shown = number(&answer["value"]);
    if answer["unit"] == "MM" { shown / 25.4 } else { shown }
}

#[track_caller]
pub(crate) fn assert_size(s: &mut Session, page: u32, id: u32, want: (f64, f64)) {
    let got = (cell_number(s, page, id, "Width"), cell_number(s, page, id, "Height"));
    assert!((got.0 - want.0).abs() < 1e-12 && (got.1 - want.1).abs() < 1e-12, "the shape is {got:?}, and {want:?} is wanted");
}

/// The shape's connection points as shares of its box, sorted.
pub(crate) fn points(s: &mut Session, page: u32, id: u32) -> Vec<(f64, f64)> {
    let (w, h) = (cell_number(s, page, id, "Width"), cell_number(s, page, id, "Height"));
    let mut out: Vec<(f64, f64)> = (1..=4)
        .map(|n| {
            let (x, y) = (cell_number(s, page, id, &format!("Connections.X{n}")), cell_number(s, page, id, &format!("Connections.Y{n}")));
            (x / w, y / h)
        })
        .collect();
    out.sort_by(|a, b| a.partial_cmp(b).unwrap());
    out
}

#[track_caller]
fn assert_sides(s: &mut Session, page: u32, id: u32) {
    let want = [(0.0, 0.5), (0.5, 0.0), (0.5, 1.0), (1.0, 0.5)];
    let got = points(s, page, id);
    assert_eq!(got.len(), 4);
    for ((x, y), (wx, wy)) in got.iter().zip(want) {
        assert!((x - wx).abs() < 1e-8 && (y - wy).abs() < 1e-8, "connection points {got:?}, and the middles of the sides are wanted");
    }
}

pub(crate) fn fields(s: &mut Session, page: u32, id: u32) -> Vec<Value> {
    run(s, "shapedata.list", json!({"id": id, "page": page}))["fields"].as_array().unwrap().clone()
}

pub(crate) fn field<'a>(list: &'a [Value], row: &str) -> &'a Value {
    list.iter().find(|f| f["row"] == row).unwrap_or_else(|| panic!("no row {row} in {list:?}"))
}

#[track_caller]
pub(crate) fn assert_rows(s: &mut Session, page: u32, id: u32) {
    let list = fields(s, page, id);
    let names: Vec<&str> = list.iter().map(|f| f["row"].as_str().unwrap()).collect();
    assert_eq!(names, ROWS.map(|r| r.0), "the seven rows in order");
    for (f, (row, label, code, format)) in list.iter().zip(ROWS) {
        assert_eq!(f["label"], label, "{row}");
        assert_eq!(f["type_code"], code, "{row}");
        assert_eq!(f["format"], format, "{row}");
    }
    assert_eq!(field(&list, "Status")["items"], json!(STATUS_ITEMS));
}

fn menu(s: &mut Session, page: u32, id: u32) -> Vec<Value> {
    run(s, "shape.actions", json!({"id": id, "page": page}))["items"].as_array().unwrap().clone()
}

/// Every item a `shape.actions` answer lists, those of a submenu after the item that opens it.
pub(crate) fn every_item(answer: &Value) -> Vec<Value> {
    let inside = |item: &Value| item["children"].as_array().unwrap().clone();
    answer["items"].as_array().unwrap().iter().flat_map(|item| std::iter::once(item.clone()).chain(inside(item))).collect()
}

fn refusal(s: &mut Session, command: &str, params: Value) -> String {
    let before = snapshot(s);
    let error = s.execute(command, &params).unwrap_err().to_string();
    assert_eq!(snapshot(s), before, "a refusal changes nothing");
    check_session(s).unwrap();
    error
}

// ------------------------------------------------------------------------------------------------------------------------- size by the page's units

#[test]
fn decision_drops_at_one_by_three_quarter_inches_on_a_us_page() {
    let mut s = blank_session();
    let (id, answer) = drop_decision(&mut s, 1, 4.0, 4.0);
    assert_eq!((answer["width"].as_f64().unwrap(), answer["height"].as_f64().unwrap()), US);
    assert_size(&mut s, 1, id, US);
    assert_eq!(cell(&mut s, 1, id, "Width")["unit"], "IN");
    assert_sides(&mut s, 1, id);
}

#[test]
fn decision_drops_at_twenty_five_by_fifteen_millimetres_on_a_metric_page() {
    let mut s = blank_session();
    make_metric(&mut s, 1);
    let (id, answer) = drop_decision(&mut s, 1, 4.0, 4.0);
    let got = (answer["width"].as_f64().unwrap(), answer["height"].as_f64().unwrap());
    assert!((got.0 - METRIC.0).abs() < 1e-12 && (got.1 - METRIC.1).abs() < 1e-12, "{got:?}");
    assert_size(&mut s, 1, id, METRIC);
    assert_eq!(cell(&mut s, 1, id, "Width")["unit"], "MM");
    assert_sides(&mut s, 1, id);
}

#[test]
fn a_drawing_with_a_page_of_each_unit_holds_both_sizes_in_two_masters() {
    let mut s = blank_session();
    run(&mut s, "page.add", json!({}));
    make_metric(&mut s, 2);
    let (us, _) = drop_decision(&mut s, 1, 4.0, 4.0);
    let (metric, _) = drop_decision(&mut s, 2, 4.0, 4.0);
    let (us_again, _) = drop_decision(&mut s, 1, 6.0, 4.0);
    assert_size(&mut s, 1, us, US);
    assert_size(&mut s, 2, metric, METRIC);
    assert_size(&mut s, 1, us_again, US);
    let doc = s.document().unwrap();
    assert_eq!(doc.masters.len(), 2, "one master for each size, and each reused");
    assert_ne!(doc.masters.get(0).unwrap().unique_id, doc.masters.get(1).unwrap().unique_id);
    check_session(&s).unwrap();
}

#[test]
fn the_other_masters_keep_the_size_and_the_cells_they_had() {
    let mut s = blank_session();
    make_metric(&mut s, 1);
    let answer = run(&mut s, "shape.drop", json!({"master": "multiple_documents", "page": 1, "x": 4.0, "y": 4.0}));
    assert_eq!((answer["width"].as_f64().unwrap(), answer["height"].as_f64().unwrap()), (1.5, 1.0));
    assert!(fields(&mut s, 1, id_of(&answer)).is_empty(), "no shape data is invented for another master");
    assert!(menu(&mut s, 1, id_of(&answer)).is_empty(), "nor a menu");
}

#[test]
fn the_list_gives_the_size_a_drop_on_the_page_would_have() {
    let mut s = blank_session();
    run(&mut s, "page.add", json!({}));
    make_metric(&mut s, 2);
    let entry = |s: &mut Session, params: Value| -> Value {
        let list = run(s, "stencil.list", params);
        let flowchart = list["stencils"].as_array().unwrap().iter().find(|st| st["id"] == "flowchart").unwrap().clone();
        flowchart["masters"].as_array().unwrap().iter().find(|m| m["id"] == "decision").unwrap().clone()
    };
    let first = entry(&mut s, json!({}));
    assert_eq!((first["width"].as_f64().unwrap(), first["height"].as_f64().unwrap()), US, "no page named: the first page of the drawing");
    assert_eq!(first["units"], "us");
    let second = entry(&mut s, json!({"page": 2}));
    assert!((second["width"].as_f64().unwrap() - METRIC.0).abs() < 1e-12, "{second}");
    assert_eq!(second["units"], "metric");
    for listed in [&first, &second] {
        assert_eq!(listed["variants"]["us"], json!({"width": US.0, "height": US.1}));
        assert!((listed["variants"]["metric"]["height"].as_f64().unwrap() - METRIC.1).abs() < 1e-12);
        let named = diacraft_engine::stencil::MASTER_NAMES.iter().find(|(id, _)| *id == "decision").unwrap().1;
        assert_eq!(listed["name"], named, "the name of the one table, keyed by the id");
        assert_eq!(listed["connection_points"], 4);
    }
    // With no drawing the sizes are those of the system's measurement region, as a new drawing's page has them.
    let mut empty = Session::isolated();
    let region = match diacraft_engine::template::system_units() {
        diacraft_engine::stencil::Units::Us => "us",
        diacraft_engine::stencil::Units::Metric => "metric",
    };
    assert_eq!(entry(&mut empty, json!({}))["units"], region);
    // A master the catalogue holds nothing for is listed as it was.
    let list = run(&mut s, "stencil.list", json!({}));
    let masters = list["stencils"][1]["masters"].as_array().unwrap();
    let extra = masters.iter().find(|m| m["id"] == "multiple_documents").unwrap();
    assert!(extra.get("units").is_none() && extra.get("variants").is_none(), "{extra}");
    let message = refusal(&mut s, "stencil.list", json!({"page": 99}));
    assert!(message.contains("99"), "{message}");
}

#[test]
fn quick_shapes_and_search_list_the_size_of_the_page_too() {
    let mut s = blank_session();
    make_metric(&mut s, 1);
    let quick = run(&mut s, "stencil.quick", json!({"stencil": "flowchart", "page": 1}));
    let decision = quick["stencils"][0]["masters"].as_array().unwrap().iter().find(|m| m["id"] == "decision").unwrap().clone();
    assert_eq!(decision["units"], "metric", "{decision}");
    let found = run(&mut s, "stencil.search", json!({"text": "decision"}));
    let hit =
        found["results"].as_array().unwrap().iter().flat_map(|g| g["masters"].as_array().unwrap().clone()).find(|m| m["id"] == "decision").unwrap();
    assert_eq!(hit["units"], "metric", "{hit}");
}

#[test]
fn a_drop_beyond_the_range_of_eight_scales_the_variant_of_the_page() {
    let mut s = blank_session();
    run(&mut s, "page.scale", json!({"page": 1, "preset": "metric_1_100"}));
    let (id, answer) = drop_decision(&mut s, 1, 4.0, 4.0);
    let factor = answer["drop_on_page_scale"].as_f64().unwrap();
    assert!((factor - 100.0).abs() < 1e-9);
    // The answer is in paper inches (the variant's own), the cells in drawing units.
    assert!((answer["width"].as_f64().unwrap() - METRIC.0).abs() < 1e-9, "{answer}");
    assert!((cell_number(&mut s, 1, id, "Width") - METRIC.0 * 100.0).abs() < 1e-7);
}

#[test]
fn change_shape_and_autoconnect_use_the_variant_of_the_page() {
    let mut s = blank_session();
    make_metric(&mut s, 1);
    let a = id_of(&run(&mut s, "shape.drop", json!({"master": "process", "page": 1, "x": 3.0, "y": 6.0})));
    let made = run(&mut s, "connector.autoconnect", json!({"from": a, "direction": "down", "master": "decision"}));
    assert_eq!(made["created"], true);
    assert_size(&mut s, 1, id_of(&made), METRIC);
    let b = id_of(&run(&mut s, "shape.drop", json!({"master": "process", "page": 1, "x": 6.0, "y": 6.0})));
    let r = run(&mut s, "shape.change", json!({"ids": [b], "master": "decision"}));
    let b = u32::try_from(r["changed"][0].as_u64().unwrap()).unwrap();
    assert_eq!(s.document().unwrap().masters.len(), 2, "Process and the metric Decision, which AutoConnect and Change Shape share");
    assert_rows(&mut s, 1, b);
}

// ------------------------------------------------------------------------------------------------------------------------- shape data

#[test]
fn decision_has_the_seven_typed_rows_with_the_status_choices_and_no_invented_value_or_prompt() {
    for metric in [false, true] {
        let mut s = blank_session();
        if metric {
            make_metric(&mut s, 1);
        }
        let (id, _) = drop_decision(&mut s, 1, 4.0, 4.0);
        assert_rows(&mut s, 1, id);
        for f in fields(&mut s, 1, id) {
            assert_eq!(
                (f["value"].as_str().unwrap_or(""), f["prompt"].as_str().unwrap_or("")),
                (if f["type_code"] == 5 { "0" } else { "" }, ""),
                "{f}"
            );
            assert_eq!(f["shown"], "", "a value never given shows nothing: {f}");
            assert_eq!(f["invisible"], false);
        }
    }
}

#[test]
fn the_rows_take_values_of_their_types_and_a_new_status_keeps_the_empty_choice() {
    let mut s = blank_session();
    let (id, _) = drop_decision(&mut s, 1, 4.0, 4.0);
    run(
        &mut s,
        "shapedata.set",
        json!({"id": id, "values": [
            {"row": "Cost", "value": "1234.5"}, {"row": "ProcessNumber", "value": "7"}, {"row": "Owner", "value": "Ada"},
            {"row": "Function", "value": "Billing"}, {"row": "StartDate", "value": "2026-03-04"}, {"row": "Status", "value": "In Progress"},
        ]}),
    );
    let list = fields(&mut s, 1, id);
    for (row, shown) in [
        ("Cost", "$1,234.50"),
        ("ProcessNumber", "7"),
        ("Owner", "Ada"),
        ("Function", "Billing"),
        ("StartDate", "3/4/2026"),
        ("EndDate", ""),
        ("Status", "In Progress"),
    ] {
        assert_eq!(field(&list, row)["shown"], shown, "{row}");
    }
    assert!(refusal(&mut s, "shapedata.set", json!({"id": id, "row": "ProcessNumber", "value": "seven"})).contains("number"));
    // A variable list takes a new value into its choices, at the end: the empty choice stays where it was.
    run(&mut s, "shapedata.set", json!({"id": id, "row": "Status", "value": "Blocked"}));
    let list = fields(&mut s, 1, id);
    assert_eq!(field(&list, "Status")["format"], format!("{};Blocked", ROWS[6].3));
    // The empty choice is still taken, and the master's own list is untouched for the next shape.
    run(&mut s, "shapedata.set", json!({"id": id, "row": "Status", "value": ""}));
    assert_eq!(field(&fields(&mut s, 1, id), "Status")["shown"], "");
    let (next, _) = drop_decision(&mut s, 1, 6.0, 4.0);
    assert_rows(&mut s, 1, next);
}

// ------------------------------------------------------------------------------------------------------------------------- the shortcut menu

#[test]
fn decision_holds_its_three_menu_rows_and_shows_properties_alone() {
    let mut s = blank_session();
    let (id, _) = drop_decision(&mut s, 1, 4.0, 4.0);
    let items = menu(&mut s, 1, id);
    let labels: Vec<&str> = items.iter().map(|i| i["label"].as_str().unwrap()).collect();
    assert_eq!(labels, ["Properties"], "The resize rows are hidden on a fresh drop");
    assert_eq!(cell(&mut s, 1, id, "Actions.Row_1.Menu")["value"], "%Properties", "the cell keeps the percent sign");
    for row in ["SetDefaultSize", "ResizeWithText"] {
        assert_eq!(cell(&mut s, 1, id, &format!("Actions.{row}.Invisible"))["value"], true, "{row}");
    }
    assert_eq!(items[0]["enabled"], true);
    assert_eq!(items[0]["effect"], "shape_data");
    assert_eq!(items[0]["at_bottom"], true);
    assert_eq!(cell(&mut s, 1, id, "Actions.Row_1.Action")["formula"], "DOCMD(1312)");
}

#[test]
fn properties_asks_for_the_shape_data_window_and_changes_nothing() {
    let mut s = blank_session();
    let (id, _) = drop_decision(&mut s, 1, 4.0, 4.0);
    let before = snapshot(&s);
    let answer = run(&mut s, "shape.run_action", json!({"id": id, "row": "row_1"}));
    assert_eq!((answer["effect"].as_str(), answer["opens"].as_str()), (Some("shape_data"), Some("shape_data")), "{answer}");
    assert_eq!((answer["id"].as_u64(), answer["page"].as_u64()), (Some(u64::from(id)), Some(1)));
    let after = snapshot(&s);
    assert_eq!(
        (after.document, after.undo_steps, after.revision),
        (before.document, before.undo_steps, before.revision),
        "a programmatic call opens no dialog and writes nothing"
    );
}

#[test]
fn a_hidden_row_and_an_item_whose_effect_is_not_known_are_refused() {
    let mut s = blank_session();
    let (id, _) = drop_decision(&mut s, 1, 4.0, 4.0);
    for row in ["SetDefaultSize", "ResizeWithText"] {
        let message = refusal(&mut s, "shape.run_action", json!({"id": id, "row": row}));
        assert!(message.contains("not on the shape's menu"), "{row}: {message}");
        run(&mut s, "sheet.set_cell", json!({"id": id, "cell": format!("Actions.{row}.Invisible"), "formula": "FALSE"}));
    }
    // Shown, Set to Default Size runs the effect the master declares (a shape of its default size changes nothing); what Resize with Text does is not known.
    assert_eq!(run(&mut s, "shape.run_action", json!({"id": id, "row": "SetDefaultSize"}))["changed"], false);
    let message = refusal(&mut s, "shape.run_action", json!({"id": id, "row": "ResizeWithText"}));
    assert!(message.contains("not yet known"), "{message}");
    assert!(refusal(&mut s, "shape.run_action", json!({"id": id, "row": "Nothing"})).contains("Nothing"));
    assert!(refusal(&mut s, "shape.run_action", json!({"id": id + 99, "row": "Row_1"})).contains(&(id + 99).to_string()));
}

/// Gives shape `id` an Actions section when it has none (a new one holds a row with no text, which no menu shows).
fn actions_section(s: &mut Session, id: u32) {
    let sections = run(s, "sheet.sections", json!({ "id": id }));
    if !sections["present"].as_array().unwrap().iter().any(|section| section["section"] == "Actions") {
        run(s, "sheet.add_section", json!({"id": id, "section": "Actions"}));
    }
}

/// A shape's own row with the formula `action`: what a file's author wrote.
fn add_action(s: &mut Session, id: u32, name: &str, action: &str) {
    actions_section(s, id);
    run(s, "sheet.add_row", json!({"id": id, "section": "Actions", "name": name}));
    run(s, "sheet.set_cell", json!({"id": id, "cell": format!("Actions.{name}.Menu"), "formula": format!("\"{name}\"")}));
    run(s, "sheet.set_cell", json!({"id": id, "cell": format!("Actions.{name}.Action"), "formula": action}));
}

#[test]
fn only_a_call_the_build_has_a_command_for_runs_and_no_other_code() {
    let mut s = blank_session();
    let id = id_of(&run(&mut s, "shape.drop", json!({"master": "process", "page": 1, "x": 4.0, "y": 4.0})));
    // The command of the id, chosen, runs as from the ribbon.
    add_action(&mut s, id, "Flip", "DOCMD(1057)");
    let answer = run(&mut s, "shape.run_action", json!({"id": id, "row": "Flip"}));
    assert_eq!(answer["effect"], "flip_vertical", "{answer}");
    assert_eq!(cell_number(&mut s, 1, id, "FlipY"), 1.0);
    run(&mut s, "edit.undo", json!({}));
    assert_eq!(cell_number(&mut s, 1, id, "FlipY"), 0.0, "one undo step");
    // And what the build runs no code for.
    for (name, formula, words) in [
        ("Unknown", "DOCMD(64999)", "64999"),
        ("Addon", "RUNADDON(\"notepad\")", "runs an add-on"),
        ("Call", "CALLTHIS(\"x\")", "runs a macro"),
        ("Both", "DOCMD(1057)+RUNADDON(\"x\")", "runs an add-on"),
        ("Text", "\"DOCMD(1057)\"", "does not run"),
        ("NoNumber", "DOCMD(Width)", "whole number"),
        ("Half", "DOCMD(1057.5)", "whole number"),
        ("Two", "DOCMD(1057,1058)", "whole number"),
    ] {
        add_action(&mut s, id, name, formula);
        let message = refusal(&mut s, "shape.run_action", json!({"id": id, "row": name}));
        assert!(message.contains(words), "{name}: {message}");
    }
    let listed = menu(&mut s, 1, id);
    let by_row = |row: &str| listed.iter().find(|i| i["row"] == row).unwrap().clone();
    assert_eq!(by_row("Flip")["enabled"], true);
    assert_eq!(by_row("Addon")["enabled"], false);
    assert_eq!(by_row("Addon")["effect"], Value::Null);
}

#[test]
fn a_menu_honours_disabled_invisible_read_only_checked_group_and_sort_key() {
    let mut s = blank_session();
    // A master with no rows of its own, so that the menu holds the test's alone.
    let id = id_of(&run(&mut s, "shape.drop", json!({"master": "multiple_documents", "page": 1, "x": 4.0, "y": 4.0})));
    for (name, sort) in [("Late", "30"), ("Early", "10"), ("Middle", "20")] {
        add_action(&mut s, id, name, "DOCMD(1058)");
        run(&mut s, "sheet.set_cell", json!({"id": id, "cell": format!("Actions.{name}.SortKey"), "formula": format!("\"{sort}\"")}));
    }
    add_action(&mut s, id, "Hidden", "DOCMD(1058)");
    run(&mut s, "sheet.set_cell", json!({"id": id, "cell": "Actions.Hidden.Invisible", "formula": "TRUE"}));
    run(&mut s, "sheet.set_cell", json!({"id": id, "cell": "Actions.Early.Disabled", "formula": "TRUE"}));
    run(&mut s, "sheet.set_cell", json!({"id": id, "cell": "Actions.Middle.Checked", "formula": "1"}));
    run(&mut s, "sheet.set_cell", json!({"id": id, "cell": "Actions.Middle.BeginGroup", "formula": "1"}));
    run(&mut s, "sheet.set_cell", json!({"id": id, "cell": "Actions.Late.ReadOnly", "formula": "1"}));
    let items = menu(&mut s, 1, id);
    let rows: Vec<&str> = items.iter().map(|i| i["row"].as_str().unwrap()).collect();
    assert_eq!(rows, ["Early", "Middle", "Late"]);
    assert_eq!((items[1]["checked"].as_bool(), items[1]["begins_group"].as_bool()), (Some(true), Some(true)));
    assert_eq!((items[0]["enabled"].as_bool(), items[2]["enabled"].as_bool()), (Some(false), Some(false)));
    for row in ["Early", "Late", "Hidden"] {
        refusal(&mut s, "shape.run_action", json!({"id": id, "row": row}));
    }
}

#[test]
fn a_menu_is_bounded() {
    let mut s = blank_session();
    let id = id_of(&run(&mut s, "shape.drop", json!({"master": "process", "page": 1, "x": 4.0, "y": 4.0})));
    actions_section(&mut s, id);
    for n in 0..300 {
        run(&mut s, "sheet.add_row", json!({"id": id, "section": "Actions", "name": format!("R{n}")}));
    }
    let message = refusal(&mut s, "shape.actions", json!({"id": id}));
    assert!(message.contains("256"), "{message}");
}

// ------------------------------------------------------------------------------------------------------------------------- old drawings, edits, undo

/// A drawing of the version before: its Decision master, 1.5 by 1.0 inches, with the identity the program gave it then, and one shape of it.
fn old_drawing() -> Vec<u8> {
    const OLD: &str = "{D1AC0002-0000-4000-8000-000000000002}";
    let master = MasterSpec::new(1, "Decision").attrs(&format!(r#" UniqueID="{OLD}" BaseID="{OLD}""#)).shapes(&shape(5, &box_cells(1.5, 1.0)));
    let instance = r#"<Shape ID="1" Type="Shape" Master="1"><Cell N="PinX" V="3"/><Cell N="PinY" V="4"/></Shape>"#;
    VsdxBuilder::new().master(master).page(PageSpec::new(0, "Page-1").shapes(instance)).build()
}

#[test]
fn an_old_drawing_keeps_its_master_and_its_shape_and_a_new_drop_brings_the_new_one() {
    let dir = Dir::new();
    let path = dir.write("old.vsdx", &old_drawing());
    let mut s = Session::isolated();
    run(&mut s, "file.open", json!({ "path": path }));
    let page = s.document().unwrap().pages.get(0).unwrap().id;
    assert_size(&mut s, page, 1, (1.5, 1.0));
    let before = s.document().unwrap().masters.get(0).unwrap().clone();
    let (id, _) = drop_decision(&mut s, page, 6.0, 4.0);
    assert_size(&mut s, page, id, US);
    assert_size(&mut s, page, 1, (1.5, 1.0));
    assert!(fields(&mut s, page, 1).is_empty(), "the old shape gains no row");
    assert_rows(&mut s, page, id);
    let doc = s.document().unwrap();
    assert_eq!(doc.masters.len(), 2);
    assert_eq!(*doc.masters.get(0).unwrap(), before, "the master the drawing had is as it was");
    run(&mut s, "shape.move", json!({"ids": [1], "dx": 1.0, "dy": 0.5}));
    assert_eq!(cell_number(&mut s, page, 1, "PinX"), 4.0);
    assert_size(&mut s, page, 1, (1.5, 1.0));
    run(&mut s, "edit.undo", json!({}));
    run(&mut s, "edit.undo", json!({}));
    assert_eq!(s.document().unwrap().masters.len(), 1, "undoing the drop takes its master away");
    run(&mut s, "edit.redo", json!({}));
    assert_eq!(s.document().unwrap().masters.len(), 2);
    check_session(&s).unwrap();
}

#[test]
fn a_new_drop_overwrites_no_authored_override_of_the_master_or_a_shape() {
    let mut s = blank_session();
    let (first, _) = drop_decision(&mut s, 1, 2.0, 4.0);
    let master = s.document().unwrap().masters.get(0).unwrap().id;
    run(&mut s, "master.alt_text", json!({"id": master, "title": "An authored title", "description": "An authored description"}));
    run(&mut s, "sheet.set_cell", json!({"master": master, "id": 5, "cell": "Prop.Cost.Label", "formula": "\"Price\""}));
    run(&mut s, "shape.resize", json!({"id": first, "x": 1.0, "y": 3.0, "width": 2.0, "height": 1.5}));
    run(&mut s, "sheet.set_cell", json!({"id": first, "cell": "Prop.Owner.Value", "formula": "\"Grace\""}));
    let (second, _) = drop_decision(&mut s, 1, 6.0, 4.0);
    assert_eq!(s.document().unwrap().masters.len(), 1, "the drawing's master is used again");
    assert_size(&mut s, 1, first, (2.0, 1.5));
    assert_size(&mut s, 1, second, US);
    for id in [first, second] {
        assert_eq!(field(&fields(&mut s, 1, id), "Cost")["label"], "Price");
        assert_sides(&mut s, 1, id);
    }
    assert_eq!(field(&fields(&mut s, 1, first), "Owner")["value"], "Grace");
    assert_eq!(field(&fields(&mut s, 1, second), "Owner")["value"], "");
    let text = run(&mut s, "master.alt_text", json!({"id": master}));
    assert_eq!((text["title"].as_str(), text["description"].as_str()), (Some("An authored title"), Some("An authored description")));
}

/// A drawing of a Decision on a US page and one on a metric page, each with values given: saved as `name`, read again.
fn saved_and_read(name: &str) -> (Session, [Shown; 2], Dir) {
    let dir = Dir::new();
    let mut s = blank_session();
    run(&mut s, "page.add", json!({}));
    make_metric(&mut s, 2);
    let (us, _) = drop_decision(&mut s, 1, 4.0, 4.0);
    let (metric, _) = drop_decision(&mut s, 2, 4.0, 4.0);
    for (page, id) in [(1, us), (2, metric)] {
        run(
            &mut s,
            "shapedata.set",
            json!({"id": id, "page": page, "values": [
            {"row": "Cost", "value": "5"}, {"row": "Status", "value": "Completed"}, {"row": "Owner", "value": "Ada"}]}),
        );
    }
    let first_master = s.document().unwrap().masters.get(0).unwrap().id;
    run(&mut s, "master.alt_text", json!({"id": first_master, "description": "A branch of the process"}));
    let path = dir.path(name);
    run(&mut s, "file.save_as", json!({ "path": path }));
    let mut again = Session::isolated();
    run(&mut again, "file.open", json!({ "path": path }));
    (again, [(0, us, US), (1, metric, METRIC)], dir)
}

/// What the file must give back: the sizes, the data with its values, the points and the menu; the drawing stays editable.
fn assert_reopened(name: &str) {
    let (mut again, shapes, dir) = saved_and_read(name);
    for (at, id, size) in shapes {
        let page = again.document().unwrap().pages.get(at as usize).unwrap().id;
        assert_size(&mut again, page, id, size);
        assert_sides(&mut again, page, id);
        assert_rows(&mut again, page, id);
        let list = fields(&mut again, page, id);
        for (row, shown) in [("Cost", "$5.00"), ("Status", "Completed"), ("Owner", "Ada"), ("EndDate", "")] {
            assert_eq!(field(&list, row)["shown"], shown, "{name} {row}");
        }
        let labels: Vec<String> = menu(&mut again, page, id).iter().map(|i| i["label"].as_str().unwrap().to_owned()).collect();
        assert_eq!(labels, ["Properties"], "{name}");
        assert_eq!(menu(&mut again, page, id)[0]["effect"], "shape_data", "{name}");
        run(&mut again, "shapedata.set", json!({"id": id, "page": page, "row": "Status", "value": "Deferred"}));
        run(&mut again, "shape.move", json!({"ids": [id], "page": page, "dx": 0.5, "dy": 0.0}));
        assert_size(&mut again, page, id, size);
    }
    let second = dir.path(&format!("second-{name}"));
    run(&mut again, "file.save_as", json!({ "path": second }));
    let mut third = Session::isolated();
    run(&mut third, "file.open", json!({ "path": second }));
    for (at, id, size) in shapes {
        let page = third.document().unwrap().pages.get(at as usize).unwrap().id;
        assert_size(&mut third, page, id, size);
        assert_eq!(field(&fields(&mut third, page, id), "Status")["shown"], "Deferred", "{name}");
    }
}

#[test]
fn a_diacraft_file_gives_the_decision_back() {
    assert_reopened("a.diacraft");
}

#[test]
fn a_vsdx_file_gives_the_decision_back() {
    assert_reopened("a.vsdx");
}

#[test]
fn an_odg_file_gives_the_decision_back() {
    assert_reopened("a.odg");
}

/// The `Master` rows of a stencil file's masters index: each row's `UniqueID` and `Prompt`.
fn master_rows(path: &str) -> Vec<(String, Option<String>)> {
    let bytes = std::fs::read(path).unwrap();
    let package = diacraft_opc::Package::read(&bytes, &diacraft_opc::Limits::default()).unwrap();
    let part = package.parts().find(|p| p.ends_with("/masters/masters.xml")).unwrap();
    let root = diacraft_container::xml::parse(package.part(part).unwrap()).unwrap();
    root.children_named("Master").map(|m| (m.attr("UniqueID").unwrap().to_owned(), m.attr("Prompt").map(str::to_owned))).collect()
}

/// A stencil file written from a drawing that holds both Decision masters: the one with an authored description has it as its `Prompt`, the other its name; the catalogue
/// gives none of its own. Opened again, each master drops at its own size with its data and menu.
#[test]
#[expect(clippy::cast_precision_loss, reason = "the two decision masters are small, exact in f64")]
fn a_stencil_file_of_both_decision_masters_takes_the_description_else_the_name_as_each_prompt() {
    let dir = Dir::new();
    let mut s = blank_session();
    run(&mut s, "page.add", json!({}));
    make_metric(&mut s, 2);
    drop_decision(&mut s, 1, 4.0, 4.0);
    drop_decision(&mut s, 2, 4.0, 4.0);
    let masters: Vec<(u32, String)> = s.document().unwrap().masters.iter().map(|m| (m.id, m.unique_id.as_deref().unwrap().to_owned())).collect();
    let described = "A branch & <choice>";
    run(&mut s, "master.alt_text", json!({"id": masters[0].0, "description": described}));
    let path = dir.path("decisions.vssx");
    run(&mut s, "file.save_as", json!({ "path": path }));
    let rows = master_rows(&path);
    assert_eq!(rows.len(), 2);
    for (unique, prompt) in &rows {
        let want = if *unique == masters[0].1 { described } else { "Decision" };
        assert_eq!(prompt.as_deref(), Some(want), "{unique}");
    }
    let mut other = blank_session();
    let opened = run(&mut other, "stencil.open", json!({ "path": path }));
    let listed = opened["masters"].as_array().unwrap().clone();
    assert_eq!(listed.len(), 2);
    let mut sizes = Vec::new();
    for (n, master) in listed.iter().enumerate() {
        let answer =
            run(&mut other, "shape.drop", json!({"stencil": opened["id"], "master": master["id"], "page": 1, "x": 2.0 + 2.0 * n as f64, "y": 4.0}));
        let id = id_of(&answer);
        sizes.push((cell_number(&mut other, 1, id, "Width"), cell_number(&mut other, 1, id, "Height")));
        assert_rows(&mut other, 1, id);
        assert_eq!(menu(&mut other, 1, id).len(), 1);
    }
    sizes.sort_by(|a, b| a.partial_cmp(b).unwrap());
    for (got, want) in sizes.iter().zip([METRIC, US]) {
        assert!((got.0 - want.0).abs() < 1e-9 && (got.1 - want.1).abs() < 1e-9, "{sizes:?}");
    }
}

#[test]
fn a_vsdx_file_keeps_the_masters_authored_alt_text_and_writes_no_prompt_of_the_catalogues() {
    let (mut again, _, _dir) = saved_and_read("a.vsdx");
    let masters = again.document().unwrap().masters.clone();
    assert_eq!(masters.len(), 2);
    let described =
        masters.iter().map(|m| m.id).find(|id| run(&mut again, "master.alt_text", json!({"id": id}))["description"] == "A branch of the process");
    assert!(described.is_some(), "the authored description is read back");
    for m in masters.iter() {
        // No prompt is known, so the catalogue adds none: a writer that gives a master a prompt of its own takes the authored alt text, else the master's name.
        assert!(matches!(m.raw.get("Prompt"), None | Some("A branch of the process" | "Decision")), "{:?}", m.raw.get("Prompt"));
        assert_eq!(m.name.as_deref(), Some("Decision"));
    }
}
