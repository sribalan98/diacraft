//! The worked pattern for one catalogued master: the Basic Flowchart's Decision, walked from More Shapes to a saved file and back, in each of the
//! three formats DiaCraft saves. Each part has a test of its own already (`stencil_meta`, `stencil_search`, `stencil.open`, the connectors), and none
//! is repeated here: this file holds only what happens when they are put together (a search, the stencil opened once, drops on a US and a metric
//! page, a connector glued to a point, data edited, a resize, undo and redo, saves into one file and reads).
//!
//! **A batch task copies this file for a master of its own** and gives it what the clean spec gives: the constants below, then the three lists of
//! [`the_decision_walks_from_more_shapes_to_a_diacraft_file_and_back`]. A field the spec does not give is not asserted as the reference
//! application's, and no value is made up for it.

use serde_json::{Value, json};

use crate::stencil::model::stencil_meta::{
    METRIC, US, assert_rows, assert_size, cell, cell_number, drop_decision, field, fields, id_of, make_metric, number, points,
};
use crate::stencil::store::stencil_open::Dir;
use crate::{check_session, run};
use diacraft_engine::Session;

const STENCIL: &str = "flowchart";
const STENCIL_TITLE: &str = "Basic Flowchart";
const MASTER: &str = "decision";
const MASTER_NAME: &str = "Decision";
/// A word that is no part of the master's name: one of DiaCraft's search words for it.
const KEYWORD: &str = "branch";
/// The master a drawing holds for each unit, US then metric: its `UniqueID` and `BaseID`.
const IDENTITIES: [&str; 2] = ["{D1AC0002-0001-4000-8000-000000000002}", "{D1AC0002-0002-4000-8000-000000000002}"];
/// The connection points of a master (M7), as shares of the box, sorted.
const SIDES: [(f64, f64); 4] = [(0.0, 0.5), (0.5, 0.0), (0.5, 1.0), (1.0, 0.5)];
/// The corners of DiaCraft's diamond in the order its path draws them, as shares of the box.
const DIAMOND: [(f64, f64); 5] = [(0.5, 0.0), (1.0, 0.5), (0.5, 1.0), (0.0, 0.5), (0.5, 0.0)];
/// The sizes the shapes are given before the first save, US then metric, and after the first reading. Each changes both axes by a different factor, so that a point that tracks one only shows.
const RESIZED: [(f64, f64); 2] = [(2.0, 0.5), (60.0 / 25.4, 20.0 / 25.4)];
const REOPENED: [(f64, f64); 2] = [(0.75, 1.5), (30.0 / 25.4, 40.0 / 25.4)];

const CHOICES: &str = ";Not Started;In Progress;Completed;Deferred;Waiting on Input";

/// One Decision of the walk: where it is and which units' master it came from (0 US, 1 metric).
#[derive(Clone, Copy)]
struct Placed {
    /// The place of its page in the drawing: a format may number its pages again.
    page: usize,
    id: u32,
    units: usize,
}

fn page_id(s: &Session, at: usize) -> u32 {
    s.document().unwrap().pages.get(at).unwrap().id
}

/// The family is not open, is offered in its folder, is found by a word that is no part of its name, and opens once.
fn choose_the_family(s: &mut Session) {
    let list = run(s, "stencil.list", json!({}));
    assert!(list["stencils"].as_array().unwrap().iter().all(|st| st["id"] != STENCIL), "the template leaves the family closed");
    let offered = list["available"].as_array().unwrap().iter().find(|st| st["id"] == STENCIL).expect("More Shapes offers it").clone();
    assert_eq!((offered["name"].as_str(), offered["category"].as_str()), (Some(STENCIL_TITLE), Some("Flowchart")));
    assert_eq!(offered["category_path"], json!([{"id": "flowchart", "name": "Flowchart"}]));
    assert!(!MASTER_NAME.to_lowercase().contains(KEYWORD), "the word finds the master by its search words");
    let found = run(s, "stencil.search", json!({ "text": KEYWORD }));
    let group = found["results"].as_array().unwrap().iter().find(|g| g["id"] == STENCIL).expect("the closed family is searched").clone();
    assert_eq!(group["open"], false);
    let masters: Vec<(&str, &str)> =
        group["masters"].as_array().unwrap().iter().map(|m| (m["id"].as_str().unwrap(), m["name"].as_str().unwrap())).collect();
    assert_eq!(masters, [(MASTER, MASTER_NAME)]);
    assert_eq!(run(s, "stencil.open", json!({ "id": STENCIL }))["already_open"], false);
    assert_eq!(run(s, "stencil.open", json!({ "id": STENCIL }))["already_open"], true, "opening it again opens nothing more");
    assert_eq!(open_families(s).iter().filter(|id| *id == STENCIL).count(), 1);
}

fn open_families(s: &mut Session) -> Vec<String> {
    run(s, "stencil.list", json!({}))["stencils"].as_array().unwrap().iter().map(|st| st["id"].as_str().unwrap().to_owned()).collect()
}

/// The shape's outline as shares of its box, in the order of the path.
fn outline(s: &mut Session, page: u32, id: u32) -> Vec<(f64, f64)> {
    let (w, h) = (cell_number(s, page, id, "Width"), cell_number(s, page, id, "Height"));
    (1..=DIAMOND.len())
        .map(|n| (cell_number(s, page, id, &format!("Geometry1.X{n}")) / w, cell_number(s, page, id, &format!("Geometry1.Y{n}")) / h))
        .collect()
}

fn close(got: &[(f64, f64)], want: &[(f64, f64)]) -> bool {
    got.len() == want.len() && got.iter().zip(want).all(|(g, w)| (g.0 - w.0).abs() < 1e-8 && (g.1 - w.1).abs() < 1e-8)
}

/// What a shape of the master is at any size: the size, and the four points and the diamond on its box. A size a person gives is held to a billionth (a command writes it to eleven figures).
#[track_caller]
fn assert_follows_its_box(s: &mut Session, page: u32, id: u32, size: (f64, f64), what: &str) {
    let held = (cell_number(s, page, id, "Width"), cell_number(s, page, id, "Height"));
    assert!((held.0 - size.0).abs() < 1e-9 && (held.1 - size.1).abs() < 1e-9, "{what}: the size {held:?} for {size:?}");
    let got = points(s, page, id);
    assert!(close(&got, &SIDES), "{what}: the points {got:?}");
    let drawn = outline(s, page, id);
    assert!(close(&drawn, &DIAMOND), "{what}: the outline {drawn:?}");
}

/// The drawing holds the master of the shape's units, under its name and identity.
#[track_caller]
fn assert_identity(s: &Session, placed: Placed) {
    let doc = s.document().unwrap();
    let shape = doc.pages.get(placed.page).unwrap().shapes.iter().find(|sh| sh.id == placed.id).unwrap();
    let master = doc.master(shape.master.expect("an instance of a master")).unwrap();
    let want = IDENTITIES[placed.units];
    // The `UniqueID` is a GUID of its own, and the identity of the units is the `BaseID`'s.
    assert!(master.unique_id.as_deref().is_some_and(|unique| unique != want), "UniqueID: {:?}", master.unique_id);
    assert_eq!(master.raw.get("BaseID"), Some(want), "BaseID");
    assert_eq!((master.name.as_deref(), master.name_u.as_deref()), (Some(MASTER_NAME), Some(MASTER_NAME)));
    assert_eq!(master.shapes.len(), 1, "a master of one shape, no group (M4)");
    for held in [&master.shapes.get(0).unwrap().sheet, &shape.sheet] {
        for (name, cell) in held.cells.iter().filter(|(name, _)| name.as_str().starts_with("Lock")) {
            // Nothing is locked but `LockCalcWH`, which the observation records (M9).
            let want = if name.as_str() == "LockCalcWH" { 1.0 } else { 0.0 };
            assert_eq!(cell.value.as_ref().and_then(diacraft_doc::Value::number), Some(want), "{}", name.as_str());
        }
    }
}

/// The place of a point on the page, for a shape that is neither turned nor flipped.
fn point_on_page(s: &mut Session, page: u32, id: u32, n: usize) -> (f64, f64) {
    ["X", "Y"]
        .map(|axis| {
            cell_number(s, page, id, &format!("Pin{axis}")) - cell_number(s, page, id, &format!("LocPin{axis}"))
                + cell_number(s, page, id, &format!("Connections.{axis}{n}"))
        })
        .into()
}

/// The number (from 1) of the point at the middle of the top side.
fn top_point(s: &mut Session, page: u32, id: u32) -> usize {
    let (w, h) = (cell_number(s, page, id, "Width"), cell_number(s, page, id, "Height"));
    (1..=4)
        .find(|n| {
            let (x, y) = (cell_number(s, page, id, &format!("Connections.X{n}")), cell_number(s, page, id, &format!("Connections.Y{n}")));
            (x / w - 0.5).abs() < 1e-8 && (y / h - 1.0).abs() < 1e-8
        })
        .unwrap()
}

/// The end of `connector` is on the point at the middle of the top of the US shape, wherever the shape is and however big.
#[track_caller]
fn assert_glued(s: &mut Session, connector: u32, us: Placed) {
    let page = page_id(s, us.page);
    let n = top_point(s, page, us.id);
    let want = point_on_page(s, page, us.id, n);
    let got = (cell_number(s, page, connector, "EndX"), cell_number(s, page, connector, "EndY"));
    assert!((got.0 - want.0).abs() < 1e-6 && (got.1 - want.1).abs() < 1e-6, "the connector ends at {got:?}, and the top point is at {want:?}");
}

/// Resizes the shape about its lower-left corner, as dragging a handle does.
fn resize(s: &mut Session, placed: Placed, (width, height): (f64, f64)) {
    let page = page_id(s, placed.page);
    let corner =
        ["X", "Y"].map(|axis| cell_number(s, page, placed.id, &format!("Pin{axis}")) - cell_number(s, page, placed.id, &format!("LocPin{axis}")));
    run(s, "shape.resize", json!({"id": placed.id, "page": page, "x": corner[0], "y": corner[1], "width": width, "height": height}));
}

fn status(s: &mut Session, placed: Placed) -> (String, String) {
    let page = page_id(s, placed.page);
    let list = fields(s, page, placed.id);
    let status = field(&list, "Status");
    (status["shown"].as_str().unwrap().to_owned(), status["format"].as_str().unwrap().to_owned())
}

/// Everything a Decision is to this walk, read through the commands: what a save and a reading must give back unchanged.
fn facts(s: &mut Session, placed: Placed) -> Value {
    let page = page_id(s, placed.page);
    let id = placed.id;
    let mut cells = serde_json::Map::new();
    let mut names: Vec<String> = ["Width", "Height", "PinX", "PinY", "LocPinX", "LocPinY", "Angle"].map(str::to_owned).to_vec();
    names.extend((1..=4).flat_map(|n| ["X", "Y", "DirX", "DirY", "Type"].map(|c| format!("Connections.{c}{n}"))));
    names.extend((1..=DIAMOND.len()).flat_map(|n| ["X", "Y"].map(|c| format!("Geometry1.{c}{n}"))));
    for name in names {
        let answer = cell(s, page, id, &name);
        cells.insert(name.clone(), json!({"value": number(&answer["value"]), "unit": answer["unit"], "formula": answer["formula"]}));
    }
    let data: Vec<Value> = fields(s, page, id)
        .into_iter()
        .map(|f| {
            json!([f["row"], f["label"], f["type_code"], f["format"], f["value"], f["unit"], f["shown"], f["prompt"], f["items"], f["invisible"]])
        })
        .collect();
    let menu = run(s, "shape.actions", json!({"id": id, "page": page}))["items"].clone();
    json!({"cells": cells, "data": data, "menu": menu})
}

/// Where `got` is not `want`, a number within a billionth, one line each.
fn differences(got: &Value, want: &Value, at: &str, out: &mut Vec<String>) {
    match (got, want) {
        (Value::Number(_), Value::Number(_)) => {
            if (got.as_f64().unwrap() - want.as_f64().unwrap()).abs() >= 1e-9 {
                out.push(format!("{at}: {got} for {want}"));
            }
        }
        (Value::Array(g), Value::Array(w)) if g.len() == w.len() => {
            for (n, (g, w)) in g.iter().zip(w).enumerate() {
                differences(g, w, &format!("{at}[{n}]"), out);
            }
        }
        (Value::Object(g), Value::Object(w)) if g.keys().eq(w.keys()) => {
            for (key, w) in w {
                differences(&g[key], w, &format!("{at}.{key}"), out);
            }
        }
        _ => {
            if got != want {
                out.push(format!("{at}: {got} for {want}"));
            }
        }
    }
}

#[track_caller]
fn assert_same(got: &Value, want: &Value, at: &str) {
    let mut out = Vec::new();
    differences(got, want, at, &mut out);
    assert!(out.is_empty(), "{}", out.join("\n"));
}

/// What a `.diacraft` and a VSDX file read back: every fact as it was. **An `.odg` reads some units differently**, held here so that a change shows: a metric shape's local pin and the formula cells
/// the writer takes into the file's geometry come back shown in inches (`0 mm` as `0 in`), and a metric shape that a save into the file added (`added`) comes back with its `Width` and `Height` in
/// inches too. The lengths are the same ones; the unit a cell shows is not. The Decision's connection points are not the four a reader gives a shape, in the order of the specification, so the
/// file keeps them in DiaCraft's data and they come back as they were.
fn read_back(ext: &str, want: &Value, added: bool) -> Value {
    let mut out = want.clone();
    if ext != "odg" {
        return out;
    }
    for (name, cell) in out["cells"].as_object_mut().unwrap() {
        let taken = ["Geometry1.", "LocPin"].iter().any(|start| name.starts_with(start)) || (added && (name == "Width" || name == "Height"));
        if taken && cell["unit"] == "MM" {
            let inches = cell["value"].as_f64().unwrap() / 25.4;
            cell["unit"] = json!("IN");
            cell["value"] = json!(inches);
            // A constant is shown as its number to four places.
            if cell["formula"] == "0 mm" {
                cell["formula"] = json!("0 in");
            } else if cell["formula"].as_str().is_some_and(|f| f.ends_with(" mm")) {
                cell["formula"] = json!(format!("{inches:.4} in"));
            }
        }
    }
    out
}

/// What a save said, besides its bytes. A `.diacraft` and a VSDX file hold everything: no warning, nothing carried, no note. **An `.odg` says what it cannot say itself**: the first save, made from the
/// model, carries what the format has no place for, and each save notes the shapes with data rows of their own, which a LibreOffice save would drop (`first`: the Save As).
#[track_caller]
fn assert_told(ext: &str, saved: &Value, first: bool) {
    assert_eq!((&saved["warnings"], &saved["macros_dropped"]), (&json!([]), &json!(0)), "{ext}: {saved}");
    let carried = if ext == "odg" && first { json!(["page data"]) } else { json!([]) };
    assert_eq!(saved["carried"]["classes"], carried, "{ext}: {saved}");
    if ext != "odg" {
        assert_eq!(saved["notes"], Value::Null, "{ext}: {saved}");
        return;
    }
    let notes: Vec<(&str, u64, u64)> = saved["notes"]
        .as_array()
        .unwrap()
        .iter()
        .map(|n| (n["class"].as_str().unwrap(), n["shape_data"].as_u64().unwrap(), n["cross_shape_formulas"].as_u64().unwrap()))
        .collect();
    // The two Decisions whose values were entered; the two dropped later hold the rows their master gives and are not counted.
    assert_eq!(notes, [("libreoffice_would_drop", 2, 0)], "{ext}: {saved}");
}

fn open(path: &str) -> Session {
    let mut s = Session::isolated();
    run(&mut s, "file.open", json!({ "path": path }));
    check_session(&s).unwrap();
    s
}

/// The walk, saved as `walk.<ext>`.
fn walk(ext: &str) {
    let dir = Dir::new();
    let mut s = Session::isolated();
    run(&mut s, "file.new", json!({"template":"c4_diagram"}));
    choose_the_family(&mut s);
    let us_page = page_id(&s, 0);
    let metric_page = id_of(&run(&mut s, "page.add", json!({})));
    make_metric(&mut s, metric_page);
    for (page, size, units) in [(us_page, US, "us"), (metric_page, METRIC, "metric")] {
        let found = run(&mut s, "stencil.search", json!({"text": KEYWORD, "page": page}));
        let hit = &found["results"].as_array().unwrap().iter().find(|g| g["id"] == STENCIL).unwrap()["masters"][0];
        assert_eq!(hit["units"], units);
        assert!((hit["width"].as_f64().unwrap() - size.0).abs() < 1e-12 && (hit["height"].as_f64().unwrap() - size.1).abs() < 1e-12, "{hit}");
    }
    let (us, metric, connector, top) = drop_shapes_and_glue_connector(&mut s, us_page, metric_page);
    let added = edit_shape_data(&mut s, us_page, metric_page, us, metric);
    resize_and_undo(&mut s, us_page, metric_page, us, metric, connector, top);
    let (mut s, path, us_page, metric_page) = save_and_read_again(ext, &dir, s, us, metric, connector);
    let (fresh_us, fresh_metric) = edit_after_reading(&mut s, us_page, metric_page, us, metric, connector, &added);
    let all = [us, metric, fresh_us, fresh_metric];
    save_again_and_read(ext, &path, &mut s, all, connector);
}

/// A connector's end is glued to the middle of the top of the US shape.
fn drop_shapes_and_glue_connector(s: &mut Session, us_page: u32, metric_page: u32) -> (Placed, Placed, u32, usize) {
    let process = id_of(&run(s, "shape.drop", json!({"master": "process", "page": us_page, "x": 2.0, "y": 2.0})));
    let us = Placed { page: 0, id: drop_decision(s, us_page, 5.0, 4.0).0, units: 0 };
    let metric = Placed { page: 1, id: drop_decision(s, metric_page, 4.0, 4.0).0, units: 1 };
    for (placed, size) in [(us, US), (metric, METRIC)] {
        let page = page_id(s, placed.page);
        assert_size(s, page, placed.id, size);
        assert_follows_its_box(s, page, placed.id, size, "dropped");
        assert_rows(s, page, placed.id);
        assert_identity(s, placed);
    }
    let top = top_point(s, us_page, us.id);
    let connector = id_of(&run(s, "connector.add", json!({"page": us_page, "from": {"id": process}, "to": {"id": us.id, "point": top - 1}})));
    assert_glued(s, connector, us);
    (us, metric, connector, top)
}

/// Data: a value of each type on the US shape; on the metric one a choice, and then a choice the list does not have, which joins it.
fn edit_shape_data(s: &mut Session, us_page: u32, metric_page: u32, us: Placed, metric: Placed) -> String {
    run(
        s,
        "shapedata.set",
        json!({"id": us.id, "page": us_page, "values": [
            {"row": "Cost", "value": "1234.5"}, {"row": "ProcessNumber", "value": "7"}, {"row": "Owner", "value": "Ada"}, {"row": "Function", "value": "Billing"},
            {"row": "StartDate", "value": "2026-03-04"}, {"row": "EndDate", "value": "2026-04-05"}, {"row": "Status", "value": "In Progress"},
        ]}),
    );
    run(s, "shapedata.set", json!({"id": metric.id, "page": metric_page, "row": "Status", "value": "Deferred"}));
    run(s, "shapedata.set", json!({"id": metric.id, "page": metric_page, "row": "Status", "value": "Blocked"}));
    let added = format!("{CHOICES};Blocked");
    assert_eq!(status(s, metric), ("Blocked".to_owned(), added.clone()));
    assert_eq!(status(s, us), ("In Progress".to_owned(), CHOICES.to_owned()), "a list is a shape's own");
    run(s, "edit.undo", json!({}));
    assert_eq!(status(s, metric), ("Deferred".to_owned(), CHOICES.to_owned()), "one step takes the choice and its value back");
    run(s, "edit.redo", json!({}));
    assert_eq!(status(s, metric), ("Blocked".to_owned(), added.clone()));
    added
}

/// Resized: the points and the outline follow the box, and the glued end follows its point. One undo step each.
fn resize_and_undo(s: &mut Session, us_page: u32, metric_page: u32, us: Placed, metric: Placed, connector: u32, top: usize) {
    let before = point_on_page(s, us_page, us.id, top);
    for (placed, size) in [(us, RESIZED[0]), (metric, RESIZED[1])] {
        resize(s, placed, size);
        let page = page_id(s, placed.page);
        assert_follows_its_box(s, page, placed.id, size, "resized");
    }
    assert!((point_on_page(s, us_page, us.id, top).1 - before.1).abs() > 0.1, "the point moved");
    assert_glued(s, connector, us);
    run(s, "edit.undo", json!({}));
    assert_follows_its_box(s, metric_page, metric.id, METRIC, "the metric resize undone");
    assert_eq!(status(s, metric).0, "Blocked", "and nothing else");
    run(s, "edit.redo", json!({}));
    assert_follows_its_box(s, metric_page, metric.id, RESIZED[1], "redone");
}

/// Saved, and read again: the same sizes, points, outlines, cells, data and menu, the same master for each unit, the family open and the glue held.
fn save_and_read_again(ext: &str, dir: &Dir, mut s: Session, us: Placed, metric: Placed, connector: u32) -> (Session, String, u32, u32) {
    let want = [facts(&mut s, us), facts(&mut s, metric)];
    assert!(s.is_dirty());
    let path = dir.path(&format!("walk.{ext}"));
    let saved = run(&mut s, "file.save_as", json!({ "path": path }));
    assert_told(ext, &saved, true);
    assert!(!s.is_dirty());
    let mut s = open(&path);
    assert!(!s.is_dirty(), "reading it changes nothing");
    for (placed, want) in [us, metric].into_iter().zip(&want) {
        let got = facts(&mut s, placed);
        assert_same(&got, &read_back(ext, want, false), ext);
        assert_identity(&s, placed);
        let page = page_id(&s, placed.page);
        assert_follows_its_box(&mut s, page, placed.id, RESIZED[placed.units], "read again");
    }
    assert!(open_families(&mut s).iter().any(|id| id == STENCIL), "{ext} reopens the stencil selected before saving");
    let (us_page, metric_page) = (page_id(&s, 0), page_id(&s, 1));
    let list = run(&mut s, "stencil.list", json!({ "page": metric_page }));
    let listed = list["stencils"].as_array().unwrap().iter().find(|st| st["id"] == STENCIL).unwrap()["masters"].as_array().unwrap().clone();
    assert_eq!(listed.iter().find(|m| m["id"] == MASTER).unwrap()["units"], "metric", "the page is still metric");
    assert_glued(&mut s, connector, us);
    (s, path, us_page, metric_page)
}

/// Edited after the reading: the points still follow the box and the glue, the empty choice is still a choice, and a new drop takes the drawing's own master of its units.
fn edit_after_reading(s: &mut Session, us_page: u32, metric_page: u32, us: Placed, metric: Placed, connector: u32, added: &str) -> (Placed, Placed) {
    for (placed, size) in [(us, REOPENED[0]), (metric, REOPENED[1])] {
        resize(s, placed, size);
        let page = page_id(s, placed.page);
        assert_follows_its_box(s, page, placed.id, size, "resized after the reading");
    }
    assert!(s.is_dirty());
    assert_glued(s, connector, us);
    run(s, "shapedata.set", json!({"id": metric.id, "page": metric_page, "row": "Status", "value": ""}));
    assert_eq!(status(s, metric), (String::new(), added.to_owned()));
    let masters = s.document().unwrap().masters.len();
    let fresh_us = Placed { page: 0, id: drop_decision(s, us_page, 8.0, 6.0).0, units: 0 };
    let fresh_metric = Placed { page: 1, id: drop_decision(s, metric_page, 7.0, 7.0).0, units: 1 };
    assert_eq!(s.document().unwrap().masters.len(), masters, "no third master");
    for (placed, size) in [(fresh_us, US), (fresh_metric, METRIC)] {
        let page = page_id(s, placed.page);
        assert_size(s, page, placed.id, size);
        assert_follows_its_box(s, page, placed.id, size, "dropped after the reading");
        assert_rows(s, page, placed.id);
        assert_identity(s, placed);
        assert_eq!(status(s, placed).1, CHOICES, "the list of the master is as it was");
    }
    (fresh_us, fresh_metric)
}

/// Saved into the same file and read once more.
fn save_again_and_read(ext: &str, path: &str, s: &mut Session, all: [Placed; 4], connector: u32) {
    let us = all[0];
    let want = all.map(|placed| facts(&mut *s, placed));
    let saved = run(s, "file.save", json!({}));
    assert_told(ext, &saved, false);
    assert!(!s.is_dirty());
    let mut s = open(path);
    for (n, (placed, want)) in all.into_iter().zip(&want).enumerate() {
        let got = facts(&mut s, placed);
        // The last two are the shapes the second save added to the file.
        assert_same(&got, &read_back(ext, want, n >= 2), &format!("{ext}, the second reading"));
        assert_identity(&s, placed);
    }
    assert_glued(&mut s, connector, us);
}

/// A search by a keyword in a stencil that is not open, the stencil opened once, a drop on a US page and on a metric one, a connector glued to a
/// point, data edited (a choice added to a variable list), resized, undone and redone, saved, read again, edited again, saved into the same file and
/// read once more. The fields of a master's record for the Decision, as this walk holds them:
///
/// * **Checked against the spec** (positions, words and numbers): M1 name, M4 one shape and no group, M5 both sizes, M7 four points at the middles of
///   the sides, M9 no lock other than 0, M10 the seven rows in order with their labels, types and `Status` choices, M15 the metric and US sizes.
/// * **DiaCraft's own, checked only to survive** (the spec gives nothing or another word): the stencil's title (the spec's is the reference's longer
///   one, M2), the More Shapes folder, the search word, the identities, the diamond's outline (M18), the direction and type cells of the points (M7:
///   their kind is unknown).
/// * **Unknown, and so not checked**: M1 hidden or shown, M6 text on drop and its block, M7 the kind of the points, M8 control handles, M9 how it
///   resizes, M10 default values and prompts, M11 what two items do, M12 behaviour, M13 style, M14 layers, M15 the other stencils' masters of related
///   names.
#[test]
fn the_decision_walks_from_more_shapes_to_a_diacraft_file_and_back() {
    walk("diacraft");
}

#[test]
fn the_decision_walks_from_more_shapes_to_a_vsdx_file_and_back() {
    walk("vsdx");
}

#[test]
fn the_decision_walks_from_more_shapes_to_an_odg_file_and_back() {
    walk("odg");
}
