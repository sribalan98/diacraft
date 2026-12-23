//! Distribute Shapes in the window: Home > Arrange > Position > Distribute Horizontally, Distribute Vertically and More Distribute Options..., and the dialog with its eight buttons and
//! the box that makes guides. The pointer is given to egui as a person's would be; what is checked is the drawing the
//! commands changed and what the window drew.

use egui_kittest::kittest::Queryable;
use serde_json::{Value, json};

use crate::edit::text::editing::edit_window;
use crate::support::{Rest, Window, click, press, run_command};

fn undo_steps(w: &Window) -> usize {
    w.state().session().history().map_or(0, |h| h.undo_len())
}

fn undo_label(w: &Window) -> Option<String> {
    w.state().session().history().and_then(|h| h.next_undo_label()).map(str::to_owned)
}

fn enabled(w: &Window, name: &str) -> bool {
    w.state().element(name).unwrap_or_else(|| panic!("{name} is not drawn")).enabled
}

fn click_on(w: &mut Window, name: &str) {
    let pos = w.state().element(name).unwrap_or_else(|| panic!("{name} is not drawn")).rect.center();
    click(w, pos);
    w.rest();
}

/// The box of a shape on the page, in inches: (left, bottom, right, top).
fn box_of(w: &Window, id: u32) -> (f64, f64, f64, f64) {
    let doc = w.state().session().document().unwrap();
    let c = diacraft_engine::draw::shape_corners(doc, 1, id).unwrap();
    let xs = c.iter().map(|p| p.0);
    let ys = c.iter().map(|p| p.1);
    (
        xs.clone().fold(f64::INFINITY, f64::min),
        ys.clone().fold(f64::INFINITY, f64::min),
        xs.fold(f64::NEG_INFINITY, f64::max),
        ys.fold(f64::NEG_INFINITY, f64::max),
    )
}

/// The middle of a shape on the page, in inches.
fn centre(w: &Window, id: u32) -> (f64, f64) {
    let b = box_of(w, id);
    ((b.0 + b.2) / 2.0, (b.1 + b.3) / 2.0)
}

fn near(a: f64, b: f64) -> bool {
    (a - b).abs() < 1.0e-6
}

fn select(w: &mut Window, ids: &[u32]) {
    run_command(w, "edit.select", json!({ "ids": ids }));
    w.rest();
}

/// The vectors' three rectangles: A 1 by 1 in at (1.5, 8), B 2 by 1 in at (3.2, 8.5) and C 3 by 0.5 in at (6.5, 7), all selected, in a window on the Home tab.
fn window_with_three() -> (Window, [u32; 3]) {
    let mut w = edit_window([1400.0, 900.0]);
    let mut put = |x: f64, y: f64, width: f64, height: f64| {
        let id =
            w.state_mut().execute("shape.drop", &json!({"master": "rectangle", "page": 1, "x": x, "y": y})).unwrap()["id"].as_u64().unwrap() as u32;
        w.state_mut()
            .execute("shape.resize", &json!({"id": id, "x": x - width / 2.0, "y": y - height / 2.0, "width": width, "height": height}))
            .unwrap();
        id
    };
    let shapes = [put(1.5, 8.0, 1.0, 1.0), put(3.2, 8.5, 2.0, 1.0), put(6.5, 7.0, 3.0, 0.5)];
    run_command(&mut w, "window.tab", json!({"tab": "Home"}));
    select(&mut w, &shapes);
    (w, shapes)
}

fn open_position(w: &mut Window) {
    press(w, "ribbon.Home.PositionMenu");
    w.rest();
}

fn open_dialog(w: &mut Window) {
    run_command(w, "window.distributeShapes", json!({}));
    w.rest();
}

fn dialog(w: &Window) -> Value {
    w.state().window_state()["distributeDialog"].clone()
}

// ---- the Position menu ---------------------------------------------------------------------------------------------------------------

#[test]
fn the_position_menu_has_the_three_distribute_entries_after_spacing_options() {
    let (mut w, _) = window_with_three();
    open_position(&mut w);
    for name in ["menu.DistributeCenter", "menu.DistributeMiddle", "menu.DistributeShapesDialog"] {
        assert!(enabled(&w, name), "{name} works with three shapes selected");
    }
    // They stand after Spacing Options and before the page breaks, as the menu's pages list them.
    let top = |name: &str| w.state().element(name).unwrap().rect.top();
    assert!(top("menu.SpacingOptionsDialog") < top("menu.DistributeCenter"));
    assert!(top("menu.DistributeCenter") < top("menu.DistributeMiddle") && top("menu.DistributeMiddle") < top("menu.DistributeShapesDialog"));
    assert!(top("menu.DistributeShapesDialog") < top("menu.ShapesMoveOffPageBreaks"));
}

#[test]
fn the_three_entries_are_greyed_below_three_shapes_and_say_why() {
    let (mut w, shapes) = window_with_three();
    for (chosen, words) in [(&shapes[..2], "two shapes are selected"), (&shapes[..1], "one shape is selected"), (&shapes[..0], "nothing is selected")]
    {
        select(&mut w, chosen);
        for command in ["arrange.distribute", "window.distributeShapes"] {
            let why = w.state().command_enabled(command).expect_err("greyed below three shapes");
            assert!(why.contains(words) && why.contains("Distribute needs three shapes or more"), "{command}: {why}");
        }
        open_position(&mut w);
        for name in ["menu.DistributeCenter", "menu.DistributeMiddle", "menu.DistributeShapesDialog"] {
            assert!(!enabled(&w, name), "{name} is greyed with {words}");
        }
        press(&mut w, "ribbon.Home.PositionMenu");
        w.rest();
    }
}

/// Two rectangles and a connector between them selected: both rows are greyed, and the words say two of the three can be distributed.
#[test]
fn v66_a_connector_between_two_selected_shapes_is_not_one_of_the_three() {
    let (mut w, shapes) = window_with_three();
    let wire =
        w.state_mut().execute("connector.add", &json!({"from": {"id": shapes[0]}, "to": {"id": shapes[1]}})).unwrap()["id"].as_u64().unwrap() as u32;
    select(&mut w, &[shapes[0], shapes[1], wire]);
    let why = w.state().command_enabled("arrange.distribute").expect_err("two of the three");
    assert!(why.contains("Distribute needs three shapes or more") && why.contains("2 of the 3"), "{why}");
    open_position(&mut w);
    assert!(!enabled(&w, "menu.DistributeCenter") && !enabled(&w, "menu.DistributeShapesDialog"));
    press(&mut w, "ribbon.Home.PositionMenu");
    w.rest();
    // Three rectangles of which two are joined: the connector follows and is not counted.
    select(&mut w, &shapes);
    assert!(w.state().command_enabled("arrange.distribute").is_ok());
    let was = box_of(&w, wire);
    run_command(&mut w, "arrange.distribute", json!({"how": "center"}));
    assert!(box_of(&w, wire) != was, "the connector follows the shape that moved");
}

/// Distribute Horizontally and Distribute Vertically make the gaps equal, `space_across` and `space_down`, and their undo steps are named
/// Distribute Horizontal Spacing and Distribute Vertical Spacing. B goes to (3.5, 8.5), and then A to (1.5, 7.625).
#[test]
fn the_direct_entries_make_the_gaps_equal_across_and_down_in_steps_named_for_them() {
    let (mut w, shapes) = window_with_three();
    open_position(&mut w);
    let steps = undo_steps(&w);
    click_on(&mut w, "menu.DistributeCenter");
    assert_eq!((undo_steps(&w), undo_label(&w)), (steps + 1, Some("Distribute Horizontal Spacing".to_owned())));
    let b = centre(&w, shapes[1]);
    assert!(near(b.0, 3.5) && near(b.1, 8.5), "{b:?}");
    assert!(near(centre(&w, shapes[0]).0, 1.5) && near(centre(&w, shapes[2]).0, 6.5));
    open_position(&mut w);
    click_on(&mut w, "menu.DistributeMiddle");
    assert_eq!((undo_steps(&w), undo_label(&w)), (steps + 2, Some("Distribute Vertical Spacing".to_owned())));
    let a = centre(&w, shapes[0]);
    assert!(near(a.0, 1.5) && near(a.1, 7.625), "{a:?}");
}

/// V66, read by gesture 5 (c): three rectangles and the connector from A to C all selected (Ctrl+A): both rows are live and give the same places as without the connector.
#[test]
fn a_connector_in_the_selection_is_not_counted_by_the_two_rows() {
    let (mut w, shapes) = window_with_three();
    let wire =
        w.state_mut().execute("connector.add", &json!({"from": {"id": shapes[0]}, "to": {"id": shapes[2]}})).unwrap()["id"].as_u64().unwrap() as u32;
    select(&mut w, &[shapes[0], shapes[1], shapes[2], wire]);
    open_position(&mut w);
    assert!(enabled(&w, "menu.DistributeCenter") && enabled(&w, "menu.DistributeMiddle"));
    click_on(&mut w, "menu.DistributeCenter");
    let b = centre(&w, shapes[1]);
    assert!(near(b.0, 3.5) && near(b.1, 8.5), "{b:?}");
    open_position(&mut w);
    click_on(&mut w, "menu.DistributeMiddle");
    let a = centre(&w, shapes[0]);
    assert!(near(a.0, 1.5) && near(a.1, 7.625), "{a:?}");
}

/// A row with the guides made is one step named for the row too, and the ways no row has keep the name of the command.
#[test]
fn a_row_with_guides_is_named_for_the_row_and_the_other_ways_keep_distribute_shapes() {
    let (mut w, _) = window_with_three();
    let steps = undo_steps(&w);
    run_command(&mut w, "arrange.distribute", json!({"how": "space_down", "guides": true}));
    assert_eq!((undo_steps(&w), undo_label(&w)), (steps + 1, Some("Distribute Vertical Spacing".to_owned())));
    for how in ["center", "left", "bottom"] {
        let (mut w, _) = window_with_three();
        run_command(&mut w, "arrange.distribute", json!({"how": how}));
        assert_eq!(undo_label(&w), Some("Distribute Shapes".to_owned()), "{how}");
    }
}

// ---- the dialog ------------------------------------------------------------------------------------------------------------------------

/// The group Vertical distribution above (Space, Top, Center, Bottom) and Horizontal distribution below (Space, Left, Center,
/// Right), Horizontal Space pressed when it opens, and OK and the guides box live.
#[test]
fn the_dialog_opens_with_horizontal_space_pressed_and_ok_and_the_guides_box_live() {
    let (mut w, _) = window_with_three();
    open_position(&mut w);
    click_on(&mut w, "menu.DistributeShapesDialog");
    assert_eq!(dialog(&w), json!({"vertical": null, "horizontal": "space_across", "guides": false}));
    for how in ["space_down", "top", "middle", "bottom"] {
        assert!(enabled(&w, &format!("distribute.vertical.{how}")), "vertical {how} is a button");
    }
    for how in ["space_across", "left", "center", "right"] {
        assert!(enabled(&w, &format!("distribute.horizontal.{how}")), "horizontal {how} is a button");
    }
    assert!(enabled(&w, "distribute.ok") && enabled(&w, "distribute.guides") && enabled(&w, "distribute.cancel"));
    // The two groups are named, and the buttons are known by the names they have in the groups.
    for title in ["Vertical distribution", "Horizontal distribution"] {
        assert!(w.query_by_label(title).is_some(), "{title}");
    }
    for (name, count) in [("Space", 2), ("Top", 1), ("Center", 2), ("Bottom", 1), ("Left", 1), ("Right", 1)] {
        // The ribbon behind the dialog may hold a control of the same name: at least the buttons of the dialog are named so.
        assert!(w.query_all_by_label(name).count() >= count, "the buttons named {name}");
    }
    // Vertical distribution is above Horizontal distribution, and each group runs left to right.
    let rect = |name: &str| w.state().element(name).unwrap().rect;
    assert!(rect("distribute.vertical.bottom").bottom() <= rect("distribute.horizontal.left").top());
    for group in [
        ["vertical.space_down", "vertical.top", "vertical.middle", "vertical.bottom"],
        ["horizontal.space_across", "horizontal.left", "horizontal.center", "horizontal.right"],
    ] {
        let lefts: Vec<f32> = group.iter().map(|b| rect(&format!("distribute.{b}")).left()).collect();
        assert!(lefts.windows(2).all(|pair| pair[0] < pair[1]), "{group:?}: {lefts:?}");
    }
}

/// One button of the eight is pressed at a time: a press in the other group releases the one pressed, and a press on the one pressed leaves it pressed.
#[test]
fn one_button_of_the_eight_is_pressed_at_a_time_and_a_press_on_it_again_leaves_it_pressed() {
    let (mut w, _) = window_with_three();
    open_dialog(&mut w);
    click_on(&mut w, "distribute.horizontal.left");
    assert_eq!(dialog(&w), json!({"vertical": null, "horizontal": "left", "guides": false}));
    click_on(&mut w, "distribute.vertical.top");
    assert_eq!(dialog(&w), json!({"vertical": "top", "horizontal": null, "guides": false}));
    click_on(&mut w, "distribute.vertical.top");
    assert_eq!(dialog(&w), json!({"vertical": "top", "horizontal": null, "guides": false}), "a button pressed again stays pressed");
    click_on(&mut w, "distribute.vertical.bottom");
    assert_eq!(dialog(&w)["vertical"], "bottom", "a press in the group moves the choice");
    assert!(enabled(&w, "distribute.ok") && enabled(&w, "distribute.guides"), "OK and the box are live whatever is pressed");
}

/// V67 in its new form: the dialog opened on V65 has Horizontal Space pressed and OK live; Left pressed releases it, and OK with Left puts B's left edge at 3 in in one undo step,
/// Distribute Shapes.
#[test]
fn v67_ok_with_left_edges_pressed_is_one_undo_step_distribute_shapes() {
    let (mut w, shapes) = window_with_three();
    open_dialog(&mut w);
    assert!(enabled(&w, "distribute.ok"));
    click_on(&mut w, "distribute.horizontal.left");
    let steps = undo_steps(&w);
    click_on(&mut w, "distribute.ok");
    assert_eq!(dialog(&w), Value::Null, "OK closes the dialog");
    assert_eq!((undo_steps(&w), undo_label(&w)), (steps + 1, Some("Distribute Shapes".to_owned())));
    assert!(near(box_of(&w, shapes[1]).0, 3.0), "{:?}", box_of(&w, shapes[1]));
    run_command(&mut w, "edit.undo", json!({}));
    assert!(near(box_of(&w, shapes[1]).0, 2.2), "one undo puts it back");
}

/// OK at once, with Horizontal Space pressed, does what the row does but keeps the dialog's name for the step; Enter does the same as OK.
#[test]
fn ok_at_open_makes_equal_gaps_across_in_a_step_named_distribute_shapes_and_enter_does_the_same() {
    let (mut w, shapes) = window_with_three();
    open_dialog(&mut w);
    let steps = undo_steps(&w);
    click_on(&mut w, "distribute.ok");
    assert_eq!((undo_steps(&w), undo_label(&w)), (steps + 1, Some("Distribute Shapes".to_owned())));
    let b = centre(&w, shapes[1]);
    assert!(near(b.0, 3.5) && near(b.1, 8.5), "{b:?}");
    let (mut w, shapes) = window_with_three();
    open_dialog(&mut w);
    crate::support::input(
        &mut w,
        egui::Event::Key { key: egui::Key::Enter, physical_key: None, pressed: true, repeat: false, modifiers: egui::Modifiers::NONE },
    );
    w.rest();
    assert_eq!(dialog(&w), Value::Null);
    assert!(near(centre(&w, shapes[1]).0, 3.5), "{:?}", centre(&w, shapes[1]));
}

/// V69 through the dialog: equal gaps across with the box ticked make the guides through the middles, 1.5, 3.5 and 6.5, and the last moved to 7.5 puts the second at 4.
#[test]
fn the_box_makes_the_guides_and_the_last_guide_spaces_the_others_again() {
    let (mut w, shapes) = window_with_three();
    open_dialog(&mut w);
    click_on(&mut w, "distribute.guides");
    assert_eq!(dialog(&w)["guides"], true);
    let steps = undo_steps(&w);
    click_on(&mut w, "distribute.ok");
    assert_eq!(undo_steps(&w), steps + 1, "the guides and the move are one step");
    let listed = w.state_mut().execute("guide.list", &json!({"page": 1})).unwrap();
    let guides = listed["guides"].as_array().unwrap();
    let at: Vec<f64> = guides.iter().map(|g| g["at"].as_f64().unwrap()).collect();
    assert!(at.len() == 3 && near(at[0], 1.5) && near(at[1], 3.5) && near(at[2], 6.5), "{listed}");
    w.state_mut().execute("guide.move", &json!({"id": guides[2]["id"], "at": 7.5})).unwrap();
    assert!(near(centre(&w, shapes[1]).0, 4.0) && near(centre(&w, shapes[2]).0, 7.5), "{:?} {:?}", centre(&w, shapes[1]), centre(&w, shapes[2]));
    // One undo takes the guide's move away, and one more the guides and the distribution.
    run_command(&mut w, "edit.undo", json!({}));
    run_command(&mut w, "edit.undo", json!({}));
    let listed = w.state_mut().execute("guide.list", &json!({"page": 1})).unwrap();
    assert!(listed["guides"].as_array().unwrap().is_empty(), "{listed}");
}

#[test]
fn cancel_and_escape_send_nothing() {
    let (mut w, _) = window_with_three();
    open_dialog(&mut w);
    click_on(&mut w, "distribute.horizontal.left");
    let steps = undo_steps(&w);
    click_on(&mut w, "distribute.cancel");
    assert_eq!(dialog(&w), Value::Null);
    assert_eq!(undo_steps(&w), steps);
    open_dialog(&mut w);
    click_on(&mut w, "distribute.horizontal.left");
    crate::support::input(
        &mut w,
        egui::Event::Key { key: egui::Key::Escape, physical_key: None, pressed: true, repeat: false, modifiers: egui::Modifiers::NONE },
    );
    w.rest();
    assert_eq!(dialog(&w), Value::Null);
    assert_eq!(undo_steps(&w), steps);
}

#[test]
fn the_dialog_opens_only_with_three_shapes_that_count() {
    let (mut w, shapes) = window_with_three();
    select(&mut w, &shapes[..2]);
    assert!(w.state_mut().execute("window.distributeShapes", &json!({})).is_err());
    assert_eq!(dialog(&w), Value::Null);
}

// ---- what the status bar says ----------------------------------------------------------------------------------------------------------

/// The vectors' three rectangles and a fourth at (10, 6), so that two shapes move when the centers are spread; B is locked against moving
/// sideways, and all four are selected.
fn window_with_a_locked_shape_of_four() -> Window {
    let (mut w, shapes) = window_with_three();
    let fourth =
        w.state_mut().execute("shape.drop", &json!({"master": "rectangle", "page": 1, "x": 10.0, "y": 6.0})).unwrap()["id"].as_u64().unwrap() as u32;
    run_command(&mut w, "sheet.set_cell", json!({"id": shapes[1], "page": 1, "cell": "LockMoveX", "formula": "1"}));
    select(&mut w, &[shapes[0], shapes[1], shapes[2], fourth]);
    w
}

fn said(w: &Window) -> String {
    w.state().notice().unwrap_or_default().to_owned()
}

#[test]
fn a_direct_entry_says_in_the_status_bar_what_a_move_lock_held() {
    let mut w = window_with_a_locked_shape_of_four();
    open_position(&mut w);
    click_on(&mut w, "menu.DistributeCenter");
    assert!(said(&w).contains("locked against moving"), "{:?}", said(&w));
}

/// With guides the locked shape is on no guide: the status bar says both, from the command and from the dialog's OK.
fn says_lock_and_guide(w: &Window) {
    let words = said(w);
    assert!(words.contains("locked against moving") && words.contains("not glued to a guide"), "{words:?}");
}

#[test]
fn the_command_with_guides_says_what_is_on_no_guide_and_what_a_move_lock_held() {
    let mut w = window_with_a_locked_shape_of_four();
    run_command(&mut w, "arrange.distribute", json!({"how": "center", "guides": true}));
    says_lock_and_guide(&w);
}

#[test]
fn the_dialogs_ok_says_what_is_on_no_guide_and_what_a_move_lock_held() {
    let mut w = window_with_a_locked_shape_of_four();
    open_dialog(&mut w);
    click_on(&mut w, "distribute.horizontal.center");
    click_on(&mut w, "distribute.guides");
    click_on(&mut w, "distribute.ok");
    assert_eq!(dialog(&w), Value::Null);
    says_lock_and_guide(&w);
}

// ---- pictures --------------------------------------------------------------------------------------------------------------------------

/// Gesture 6's three rectangles (moved down the page), as the page of a picture holds them, all selected, in a window on the Home tab.
fn rectangles_for_pictures(w: &mut Window) -> Vec<u32> {
    let mut ids = Vec::new();
    for (x, y, wide, high) in [(2.0, 5.0, 1.0, 1.0), (3.7, 5.5, 2.0, 1.0), (7.0, 4.0, 3.0, 0.5)] {
        let id =
            w.state_mut().execute("shape.drop", &json!({"master": "rectangle", "page": 1, "x": x, "y": y})).unwrap()["id"].as_u64().unwrap() as u32;
        w.state_mut().execute("shape.resize", &json!({"id": id, "x": x - wide / 2.0, "y": y - high / 2.0, "width": wide, "height": high})).unwrap();
        ids.push(id);
    }
    run_command(w, "window.tab", json!({"tab": "Home"}));
    select(w, &ids);
    ids
}

/// Pictures of Distribute written to the folder `DISTRIBUTE_SHOTS` names: gesture 6's three rectangles before, the Position menu, the dialog at first and with the guides box ticked,
/// the page after (the guides through the middles of the shapes), and the dialog in a narrow window. Not a test of anything.
#[test]
#[ignore = "writes pictures of Distribute to DISTRIBUTE_SHOTS, for a person to look at"]
fn a_look_at_distribute() {
    use crate::stencils::stencils::{Textures, paint, save_png};
    let dir = std::path::PathBuf::from(std::env::var_os("DISTRIBUTE_SHOTS").expect("DISTRIBUTE_SHOTS names the folder to write to"));
    std::fs::create_dir_all(&dir).unwrap();
    let textures = Textures::default();
    let window = |size: [f32; 2]| {
        let app = diacraft_ui_egui::DiacraftApp::new(diacraft_testkit::fixtures::landscape_session(), None)
            .with_inline_pictures(diacraft_ui_egui::render_worker::bundled_drawer());
        let mut w = crate::support::fast_window_with(app, size, textures.clone());
        w.rest();
        run_command(&mut w, "view.zoom", json!({"percent": 100}));
        w
    };
    let shot = |w: &Window, name: &str| save_png(&dir.join(format!("{name}.png")), paint(w, &textures));
    let mut w = window([1280.0, 900.0]);
    rectangles_for_pictures(&mut w);
    shot(&w, "1-before");
    open_position(&mut w);
    shot(&w, "2-position-menu");
    press(&mut w, "ribbon.Home.PositionMenu");
    w.rest();
    open_dialog(&mut w);
    shot(&w, "3-dialog-at-first");
    // In the dialog that opens with nothing pressed this chooses Horizontal Space, and in the one that opens with it pressed it leaves it so.
    click_on(&mut w, "distribute.horizontal.space_across");
    click_on(&mut w, "distribute.guides");
    shot(&w, "4-dialog-chosen");
    click_on(&mut w, "distribute.ok");
    w.rest();
    shot(&w, "5-after");
    assert_eq!(w.state().ui_panics(), 0);
    let mut narrow = window([480.0, 700.0]);
    rectangles_for_pictures(&mut narrow);
    open_dialog(&mut narrow);
    shot(&narrow, "6-dialog-narrow");
    assert_eq!(narrow.state().ui_panics(), 0);
}
