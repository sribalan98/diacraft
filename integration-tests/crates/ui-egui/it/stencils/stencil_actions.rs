//! The window's part of a built-in master's own actions and of the dialog a person's drop asks for. The declarations are the
//! test's, given to the shipped Basic Flowchart's Decision; the shapes, the cards and the commands are the program's.

use diacraft_engine::draw::actions::testing::declare;
use diacraft_engine::draw::actions::{Behaviour, Dialog, Literal, Local, RowBehaviour};
use egui::{Event, Key, Modifiers, PointerButton, Pos2};
use serde_json::{Value, json};

use crate::edit::text::editing::{at, drag_tile_to, edit_window, key, shape_ids, type_text};
use crate::files::saving::ctrl;
use crate::support::{Rest, Window, click, drag, elements_named, move_to, run_command};

static ASKS: Dialog = Dialog::ShapeData(&["Owner", "Status"]);

static ROWS: [RowBehaviour; 4] = [
    RowBehaviour { row: "KindA", behaviour: Behaviour::Choose { cell: Local::User("Kind"), value: Literal::Number(0.0) }, formula: None },
    RowBehaviour { row: "KindB", behaviour: Behaviour::Choose { cell: Local::User("Kind"), value: Literal::Number(1.0) }, formula: None },
    RowBehaviour { row: "Arrows", behaviour: Behaviour::Open(Dialog::LineEnds), formula: None },
    RowBehaviour { row: "Details", behaviour: Behaviour::Open(Dialog::ShapeData(&["Owner"])), formula: None },
];

/// A window on a new drawing with the flowchart's masters in the Shapes window.
fn flowchart_window() -> Window {
    let mut w = edit_window([1280.0, 900.0]);
    assert!(w.state_mut().show_stencil("flowchart"));
    w.rest();
    w
}

fn page_id(w: &Window) -> u32 {
    w.state().session().document().unwrap().pages.get(0).unwrap().id
}

fn undo_steps(w: &Window) -> usize {
    w.state().session().history().unwrap().undo_len()
}

fn ask(w: &Window) -> Value {
    w.state().window_state()["shapeData"]["ask"].clone()
}

/// The shape the card asks about and the rows it lists.
fn asked(w: &Window) -> (u64, Vec<String>) {
    let card = ask(w);
    assert!(!card.is_null(), "no card is open");
    let rows = card["fields"].as_array().unwrap().iter().map(|f| f["row"].as_str().unwrap().to_owned()).collect();
    (card["id"].as_u64().unwrap(), rows)
}

fn rect_of(w: &Window, name: &str) -> egui::Rect {
    w.state().element(name).unwrap_or_else(|| panic!("{name} is not drawn: {:?}", elements_named(w, ""))).rect
}

fn press(w: &mut Window, name: &str) {
    let to = rect_of(w, name).center();
    click(w, to);
    w.rest();
}

fn values(w: &mut Window, id: u32) -> Vec<(String, String)> {
    let answer = w.state_mut().execute("shapedata.list", &json!({"id": id})).unwrap();
    answer["fields"]
        .as_array()
        .unwrap()
        .iter()
        .map(|f| (f["row"].as_str().unwrap().to_owned(), f["shown"].as_str().unwrap_or("").to_owned()))
        .collect()
}

fn value_of(w: &mut Window, id: u32, row: &str) -> String {
    values(w, id).into_iter().find(|(r, _)| r == row).unwrap().1
}

fn right_click(w: &mut Window, pos: Pos2) {
    for _ in 0..3 {
        move_to(w, pos);
    }
    for pressed in [true, false] {
        w.input_mut().events.push(Event::PointerButton { pos, button: PointerButton::Secondary, pressed, modifiers: Modifiers::NONE });
        w.step();
    }
    w.rest();
}

fn click_holding(w: &mut Window, pos: Pos2, modifiers: Modifiers) {
    for _ in 0..3 {
        move_to(w, pos);
    }
    w.input_mut().events.push(Event::ModifiersChanged(modifiers));
    for pressed in [true, false] {
        w.input_mut().events.push(Event::PointerButton { pos, button: PointerButton::Primary, pressed, modifiers });
        w.step();
    }
    w.input_mut().events.push(Event::ModifiersChanged(Modifiers::NONE));
    w.step();
    w.rest();
}

#[test]
fn a_persons_drag_of_a_master_that_asks_opens_one_card_and_a_programs_drop_opens_none() {
    let _declared = declare("decision", &[], Some(ASKS));
    let mut w = flowchart_window();
    let page = page_id(&w);
    w.state_mut().execute("shape.drop", &json!({"master": "decision", "page": page, "x": 2.0, "y": 2.0})).unwrap();
    w.rest();
    assert!(ask(&w).is_null(), "a program's drop opens nothing");
    drag_tile_to(&mut w, "Decision", 5.0, 5.0);
    let ids = shape_ids(&w);
    assert_eq!(ids.len(), 2);
    assert_eq!(asked(&w), (u64::from(ids[1]), vec!["Owner".to_owned(), "Status".to_owned()]));
    assert_eq!(elements_named(&w, "ask.ok").len(), 1, "one card");
    assert_eq!(undo_steps(&w), 2, "the drops, and nothing for the card");
}

#[test]
fn an_ordinary_shape_asks_for_nothing() {
    let _declared = declare("decision", &[], Some(ASKS));
    let mut w = flowchart_window();
    drag_tile_to(&mut w, "Process", 4.0, 5.0);
    assert!(ask(&w).is_null());
    assert!(!w.state().is_modal_open());
}

#[test]
fn cancel_keeps_the_shape_as_it_fell_with_no_further_step() {
    let _declared = declare("decision", &[], Some(ASKS));
    let mut w = flowchart_window();
    drag_tile_to(&mut w, "Decision", 4.0, 5.0);
    let id = shape_ids(&w)[0];
    let steps = undo_steps(&w);
    let before = values(&mut w, id);
    press(&mut w, "ask.cancel");
    assert!(ask(&w).is_null());
    assert_eq!(shape_ids(&w), [id], "the shape stays");
    assert_eq!(undo_steps(&w), steps);
    assert_eq!(values(&mut w, id), before);
}

#[test]
fn ok_writes_the_values_typed_in_one_step() {
    let _declared = declare("decision", &[], Some(ASKS));
    let mut w = flowchart_window();
    drag_tile_to(&mut w, "Decision", 4.0, 5.0);
    let id = shape_ids(&w)[0];
    let steps = undo_steps(&w);
    press(&mut w, "ask.Owner");
    type_text(&mut w, "Ann");
    press(&mut w, "ask.ok");
    assert!(ask(&w).is_null());
    assert_eq!(value_of(&mut w, id, "Owner"), "Ann");
    assert_eq!(undo_steps(&w), steps + 1);
}

#[test]
fn the_keys_of_the_drawing_do_not_reach_it_while_the_card_is_open() {
    let _declared = declare("decision", &[], Some(ASKS));
    let mut w = flowchart_window();
    drag_tile_to(&mut w, "Decision", 4.0, 5.0);
    let steps = undo_steps(&w);
    key(&mut w, Key::Delete, Modifiers::NONE);
    key(&mut w, Key::Z, ctrl());
    assert_eq!(shape_ids(&w).len(), 1);
    assert_eq!(undo_steps(&w), steps);
    assert!(!ask(&w).is_null(), "the card keeps the keys");
    key(&mut w, Key::Escape, Modifiers::NONE);
    assert!(ask(&w).is_null(), "Escape cancels");
    assert_eq!(shape_ids(&w).len(), 1);
    assert_eq!(undo_steps(&w), steps);
    drag_tile_to(&mut w, "Decision", 7.0, 5.0);
    let steps = undo_steps(&w);
    key(&mut w, Key::Enter, Modifiers::NONE);
    assert!(ask(&w).is_null(), "Enter is OK");
    assert_eq!(undo_steps(&w), steps, "OK with nothing changed records no step");
}

#[test]
fn a_pending_card_is_kept_and_a_new_drawing_drops_it_without_an_edit() {
    let _declared = declare("decision", &[], Some(ASKS));
    let mut w = flowchart_window();
    let page = page_id(&w);
    w.state_mut().execute("shape.drop", &json!({"master": "decision", "page": page, "x": 2.0, "y": 2.0})).unwrap();
    w.rest();
    drag_tile_to(&mut w, "Decision", 5.0, 5.0);
    let (first, _) = asked(&w);
    let other = shape_ids(&w)[0];
    run_command(&mut w, "window.askShapeData", json!({"id": other}));
    assert_eq!(asked(&w).0, first, "the card that waits is not replaced");
    run_command(&mut w, "file.new", json!({}));
    assert!(ask(&w).is_null());
    assert_eq!(undo_steps(&w), 0);
}

#[test]
fn ctrl_enter_asks_once_for_the_first_inserted_master_that_declares_a_dialog() {
    let _declared = declare("decision", &[], Some(ASKS));
    let mut w = flowchart_window();
    let process = rect_of(&w, "shapes.tile.Process").center();
    click(&mut w, process);
    w.rest();
    let decision = rect_of(&w, "shapes.tile.Decision").center();
    click_holding(&mut w, decision, ctrl());
    key(&mut w, Key::Enter, ctrl());
    let ids = shape_ids(&w);
    assert_eq!(ids.len(), 2);
    assert_eq!(asked(&w).0, u64::from(ids[1]), "the Decision, inserted second, is the one asked about");
    assert_eq!(elements_named(&w, "ask.ok").len(), 1);
}

#[test]
fn an_autoconnect_drop_of_a_master_asks_and_a_copy_of_a_shape_does_not() {
    let _declared = declare("decision", &[], Some(ASKS));
    let mut w = flowchart_window();
    let page = page_id(&w);
    let answer = w.state_mut().execute("shape.drop", &json!({"master": "decision", "page": page, "x": 4.0, "y": 4.0})).unwrap();
    let from = u32::try_from(answer["id"].as_u64().unwrap()).unwrap();
    w.state_mut().select(&[from]);
    w.rest();
    // Alt+Right copies the shape beside itself: no master is dropped, and nothing is asked.
    key(&mut w, Key::ArrowRight, Modifiers::ALT);
    assert_eq!(shape_ids(&w).len(), 3);
    assert!(ask(&w).is_null());
    w.state_mut().select(&[from]);
    w.rest();
    key(&mut w, Key::ArrowDown, Modifiers::ALT | Modifiers::SHIFT);
    key(&mut w, Key::ArrowDown, Modifiers::NONE);
    key(&mut w, Key::Enter, Modifiers::NONE);
    let ids = shape_ids(&w);
    assert_eq!(ids.len(), 5, "the master and its connector: {ids:?}");
    let (id, _) = asked(&w);
    let doc = w.state().session().document().unwrap();
    let made = doc.pages.get(0).unwrap().shapes.iter().find(|s| u64::from(s.id) == id).unwrap();
    assert_eq!(made.master.and_then(|m| doc.master(m)).and_then(|m| m.name.as_deref()), Some("Decision"));
}

/// Adds the section to the shape, unless it holds it.
fn add_section_once(w: &mut Window, id: u32, section: &str) {
    let answer = w.state_mut().execute("sheet.sections", &json!({"id": id})).unwrap();
    if answer["can_add"].as_array().unwrap().iter().any(|offer| offer["section"] == section) {
        run_command(w, "sheet.add_section", json!({"id": id, "section": section}));
    }
}

/// A Decision on the page with a row of each of [`ROWS`] and one whose formula is a file's own, selected.
fn decision_with_rows(w: &mut Window) -> u32 {
    let page = page_id(w);
    let answer = w.state_mut().execute("shape.drop", &json!({"master": "decision", "page": page, "x": 4.0, "y": 5.0})).unwrap();
    let id = u32::try_from(answer["id"].as_u64().unwrap()).unwrap();
    // A real master may hold the section already.
    add_section_once(w, id, "User");
    run_command(w, "sheet.add_row", json!({"id": id, "section": "User", "name": "Kind"}));
    run_command(w, "sheet.set_cell", json!({"id": id, "cell": "User.Kind.Value", "formula": "0"}));
    for row in ["KindA", "KindB", "Arrows", "Details", "Foreign"] {
        run_command(w, "sheet.add_row", json!({"id": id, "section": "Actions", "name": row}));
        run_command(w, "sheet.set_cell", json!({"id": id, "cell": format!("Actions.{row}.Menu"), "formula": row}));
    }
    run_command(w, "sheet.set_cell", json!({"id": id, "cell": "Actions.Foreign.Action", "formula": "RUNADDON(\"x\")"}));
    run_command(w, "edit.select", json!({"ids": [id]}));
    id
}

fn open_menu(w: &mut Window) {
    let on_shape = at(w, 4.0, 5.0);
    right_click(w, on_shape);
}

#[test]
fn an_item_declared_by_the_master_runs_from_the_menu_in_one_step_and_shows_its_check() {
    let _declared = declare("decision", &ROWS, None);
    let mut w = flowchart_window();
    let id = decision_with_rows(&mut w);
    open_menu(&mut w);
    let foreign = w.state().element("menu.ShapeAction.Foreign").unwrap();
    assert!(!foreign.enabled, "a file's own formula is greyed");
    assert!(w.state().element("menu.ShapeAction.KindB").unwrap().enabled);
    let steps = undo_steps(&w);
    press(&mut w, "menu.ShapeAction.KindB");
    assert_eq!(undo_steps(&w), steps + 1);
    open_menu(&mut w);
    let answer = w.state_mut().execute("shape.actions", &json!({"id": id})).unwrap();
    let checked: Vec<&str> =
        answer["items"].as_array().unwrap().iter().filter(|i| i["checked"] == true).map(|i| i["row"].as_str().unwrap()).collect();
    assert_eq!(checked, ["KindB"]);
}

#[test]
fn line_ends_and_shape_data_items_open_their_windows_and_a_programs_choice_opens_none() {
    let _declared = declare("decision", &ROWS, None);
    let mut w = flowchart_window();
    let id = decision_with_rows(&mut w);
    for row in ["Arrows", "Details"] {
        let answer = w.state_mut().execute("shape.run_action", &json!({"id": id, "row": row})).unwrap();
        assert!(answer["opens"].is_string(), "{answer}");
    }
    w.rest();
    assert!(ask(&w).is_null() && w.state().window_state()["panes"].as_array().unwrap().is_empty(), "a program opens nothing");
    let steps = undo_steps(&w);
    open_menu(&mut w);
    press(&mut w, "menu.ShapeAction.Arrows");
    assert_eq!(w.state().window_state()["panes"], json!([["format_shape"]]));
    open_menu(&mut w);
    press(&mut w, "menu.ShapeAction.Details");
    assert_eq!(asked(&w), (u64::from(id), vec!["Owner".to_owned()]));
    assert_eq!(undo_steps(&w), steps);
}

#[test]
fn a_general_masters_own_menu_row_runs_from_the_menu_and_one_undo_takes_it_back() {
    // The declarations are the shipped master's own, no test's.
    let mut w = edit_window([1280.0, 900.0]);
    let page = page_id(&w);
    let answer = w.state_mut().execute("shape.drop", &json!({"master": "round_corner_rectangle", "page": page, "x": 4.0, "y": 5.0})).unwrap();
    let id = u32::try_from(answer["id"].as_u64().unwrap()).unwrap();
    run_command(&mut w, "edit.select", json!({"ids": [id]}));
    let locked = |w: &mut Window| w.state_mut().execute("sheet.cell", &json!({"id": id, "cell": "User.CornerLockHoriz"})).unwrap()["value"].clone();
    let checked = |w: &mut Window| {
        let rows = w.state_mut().execute("shape.actions", &json!({"id": id})).unwrap();
        rows["items"].as_array().unwrap().iter().find(|i| i["row"] == "LockCornersHorizontally").unwrap()["checked"].clone()
    };
    let before = (locked(&mut w), checked(&mut w));
    let steps = undo_steps(&w);
    open_menu(&mut w);
    assert!(w.state().element("menu.ShapeAction.LockCornersHorizontally").unwrap().enabled);
    press(&mut w, "menu.ShapeAction.LockCornersHorizontally");
    assert_eq!(undo_steps(&w), steps + 1);
    assert_ne!(locked(&mut w), before.0);
    assert_ne!(checked(&mut w), before.1);
    run_command(&mut w, "edit.undo", json!({}));
    assert_eq!((locked(&mut w), checked(&mut w)), before);
}

#[test]
fn an_item_at_the_bottom_is_below_the_usual_rows_and_the_others_above_them() {
    let mut w = flowchart_window();
    drag_tile_to(&mut w, "Decision", 4.0, 5.0);
    let id = shape_ids(&w)[0];
    // Rows of the test's own: what the catalogue's rows are, and which of them show, is the stencil's.
    add_section_once(&mut w, id, "Actions");
    for (row, menu) in [("BodyItem", "Body item"), ("BottomItem", "%Bottom item")] {
        run_command(&mut w, "sheet.add_row", json!({"id": id, "section": "Actions", "name": row}));
        run_command(&mut w, "sheet.set_cell", json!({"id": id, "cell": format!("Actions.{row}.Menu"), "formula": menu}));
    }
    run_command(&mut w, "edit.select", json!({"ids": [id]}));
    open_menu(&mut w);
    let (body, bottom) = (rect_of(&w, "menu.ShapeAction.BodyItem"), rect_of(&w, "menu.ShapeAction.BottomItem"));
    let cut = rect_of(&w, "menu.CanvasCut");
    assert!(body.max.y <= cut.min.y, "a body item is above the usual rows");
    let usual: Vec<_> = elements_named(&w, "menu.").into_iter().filter(|(name, ..)| !name.starts_with("menu.ShapeAction.")).collect();
    assert!(usual.len() > 5, "the usual rows are drawn: {usual:?}");
    for (name, rect, _) in usual {
        assert!(bottom.min.y >= rect.max.y, "a percent item is below every usual row: {bottom:?} is above {name} {rect:?}");
    }
}

/// The names of a stencil's Quick Shapes, in order, as `stencil.quick` answers them.
fn quick_names(w: &mut Window, stencil: &str) -> Vec<String> {
    let answer = w.state_mut().execute("stencil.quick", &json!({ "stencil": stencil })).unwrap();
    answer["stencils"][0]["masters"].as_array().unwrap().iter().map(|m| m["name"].as_str().unwrap().to_owned()).collect()
}

/// A tile let go on a Quick Shape takes that shape's place in the group, also while the words in the box hide the Quick Shapes before it.
#[test]
fn a_tile_let_go_on_a_quick_shape_takes_its_place_while_the_words_hide_the_ones_before_it() {
    let mut w = edit_window([1280.0, 900.0]);
    let before = quick_names(&mut w, "basic");
    let place = before.iter().position(|n| n == "Triangle").expect("Triangle is a Quick Shape of Basic Shapes");
    run_command(&mut w, "window.shapeFilter", json!({"query": "angle"}));
    let from = rect_of(&w, "shapes.tile.Rounded Rectangle").center();
    let onto = rect_of(&w, "shapes.tile.Triangle").center();
    drag(&mut w, from, onto - from);
    w.rest();
    let after = quick_names(&mut w, "basic");
    assert_eq!(after.len(), before.len() + 1, "the master is a Quick Shape now: {after:?}");
    assert_eq!(after.iter().position(|n| n == "Rounded Rectangle"), Some(place), "it stands where Triangle stood: {after:?}");
}

/// The Shapes window shows a Quick Shape that a batch added, as it shows one that a command of its own added.
#[test]
fn a_quick_shape_added_in_a_batch_stands_above_the_divider_at_once() {
    let mut w = edit_window([1280.0, 900.0]);
    let add = json!({"command": "stencil.add_quick", "params": {"stencil": "basic", "master": "hexagon", "at": 0}});
    run_command(&mut w, "command.batch", json!({ "commands": [add] }));
    w.rest();
    assert_eq!(quick_names(&mut w, "basic")[0], "Hexagon", "the drawing holds the choice");
    let (hexagon, divider) = (rect_of(&w, "shapes.tile.Hexagon"), rect_of(&w, "shapes.quickDivider"));
    assert!(hexagon.bottom() <= divider.top() + 1.0, "its tile is above the divider: {hexagon:?}, divider {divider:?}");
}

/// The Shapes window shows a master that a command added to a stencil open for editing.
#[test]
fn a_master_added_to_a_stencil_open_for_editing_has_its_tile_at_once() {
    let mut w = edit_window([1280.0, 900.0]);
    let made = w.state_mut().execute("stencil.new", &json!({})).unwrap();
    let id = made["id"].as_str().unwrap().to_owned();
    w.rest();
    assert!(w.state_mut().show_stencil(&id), "the new stencil is listed");
    w.rest();
    run_command(&mut w, "master.new", json!({"stencil": id, "name": "Valve"}));
    w.rest();
    assert!(w.state().element("shapes.tile.Valve").is_some(), "the gallery shows the new master: {:?}", elements_named(&w, "shapes.tile."));
}
