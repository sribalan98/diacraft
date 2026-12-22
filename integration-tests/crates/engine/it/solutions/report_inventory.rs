//! The tenth Shape Report, Inventory, which counts the shapes of a page that come from a master and DiaCraft's own connectors, by the name of the master
//! (part E, and the vectors but the window's and the command line's).
//!
//! Fixture **I** is made by the commands a person uses: a new drawing in US units; on page "Plan" three Rectangles and two Circles of the basic shapes,
//! a connector from the first rectangle to the first circle, a Triangle and a Square grouped, and a rectangle drawn with the Rectangle tool; a page
//! "Store" with one Rectangle; and a background page "BG" behind "Plan" with one Octagon. The pages of the other vectors are made in code, with masters
//! of the names the vectors give.

use std::sync::Arc;

use diacraft_doc::{CellName, Document, Master, Shape, ShapeList, ShapeType};
use diacraft_engine::Session;
use diacraft_engine::report;
use serde_json::{Value, json};

use crate::support::native_common::Dir;
use crate::{run, snapshot};

const BOM: &str = "\u{feff}";

/// The rows.
const V11_ROWS: [(&str, &str); 5] = [("Circle", "2"), ("Dynamic connector", "1"), ("Rectangle", "3"), ("Square", "1"), ("Triangle", "1")];

const WHAT_IT_COUNTS: &str = " It counts the shapes that come from a master, and connectors.";

fn id_of(answer: &Value) -> u32 {
    u32::try_from(answer["id"].as_u64().unwrap_or_else(|| panic!("no id in {answer}"))).unwrap()
}

fn drop(s: &mut Session, page: u32, master: &str, x: f64, y: f64) -> u32 {
    id_of(&run(s, "shape.drop", json!({"master": master, "page": page, "x": x, "y": y})))
}

fn first_page(s: &Session) -> u32 {
    s.document().unwrap().pages.iter().find(|p| !p.background).unwrap().id
}

/// Fixture I.
fn fixture_i() -> Session {
    let mut s = Session::isolated();
    run(&mut s, "file.new", json!({"units": "us"}));
    let plan = first_page(&s);
    run(&mut s, "page.rename", json!({"id": plan, "name": "Plan"}));
    let first_rectangle = drop(&mut s, plan, "rectangle", 1.0, 1.0);
    drop(&mut s, plan, "rectangle", 2.0, 1.0);
    drop(&mut s, plan, "rectangle", 3.0, 1.0);
    let first_circle = drop(&mut s, plan, "circle", 1.0, 4.0);
    drop(&mut s, plan, "circle", 2.0, 4.0);
    run(&mut s, "connector.add", json!({"from": {"id": first_rectangle}, "to": {"id": first_circle}}));
    let triangle = drop(&mut s, plan, "triangle", 5.0, 5.0);
    let square = drop(&mut s, plan, "square", 6.5, 5.0);
    run(&mut s, "shape.group", json!({"ids": [triangle, square]}));
    run(&mut s, "shape.draw", json!({"page": plan, "tool": "rectangle", "points": [[5.0, 1.0], [6.0, 2.0]]}));
    let store = u32::try_from(run(&mut s, "page.add", json!({"name": "Store"}))["id"].as_u64().unwrap()).unwrap();
    drop(&mut s, store, "rectangle", 2.0, 2.0);
    let back = u32::try_from(run(&mut s, "page.add", json!({"name": "BG", "background": true}))["id"].as_u64().unwrap()).unwrap();
    drop(&mut s, back, "octagon", 2.0, 2.0);
    run(&mut s, "page.background", json!({"page": plan, "background": back}));
    s
}

fn inventory(s: &mut Session, more: Value) -> Value {
    let mut params = json!({"report": "inventory"});
    if let (Some(map), Value::Object(more)) = (params.as_object_mut(), more) {
        map.extend(more);
    }
    run(s, "report.run", params)
}

fn export(s: &mut Session, dir: &Dir, report: &str, file: &str, more: Value) -> (Value, String) {
    let path = dir.path(file);
    let mut params = json!({"report": report, "path": path});
    if let (Some(map), Value::Object(more)) = (params.as_object_mut(), more) {
        map.extend(more);
    }
    (run(s, "report.export", params), path)
}

fn text_of(path: &str) -> String {
    String::from_utf8(std::fs::read(path).unwrap()).unwrap()
}

/// The rows of a run's answer as (name, quantity).
fn rows(answer: &Value) -> Vec<(String, String)> {
    answer["rows"].as_array().unwrap().iter().map(|r| (r[0].as_str().unwrap().to_owned(), r[1].as_str().unwrap().to_owned())).collect()
}

fn owned(rows: &[(&str, &str)]) -> Vec<(String, String)> {
    rows.iter().map(|(a, b)| ((*a).to_owned(), (*b).to_owned())).collect()
}

/// A master of the drawing named `name`, whose part is one plain shape.
fn master(id: u32, name: &str) -> Master {
    Master {
        id,
        name: Some(Arc::from(name)),
        name_u: Some(Arc::from(name)),
        shapes: ShapeList::from_vec(vec![Arc::new(Shape::new(1))]),
        ..Master::default()
    }
}

/// An instance of the master `master`, of `ID` `id`.
fn instance(id: u32, master: u32) -> Shape {
    Shape { master: Some(master), ..Shape::new(id) }
}

/// A session on a document whose masters are `masters` and whose first page, named "Plan", holds `shapes`.
fn session_with(masters: Vec<Master>, shapes: Vec<Shape>) -> Session {
    let mut doc: Document = diacraft_engine::snap::blank_drawing();
    for m in masters {
        doc.add_master(m).unwrap();
    }
    let page = doc.pages.get_mut(0).map(Arc::make_mut).unwrap();
    page.name = Arc::from("Plan");
    for shape in shapes {
        page.push_shape(Arc::new(shape));
    }
    Session::with_test_document(doc).unwrap()
}

/// On fixture I the Inventory answers its two columns and a row for each master's name in name order, the connector in the row "Dynamic connector";
/// the group and the drawn rectangle are read and not counted (`matched` 8, `read` 10), and the shapes of "Store" and of the background page are not read.
#[test]
fn rpt_v11_the_inventory_of_fixture_i_counts_the_page_by_master() {
    let mut s = fixture_i();
    let answer = inventory(&mut s, json!({}));
    assert_eq!(answer["columns"], json!([{"key": "master_name", "label": "Master Name"}, {"key": "quantity", "label": "Quantity"}]));
    assert_eq!(rows(&answer), owned(&V11_ROWS), "{answer}");
    assert_eq!(
        (answer["report"].as_str(), answer["name"].as_str(), answer["matched"].as_u64(), answer["read"].as_u64(), answer["cut"].as_bool()),
        (Some("inventory"), Some("Inventory"), Some(8), Some(10), Some(false))
    );
    assert!(answer.get("notes").is_none(), "{answer}");
    assert!(answer.get("message").is_none());
    // Named by its name too, in any letter case.
    assert_eq!(run(&mut s, "report.run", json!({"report": "INVENTORY"}))["report"], "inventory");
}

/// The file of fixture I's Inventory: the byte order mark, `Master Name,Quantity` and a record for each row, each ended by CR LF, and no record
/// for the shapes with no master's name.
#[test]
fn rpt_v12_the_inventory_of_fixture_i_is_the_specified_file() {
    let mut s = fixture_i();
    let dir = Dir::new();
    let (answer, path) = export(&mut s, &dir, "inventory", "inv.csv", json!({}));
    let expected = format!("{BOM}Master Name,Quantity\r\nCircle,2\r\nDynamic connector,1\r\nRectangle,3\r\nSquare,1\r\nTriangle,1\r\n");
    assert_eq!(text_of(&path), expected);
    assert_eq!(
        (answer["pages"].as_u64(), answer["matched"].as_u64(), answer["rows"].as_u64(), answer["cut"].as_bool()),
        (Some(1), Some(8), Some(5), Some(false))
    );
    assert_eq!(answer["notes"], json!([]), "no note");
    assert_eq!(answer["bytes"].as_u64(), Some(expected.len() as u64));
}

/// With every page, a Page column first and a record for each page and kind; the background page is not read.
#[test]
fn rpt_v13_all_pages_write_a_record_for_each_page_and_kind() {
    let mut s = fixture_i();
    let dir = Dir::new();
    let (answer, path) = export(&mut s, &dir, "inventory", "inv.csv", json!({"scope": "all"}));
    let expected = format!(
        "{BOM}Page,Master Name,Quantity\r\nPlan,Circle,2\r\nPlan,Dynamic connector,1\r\nPlan,Rectangle,3\r\nPlan,Square,1\r\nPlan,Triangle,1\r\nStore,Rectangle,1\r\n"
    );
    assert_eq!(text_of(&path), expected);
    assert_eq!(
        (answer["pages"].as_u64(), answer["matched"].as_u64(), answer["rows"].as_u64(), answer["cut"].as_bool()),
        (Some(2), Some(9), Some(6), Some(false))
    );
}

/// Names go by their text from A to Z (a digit is a character), masters of one name share a row, and names that differ in letter case
/// are two rows, next to each other.
#[test]
fn rpt_v14_names_sort_by_text_and_masters_of_one_name_share_a_row() {
    let names = ["5-Point Star", "16-Point Star", "24-Point Star", "rectangle", "Rectangle", "Rectangle"];
    let masters: Vec<Master> = names.iter().zip(1_u32..).map(|(name, id)| master(id, name)).collect();
    let shapes: Vec<Shape> = (1_u32..=6).map(|id| instance(id, id)).collect();
    let mut s = session_with(masters, shapes);
    let answer = inventory(&mut s, json!({}));
    assert_eq!(
        rows(&answer),
        owned(&[("16-Point Star", "1"), ("24-Point Star", "1"), ("5-Point Star", "1"), ("Rectangle", "2"), ("rectangle", "1")]),
        "{answer}"
    );
    assert_eq!(answer["matched"], 6);
}

/// A master's instance that is a group counts once, by its master's name: its members stand for the master's shapes and do not count.
#[test]
fn rpt_v15_an_instance_that_is_a_group_counts_once() {
    let mut member_a = Shape::new(2);
    member_a.kind = ShapeType::Shape;
    let mut member_b = Shape::new(3);
    member_b.kind = ShapeType::Shape;
    let group = Shape { kind: ShapeType::Group, children: ShapeList::from_vec(vec![Arc::new(member_a), Arc::new(member_b)]), ..Shape::new(1) };
    let master = Master { id: 4, name: Some(Arc::from("Pump skid")), shapes: ShapeList::from_vec(vec![Arc::new(group)]), ..Master::default() };
    let parts = vec![Arc::new(Shape { master_shape: Some(2), ..Shape::new(11) }), Arc::new(Shape { master_shape: Some(3), ..Shape::new(12) })];
    let placed = Shape { kind: ShapeType::Group, master: Some(4), master_shape: Some(1), children: ShapeList::from_vec(parts), ..Shape::new(10) };
    let mut s = session_with(vec![master], vec![placed]);
    let answer = inventory(&mut s, json!({}));
    assert_eq!(rows(&answer), owned(&[("Pump skid", "1")]), "{answer}");
    assert_eq!((answer["matched"].as_u64(), answer["read"].as_u64()), (Some(1), Some(3)), "the parts are read and not counted");
}

/// A shape on a layer that is not visible counts; a guide is read and does not.
#[test]
fn rpt_v16_a_hidden_layer_and_a_guide_count() {
    let mut s = Session::isolated();
    run(&mut s, "file.new", json!({"units": "us"}));
    let page = first_page(&s);
    let rectangle = drop(&mut s, page, "rectangle", 2.0, 2.0);
    run(&mut s, "layer.add", json!({"name": "Hidden", "page": page}));
    run(&mut s, "layer.assign", json!({"ids": [rectangle], "layers": ["Hidden"], "page": page}));
    run(&mut s, "layer.set", json!({"layer": "Hidden", "visible": false, "page": page}));
    run(&mut s, "guide.add", json!({"page": page, "orientation": "vertical", "at": 6.0}));
    let answer = inventory(&mut s, json!({}));
    assert_eq!(rows(&answer), owned(&[("Rectangle", "1")]), "{answer}");
    assert_eq!((answer["matched"].as_u64(), answer["read"].as_u64()), (Some(1), Some(2)), "the guide is read and not counted");
}

/// On a blank page Inventory answers nothing matched in the run's words, places nothing and records no undo step; the export writes
/// no file and answers in the same form, for Inventory and for the Asset report, on a page and on every page.
#[test]
fn rpt_v17_a_blank_page_counts_nothing_and_every_export_says_so_in_the_runs_form() {
    let mut s = Session::isolated();
    run(&mut s, "file.new", json!({"units": "us"}));
    run(&mut s, "page.add", json!({"name": "Second"}));
    let before = snapshot(&s);
    for more in [json!({}), json!({"place": true})] {
        let answer = inventory(&mut s, more);
        assert_eq!((answer["matched"].as_u64(), answer["rows"].clone()), (Some(0), json!([])), "{answer}");
        assert_eq!(answer["message"], "No shape on the page matches the report \"Inventory\", so nothing was placed.");
        assert!(answer.get("id").is_none(), "nothing is placed: {answer}");
    }
    let after = snapshot(&s);
    assert_eq!(after.document, before.document);
    assert_eq!(after.undo_steps, before.undo_steps, "no undo step");
    let dir = Dir::new();
    let (page, _) = export(&mut s, &dir, "inventory", "inv.csv", json!({}));
    assert_eq!(page["message"], "No shape on the page matches the report \"Inventory\", so no file was written.");
    let (all, _) = export(&mut s, &dir, "inventory", "inv.csv", json!({"scope": "all"}));
    assert_eq!(all["message"], "No shape on any page matches the report \"Inventory\", so no file was written.");
    let (asset, _) = export(&mut s, &dir, "asset-report", "a.csv", json!({}));
    assert_eq!(asset["message"], "No shape on the page matches the report \"Asset report\", so no file was written.");
    let (assets, _) = export(&mut s, &dir, "asset-report", "a.csv", json!({"scope": "all"}));
    assert_eq!(assets["message"], "No shape on any page matches the report \"Asset report\", so no file was written.");
    assert!(dir.files().is_empty(), "no file was written");
}

/// On a page that holds only a rectangle of the Rectangle tool, or only a guide, Inventory counts nothing and its three messages go on
/// with the second sentence (the walk read a shape); the Asset report on the same page keeps its one sentence, and a blank page gets no second sentence.
#[test]
fn rpt_v17_a_page_of_shapes_with_no_master_says_what_inventory_counts() {
    for what in ["rectangle", "guide"] {
        let mut s = Session::isolated();
        run(&mut s, "file.new", json!({"units": "us"}));
        let page = first_page(&s);
        if what == "rectangle" {
            run(&mut s, "shape.draw", json!({"page": page, "tool": "rectangle", "points": [[1.0, 1.0], [2.0, 2.0]]}));
        } else {
            run(&mut s, "guide.add", json!({"page": page, "orientation": "vertical", "at": 6.0}));
        }
        let before = snapshot(&s);
        for more in [json!({}), json!({"place": true})] {
            let answer = inventory(&mut s, more);
            assert_eq!(
                (answer["matched"].as_u64(), answer["read"].as_u64(), answer["rows"].clone()),
                (Some(0), Some(1), json!([])),
                "{what}: {answer}"
            );
            assert_eq!(
                answer["message"],
                format!("No shape on the page matches the report \"Inventory\", so nothing was placed.{WHAT_IT_COUNTS}"),
                "{what}"
            );
            assert!(answer.get("id").is_none(), "{what}: nothing is placed: {answer}");
        }
        let dir = Dir::new();
        for (scope, words) in [(json!({}), "the page"), (json!({"scope": "all"}), "any page")] {
            let (answer, _) = export(&mut s, &dir, "inventory", "inv.csv", scope);
            assert_eq!(
                answer["message"],
                format!("No shape on {words} matches the report \"Inventory\", so no file was written.{WHAT_IT_COUNTS}"),
                "{what}"
            );
            assert_eq!((answer["matched"].as_u64(), answer["rows"].as_u64(), answer["read"].as_u64()), (Some(0), Some(0), Some(1)));
        }
        let (asset, _) = export(&mut s, &dir, "asset-report", "a.csv", json!({}));
        assert_eq!(asset["message"], "No shape on the page matches the report \"Asset report\", so no file was written.", "{what}");
        assert!(dir.files().is_empty(), "{what}: no file was written");
        let after = snapshot(&s);
        assert_eq!(after.document, before.document, "{what}");
        assert_eq!(after.undo_steps, before.undo_steps, "{what}: no undo step");
    }
}

/// For every one of the ten: the export's words on a blank page name the report in quotes, in the form of the run's.
#[test]
fn every_reports_export_on_a_blank_page_names_it_in_quotes() {
    let mut s = Session::isolated();
    run(&mut s, "file.new", json!({"units": "us"}));
    let dir = Dir::new();
    for r in report::REPORTS {
        let (answer, _) = export(&mut s, &dir, r.id, "x.csv", json!({}));
        assert_eq!(answer["message"], format!("No shape on the page matches the report \"{}\", so no file was written.", r.name), "{}", r.id);
    }
}

fn user_text(shape: &Shape, row: &str) -> Option<String> {
    let section = shape.sheet.sections.iter().find(|s| s.name.as_str() == "User")?;
    let found = section.rows.iter().find(|r| r.name.as_deref() == Some(row))?;
    found.cells.get(&CellName::new("Value")).and_then(|c| c.value.as_ref()).map(|v| v.text().to_owned())
}

/// The placed table is one group named `Inventory.<ID>` of 13 members, marked with its report, as one undo step; a second run reads
/// past it and answers the rows.
#[test]
fn rpt_v18_the_placed_table_is_one_group_and_a_second_run_reads_past_it() {
    let mut s = fixture_i();
    let page = first_page(&s);
    let before = snapshot(&s);
    let placed = inventory(&mut s, json!({"place": true}));
    let table = id_of(&placed);
    assert_eq!(snapshot(&s).undo_steps, before.undo_steps + 1, "one undo step");
    let doc = s.document().unwrap();
    let at = doc.find_shape(diacraft_doc::Owner::Page(page), table).unwrap();
    let group = Shape::clone(doc.shape(&at).unwrap());
    assert_eq!(group.kind, ShapeType::Group);
    assert_eq!(group.name.as_deref(), Some(format!("Inventory.{table}").as_str()));
    assert_eq!(group.children.len(), 13, "the frame and 12 cells: two columns, a heading row and five rows");
    assert_eq!(user_text(&group, report::REPORT_ROW).as_deref(), Some("inventory"));
    let again = inventory(&mut s, json!({}));
    assert_eq!(rows(&again), owned(&V11_ROWS), "{again}");
    assert_eq!(again["matched"], 8);
}

/// A master named `+Tee` is guarded in the file, and a name of 200 characters is cut in the run and whole in the file.
#[test]
fn rpt_v19_a_name_is_guarded_in_the_file_and_cut_only_in_the_run() {
    let long = "x".repeat(200);
    let mut s = session_with(vec![master(1, "+Tee"), master(2, &long)], vec![instance(1, 1), instance(2, 2)]);
    let answer = inventory(&mut s, json!({}));
    let got = rows(&answer);
    assert_eq!(got[0], ("+Tee".to_owned(), "1".to_owned()), "a name is not guarded in a run");
    assert_eq!(got[1].0.chars().count(), report::MAX_CELL_CHARS);
    assert!(got[1].0.ends_with('\u{2026}'));
    let dir = Dir::new();
    let (written, path) = export(&mut s, &dir, "inventory", "inv.csv", json!({}));
    assert_eq!(text_of(&path), format!("{BOM}Master Name,Quantity\r\n'+Tee,1\r\n{long},1\r\n"));
    let notes = written["notes"].to_string();
    assert_eq!(written["notes"].as_array().unwrap().len(), 1, "{notes}");
    assert!(notes.contains("1 field that a spreadsheet would run"), "{notes}");
}

/// the list: ten reports, Inventory first and not provisional, with its two columns, then the nine in the order of 0.2.6, each provisional.
#[test]
fn rpt_v20_the_list_gives_ten_reports_inventory_first() {
    let mut s = Session::isolated();
    let listed = run(&mut s, "report.list", json!({}));
    let reports = listed["reports"].as_array().unwrap();
    assert_eq!(reports.len(), 10);
    let first = &reports[0];
    assert_eq!((first["id"].as_str(), first["name"].as_str(), first["provisional"].as_bool()), (Some("inventory"), Some("Inventory"), Some(false)));
    assert_eq!(first["columns"], json!([{"key": "master_name", "label": "Master Name"}, {"key": "quantity", "label": "Quantity"}]));
    assert_eq!(
        first["description"],
        "Counts the shapes of the page that come from a master: one row for each master's name, with how many there are. Connectors count too."
    );
    let ids: Vec<&str> = reports.iter().skip(1).map(|r| r["id"].as_str().unwrap()).collect();
    assert_eq!(
        ids,
        [
            "door-schedule",
            "window-schedule",
            "space-report",
            "asset-report",
            "move-report",
            "equipment-list",
            "pipeline-list",
            "valve-list",
            "instrument-list"
        ]
    );
    assert!(reports.iter().skip(1).all(|r| r["provisional"] == true), "the nine others stay provisional");
    assert_eq!(report::REPORTS[0].id, "inventory");
}

/// 600 kinds: a run keeps the first 500 and says so, and the file holds all 600.
#[test]
fn rpt_v22_a_run_keeps_500_kinds_and_the_file_all_of_them() {
    let masters: Vec<Master> = (1_u32..=600).map(|id| master(id, &format!("M{id:03}"))).collect();
    let shapes: Vec<Shape> = (1_u32..=600).map(|id| instance(id, id)).collect();
    let mut s = session_with(masters, shapes);
    let answer = inventory(&mut s, json!({}));
    let got = rows(&answer);
    assert_eq!(got.len(), 500);
    assert_eq!((got[0].0.as_str(), got[499].0.as_str()), ("M001", "M500"));
    assert_eq!(answer["cut"], true);
    assert_eq!(answer["notes"], json!(["More than 500 kinds of shape are on the page: the report keeps the first 500."]));
    assert_eq!(answer["matched"], 600);
    let dir = Dir::new();
    let (written, path) = export(&mut s, &dir, "inventory", "inv.csv", json!({}));
    assert_eq!((written["rows"].as_u64(), written["cut"].as_bool()), (Some(600), Some(false)));
    let text = text_of(&path);
    assert_eq!(text.matches("\r\n").count(), 601, "the header and 600 records");
    assert!(text.ends_with("M600,1\r\n"));
}

/// A connector of the Connector tool between two free places (inches): no master makes it.
fn connector(s: &mut Session, from: [f64; 2], to: [f64; 2]) -> u32 {
    id_of(&run(s, "connector.add", json!({"from": {"x": from[0], "y": from[1]}, "to": {"x": to[0], "y": to[1]}})))
}

/// A shape drawn with `tool` between two places (inches).
fn draw(s: &mut Session, page: u32, tool: &str, from: [f64; 2], to: [f64; 2]) -> u32 {
    id_of(&run(s, "shape.draw", json!({"page": page, "tool": tool, "points": [from, to]})))
}

/// A connector of `connector.add` counts in the row "Dynamic connector", which it shares with the instances of a master of that exact
/// name (a Dynamic connector of the Connectors stencil here) and not with `dynamic connector`; a line of the Line tool does not count.
#[test]
fn rpt_v23_a_connector_of_the_connector_tool_counts_as_a_dynamic_connector() {
    let mut s = session_with(vec![master(1, "dynamic connector")], vec![instance(1, 1)]);
    let page = first_page(&s);
    connector(&mut s, [1.0, 1.0], [3.0, 1.0]);
    drop(&mut s, page, "connectors.dynamic-connector", 5.0, 5.0);
    draw(&mut s, page, "line", [1.0, 6.0], [3.0, 6.0]);
    let answer = inventory(&mut s, json!({}));
    assert_eq!(rows(&answer), owned(&[("Dynamic connector", "2"), ("dynamic connector", "1")]), "{answer}");
    assert_eq!((answer["matched"].as_u64(), answer["read"].as_u64(), answer["cut"].as_bool()), (Some(3), Some(4), Some(false)));
}

/// A group made on the page that holds a connector of `connector.add` counts the connector and not the group (nor the line beside the connector).
#[test]
fn rpt_v23_a_group_of_the_page_counts_its_connector_and_not_itself() {
    let mut s = Session::isolated();
    run(&mut s, "file.new", json!({"units": "us"}));
    let page = first_page(&s);
    let wire = connector(&mut s, [1.0, 1.0], [3.0, 1.0]);
    let line = draw(&mut s, page, "line", [1.0, 4.0], [3.0, 4.0]);
    run(&mut s, "shape.group", json!({"ids": [wire, line]}));
    let answer = inventory(&mut s, json!({}));
    assert_eq!(rows(&answer), owned(&[("Dynamic connector", "1")]), "{answer}");
    assert_eq!((answer["matched"].as_u64(), answer["read"].as_u64()), (Some(1), Some(3)), "the group, the connector and the line are read");
}

/// Shapes drawn with the tools and one connector between them give the one row "Dynamic connector": the connector is the only shape counted.
#[test]
fn rpt_v23_shapes_drawn_with_the_tools_give_only_the_connector() {
    let mut s = Session::isolated();
    run(&mut s, "file.new", json!({"units": "us"}));
    let page = first_page(&s);
    let a = draw(&mut s, page, "rectangle", [1.0, 1.0], [2.0, 2.0]);
    let b = draw(&mut s, page, "ellipse", [5.0, 1.0], [6.0, 2.0]);
    run(&mut s, "connector.add", json!({"from": {"id": a}, "to": {"id": b}}));
    let answer = inventory(&mut s, json!({}));
    assert_eq!(rows(&answer), owned(&[("Dynamic connector", "1")]), "{answer}");
    assert_eq!((answer["matched"].as_u64(), answer["read"].as_u64()), (Some(1), Some(3)));
}

/// A shape whose `Master` names no master of the drawing, or a master whose names are blank, has no master's name and is not counted, on the page and
/// in the file.
#[test]
fn rpt_e7_a_shape_of_a_missing_or_nameless_master_does_not_count() {
    let nameless = Master { id: 2, name: Some(Arc::from(" \t")), name_u: None, ..Master::default() };
    let mut s = session_with(vec![master(1, "Valve"), nameless], vec![instance(1, 1), instance(2, 2), instance(3, 77)]);
    let answer = inventory(&mut s, json!({}));
    assert_eq!(rows(&answer), owned(&[("Valve", "1")]), "{answer}");
    assert_eq!((answer["matched"].as_u64(), answer["read"].as_u64()), (Some(1), Some(3)));
    let dir = Dir::new();
    let (written, path) = export(&mut s, &dir, "inventory", "inv.csv", json!({}));
    assert_eq!(text_of(&path), format!("{BOM}Master Name,Quantity\r\nValve,1\r\n"));
    assert_eq!((written["matched"].as_u64(), written["rows"].as_u64(), written["read"].as_u64()), (Some(1), Some(1), Some(3)));
}
