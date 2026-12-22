//! The right-click menu of a file's shape (item 1):
//! its submenus, separators, ticks and greyed items, the letters that choose an item, and the status bar's words for what an item could not do. What an item does to the drawing is the
//! engine's (`integration-tests/crates/engine/it/draw/actions/action_set_cells.rs`).

use diacraft_doc::{Document, RowKey};
use diacraft_testkit::build::{DocBuilder, PageBuilder, ShapeBuilder};
use diacraft_ui_egui::DiacraftApp;
use diacraft_ui_egui::render_worker::bundled_drawer;
use egui::{Key, Modifiers, Pos2, Rect};
use serde_json::json;

use crate::edit::text::editing::{at, edit_window_on, key};
use crate::support::{Rest, Window, click, elements_named, move_to, run_command};

/// A door's menu: two submenus, a ticked item, items of every kind, and one at the bottom.
const DOOR: [Row<'static>; 12] = [
    ("Width", "&Width", "", &[]),
    ("Narrow", "&Narrow", "SETF(GETREF(Width),2 in)", &["FlyoutChild", "Checked"]),
    ("Wide", "W&ide", "SETF(GETREF(Width),3 in)", &["FlyoutChild"]),
    ("Vast", "&Vast", "SETF(GETREF(Width),4 in)", &["FlyoutChild", "BeginGroup"]),
    ("Locked", "Height", "", &["Disabled"]),
    ("Low", "Low", "SETF(GETREF(Height),1 in)", &["FlyoutChild"]),
    ("Mark", "_&Square Visibility", "SETF(GETREF(Actions.Mark.Checked),NOT(Actions.Mark.Checked))", &["Checked"]),
    ("Half", "Half of It", "SETF(GETREF(User.n),5)+SETF(GETREF(User.gone),1)", &[]),
    ("Addon", "Run the Tool", "SETF(GETREF(User.n),5)+RUNADDON(\"Quorlet\")", &[]),
    ("Page", "Open a Page", "HYPERLINK(\"https://example.com\")", &[]),
    ("Data", "Set and &Show", "SETF(GETREF(User.n),7)+DOCMD(1312)", &["BeginGroup"]),
    ("Reset", "%_&Reset", "SETF(GETREF(User.n),3)", &[]),
];

/// A row of the menu: its name, its `Menu` text, its `Action` and its cells that are 1.
type Row<'a> = (&'a str, &'a str, &'a str, &'a [&'a str]);

fn drawing(rows: &[Row<'_>]) -> Document {
    let mut shape = ShapeBuilder::new(1);
    for (cell, value) in [("Width", "2"), ("Height", "2"), ("PinX", "4"), ("PinY", "5"), ("LocPinX", "1"), ("LocPinY", "1")] {
        shape = shape.cell_u(cell, value, "IN");
    }
    shape = shape.row_cell("User", None, RowKey::name("n"), "Value", "3");
    for (name, menu, action, on) in rows {
        shape = shape.row_cell("Actions", None, RowKey::name(name), "Menu", menu);
        if !action.is_empty() {
            shape = shape.row_formula("Actions", None, RowKey::name(name), "Action", action, "0");
        }
        for cell in *on {
            shape = shape.row_cell("Actions", None, RowKey::name(name), cell, "1");
        }
    }
    DocBuilder::new().page(1, PageBuilder::new().name("Page-1").shape(shape)).build()
}

fn session_of(rows: &[Row<'_>]) -> diacraft_engine::Session {
    let doc = drawing(rows);
    let mut session = diacraft_testkit::fixtures::landscape_session();
    session
        .edit("build", |d| {
            d.pages = doc.pages.clone();
            Ok(())
        })
        .unwrap();
    session
}

fn right_click(w: &mut Window, pos: Pos2) {
    for _ in 0..3 {
        move_to(w, pos);
    }
    for pressed in [true, false] {
        w.input_mut().events.push(egui::Event::PointerButton { pos, button: egui::PointerButton::Secondary, pressed, modifiers: Modifiers::NONE });
        w.step();
    }
    w.rest();
}

/// The menu open on the shape of `w`.
fn open_menu(w: &mut Window) {
    run_command(w, "edit.select", json!({"ids": [1]}));
    let on_shape = at(w, 4.0, 5.0);
    right_click(w, on_shape);
}

fn window_on(rows: &[Row<'_>], size: [f32; 2]) -> Window {
    let mut w = edit_window_on(session_of(rows), size);
    open_menu(&mut w);
    w
}

fn item(w: &Window, row: &str) -> Option<(Rect, bool)> {
    w.state().element(&format!("menu.ShapeAction.{row}")).map(|e| (e.rect, e.enabled))
}

fn place(w: &Window, row: &str) -> Rect {
    item(w, row).unwrap_or_else(|| panic!("{row} is not drawn: {:?}", elements_named(w, "menu."))).0
}

fn press_item(w: &mut Window, row: &str) {
    let pos = place(w, row).center();
    click(w, pos);
    w.rest();
}

fn number(w: &mut Window, name: &str) -> f64 {
    let answer = w.state_mut().execute("sheet.cell", &json!({"id": 1, "cell": name})).unwrap();
    let value = &answer["value"];
    value.as_f64().or_else(|| value.as_bool().map(f64::from)).unwrap_or_else(|| panic!("{name}: {answer}"))
}

fn undo_steps(w: &Window) -> usize {
    w.state().session().history().unwrap().undo_len()
}

fn closed(w: &Window) -> bool {
    elements_named(w, "menu.").is_empty()
}

/// A submenu opens beside its row and not over the menu, its items run and the whole menu closes.
#[test]
fn an_item_of_a_submenu_runs_and_the_menu_closes() {
    let mut w = window_on(&DOOR, [1280.0, 900.0]);
    let steps = undo_steps(&w);
    assert!(item(&w, "Narrow").is_none(), "a submenu is closed until it is asked for");
    press_item(&mut w, "Width");
    let (parent, child) = (place(&w, "Width"), place(&w, "Wide"));
    assert!(child.left() >= parent.right() || child.right() <= parent.left(), "{child:?} beside {parent:?}");
    assert_eq!(undo_steps(&w), steps, "opening a submenu does nothing to the drawing");
    press_item(&mut w, "Wide");
    assert!(closed(&w));
    assert_eq!((number(&mut w, "Width"), undo_steps(&w)), (3.0, steps + 1));
    run_command(&mut w, "edit.undo", json!({}));
    assert_eq!(number(&mut w, "Width"), 2.0);
}

/// The order and the places: the shape's items first, a gap for the separator above the items that ask for one, and the one at the bottom under the usual rows.
#[test]
fn the_separators_and_the_item_at_the_bottom_are_in_their_places() {
    let mut w = window_on(&DOOR, [1280.0, 1000.0]);
    let gap = |w: &Window, above: &str, below: &str| place(w, below).top() - place(w, above).bottom();
    let plain = gap(&w, "Half", "Addon");
    for (above, below) in [("Locked", "Mark"), ("Page", "Data")] {
        assert!(gap(&w, above, below) > plain + 2.0, "a separator between {above} and {below}");
    }
    assert!(gap(&w, "Width", "Locked") <= plain, "and none where no row asks for one");
    let usual = w.state().element("menu.CanvasCut").unwrap().rect;
    assert!(place(&w, "Data").bottom() < usual.top() && place(&w, "Reset").top() > usual.bottom());
    press_item(&mut w, "Width");
    assert!(gap(&w, "Wide", "Vast") > gap(&w, "Narrow", "Wide") + 2.0, "a separator in a submenu");
}

/// The items that cannot be chosen are greyed and do nothing: one that runs an add-on, one that opens an address, and one whose submenu does not open.
#[test]
fn a_greyed_item_does_nothing_and_a_disabled_one_opens_no_submenu() {
    let mut w = window_on(&DOOR, [1280.0, 900.0]);
    let steps = undo_steps(&w);
    let live: Vec<(String, bool)> =
        elements_named(&w, "menu.ShapeAction.").into_iter().map(|(name, _, live)| (name.rsplit('.').next().unwrap().to_owned(), live)).collect();
    let greyed: Vec<&str> = live.iter().filter(|(_, live)| !live).map(|(name, _)| name.as_str()).collect();
    assert_eq!(greyed, ["Locked", "Addon", "Page"]);
    for row in ["Locked", "Addon", "Page"] {
        press_item(&mut w, row);
        assert!(item(&w, "Low").is_none(), "{row}");
        if closed(&w) {
            open_menu(&mut w);
        }
    }
    assert_eq!((number(&mut w, "User.n"), undo_steps(&w)), (3.0, steps));
}

/// The letter a label underlines chooses the item: a top one at once, one that opens a submenu opens it, and the letter is then for the items inside. The drawing sees none of them.
#[test]
fn a_letter_chooses_the_item_that_underlines_it() {
    let mut w = window_on(&DOOR, [1280.0, 900.0]);
    let steps = undo_steps(&w);
    key(&mut w, Key::S, Modifiers::NONE);
    assert!(closed(&w), "the first item with the letter runs: {:?}", elements_named(&w, "menu."));
    assert_eq!((number(&mut w, "Actions.Mark.Checked"), undo_steps(&w)), (0.0, steps + 1));
    open_menu(&mut w);
    key(&mut w, Key::W, Modifiers::NONE);
    assert!(item(&w, "Wide").is_some(), "the letter of a parent opens its submenu: {:?}", elements_named(&w, "menu."));
    assert_eq!(undo_steps(&w), steps + 1);
    // S is the letter of an item of the menu the submenu stands beside: it is not for that one now.
    key(&mut w, Key::S, Modifiers::NONE);
    assert_eq!(undo_steps(&w), steps + 1);
    w.input_mut().events.push(egui::Event::Text("v".to_owned()));
    w.step();
    w.rest();
    assert!(closed(&w));
    assert_eq!((number(&mut w, "Width"), undo_steps(&w)), (4.0, steps + 2));
    open_menu(&mut w);
    key(&mut w, Key::R, Modifiers::NONE);
    assert!(closed(&w), "the item at the bottom has its letter too");
    assert_eq!(w.state().ui_panics(), 0);
}

/// What an item could not do is said in the status bar, and an item that asks for the Shape Data window opens it after its writes.
#[test]
fn the_status_bar_says_what_an_item_could_not_do() {
    let mut w = window_on(&DOOR, [1280.0, 900.0]);
    press_item(&mut w, "Half");
    assert_eq!(number(&mut w, "User.n"), 5.0);
    // (Reading a cell above is a command, which takes a notice away: the item is chosen again for its words.)
    open_menu(&mut w);
    press_item(&mut w, "Half");
    let notice = w.state().notice().unwrap_or_default().to_owned();
    assert!(notice.starts_with("1 call of the item failed"), "{notice:?}");
    open_menu(&mut w);
    press_item(&mut w, "Data");
    assert_eq!(w.state().window_state()["panes"], json!([["shape_data"]]));
    assert_eq!(number(&mut w, "User.n"), 7.0);
}

/// With several shapes selected the items are those of the one under the click, and run on it alone.
#[test]
fn an_item_runs_on_the_shape_under_the_click_alone() {
    let mut w = edit_window_on(session_of(&DOOR), [1280.0, 900.0]);
    let copied = w.state_mut().execute("shape.duplicate", &json!({"ids": [1], "dx": 3.0, "dy": 0.0})).unwrap();
    let copy = copied["ids"][0].clone();
    run_command(&mut w, "edit.select", json!({"ids": [1, copy]}));
    let on_first = at(&w, 4.0, 5.0);
    right_click(&mut w, on_first);
    press_item(&mut w, "Data");
    assert_eq!(number(&mut w, "User.n"), 7.0);
    let other = w.state_mut().execute("sheet.cell", &json!({"id": copy, "cell": "User.n"})).unwrap();
    assert_eq!(other["value"], json!(3.0), "{other}");
}

/// Where the window has no room on the right the submenu opens on the left, and a long one scrolls inside the window.
#[test]
fn a_submenu_is_beside_its_menu_and_inside_the_window() {
    let names: Vec<String> = (0..60).map(|n| format!("Size{n}")).collect();
    let mut rows: Vec<Row<'_>> = vec![("Sizes", "Sizes", "", &[][..])];
    rows.extend(names.iter().map(|name| (name.as_str(), name.as_str(), "SETF(GETREF(User.n),1)", &["FlyoutChild"][..])));
    for size in [[1280.0, 900.0], [640.0, 480.0]] {
        let mut w = window_on(&rows, size);
        press_item(&mut w, "Sizes");
        let (parent, first) = (place(&w, "Sizes"), place(&w, "Size0"));
        assert!(first.left() >= parent.right() || first.right() <= parent.left(), "{size:?}: {first:?} beside {parent:?}");
        let screen = Rect::from_min_size(Pos2::ZERO, size.into());
        assert!(screen.contains_rect(first), "{size:?}: {first:?}");
    }
}

/// Pictures of the menu, written to the folder `SHAPE_MENU_SHOTS` names: the menu with its separators, ticks, underlined letters and greyed items, and a submenu open, in both themes, in a
/// wide and in a narrow window. Not a test of anything.
#[test]
#[ignore = "writes pictures of a shape's own menu and its submenu to SHAPE_MENU_SHOTS, for a person to look at"]
fn a_look_at_a_shapes_own_menu() {
    use crate::stencils::stencils::{Textures, paint, save_png};
    let dir = std::path::PathBuf::from(std::env::var_os("SHAPE_MENU_SHOTS").expect("SHAPE_MENU_SHOTS names the folder to write to"));
    std::fs::create_dir_all(&dir).unwrap();
    for (theme, size) in [("light", [1280.0, 900.0]), ("dark", [1280.0, 900.0]), ("light", [640.0, 480.0])] {
        let textures = Textures::default();
        let app = DiacraftApp::new(session_of(&DOOR), None).with_inline_pictures(bundled_drawer());
        let mut w = crate::support::fast_window_with(app, size, textures.clone());
        w.rest();
        run_command(&mut w, "view.zoom", json!({"percent": 100}));
        run_command(&mut w, "window.theme", json!({ "theme": theme }));
        open_menu(&mut w);
        let shot = |w: &Window, name: &str| save_png(&dir.join(format!("{theme}-{}-{name}.png", size[0])), paint(w, &textures));
        shot(&w, "menu");
        press_item(&mut w, "Width");
        shot(&w, "submenu");
        assert_eq!(w.state().ui_panics(), 0);
    }
}
