//! Basic Flowchart against its specification: its test vectors (BF-nn.V1) and the facts it gives of each master (M5, M7, M10, M11, M13, M14),
//! held through the commands a person's program runs. The expected values are written out here from the spec.

use serde_json::{Value, json};

use crate::Session;
use crate::draw::connection_points;
use crate::stencil::{FLOWCHART_ID, Units, find_master};

/// The seven rows, as `shapedata.list` words their kinds.
const SEVEN: [(&str, &str); 7] = [
    ("Cost", "currency"),
    ("Process Number", "number"),
    ("Owner", "string"),
    ("Function", "string"),
    ("Start Date", "date"),
    ("End Date", "date"),
    ("Status", "variable_list"),
];

const PROPERTIES: &[&str] = &["Properties"];
const SIDES: &[(f64, f64)] = &[(0.0, 0.5), (1.0, 0.5), (0.5, 0.0), (0.5, 1.0)];
const FLOW: &[&str] = &["Flowchart"];
const BOTH: &[&str] = &["Connector", "Flowchart"];

/// DiaCraft's order; the Dynamic connector, hidden, is DiaCraft's connector.
const MASTERS: [Master; 14] = [
    Master { us: Some((1.0, 0.75)), ..main("process", "Process", (25.0, 15.0), SIDES) },
    Master { us: Some((1.0, 0.75)), ..main("decision", "Decision", (25.0, 15.0), &[(0.0, 0.5), (1.0, 0.5), (0.5, 1.0), (0.5, 0.0)]) },
    main("terminator", "Start/End", (25.0, 10.0), &[(0.5, 0.0), (0.5, 1.0), (0.0, 0.5), (1.0, 0.5)]),
    main("data", "Data", (25.0, 15.0), SIDES),
    main("document", "Document", (25.0, 15.0), &[(0.0, 0.5), (1.0, 0.5), (0.5, 1.0), (0.5, 0.125)]),
    main("predefined_process", "Subprocess", (25.0, 15.0), SIDES),
    Master {
        seven: false,
        layers: BOTH,
        ..main("on_page_reference", "On-Page Reference", (9.0, 9.0), &[(0.0, 0.5), (0.5, 0.0), (1.0, 0.5), (0.5, 1.0)])
    },
    Master {
        seven: false,
        layers: BOTH,
        items: &["Outgoing", "Incoming", "Circle", "Arrow", "Properties"],
        ..main("off_page_reference", "Off-Page Reference", (12.0, 12.0), &[(0.5, 1.0), (1.0, 0.5), (0.5, 0.0), (0.0, 0.5)])
    },
    main("database", "Database", (25.0, 15.0), &[(0.0, 0.5), (0.5, 1.0), (0.5, 0.0), (1.075, 0.5), (1.0, 0.5)]),
    main("external_data", "External Data", (25.0, 15.0), &[(0.0, 0.5), (0.5, 1.0), (0.5, 0.0), (0.925, 0.5)]),
    main("custom_1", "Custom 1", (25.0, 15.0), &[(0.0, 0.5), (1.0, 0.5), (0.5, 0.0), (0.5, 0.8)]),
    main("custom_2", "Custom 2", (25.0, 15.0), &[(0.12, 0.5), (0.88, 0.5), (0.5, 0.0), (0.5, 1.0)]),
    main("custom_3", "Custom 3", (25.0, 15.0), SIDES),
    main("custom_4", "Custom 4", (25.0, 15.0), SIDES),
];

const EXTRAS: [&str; 9] =
    ["multiple_documents", "manual_input", "manual_operation", "preparation", "internal_storage", "delay", "display", "summing_junction", "or"];

struct Master {
    /// The id the stencil lists it by, and the name it shows.
    id: &'static str,
    name: &'static str,
    /// The metric size of the spec, in millimetres, and the US size where one is evidenced (inches).
    mm: (f64, f64),
    us: Option<(f64, f64)>,
    /// M7: the connection points in order, as shares of the width and height.
    points: &'static [(f64, f64)],
    seven: bool,
    /// M11: the items the menu shows on a fresh drop.
    items: &'static [&'static str],
    layers: &'static [&'static str],
}

/// What the vectors read of a connector: its span in inches, its connection points, its menu rows, its text size in points and alignment, its layers and its routing cells.
#[derive(Debug, PartialEq)]
struct Connector {
    span: (f64, f64),
    points: usize,
    rows: Vec<String>,
    text: (Option<f64>, Option<f64>, Option<f64>),
    layers: Vec<String>,
    routing: (Option<f64>, Option<f64>),
}

/// A page of millimetres, which is what chooses a master's metric size.
pub(in crate::stencil) fn metric(s: &mut Session) {
    run(s, "page.scale", json!({"page": 1, "paper": 1, "paper_unit": "mm", "drawing": 1, "drawing_unit": "mm"}));
}

/// A blank US drawing with Basic Flowchart open: a blank drawing takes the system's measurement region and opens no stencil.
pub(in crate::stencil) fn blank() -> Session {
    let mut s = Session::new();
    run(&mut s, "file.new", json!({"units": "us"}));
    run(&mut s, "stencil.open", json!({"id": FLOWCHART_ID}));
    s
}

pub(in crate::stencil) fn run(s: &mut Session, command: &str, params: Value) -> Value {
    s.execute(command, &params).unwrap_or_else(|e| panic!("{command} {params}: {e}"))
}

fn drop(s: &mut Session, master: &str) -> u32 {
    let answer = run(s, "shape.drop", json!({"master": master, "stencil": FLOWCHART_ID, "page": 1, "x": 4.0, "y": 4.0}));
    u32::try_from(answer["id"].as_u64().unwrap()).unwrap()
}

/// The address of a cell by the name these tests write: `Char.Size` in the first character row, `User.DefaultWidth` as the value of that `User` row, any other name a cell of the shape.
fn address(cell: &str) -> diacraft_doc::CellAddr {
    use diacraft_doc::{CellAddr, RowKey};
    match cell.split_once('.') {
        Some(("Char", name)) => CellAddr::in_row("Character", None, RowKey::Ix(0), name),
        Some(("Para", name)) => CellAddr::in_row("Paragraph", None, RowKey::Ix(0), name),
        Some(("User", row)) => CellAddr::in_row("User", None, RowKey::Name(row.into()), "Value"),
        _ => CellAddr::direct(cell),
    }
}

/// The number a cell of the shape holds, in inches or its plain value.
pub(in crate::stencil) fn number(s: &mut Session, id: u32, cell: &str) -> f64 {
    let doc = s.document().unwrap();
    let at = doc.find_shape(diacraft_doc::Owner::Page(1), id).unwrap();
    let res = diacraft_doc::Resolver::new(doc);
    let found = res.resolve(&diacraft_doc::SheetRef::Shape(at), &address(cell)).unwrap_or_else(|| panic!("no {cell}"));
    found.value.cell.and_then(|c| c.value.as_ref()).and_then(diacraft_doc::Value::number).unwrap_or_else(|| panic!("{cell} holds no number"))
}

/// A connection point as shares of the shape's width and height from its lower left corner, rounded to a thousandth.
fn shares(s: &mut Session, id: u32) -> Vec<(f64, f64)> {
    let (w, h) = (number(s, id, "Width"), number(s, id, "Height"));
    let (x0, y0) = (number(s, id, "PinX") - w / 2.0, number(s, id, "PinY") - h / 2.0);
    let round = |v: f64| (v * 1000.0).round() / 1000.0;
    connection_points(s.document().unwrap(), 1, id).iter().map(|p| (round((p.x - x0) / w), round((p.y - y0) / h))).collect()
}

/// The layers the shape is on, by name.
pub(in crate::stencil) fn layers(s: &mut Session, id: u32) -> Vec<String> {
    let doc = s.document().unwrap();
    let table = crate::draw::layers::read_layers(doc, 1).unwrap();
    let at = doc.find_shape(diacraft_doc::Owner::Page(1), id).unwrap();
    let mut names: Vec<String> = crate::draw::layers::shape_layers(doc.shape(&at).unwrap())
        .iter()
        .map(|ix| table.iter().find(|l| l.ix == *ix).unwrap().name.clone())
        .collect();
    names.sort();
    names
}

pub(in crate::stencil) fn menu(s: &mut Session, id: u32) -> Vec<String> {
    run(s, "shape.actions", json!({"id": id}))["items"].as_array().unwrap().iter().map(|i| i["label"].as_str().unwrap().to_owned()).collect()
}

/// Every item a `shape.actions` answer lists, those of a submenu after the item that opens it.
pub(in crate::stencil) fn every_item(answer: &Value) -> Vec<Value> {
    let inside = |item: &Value| item["children"].as_array().unwrap().clone();
    answer["items"].as_array().unwrap().iter().flat_map(|item| std::iter::once(item.clone()).chain(inside(item))).collect()
}

pub(in crate::stencil) fn data(s: &mut Session, id: u32) -> Vec<(String, String)> {
    run(s, "shapedata.list", json!({"id": id, "page": 1}))["fields"]
        .as_array()
        .unwrap()
        .iter()
        .map(|f| (f["label"].as_str().unwrap().to_owned(), f["type"].as_str().unwrap().to_owned()))
        .collect()
}

const fn main(id: &'static str, name: &'static str, mm: (f64, f64), points: &'static [(f64, f64)]) -> Master {
    Master { id, name, mm, us: None, points, seven: true, items: PROPERTIES, layers: FLOW }
}

#[test]
fn bf_v1_the_stencil_shows_the_fourteen_in_the_specs_order_with_diacrafts_own_nine_among_them() {
    let s = blank();
    let listed = crate::stencil::list_with(s.stencils());
    let flowchart = listed["stencils"].as_array().unwrap().iter().find(|e| e["id"] == FLOWCHART_ID).unwrap();
    let shown: Vec<(&str, &str)> =
        flowchart["masters"].as_array().unwrap().iter().map(|m| (m["id"].as_str().unwrap(), m["name"].as_str().unwrap())).collect();
    let reference: Vec<(&str, &str)> = shown.iter().copied().filter(|(id, _)| !EXTRAS.contains(id)).collect();
    assert_eq!(reference, MASTERS.map(|m| (m.id, m.name)));
    assert_eq!(shown.len(), MASTERS.len() + EXTRAS.len());
}

#[test]
fn each_master_drops_at_the_specs_metric_size_and_its_evidenced_us_size() {
    let mut wrong = Vec::new();
    for m in &MASTERS {
        for units in [Units::Metric, Units::Us] {
            let mut s = blank();
            if units == Units::Metric {
                metric(&mut s);
            }
            let id = drop(&mut s, m.id);
            let want = match (units, m.us) {
                (Units::Us, Some(us)) => us,
                _ => (m.mm.0 / 25.4, m.mm.1 / 25.4),
            };
            let got = (number(&mut s, id, "Width"), number(&mut s, id, "Height"));
            if (got.0 - want.0).abs() > 1e-9 || (got.1 - want.1).abs() > 1e-9 {
                wrong.push(format!("{} {units:?}: {got:?}, expected {want:?}", m.id));
            }
        }
    }
    assert!(wrong.is_empty(), "{}", wrong.join("\n"));
}

#[test]
fn each_master_has_the_specs_connection_points_data_menu_layers_text_and_line() {
    let mut wrong = Vec::new();
    for m in &MASTERS {
        let mut s = blank();
        metric(&mut s);
        let id = drop(&mut s, m.id);
        let points = shares(&mut s, id);
        if points != m.points {
            wrong.push(format!("{} V2 points {points:?}", m.id));
        }
        let rows = data(&mut s, id);
        let want: Vec<(String, String)> = if m.seven { SEVEN.iter().map(|(a, b)| ((*a).to_owned(), (*b).to_owned())).collect() } else { Vec::new() };
        if rows != want {
            wrong.push(format!("{} V3 data {rows:?}", m.id));
        }
        let items = menu(&mut s, id);
        if items != m.items {
            wrong.push(format!("{} V4 menu {items:?}", m.id));
        }
        let size = number(&mut s, id, "Char.Size");
        if (size - 8.0 / 72.0).abs() > 1e-9 {
            wrong.push(format!("{} V5 text {size}", m.id));
        }
        for margin in ["LeftMargin", "RightMargin", "TopMargin", "BottomMargin"] {
            let got = number(&mut s, id, margin);
            if (got - 2.0 / 72.0).abs() > 1e-9 {
                wrong.push(format!("{} M6 {margin} {got}", m.id));
            }
        }
        let weight = number(&mut s, id, "LineWeight");
        if (weight - 0.24 / 72.0).abs() > 1e-9 {
            wrong.push(format!("{} M13 line {weight}", m.id));
        }
        let kind = number(&mut s, id, "ObjType");
        if kind != 1.0 {
            wrong.push(format!("{} M12 ObjType {kind}", m.id));
        }
        let on = layers(&mut s, id);
        if on != m.layers {
            wrong.push(format!("{} V6 layers {on:?}", m.id));
        }
    }
    assert!(wrong.is_empty(), "{}", wrong.join("\n"));
}

#[test]
fn the_user_rows_hold_the_default_size_of_the_drop() {
    for (master, mm) in [("process", (25.0, 15.0)), ("terminator", (25.0, 10.0)), ("custom_1", (25.0, 15.0))] {
        let mut s = blank();
        metric(&mut s);
        let id = drop(&mut s, master);
        for (cell, want) in [("User.DefaultWidth", mm.0), ("User.DefaultHeight", mm.1), ("User.ResizeTxtHeight", mm.1)] {
            let got = number(&mut s, id, cell) * 25.4;
            assert!((got - want).abs() < 1e-6, "{master} {cell}: {got}");
        }
    }
    let mut s = blank();
    let id = drop(&mut s, "off_page_reference");
    assert_eq!(number(&mut s, id, "User.ShapeAppearance"), 1.0);
    assert_eq!(number(&mut s, id, "LockAspect"), 1.0);
}

/// A widened Process keeps its height, its two resize rows stay hidden (when they show is not known), and the restore command puts the drop size back in one step.
#[test]
fn restoring_the_default_size_puts_a_widened_process_back_and_the_resize_rows_stay_hidden() {
    let mut s = blank();
    metric(&mut s);
    let id = drop(&mut s, "process");
    assert_eq!(menu(&mut s, id), ["Properties"]);
    run(&mut s, "shape.resize", json!({"id": id, "page": 1, "x": 1.0, "y": 1.0, "width": 1.234, "height": 15.0 / 25.4}));
    assert!((number(&mut s, id, "Height") - 15.0 / 25.4).abs() < 1e-9, "the sides resize independently");
    assert_eq!(menu(&mut s, id), ["Properties"]);
    run(&mut s, "shape.restore_default_size", json!({"id": id, "page": 1}));
    assert!((number(&mut s, id, "Width") - 25.0 / 25.4).abs() < 1e-9);
    assert!((number(&mut s, id, "Height") - 15.0 / 25.4).abs() < 1e-9);
    run(&mut s, "edit.undo", json!({}));
    assert!((number(&mut s, id, "Width") - 1.234).abs() < 1e-9, "one step");
}

#[test]
fn the_reference_names_and_diacrafts_old_names_find_the_same_masters() {
    for (key, id) in [
        ("Start/End", "terminator"),
        ("Terminator", "terminator"),
        ("terminator", "terminator"),
        ("Subprocess", "predefined_process"),
        ("Predefined Process", "predefined_process"),
        ("predefined_process", "predefined_process"),
        ("On-page reference", "on_page_reference"),
        ("Off-page reference", "off_page_reference"),
        ("External Data", "external_data"),
        ("Custom 1", "custom_1"),
    ] {
        let mut s = blank();
        let answer = run(&mut s, "shape.drop", json!({"master": key, "stencil": FLOWCHART_ID, "page": 1, "x": 2.0, "y": 2.0}));
        assert_eq!(find_master(key).map(|m| m.id), Some(id), "{key}");
        assert!(answer["id"].is_u64(), "{key}: {answer}");
    }
}

#[test]
fn an_older_drawings_master_identities_are_the_ones_the_masters_still_have() {
    // The series and ordinal of the base: a drawing saved before keeps matching its master. Terminator, Data, Document, Predefined Process and Database, rebuilt since, write
    // new ordinals and keep none of these (`catalogue_tests::renewed`).
    assert_eq!(find_master("process").unwrap().guid(), "{D1AC0002-0000-4000-8000-000000000001}");
}

#[test]
fn the_six_quick_shapes_are_the_references() {
    let mut s = blank();
    let answer = run(&mut s, "stencil.quick", json!({"stencil": FLOWCHART_ID}));
    let names: Vec<&str> = answer["stencils"][0]["masters"].as_array().unwrap().iter().map(|m| m["id"].as_str().unwrap()).collect();
    assert_eq!(names, ["process", "decision", "predefined_process", "terminator", "document", "data"]);
}

#[test]
fn a_saved_drawing_keeps_the_size_data_menu_and_layers_of_a_dropped_master() {
    for format in ["vsdx", "diacraft", "odg"] {
        let mut s = blank();
        metric(&mut s);
        let id = drop(&mut s, "terminator");
        let path = std::env::temp_dir().join(format!("diacraft-b01-bf-{}-{format}.{format}", std::process::id()));
        run(&mut s, "file.save_as", json!({"path": path}));
        let mut again = Session::new();
        let opened = again.execute("file.open", &json!({"path": path}));
        // The file is the test's own and goes whatever it holds.
        std::fs::remove_file(&path).unwrap();
        opened.unwrap();
        assert!((number(&mut again, id, "Width") - 25.0 / 25.4).abs() < 1e-6, "{format}");
        assert!((number(&mut again, id, "Height") - 10.0 / 25.4).abs() < 1e-6, "{format}");
        assert_eq!(data(&mut again, id).len(), 7, "{format}");
        assert_eq!(menu(&mut again, id), ["Properties"], "{format}");
        assert_eq!(layers(&mut again, id), ["Flowchart"], "{format}");
    }
}

/// A cell of a shape on page 1, if the shape holds it or takes it from its styles.
fn held(s: &mut Session, id: u32, cell: &str) -> Option<f64> {
    let doc = s.document()?;
    let at = doc.find_shape(diacraft_doc::Owner::Page(1), id)?;
    let res = diacraft_doc::Resolver::new(doc);
    let found = res.resolve(&diacraft_doc::SheetRef::Shape(at), &address(cell))?;
    found.value.cell.and_then(|c| c.value.as_ref()).and_then(diacraft_doc::Value::number)
}

fn connector(s: &mut Session, answer: &Value) -> Connector {
    let id = u32::try_from(answer["id"].as_u64().unwrap()).unwrap();
    let round = |v: f64| (v * 1.0e6).round() / 1.0e6;
    let span = (round(number(s, id, "EndX") - number(s, id, "BeginX")), round(number(s, id, "EndY") - number(s, id, "BeginY")));
    let points = crate::draw::connection_points(s.document().unwrap(), 1, id).len();
    let rows = menu(s, id);
    let text =
        (held(s, id, "Char.Size").map(|inches| (inches * 72.0 * 100.0).round() / 100.0), held(s, id, "Para.HorzAlign"), held(s, id, "VerticalAlign"));
    let layers = layers(s, id);
    let routing = (held(s, id, "ObjType"), held(s, id, "GlueType"));
    Connector { span, points, rows, text, layers, routing }
}

/// On the connector's own path: the Dynamic connector the reference hides in the stencil is DiaCraft's connector, asked for with the flowchart context. A start and no end
/// gives the diagonal of 35.92 mm; no connection point; no `Actions` row (the window's connector menu holds Right-Angle, Straight, Curved and Reset Connector); 8 pt centred text;
/// V5: the layer Connector; M12: `ObjType` 2 and `GlueType` 2. The window's Connector tool sends the context `tool` (`integration-tests/crates/ui-egui/it/stencils/connector_flowchart.rs`).
#[test]
fn bf_15_a_flowchart_connector_is_the_reference_dynamic_connector() {
    let mut s = blank();
    metric(&mut s);
    let answer = run(&mut s, "connector.add", json!({"page": 1, "context": "flowchart", "from": {"x": 2.0, "y": 3.0}}));
    let got = connector(&mut s, &answer);
    assert!((got.span.0.hypot(got.span.1) * 25.4 - 35.92).abs() < 0.005, "{got:?}");
    let want = Connector {
        span: (1.0, -1.0),
        points: 0,
        rows: Vec::new(),
        text: (Some(8.0), Some(1.0), Some(1.0)),
        layers: vec!["Connector".to_owned()],
        routing: (Some(2.0), Some(2.0)),
    };
    assert_eq!(got, want);
    assert!(answer.get("notes").is_none(), "{answer}");
    // One step: undo takes the connector, its text and the layer away.
    run(&mut s, "edit.undo", json!({}));
    assert!(crate::draw::layers::read_layers(s.document().unwrap(), 1).unwrap().is_empty());
    // Ends that are given are kept exactly, in either context.
    for context in ["flowchart", "tool"] {
        let answer = run(&mut s, "connector.add", json!({"page": 1, "context": context, "from": {"x": 1.0, "y": 1.0}, "to": {"x": 4.0, "y": 2.0}}));
        let got = connector(&mut s, &answer);
        assert_eq!(got, Connector { span: (3.0, 1.0), rows: want.rows.clone(), layers: want.layers.clone(), ..want }, "{context}");
    }
}

#[test]
fn bf_15_a_connector_with_no_context_is_as_it_was_and_the_context_is_held_to_its_word() {
    let mut s = blank();
    metric(&mut s);
    let answer = run(&mut s, "connector.add", json!({"page": 1, "from": {"x": 2.0, "y": 3.0}, "to": {"x": 3.0, "y": 2.0}}));
    let got = connector(&mut s, &answer);
    assert_eq!((got.text.0, got.layers), (Some(12.0), Vec::new()), "the connector style's text, and no layer");
    let before = s.revision();
    for refused in [
        json!({"page": 1, "from": {"x": 2.0, "y": 3.0}}),
        json!({"page": 1, "context": "bpmn", "from": {"x": 2.0, "y": 3.0}, "to": {"x": 3.0, "y": 2.0}}),
        json!({"page": 1, "context": "flowchart", "from": {"id": answer["id"]}}),
        json!({"page": 1, "context": "tool", "from": {"x": 2.0, "y": 3.0}}),
    ] {
        assert!(s.execute("connector.add", &refused).is_err(), "{refused}");
    }
    assert_eq!(s.revision(), before, "a refused call writes nothing");
}

/// On the Decision too, and by the menu's own row where a person shows it: the row runs the same effect.
#[test]
fn restoring_the_default_size_puts_a_widened_decision_back_on_a_us_page_by_its_row_too() {
    let mut s = blank();
    let id = drop(&mut s, "decision");
    run(&mut s, "shape.resize", json!({"id": id, "page": 1, "x": 1.0, "y": 1.0, "width": 1.25, "height": 1.0}));
    run(&mut s, "shape.restore_default_size", json!({"id": id, "page": 1}));
    assert!((number(&mut s, id, "Width") - 1.0).abs() < 1e-9 && (number(&mut s, id, "Height") - 0.75).abs() < 1e-9);
    run(&mut s, "shape.resize", json!({"id": id, "page": 1, "x": 1.0, "y": 1.0, "width": 1.25, "height": 0.75}));
    run(&mut s, "sheet.set_cell", json!({"id": id, "cell": "Actions.SetDefaultSize.Invisible", "formula": "FALSE"}));
    run(&mut s, "shape.run_action", json!({"id": id, "page": 1, "row": "SetDefaultSize"}));
    assert!((number(&mut s, id, "Width") - 1.0).abs() < 1e-9);
}

/// The labels the shape's menu ticks.
fn ticked(s: &mut Session, id: u32) -> Vec<String> {
    let answer = run(s, "shape.actions", json!({"id": id, "page": 1}));
    let items = answer["items"].as_array().unwrap();
    items.iter().filter(|i| i["checked"] == true).map(|i| i["label"].as_str().unwrap().to_owned()).collect()
}

/// M11: the Off-Page Reference's four rows choose its form, one of them ticked, each a step of its own.
#[test]
fn the_off_page_references_menu_chooses_its_form() {
    let mut s = blank();
    let id = drop(&mut s, "off_page_reference");
    assert_eq!(ticked(&mut s, id), ["Outgoing"]);
    for (row, label, value) in
        [("Row_3", "Circle", 3.0), ("Row_4", "Arrow", 4.0), ("Row_2", "Incoming", 2.0), ("Row_1", "Outgoing", 1.0), ("Row_3", "Circle", 3.0)]
    {
        run(&mut s, "shape.run_action", json!({"id": id, "page": 1, "row": row}));
        assert_eq!(number(&mut s, id, "User.ShapeAppearance"), value, "{row}");
        assert_eq!(ticked(&mut s, id), [label]);
    }
    run(&mut s, "edit.undo", json!({}));
    assert_eq!((number(&mut s, id, "User.ShapeAppearance"), ticked(&mut s, id)), (1.0, vec!["Outgoing".to_owned()]));
}
