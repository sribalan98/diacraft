//! The menu commands of a file's shape that set cells, and its submenus (vectors),
//! through `shape.actions` and `shape.run_action`. What one formula asks for is `integration-tests/crates/calc/it/functions/action_calls.rs`; which formulas run and how the rows make a menu are the unit tests of
//! `draw/actions`.

use diacraft_doc::{Document, RowKey};
use diacraft_engine::Session;
use diacraft_testkit::build::{DocBuilder, MasterBuilder, PageBuilder, ShapeBuilder};
use serde_json::{Value, json};

use crate::stencil::store::stencil_open::Dir;
use crate::{blank_session, check_session, run, snapshot};

/// A shape 2 by 1 in at (4, 4) with `User.n` 3 and the menu rows `rows`: the name of each, which is its text too, and its formula.
fn shape_with(id: u32, rows: &[(&str, &str)]) -> ShapeBuilder {
    let mut shape = ShapeBuilder::new(id)
        .cell_u("Width", "2", "IN")
        .cell_u("Height", "1", "IN")
        .cell_u("PinX", "4", "IN")
        .cell_u("PinY", "4", "IN")
        .formula("LocPinX", "Width*0.5", "1")
        .formula("LocPinY", "Height*0.5", "0.5")
        .row_cell("User", None, RowKey::name("n"), "Value", "3");
    for (name, formula) in rows {
        shape = shape.row_cell("Actions", None, RowKey::name(name), "Menu", name).row_formula(
            "Actions",
            None,
            RowKey::name(name),
            "Action",
            formula,
            "0",
        );
    }
    shape
}

/// A page of letter size.
fn page() -> PageBuilder {
    PageBuilder::new().name("Page-1").cell_u("PageWidth", "8.5", "IN").cell_u("PageHeight", "11", "IN")
}

fn open(doc: Document) -> Session {
    let mut s = blank_session();
    s.edit("build", |d| {
        *d = doc;
        Ok(())
    })
    .unwrap();
    s
}

fn one(rows: &[(&str, &str)]) -> Session {
    open(DocBuilder::new().page(1, page().shape(shape_with(1, rows))).build())
}

fn cell(s: &mut Session, id: u32, name: &str) -> Value {
    run(s, "sheet.cell", json!({"id": id, "cell": name}))
}

fn number(s: &mut Session, id: u32, name: &str) -> f64 {
    let answer = cell(s, id, name);
    let value = &answer["value"];
    value.as_f64().or_else(|| value.as_bool().map(f64::from)).unwrap_or_else(|| panic!("{name} holds no number: {answer}"))
}

fn set(s: &mut Session, name: &str, formula: &str) {
    run(s, "sheet.set_cell", json!({"id": 1, "cell": name, "formula": formula}));
}

fn choose(s: &mut Session, id: u32, row: &str) -> Value {
    run(s, "shape.run_action", json!({"id": id, "row": row}))
}

/// Chooses a row that must be refused, with the drawing and its history left as they were. → the words.
fn refused(s: &mut Session, id: u32, row: &str) -> String {
    let before = snapshot(s);
    let words = s.execute("shape.run_action", &json!({"id": id, "row": row})).unwrap_err().to_string();
    let after = snapshot(s);
    assert_eq!((after.document, after.undo_steps, after.revision), (before.document, before.undo_steps, before.revision), "{row}: {words}");
    words
}

fn items(s: &mut Session, id: u32) -> Vec<Value> {
    run(s, "shape.actions", json!({"id": id}))["items"].as_array().unwrap().clone()
}

/// One step, named Shape Action, in which `Height` takes the old width; one Undo gives the cells back as they were.
#[test]
fn an_item_sets_its_cells_in_one_step_after_its_formula_is_worked_out() {
    let mut s = one(&[("Grow", "SETF(GETREF(Width),Width*2)+SETF(GETREF(Height),Width)")]);
    let before = snapshot(&s);
    let answer = choose(&mut s, 1, "Grow");
    assert_eq!((&answer["effect"], &answer["changed"], &answer["notes"]), (&json!("set_cells"), &json!(true), &json!([])), "{answer}");
    assert_eq!((number(&mut s, 1, "Width"), number(&mut s, 1, "Height")), (4.0, 2.0));
    let after = snapshot(&s);
    assert_eq!((after.undo_steps, after.next_undo.as_deref()), (before.undo_steps + 1, Some("Shape Action")));
    run(&mut s, "edit.undo", json!({}));
    assert_eq!(snapshot(&s).document, before.document, "the formulas are as they were");
    assert_eq!(check_session(&s), Ok(()));
}

/// `IF` works out only the branch it takes.
#[test]
fn an_item_takes_the_branch_its_cells_say() {
    let mut s = one(&[("Next", "IF(User.n>3,SETF(GETREF(User.n),1),SETF(GETREF(User.n),User.n+1))")]);
    for want in [4.0, 1.0, 2.0] {
        choose(&mut s, 1, "Next");
        assert_eq!(number(&mut s, 1, "User.n"), want);
    }
}

/// The tick an item turns is read by the next menu, and its dependents are worked out.
#[test]
fn an_item_turns_its_own_tick() {
    let mut shape = shape_with(1, &[("Mark", "SETF(GETREF(Actions.Mark.Checked),NOT(Actions.Mark.Checked))")]);
    shape = shape.row_cell("Actions", None, RowKey::name("Mark"), "Checked", "0").row_formula(
        "User",
        None,
        RowKey::name("Seen"),
        "Value",
        "Actions.Mark.Checked*10",
        "0",
    );
    let mut s = open(DocBuilder::new().page(1, page().shape(shape)).build());
    for (ticked, seen) in [(true, 10.0), (false, 0.0)] {
        choose(&mut s, 1, "Mark");
        assert_eq!((&items(&mut s, 1)[0]["checked"], number(&mut s, 1, "User.Seen")), (&json!(ticked), seen));
    }
}

/// Which items are live, and the words of the others, which name no add-on and no macro of the file. Item F sets its cell and asks for the Shape Data window.
#[test]
fn the_items_that_run_outside_code_are_greyed_whole() {
    let mut s = one(&[
        ("A", "SETF(GETREF(User.n),1)"),
        ("B", "SETF(GETREF(User.n),1)+RUNADDON(\"Quorlet\")"),
        ("C", "IF(FALSE,CALLTHIS(\"Tavrin\"),SETF(GETREF(User.n),1))"),
        ("D", "HYPERLINK(\"https://example.com\")"),
        ("E", "1"),
        ("F", "SETF(GETREF(User.n),1)+DOCMD(1312)"),
    ]);
    let listed = items(&mut s, 1);
    let live: Vec<&Value> = listed.iter().map(|i| &i["enabled"]).collect();
    assert_eq!(live, [true, false, false, false, false, true]);
    assert_eq!((&listed[0]["effect"], &listed[1]["effect"], &listed[5]["effect"]), (&json!("set_cells"), &Value::Null, &json!("set_cells")));
    for (row, kind) in [("B", "add-on"), ("C", "macro"), ("D", "HYPERLINK"), ("E", "does not run")] {
        let words = refused(&mut s, 1, row);
        assert!(words.contains(kind), "{row}: {words}");
        assert!(!["Quorlet", "Tavrin", "example.com"].iter().any(|text| words.contains(text)), "{row}: {words}");
    }
    let answer = choose(&mut s, 1, "F");
    assert_eq!((&answer["opens"], &answer["changed"], number(&mut s, 1, "User.n")), (&json!("shape_data"), &json!(true), 1.0));
}

/// Neither `GUARD` nor a Protection lock stops the write, and the formula becomes the cell's own.
#[test]
fn a_guard_and_a_protection_lock_do_not_stop_an_item() {
    let mut shape = shape_with(
        1,
        &[
            ("Wide", "SETF(GETREF(Width),3 in)"),
            ("Text", "SETF(GETREF(User.n),\"\"\"Basalt\"\"\")"),
            ("Formula", "SETF(GETREF(User.n),\"Height*7/13\")"),
        ],
    );
    shape = shape.cell("LockWidth", "1").formula("Width", "GUARD(2 in)", "2");
    let mut s = open(DocBuilder::new().page(1, page().shape(shape)).build());
    choose(&mut s, 1, "Wide");
    let width = cell(&mut s, 1, "Width");
    assert_eq!(width["value"], json!(3.0), "{width}");
    assert!(width["formula"].as_str().is_none_or(|f| !f.contains("GUARD")), "{width}");
    // A text, and a formula that is worked out.
    choose(&mut s, 1, "Text");
    assert_eq!(cell(&mut s, 1, "User.n")["value"], json!("Basalt"));
    choose(&mut s, 1, "Formula");
    assert_eq!(cell(&mut s, 1, "User.n")["formula"], json!("Height*7/13"));
    assert!((number(&mut s, 1, "User.n") - 7.0 / 13.0).abs() < 1e-9);
}

/// The calls that can be made are, the others are counted; an item of which nothing can be done, and one of a shape on a locked layer, is refused.
#[test]
fn a_call_that_fails_is_said_and_an_item_that_does_nothing_is_refused() {
    let mut s = one(&[
        ("Half", "SETF(GETREF(User.n),5)+SETF(GETREF(User.gone),1)"),
        ("None", "SETF(GETREF(User.gone),1)"),
        ("Broken", "IF(1/0,SETF(GETREF(User.n),1),0)"),
    ]);
    let answer = choose(&mut s, 1, "Half");
    assert_eq!(number(&mut s, 1, "User.n"), 5.0);
    let notes = answer["notes"].as_array().unwrap();
    assert!(notes.len() == 1 && notes[0].as_str().unwrap().starts_with("1 call of the item failed"), "{answer}");
    assert!(refused(&mut s, 1, "None").contains("1 call of the item failed"));
    assert!(refused(&mut s, 1, "Broken").contains("comes to an error"));
    run(&mut s, "layer.add", json!({"page": 1, "name": "Kept"}));
    run(&mut s, "layer.assign", json!({"page": 1, "ids": [1], "layers": ["Kept"]}));
    run(&mut s, "layer.set", json!({"page": 1, "layer": "Kept", "lock": true}));
    assert!(refused(&mut s, 1, "Half").contains("Kept"));
}

/// Another shape is written, and one on a locked layer is left as it is and counted.
#[test]
fn another_shape_is_written_unless_its_layer_is_locked() {
    let page = page()
        .shape(shape_with(1, &[("Both", "SETF(GETREF(Sheet.2!User.n),8)+SETF(GETREF(User.n),9)"), ("Other", "SETF(GETREF(Sheet.2!User.n),8)")]))
        .shape(shape_with(2, &[]));
    let mut s = open(DocBuilder::new().page(1, page).build());
    choose(&mut s, 1, "Both");
    assert_eq!((number(&mut s, 2, "User.n"), number(&mut s, 1, "User.n")), (8.0, 9.0));
    run(&mut s, "edit.undo", json!({}));
    run(&mut s, "layer.add", json!({"page": 1, "name": "Kept"}));
    run(&mut s, "layer.assign", json!({"page": 1, "ids": [2], "layers": ["Kept"]}));
    run(&mut s, "layer.set", json!({"page": 1, "layer": "Kept", "lock": true}));
    let answer = choose(&mut s, 1, "Both");
    assert_eq!((number(&mut s, 2, "User.n"), number(&mut s, 1, "User.n")), (3.0, 9.0));
    assert!(answer["notes"][0].as_str().unwrap().contains("locked layer"), "{answer}");
    assert!(refused(&mut s, 1, "Other").contains("locked layer"));
}

/// The tree of the menu, whose rows are sorted before they go into submenus, and a hidden parent.
#[test]
fn the_menu_holds_its_submenus() {
    let sizes = [
        ("Width", "B0", "0", "0"),
        ("900 mm", "B1", "1", "0"),
        ("1200 mm", "B3", "1", "1"),
        ("Height", "A0", "0", "0"),
        ("Tall", "A1", "1", "0"),
        ("1000 mm", "B2", "1", "0"),
    ];
    let mut shape = shape_with(1, &[]);
    for (n, (menu, key, flyout, checked)) in sizes.iter().enumerate() {
        let row = || RowKey::name(&format!("Row_{n}"));
        shape = shape.row_cell("Actions", None, row(), "Menu", menu).row_cell("Actions", None, row(), "SortKey", key);
        shape = shape.row_cell("Actions", None, row(), "FlyoutChild", flyout).row_cell("Actions", None, row(), "Checked", checked);
        if *flyout == "1" {
            shape = shape.row_formula("Actions", None, row(), "Action", &format!("SETF(GETREF(User.n),{n})"), "0");
        }
    }
    let mut s = open(DocBuilder::new().page(1, page().shape(shape)).build());
    let labels =
        |item: &Value| -> Vec<String> { item["children"].as_array().unwrap().iter().map(|c| c["label"].as_str().unwrap().to_owned()).collect() };
    let menu = items(&mut s, 1);
    assert_eq!(
        menu.iter().map(|i| (i["label"].as_str().unwrap(), labels(i))).collect::<Vec<_>>(),
        [("Height", vec!["Tall".to_owned()]), ("Width", ["900 mm", "1000 mm", "1200 mm"].map(str::to_owned).to_vec())]
    );
    let ticked: Vec<&Value> = menu[1]["children"].as_array().unwrap().iter().map(|child| &child["checked"]).collect();
    assert_eq!(ticked, [&json!(false), &json!(false), &json!(true)]);
    // The item that opens a submenu is live, does nothing itself, and its items run.
    assert_eq!((&menu[1]["enabled"], &menu[1]["effect"], &menu[1]["why"]), (&json!(true), &Value::Null, &Value::Null));
    assert!(refused(&mut s, 1, "Row_0").contains("submenu"));
    choose(&mut s, 1, "Row_1");
    assert_eq!(number(&mut s, 1, "User.n"), 1.0);
    set(&mut s, "Actions.Row_0.Invisible", "1");
    let menu = items(&mut s, 1);
    assert_eq!(menu.iter().map(|i| (i["label"].as_str().unwrap(), labels(i))).collect::<Vec<_>>(), [("Height", vec!["Tall".to_owned()])]);
    assert!(refused(&mut s, 1, "Row_1").contains("not on the shape's menu"));
}

/// The marks of the text are no part of the label.
#[test]
fn the_marks_of_a_text_are_read() {
    let mut shape = shape_with(1, &[("A", "DOCMD(1058)"), ("B", "DOCMD(1058)")]);
    shape = shape.row_cell("Actions", None, RowKey::name("A"), "Menu", "_&Lock").row_cell("Actions", None, RowKey::name("B"), "Menu", "%_Reset");
    let mut s = open(DocBuilder::new().page(1, page().shape(shape)).build());
    let menu = items(&mut s, 1);
    let read = |i: &Value| ["label", "begins_group", "at_bottom", "access_key", "access_at"].map(|key| i[key].clone());
    assert_eq!(read(&menu[0]), [json!("Lock"), json!(true), json!(false), json!("L"), json!(0)]);
    assert_eq!(read(&menu[1]), [json!("Reset"), json!(true), json!(true), Value::Null, Value::Null]);
}

/// The row of a master runs on the one instance it was chosen on.
#[test]
fn an_item_runs_on_the_shape_whose_menu_it_is() {
    let master = MasterBuilder::new().shape(shape_with(5, &[("Five", "SETF(GETREF(User.n),5)")]));
    let instance = |id: u32| ShapeBuilder::new(id).master(1).master_shape(5).cell_u("PinX", &id.to_string(), "IN");
    let mut s = open(DocBuilder::new().master(1, master).page(1, page().shape(instance(1)).shape(instance(2))).build());
    choose(&mut s, 1, "Five");
    assert_eq!((number(&mut s, 1, "User.n"), number(&mut s, 2, "User.n")), (5.0, 3.0));
}

/// A cell of the page, and the refusal where the page has no such row.
#[test]
fn an_item_sets_a_cell_of_the_page_and_makes_no_row() {
    let mut s = one(&[("Scale", "SETF(GETREF(ThePage!User.scale),2)")]);
    assert!(refused(&mut s, 1, "Scale").contains("failed"));
    let sections = run(&mut s, "sheet.sections", json!({"page": 1}));
    assert!(!sections["present"].as_array().unwrap().iter().any(|section| section["section"] == "User"), "{sections}");
    run(&mut s, "sheet.add_section", json!({"page": 1, "section": "User"}));
    run(&mut s, "sheet.add_row", json!({"page": 1, "section": "User", "name": "scale"}));
    run(&mut s, "sheet.set_cell", json!({"page": 1, "cell": "User.scale", "formula": "1"}));
    run(&mut s, "sheet.set_cell", json!({"id": 1, "cell": "User.n", "formula": "ThePage!User.scale*10"}));
    let steps = snapshot(&s).undo_steps;
    choose(&mut s, 1, "Scale");
    assert_eq!(run(&mut s, "sheet.cell", json!({"page": 1, "cell": "User.scale"}))["value"], json!(2.0));
    assert_eq!((number(&mut s, 1, "User.n"), snapshot(&s).undo_steps), (20.0, steps + 1));
}

/// A connector glued to the shape follows it, the commands of the formula run after its writes, all in the one step, and an item that changes no cell makes none.
#[test]
fn the_step_takes_the_glued_connectors_and_the_commands_with_it() {
    let mut s = one(&[
        ("Move", "DOCMD(1058)+SETF(GETREF(PinX),7 in)"),
        ("Same", "SETF(GETREF(User.n),User.n)+SETF(GETREF(Width),2 in)+SETF(GETREF(Height),Height)"),
        ("Not", "IF(FALSE,SETF(GETREF(User.n),9),0)"),
    ]);
    let other = run(&mut s, "shape.drop", json!({"master": "process", "page": 1, "x": 1.5, "y": 8.5}))["id"].clone();
    let wire =
        run(&mut s, "connector.add", json!({"from": {"id": 1}, "to": {"id": other}}))["id"].as_u64().and_then(|id| u32::try_from(id).ok()).unwrap();
    let begins = number(&mut s, wire, "BeginX");
    let steps = snapshot(&s).undo_steps;
    choose(&mut s, 1, "Move");
    assert_eq!((number(&mut s, 1, "PinX"), number(&mut s, 1, "FlipX")), (7.0, 1.0));
    let moved = number(&mut s, wire, "BeginX");
    assert!(
        (6.0 - 1e-6..=8.0 + 1e-6).contains(&moved) && (3.0 - 1e-6..=5.0 + 1e-6).contains(&begins),
        "the connector's end followed the shape: {begins} to {moved}"
    );
    let after = snapshot(&s);
    assert_eq!((after.undo_steps, after.next_undo.as_deref()), (steps + 1, Some("Shape Action")));
    run(&mut s, "edit.undo", json!({}));
    assert_eq!((number(&mut s, 1, "PinX"), number(&mut s, 1, "FlipX"), number(&mut s, wire, "BeginX")), (4.0, 0.0, begins));
    for row in ["Same", "Not"] {
        let before = snapshot(&s);
        assert_eq!(choose(&mut s, 1, row)["changed"], false, "{row}");
        assert_eq!((snapshot(&s).undo_steps, snapshot(&s).document), (before.undo_steps, before.document), "{row}");
    }
}

/// A batch runs an item as a part of its own step.
#[test]
fn an_item_runs_inside_a_batch() {
    let mut s = one(&[("Five", "SETF(GETREF(User.n),5)+DOCMD(1058)")]);
    let steps = snapshot(&s).undo_steps;
    let commands = json!([{"command": "shape.run_action", "params": {"id": 1, "row": "Five"}}, {"command": "shape.flip", "params": {"ids": [1], "axis": "vertical"}}]);
    run(&mut s, "command.batch", json!({ "commands": commands }));
    assert_eq!(
        (number(&mut s, 1, "User.n"), number(&mut s, 1, "FlipX"), number(&mut s, 1, "FlipY"), snapshot(&s).undo_steps),
        (5.0, 1.0, 1.0, steps + 1)
    );
}

/// The caps hold: the writes past 64 are dropped and said, and so are the commands past what one choice does.
#[test]
fn an_item_is_held_to_the_caps() {
    let many: Vec<String> = (0..100).map(|k| format!("SETF(GETREF(User.T{k}),{k}+1)")).collect();
    let flips = vec!["DOCMD(1058)"; 70].join("+");
    let mut shape = shape_with(1, &[("Many", &many.join("+")), ("Flips", &format!("SETF(GETREF(User.n),9)+{flips}"))]);
    for k in 0..100 {
        shape = shape.row_cell("User", None, RowKey::name(&format!("T{k}")), "Value", "0");
    }
    let mut s = open(DocBuilder::new().page(1, page().shape(shape)).build());
    let answer = choose(&mut s, 1, "Many");
    assert_eq!(answer["setf_dropped"], json!(36), "{answer}");
    assert_eq!((number(&mut s, 1, "User.T63"), number(&mut s, 1, "User.T64")), (64.0, 0.0));
    let answer = choose(&mut s, 1, "Flips");
    assert!(answer["notes"][0].as_str().unwrap().starts_with("7 calls of the item left out"), "{answer}");
    assert_eq!(number(&mut s, 1, "FlipX"), 1.0, "63 flips");
}

/// The cells an item sets work out a `SETF` of an ordinary cell that reads them, as in any edit.
#[test]
fn an_item_sets_off_the_calls_of_the_cells_that_read_what_it_wrote() {
    let shape = shape_with(1, &[("Five", "SETF(GETREF(User.n),5)")]).row_cell("User", None, RowKey::name("Copy"), "Value", "0").row_formula(
        "User",
        None,
        RowKey::name("Go"),
        "Value",
        "SETF(GETREF(User.Copy),User.n*2)",
        "0",
    );
    let mut s = open(DocBuilder::new().page(1, page().shape(shape)).build());
    choose(&mut s, 1, "Five");
    assert_eq!(number(&mut s, 1, "User.Copy"), 10.0);
    run(&mut s, "edit.undo", json!({}));
    assert_eq!(number(&mut s, 1, "User.Copy"), 0.0, "one step");
}

/// Nothing but the choice of the item runs it: not the building of its menu, a write to the cell or to what it reads, a copy, a paste, a duplicate, a save or the
/// opening of the file in each format.
#[test]
fn an_item_runs_only_when_it_is_chosen() {
    let mut s = one(&[("Trap", "SETF(GETREF(User.n),41)+SETF(GETREF(Width),Width*2)")]);
    let untouched = |s: &mut Session, id: u32, what: &str| assert_eq!((number(s, id, "User.n"), number(s, id, "Width")), (3.0, 2.0), "{what}");
    items(&mut s, 1);
    untouched(&mut s, 1, "the menu is built");
    set(&mut s, "Actions.Trap.Action", "SETF(GETREF(User.n),42)+SETF(GETREF(Width),Width*3)");
    set(&mut s, "Height", "5");
    untouched(&mut s, 1, "its formula and a cell are written");
    let copied = run(&mut s, "shape.duplicate", json!({"ids": [1]}));
    let copy = copied["ids"][0].as_u64().and_then(|id| u32::try_from(id).ok()).unwrap_or_else(|| panic!("{copied}"));
    untouched(&mut s, copy, "a copy is made");
    run(&mut s, "shape.move", json!({"ids": [1], "dx": 1.0, "dy": 0.0}));
    untouched(&mut s, 1, "the shape is moved");
    let dir = Dir::new();
    for extension in ["vsdx", "diacraft", "odg"] {
        let path = dir.path(&format!("trap.{extension}"));
        run(&mut s, "file.save_as", json!({ "path": path }));
        untouched(&mut s, 1, "the drawing is saved");
        let mut again = Session::new();
        run(&mut again, "file.open", json!({ "path": path }));
        untouched(&mut again, 1, "the file is opened");
        set(&mut again, "Height", "6");
        untouched(&mut again, 1, "a cell of the opened file is written");
        choose(&mut again, 1, "Trap");
        assert_eq!((number(&mut again, 1, "User.n"), number(&mut again, 1, "Width")), (42.0, 6.0), "{extension}: chosen, it runs");
    }
}
