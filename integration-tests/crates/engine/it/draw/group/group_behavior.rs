//! The Behavior tab's boxes as cells: `shape.behavior` says what each box reads and which boxes fit a shape, and
//! `shape.set_behavior` writes only what changed, each as a cell of the shape's own, in one undo step named Shape behavior.

use diacraft_doc::{CellAddr, CellEdit, Document, Owner, SheetRef, Value as CellValue, WriteOrigin};
use diacraft_engine::{EngineError, Session};
use serde_json::{Value as Json, json};

use crate::draw::protect::protect::box_at;
use crate::draw::shapes::edit::{doc, id_of};
use crate::{bad_params_msg, blank_session, run, snapshot};

fn shape_of(d: &Document, id: u32) -> &diacraft_doc::Shape {
    d.shape(&d.find_shape(Owner::Page(1), id).unwrap_or_else(|| panic!("no shape {id}"))).unwrap()
}

/// The cells a shape holds of its own, by name, with their text.
fn own_cells(d: &Document, id: u32) -> Vec<(String, String)> {
    let mut cells: Vec<(String, String)> = shape_of(d, id)
        .sheet
        .cells
        .iter()
        .map(|(name, cell)| (name.as_str().to_owned(), cell.value.as_ref().map(|v| v.text().to_owned()).unwrap_or_default()))
        .collect();
    cells.sort();
    cells
}

/// What a cell of the shape's own holds as a number.
fn own(d: &Document, id: u32, name: &str) -> Option<f64> {
    shape_of(d, id).sheet.cell(name)?.value.as_ref()?.number()
}

/// Writes a cell of a shape's own, as a person's edit of the ShapeSheet would.
fn put(s: &mut Session, id: u32, name: &str, value: f64) {
    s.edit("test cell", |d| {
        let sheet = SheetRef::Shape(d.find_shape(Owner::Page(1), id).expect("the shape"));
        d.write_cell(&sheet, &CellAddr::direct(name), CellEdit::Value(CellValue::from_text(&value.to_string())), WriteOrigin::Drawing)
            .map(|_| ())
            .map_err(|e| EngineError::Internal { cmd: "test".into(), msg: e.to_string() })
    })
    .unwrap();
}

/// A group of two rectangles, 2 by 1 inches, and its members.
fn group_of_two(s: &mut Session) -> (u32, u32, u32) {
    let a = box_at(s, 2.0, 2.0);
    let b = box_at(s, 5.0, 2.0);
    let g = id_of(&run(s, "shape.group", json!({"ids": [a, b]})));
    (g, a, b)
}

fn read(s: &mut Session, id: u32) -> Json {
    run(s, "shape.behavior", json!({"ids": [id]}))["shapes"][0].clone()
}

fn fits(shape: &Json) -> Vec<&str> {
    shape["fits"].as_array().unwrap().iter().map(|v| v.as_str().unwrap()).collect()
}

fn refused(s: &mut Session, params: Json) -> String {
    let before = snapshot(s);
    let e = s.execute("shape.set_behavior", &params).expect_err("the call is refused");
    let now = snapshot(s);
    assert_eq!((now.document, now.undo_steps, now.revision), (before.document, before.undo_steps, before.revision), "a refusal changes nothing");
    bad_params_msg(&e).to_owned()
}

/// A group with no cells of its own reads the starting values of the tab.
#[test]
fn a_plain_group_reads_the_starting_values_of_the_tab() {
    let mut s = blank_session();
    let (g, _, _) = group_of_two(&mut s);
    let b = read(&mut s, g);
    for (key, want) in [
        ("show_handles", json!(true)),
        ("show_control_handles", json!(true)),
        ("show_box", json!(true)),
        ("in_group", json!("group")),
        ("non_printing", json!(false)),
        ("joins_groups", json!(false)),
        ("select", json!("group_first")),
        ("own_content", json!("front")),
        ("edit_group_text", json!(true)),
        ("snap_to_members", json!(true)),
        ("takes_drops", json!(false)),
    ] {
        assert_eq!(b[key], want, "{key}: {b}");
    }
    assert_eq!(
        fits(&b),
        [
            "show_handles",
            "show_control_handles",
            "show_box",
            "in_group",
            "splits",
            "non_printing",
            "joins_groups",
            "select",
            "own_content",
            "edit_group_text",
            "snap_to_members",
            "takes_drops"
        ],
        "a group fits every box but the connector's"
    );
}

/// A lone rectangle has the group boxes greyed (they do not fit it) and the others live.
#[test]
fn a_lone_rectangle_fits_the_boxes_that_are_not_a_groups_or_a_connectors() {
    let mut s = blank_session();
    let r = box_at(&mut s, 2.0, 2.0);
    let b = read(&mut s, r);
    assert_eq!(fits(&b), ["show_handles", "show_control_handles", "show_box", "in_group", "splits", "non_printing", "joins_groups"]);
    assert_eq!((b["show_box"].as_bool(), b["show_handles"].as_bool(), b["in_group"].as_str()), (Some(true), Some(true), Some("group")));
}

/// A connector fits the selection boxes, the printing box, the drop box and the one that lets shapes cut it.
#[test]
fn a_connector_fits_its_own_boxes() {
    let mut s = blank_session();
    let (a, b) = (box_at(&mut s, 2.0, 2.0), box_at(&mut s, 6.0, 2.0));
    let c = id_of(&run(&mut s, "connector.add", json!({"from": {"id": a}, "to": {"id": b}})));
    let read = read(&mut s, c);
    assert_eq!(fits(&read), ["show_handles", "show_control_handles", "show_box", "can_be_split", "non_printing", "joins_groups"]);
    assert_eq!(read["can_be_split"], json!(true), "a connector that nothing holds reads splittable");
    run(&mut s, "shape.set_behavior", json!({"ids": [c], "can_be_split": false, "show_handles": false}));
    assert_eq!(own(doc(&s), c, "ShapeSplittable"), Some(0.0));
    assert_eq!(own(doc(&s), c, "NoObjHandles"), Some(1.0));
}

/// Each box writes its own cell, the values the specification gives, and reads back as it was set.
#[test]
#[expect(clippy::cast_possible_truncation, reason = "the test's cell values are small whole numbers")]
fn each_box_writes_its_cell_and_reads_back() {
    let cases: [(&str, Json, &str, f64); 18] = [
        ("show_handles", json!(false), "NoObjHandles", 1.0),
        ("show_control_handles", json!(false), "NoCtlHandles", 1.0),
        ("show_box", json!(false), "NoAlignBox", 1.0),
        ("in_group", json!("reposition"), "ResizeMode", 1.0),
        ("in_group", json!("scale"), "ResizeMode", 2.0),
        ("splits", json!(false), "ShapeSplit", 0.0),
        ("non_printing", json!(true), "NonPrinting", 1.0),
        ("joins_groups", json!(true), "IsDropSource", 1.0),
        ("select", json!("group_only"), "SelectMode", 0.0),
        ("select", json!("members_first"), "SelectMode", 2.0),
        ("own_content", json!("hide"), "DisplayMode", 0.0),
        ("own_content", json!("behind"), "DisplayMode", 1.0),
        ("edit_group_text", json!(false), "IsTextEditTarget", 0.0),
        ("snap_to_members", json!(false), "IsSnapTarget", 0.0),
        ("takes_drops", json!(true), "IsDropTarget", 1.0),
        ("select", json!("Group First"), "SelectMode", 1.0),
        ("own_content", json!("FRONT"), "DisplayMode", 2.0),
        ("in_group", json!("group"), "ResizeMode", 0.0),
    ];
    for (key, value, cell, number) in cases {
        let mut s = blank_session();
        let (g, _, _) = group_of_two(&mut s);
        let mut params = json!({"ids": [g]});
        params[key] = value.clone();
        run(&mut s, "shape.set_behavior", params);
        let want = if key == "select" || key == "own_content" || key == "in_group" {
            json!(value.as_str().unwrap().to_lowercase().replace(' ', "_"))
        } else {
            value
        };
        assert_eq!(read(&mut s, g)[key], want, "{key} reads back");
        // A cell that already reads what is asked is not written: the three "back to what it read" cases write nothing.
        let written = own(doc(&s), g, cell);
        let read_already = matches!((key, number as i64), ("select", 1) | ("own_content", 2) | ("in_group", 0));
        assert_eq!(written, if read_already { None } else { Some(number) }, "{key} writes {cell}");
    }
}

/// Ticking Accept dropped shapes and OK writes `IsDropTarget` 1 and no other cell, in one undo step with the name the Placement tab's step has.
#[test]
fn ticking_one_box_writes_one_cell_in_one_undo_step() {
    let mut s = blank_session();
    let (g, _, _) = group_of_two(&mut s);
    let before = own_cells(doc(&s), g);
    let steps = s.history().unwrap().undo_len();
    let r = run(&mut s, "shape.set_behavior", json!({"ids": [g], "takes_drops": true}));
    assert_eq!(r["changed"], 1);
    let after = own_cells(doc(&s), g);
    let new: Vec<_> = after.iter().filter(|c| !before.contains(c)).collect();
    assert_eq!(new, [&("IsDropTarget".to_owned(), "1".to_owned())], "only IsDropTarget is new");
    assert_eq!(after.len(), before.len() + 1);
    assert_eq!(s.history().unwrap().undo_len(), steps + 1);
    assert_eq!(s.history().unwrap().next_undo_label(), Some("Shape behavior"));
    // The same call again writes nothing and is no step.
    let again = run(&mut s, "shape.set_behavior", json!({"ids": [g], "takes_drops": true}));
    assert_eq!(again["changed"], 0);
    assert_eq!(s.history().unwrap().undo_len(), steps + 1);
    run(&mut s, "edit.undo", json!({}));
    assert_eq!(own_cells(doc(&s), g), before);
}

/// With the group and a rectangle, Add shape to groups on drop writes both and Accept dropped shapes the group only: a box that fits a shape named is written to it, and one that
/// does not is refused in words, the whole call, so the window sends each box to the shapes it fits.
#[test]
fn a_box_is_written_to_the_shapes_it_fits_and_refused_for_the_others() {
    let mut s = blank_session();
    let (g, _, _) = group_of_two(&mut s);
    let r = box_at(&mut s, 8.0, 2.0);
    let both = run(&mut s, "shape.set_behavior", json!({"ids": [g, r], "joins_groups": true}));
    assert_eq!(both["changed"], 2);
    assert_eq!((own(doc(&s), g, "IsDropSource"), own(doc(&s), r, "IsDropSource")), (Some(1.0), Some(1.0)));
    let words = refused(&mut s, json!({"ids": [g, r], "takes_drops": true}));
    assert_eq!(words, format!("shape {r} is a two-dimensional shape with no members: `takes_drops` is for a group"));
    let words = refused(&mut s, json!({"ids": [r], "select": "group_only"}));
    assert_eq!(words, format!("shape {r} is a two-dimensional shape with no members: `select` is for a group"));
    assert_eq!(own(doc(&s), r, "SelectMode"), None);
    let ok = run(&mut s, "shape.set_behavior", json!({"ids": [g], "takes_drops": true}));
    assert_eq!(ok["changed"], 1);
}

/// A word no list has is refused in words, and a guide has no box at all.
#[test]
fn a_word_no_list_has_and_a_guide_are_refused() {
    let mut s = blank_session();
    let (g, _, _) = group_of_two(&mut s);
    let words = refused(&mut s, json!({"ids": [g], "select": "front"}));
    assert_eq!(words, "`select` must be group_only, group_first or members_first, not `front`");
    let words = refused(&mut s, json!({"ids": [g], "own_content": "up"}));
    assert_eq!(words, "`own_content` must be hide, behind or front, not `up`");
    let words = refused(&mut s, json!({"ids": [g], "in_group": 2}));
    assert!(words.contains("`in_group`"), "{words}");
    let guide = id_of(&run(&mut s, "guide.add", json!({"page": 1, "orientation": "vertical", "at": 5.0})));
    let words = refused(&mut s, json!({"ids": [guide], "show_box": false}));
    assert_eq!(words, format!("shape {guide} is a guide: it is an aid, and none of the boxes of the Behavior tab fits it"));
}

/// The Placement tab's boxes still refuse a connector, and the Behavior tab's do not: a call that names only boxes of the second is not a placement call.
#[test]
fn the_placement_boxes_refuse_a_connector_as_before_and_the_tab_boxes_do_not() {
    let mut s = blank_session();
    let (a, b) = (box_at(&mut s, 2.0, 2.0), box_at(&mut s, 6.0, 2.0));
    let c = id_of(&run(&mut s, "connector.add", json!({"from": {"id": a}, "to": {"id": b}})));
    let words = refused(&mut s, json!({"ids": [c], "route_through_x": true}));
    assert!(words.starts_with(&format!("shape {c} is a connector or a line: it has no placement behavior")), "{words}");
    let words = refused(&mut s, json!({"ids": [c], "show_box": false, "route_through_x": true}));
    assert!(words.starts_with(&format!("shape {c} is a connector or a line: it has no placement behavior")), "{words}");
    assert_eq!(run(&mut s, "shape.set_behavior", json!({"ids": [c], "show_box": false}))["changed"], 1);
}

/// A shape with `LockFormat` is not refused: none of these boxes is its look.
#[test]
fn a_shape_with_lock_format_takes_the_tab_boxes() {
    let mut s = blank_session();
    let (g, _, _) = group_of_two(&mut s);
    put(&mut s, g, "LockFormat", 1.0);
    let r = run(&mut s, "shape.set_behavior", json!({"ids": [g], "select": "members_first", "own_content": "behind", "takes_drops": true}));
    assert_eq!(r["changed"], 1);
    let b = read(&mut s, g);
    assert_eq!((b["select"].as_str(), b["own_content"].as_str(), b["takes_drops"].as_bool()), (Some("members_first"), Some("behind"), Some(true)));
}

/// The cells a group has of its own, or by inheritance, are what the box reads: a cell set to 0 reads off, to 2 reads members first, and a number between reads as the choice nearest.
#[test]
fn a_box_reads_the_cell_the_shape_holds() {
    let mut s = blank_session();
    let (g, _, _) = group_of_two(&mut s);
    put(&mut s, g, "SelectMode", 0.0);
    put(&mut s, g, "DisplayMode", 1.0);
    put(&mut s, g, "IsSnapTarget", 0.0);
    put(&mut s, g, "NoAlignBox", 1.0);
    let b = read(&mut s, g);
    assert_eq!(
        (b["select"].as_str(), b["own_content"].as_str(), b["snap_to_members"].as_bool(), b["show_box"].as_bool()),
        (Some("group_only"), Some("behind"), Some(false), Some(false))
    );
}
