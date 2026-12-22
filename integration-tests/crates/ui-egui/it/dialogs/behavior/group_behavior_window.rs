//! The Behavior dialog and what a drag does with a group's settings.
//! The pointer and the keyboard are given to egui as a person's would be, and what is checked is the document they changed.

use diacraft_doc::{CellAddr, Document, Owner, Resolver, SheetRef};
use egui::{Key, Modifiers};
use serde_json::{Value as Json, json};

use crate::edit::text::editing::{at, edit_window, frame_of, key, legacy_drop};
use crate::support::{Rest, Window, button, elements_named, move_to, press, run_command};

/// A rectangle `width` by `height` inches with its middle at (`x`, `y`).
fn rect(w: &mut Window, x: f64, y: f64, width: f64, height: f64) -> u32 {
    let id = legacy_drop(w, "rectangle", x, y);
    for (cell, formula) in [("Width", format!("{width} in")), ("Height", format!("{height} in"))] {
        run_command(w, "sheet.set_cell", json!({"id": id, "cell": cell, "formula": formula}));
    }
    id
}

fn group(w: &mut Window, ids: &[u32]) -> u32 {
    let made = w.state_mut().execute("shape.group", &json!({"ids": ids})).unwrap();
    u32::try_from(made["id"].as_u64().unwrap()).unwrap()
}

fn select(w: &mut Window, ids: &[u32]) {
    run_command(w, "edit.select", json!({"ids": ids}));
}

fn dialog(w: &Window) -> Json {
    w.state().window_state()["behavior"].clone()
}

fn doc(w: &Window) -> &Document {
    w.state().session().document().unwrap()
}

/// The value of the cell `cell` of shape `id` of page 1 as it resolves, 0 when nothing holds it.
fn cell(w: &Window, id: u32, cell: &str) -> f64 {
    let sheet = SheetRef::Shape(doc(w).find_shape(Owner::Page(1), id).unwrap());
    Resolver::new(doc(w)).resolve(&sheet, &CellAddr::direct(cell)).and_then(|f| f.value.cell?.value.as_ref()?.number()).unwrap_or(0.0)
}

/// Where the lower left corner of shape `id` is on the page: a member's own frame is in its group's, which is fitted to its members again whenever one moves.
fn on_page(w: &Window, id: u32) -> (f64, f64) {
    diacraft_engine::draw::shape_corners(doc(w), 1, id).map(|corners| corners[0]).unwrap()
}

/// The cells a shape holds of its own, by name.
fn own_cells(w: &Window, id: u32) -> Vec<String> {
    let d = doc(w);
    let shape = d.shape(&d.find_shape(Owner::Page(1), id).unwrap()).unwrap();
    let mut names: Vec<String> = shape.sheet.cells.keys().map(|name| name.as_str().to_owned()).collect();
    names.sort();
    names
}

fn steps(w: &Window) -> usize {
    w.state().session().history().map_or(0, |h| h.undo_len())
}

fn next_undo(w: &Window) -> Option<String> {
    w.state().session().history().and_then(|h| h.next_undo_label().map(str::to_owned))
}

/// The `ID`s of the page's top-level shapes.
fn top(w: &Window) -> Vec<u32> {
    doc(w).page(1).unwrap().shapes.iter().map(|s| s.id).collect()
}

fn members(w: &Window, id: u32) -> Vec<u32> {
    let d = doc(w);
    d.shape(&d.find_shape(Owner::Page(1), id).unwrap()).unwrap().children.iter().map(|s| s.id).collect()
}

fn open(w: &mut Window) {
    run_command(w, "window.behavior", json!({}));
    w.rest();
}

/// A window with a group `g` of two rectangles, 2 by 1, at (2, 6) and (5, 6), and a lone rectangle `r` at (9, 3).
fn drawing() -> (Window, u32, u32, u32, u32) {
    let mut w = edit_window([1280.0, 1000.0]);
    let (a, b) = (rect(&mut w, 2.0, 6.0, 2.0, 1.0), rect(&mut w, 5.0, 6.0, 2.0, 1.0));
    let g = group(&mut w, &[a, b]);
    let r = rect(&mut w, 9.0, 3.0, 2.0, 1.0);
    (w, g, a, b, r)
}

/// Developer, Shape Design, Behavior opens the dialog on the group, with the starting values of the tab and every box live; Double-Click is greyed with its tip; Cancel writes nothing.
#[test]
fn the_ribbon_button_opens_the_dialog_on_a_group_with_the_starting_values() {
    let (mut w, g, ..) = drawing();
    select(&mut w, &[g]);
    run_command(&mut w, "window.developer", json!({"on": true}));
    run_command(&mut w, "window.tab", json!({"tab": "Developer"}));
    assert!(w.state().element("ribbon.Developer.ShapeBehavior").unwrap().enabled, "a shape is selected");
    let steps_before = steps(&w);
    press(&mut w, "ribbon.Developer.ShapeBehavior");
    w.rest();
    let d = dialog(&w);
    assert!(d.is_object(), "the dialog is open");
    assert_eq!(
        (d["choices"]["select"].as_str(), d["choices"]["own_content"].as_str(), d["choices"]["in_group"].as_str()),
        (Some("group_first"), Some("front"), Some("group"))
    );
    for (key, want) in [
        ("show_handles", true),
        ("show_control_handles", true),
        ("show_box", true),
        ("non_printing", false),
        ("joins_groups", false),
        ("edit_group_text", true),
        ("snap_to_members", true),
        ("takes_drops", false),
    ] {
        assert_eq!(d["boxes"][key], json!(want), "{key}");
    }
    for key in ["show_handles", "in_group", "splits", "select", "own_content", "edit_group_text", "snap_to_members", "takes_drops", "joins_groups"] {
        assert_eq!(d["live"][key], json!(true), "{key} fits a group");
    }
    assert_eq!(d["live"]["can_be_split"], json!(false), "the connector's box does not fit a group");
    assert!(w.state().element("behavior.tab.behavior").is_some_and(|e| e.enabled));
    assert!(w.state().element("behavior.tab.double_click").is_some_and(|e| !e.enabled), "Double-Click is greyed");
    for name in ["behavior.line", "behavior.shape"] {
        assert!(w.state().element(name).is_some_and(|e| !e.enabled), "{name}: Interaction style is greyed");
    }
    press(&mut w, "behavior.cancel");
    assert!(dialog(&w).is_null());
    assert_eq!(steps(&w), steps_before, "Cancel writes nothing");
    // Nothing selected: the button is greyed and the command says why.
    select(&mut w, &[]);
    assert!(!w.state().element("ribbon.Developer.ShapeBehavior").unwrap().enabled);
    let refused = w.state_mut().execute("window.behavior", &json!({})).unwrap_err().to_string();
    assert!(refused.contains("nothing is selected"), "{refused}");
    assert_eq!(w.state().ui_panics(), 0);
}

/// Ticking Accept dropped shapes and OK writes `IsDropTarget` 1 and no other cell, in one undo step.
#[test]
fn ticking_accept_dropped_shapes_writes_one_cell_in_one_undo_step() {
    let (mut w, g, ..) = drawing();
    select(&mut w, &[g]);
    open(&mut w);
    let before = own_cells(&w, g);
    let steps_before = steps(&w);
    press(&mut w, "behavior.box.takes_drops");
    assert_eq!(dialog(&w)["boxes"]["takes_drops"], json!(true), "ticked in the dialog, written at OK");
    assert_eq!(cell(&w, g, "IsDropTarget"), 0.0, "nothing is written before OK");
    press(&mut w, "behavior.ok");
    assert!(dialog(&w).is_null(), "OK closes the dialog");
    assert_eq!(cell(&w, g, "IsDropTarget"), 1.0);
    let after = own_cells(&w, g);
    let new: Vec<_> = after.iter().filter(|n| !before.contains(n)).collect();
    assert_eq!(new, ["IsDropTarget"], "no other cell is written");
    assert_eq!(steps(&w), steps_before + 1);
    assert_eq!(next_undo(&w).as_deref(), Some("Shape behavior"));
    // OK with nothing changed writes nothing.
    open(&mut w);
    press(&mut w, "behavior.ok");
    assert_eq!(steps(&w), steps_before + 1);
    assert_eq!(w.state().ui_panics(), 0);
}

/// A lone rectangle has the group boxes greyed and Add shape to groups on drop live.
#[test]
fn a_lone_rectangle_has_the_group_boxes_greyed_and_the_others_live() {
    let (mut w, _, _, _, r) = drawing();
    select(&mut w, &[r]);
    open(&mut w);
    let d = dialog(&w);
    for key in ["takes_drops", "edit_group_text", "snap_to_members", "select", "own_content", "can_be_split"] {
        assert_eq!(d["live"][key], json!(false), "{key} fits no rectangle");
    }
    for key in ["show_handles", "show_control_handles", "show_box", "in_group", "splits", "non_printing", "joins_groups"] {
        assert_eq!(d["live"][key], json!(true), "{key}");
    }
    for name in ["behavior.box.takes_drops", "behavior.box.can_be_split", "behavior.choice.select.group_only", "behavior.choice.own_content.hide"] {
        assert!(w.state().element(name).is_some_and(|e| !e.enabled), "{name} is greyed");
    }
    assert!(w.state().element("behavior.box.joins_groups").is_some_and(|e| e.enabled));
    assert_eq!(d["boxes"]["show_box"], json!(true));
    // A press on a greyed box changes nothing.
    press(&mut w, "behavior.box.takes_drops");
    assert_eq!(dialog(&w)["boxes"]["takes_drops"], json!(false));
    press(&mut w, "behavior.cancel");
    assert_eq!(w.state().ui_panics(), 0);
}

/// With the group and a rectangle selected, Add shape to groups on drop writes both and Accept dropped shapes the group only: one undo step takes both back.
#[test]
fn a_mixed_selection_writes_each_box_to_the_shapes_it_fits_in_one_step() {
    let (mut w, g, _, _, r) = drawing();
    select(&mut w, &[g, r]);
    open(&mut w);
    assert_eq!(dialog(&w)["live"]["takes_drops"], json!(true), "it fits the group");
    let steps_before = steps(&w);
    press(&mut w, "behavior.box.joins_groups");
    press(&mut w, "behavior.box.takes_drops");
    press(&mut w, "behavior.ok");
    assert_eq!((cell(&w, g, "IsDropSource"), cell(&w, r, "IsDropSource")), (1.0, 1.0));
    assert_eq!(
        (cell(&w, g, "IsDropTarget"), own_cells(&w, r).contains(&"IsDropTarget".to_owned())),
        (1.0, false),
        "Accept dropped shapes is the group's alone"
    );
    assert_eq!(steps(&w), steps_before + 1, "one step for both calls");
    assert_eq!(next_undo(&w).as_deref(), Some("Shape behavior"));
    run_command(&mut w, "edit.undo", json!({}));
    assert_eq!(
        (cell(&w, g, "IsDropSource"), cell(&w, r, "IsDropSource"), cell(&w, g, "IsDropTarget")),
        (0.0, 0.0, 0.0),
        "one Undo takes it all back"
    );
    assert_eq!(w.state().ui_panics(), 0);
}

/// Groups that differ show a list with no choice and a box mixed; a press chooses for all.
#[test]
fn shapes_that_differ_show_mixed_and_a_press_chooses_for_all() {
    let (mut w, g, ..) = drawing();
    let (c, d2) = (rect(&mut w, 2.0, 2.0, 1.0, 1.0), rect(&mut w, 4.0, 2.0, 1.0, 1.0));
    let h = group(&mut w, &[c, d2]);
    run_command(&mut w, "shape.set_behavior", json!({"ids": [h], "select": "group_only", "takes_drops": true}));
    select(&mut w, &[g, h]);
    open(&mut w);
    let d = dialog(&w);
    assert_eq!(d["choices"]["select"], Json::Null, "the groups differ");
    assert_eq!(d["boxes"]["takes_drops"], json!("mixed"));
    press(&mut w, "behavior.choice.select.members_first");
    press(&mut w, "behavior.box.takes_drops");
    assert_eq!(dialog(&w)["boxes"]["takes_drops"], json!(true), "a press on a mixed box ticks it");
    press(&mut w, "behavior.ok");
    assert_eq!((cell(&w, g, "SelectMode"), cell(&w, h, "SelectMode")), (2.0, 2.0));
    assert_eq!((cell(&w, g, "IsDropTarget"), cell(&w, h, "IsDropTarget")), (1.0, 1.0));
    assert_eq!(w.state().ui_panics(), 0);
}

/// Escape closes the dialog and writes nothing.
#[test]
fn escape_closes_the_dialog_and_writes_nothing() {
    let (mut w, g, ..) = drawing();
    select(&mut w, &[g]);
    open(&mut w);
    press(&mut w, "behavior.box.takes_drops");
    let steps_before = steps(&w);
    key(&mut w, Key::Escape, Modifiers::NONE);
    assert!(dialog(&w).is_null());
    assert_eq!((steps(&w), cell(&w, g, "IsDropTarget")), (steps_before, 0.0));
}

/// A drag between two points of the page, left with the button down: the pointer is at the end, the drag is on and the button is not up. → where the button comes up.
fn drag_and_hold(w: &mut Window, from: (f64, f64), to: (f64, f64), modifiers: Modifiers) -> egui::Pos2 {
    let (from, to) = (at(w, from.0, from.1), at(w, to.0, to.1));
    for _ in 0..3 {
        move_to(w, from);
    }
    crate::edit::text::editing::hold(w, modifiers);
    button(w, from, true);
    for step in 1..=5 {
        move_to(w, from + (to - from) * (step as f32 / 5.0));
    }
    w.step();
    to
}

fn release(w: &mut Window, pos: egui::Pos2) {
    button(w, pos, false);
    crate::edit::text::editing::hold(w, Modifiers::NONE);
    w.rest();
}

/// The drawing: the group G (1.5, 7.5) to (4.5, 8.5) that takes drops, and the 1 by 1 square S at (6, 5) that can be dropped. → the window, G and S.
fn drop_drawing() -> (Window, u32, u32) {
    drop_drawing_at(8.0)
}

/// The drawing with G's middle at height `y` and S three inches below it: the spec's drawing is `y` 8, whose place is above what a window of this size shows of the page, where a press is
/// on the ribbon and not on the page, so a test that presses on G or on a member of it takes a lower `y`.
fn drop_drawing_at(y: f64) -> (Window, u32, u32) {
    let mut w = edit_window([1280.0, 860.0]);
    let (a, b) = (rect(&mut w, 2.5, y, 2.0, 1.0), rect(&mut w, 3.5, y, 2.0, 1.0));
    let g = group(&mut w, &[a, b]);
    let s = rect(&mut w, 6.0, y - 3.0, 1.0, 1.0);
    run_command(&mut w, "shape.set_behavior", json!({"ids": [g], "takes_drops": true}));
    run_command(&mut w, "shape.set_behavior", json!({"ids": [s], "joins_groups": true}));
    select(&mut w, &[]);
    (w, g, s)
}

/// Dragged by its middle to (3, 8), S becomes a member of G, drawn at (3, 8), in one undo step; the group wears a mark while the drag is over it.
#[test]
fn a_shape_dragged_over_a_group_that_takes_drops_joins_it() {
    let (mut w, g, s) = drop_drawing();
    let steps_before = steps(&w);
    let end = drag_and_hold(&mut w, (6.0, 5.0), (3.0, 8.0), Modifiers::NONE);
    assert_eq!(w.state().drop_group(), Some(g), "the group that will take the shape is marked");
    release(&mut w, end);
    assert_eq!(w.state().drop_group(), None, "the mark goes with the drag");
    assert_eq!(members(&w, g).last(), Some(&s), "S is G's member");
    assert!(!top(&w).contains(&s));
    let frame = on_page(&w, s);
    assert!((frame.0 - 2.5).abs() < 1e-6 && (frame.1 - 7.5).abs() < 1e-6, "drawn at (3, 8): {frame:?}");
    assert_eq!(steps(&w), steps_before + 1, "one undo step");
    assert_eq!(w.state().selection(), [s], "S stays selected, as a member");
    run_command(&mut w, "edit.undo", json!({}));
    assert!(top(&w).contains(&s) && members(&w, g).len() == 2, "one Undo takes it back whole");
    assert_eq!(w.state().ui_panics(), 0);
}

/// Let go at (4.6, 8), outside G's box with S reaching over its edge, S stays on the page, and no group is marked.
#[test]
fn the_pointer_decides_and_not_the_edge_the_shape_reaches_over() {
    let (mut w, _, s) = drop_drawing();
    let end = drag_and_hold(&mut w, (6.0, 5.0), (4.6, 8.0), Modifiers::NONE);
    assert_eq!(w.state().drop_group(), None);
    release(&mut w, end);
    assert!(top(&w).contains(&s), "S stays on the page");
    assert_eq!(w.state().ui_panics(), 0);
}

/// With either cell 0 the shape only lands, and no group is marked.
#[test]
fn with_a_cell_clear_nothing_joins_and_no_mark_shows() {
    let (mut w, g, s) = drop_drawing();
    run_command(&mut w, "shape.set_behavior", json!({"ids": [s], "joins_groups": false}));
    let end = drag_and_hold(&mut w, (6.0, 5.0), (3.0, 8.0), Modifiers::NONE);
    assert_eq!(w.state().drop_group(), None);
    release(&mut w, end);
    assert!(top(&w).contains(&s) && members(&w, g).len() == 2);
    // A plain group, with its cell at 0, takes nothing either.
    let (mut w, g, s) = drop_drawing();
    run_command(&mut w, "shape.set_behavior", json!({"ids": [g], "takes_drops": false}));
    let end = drag_and_hold(&mut w, (6.0, 5.0), (3.0, 8.0), Modifiers::NONE);
    assert_eq!(w.state().drop_group(), None);
    release(&mut w, end);
    assert!(top(&w).contains(&s) && members(&w, g).len() == 2);
}

/// Ctrl, a copy, changes nothing in the rule: the original stays, and the copy joins.
#[test]
fn a_copy_dragged_over_a_group_joins_it_and_the_original_stays() {
    let (mut w, g, s) = drop_drawing();
    let end = drag_and_hold(&mut w, (6.0, 5.0), (3.0, 8.0), Modifiers::CTRL);
    assert_eq!(w.state().drop_group(), Some(g));
    release(&mut w, end);
    assert!(top(&w).contains(&s), "the original stays on the page");
    assert_eq!(members(&w, g).len(), 3, "the copy joined");
    assert_eq!(w.state().ui_panics(), 0);
}

/// A member dragged out of its group stays a member, and the group is fitted.
#[test]
fn a_member_dragged_out_of_its_group_stays_a_member() {
    let (mut w, g, s) = drop_drawing_at(5.0);
    let end = drag_and_hold(&mut w, (6.0, 2.0), (3.0, 5.0), Modifiers::NONE);
    release(&mut w, end);
    select(&mut w, &[s]);
    pause(&mut w);
    let end = drag_and_hold(&mut w, (3.0, 5.0), (8.0, 2.0), Modifiers::NONE);
    assert_eq!(w.state().drop_group(), None);
    release(&mut w, end);
    assert_eq!(members(&w, g).last(), Some(&s), "still G's member");
    let (group, member) = (frame_of(&w, g), on_page(&w, s));
    assert!(
        member.0 > 6.0,
        "the member went with the drag: {member:?}, the selection {:?}, the notice {:?}",
        w.state().selection(),
        w.state().notice()
    );
    assert!(group.0 + group.2 >= 8.5 - 1e-6, "the group reaches it: {group:?}");
    assert_eq!(w.state().ui_panics(), 0);
}

/// A group with `DontMoveChildren` 1 and its member selected: a drag moves nothing, no undo step, a line in the status bar; an arrow key moves the member; with the group selected,
/// a drag moves the group with both members.
#[test]
fn a_member_the_group_holds_is_not_moved_by_a_drag_but_by_a_key() {
    let (mut w, g, a, b, _) = drawing();
    run_command(&mut w, "sheet.set_cell", json!({"id": g, "cell": "DontMoveChildren", "formula": "1"}));
    select(&mut w, &[a]);
    assert_eq!(w.state().selection(), [a], "the member is selected");
    let (frame, steps_before) = (on_page(&w, a), steps(&w));
    let end = drag_and_hold(&mut w, (2.0, 6.0), (2.0, 4.0), Modifiers::NONE);
    release(&mut w, end);
    assert_eq!(on_page(&w, a), frame, "nothing moved");
    assert_eq!(steps(&w), steps_before, "no undo step");
    assert_eq!(w.state().selection(), [a], "the member stays selected");
    assert!(w.state().notice().is_some_and(|n| n.contains("held where they are")), "the status bar says why: {:?}", w.state().notice());
    key(&mut w, Key::ArrowRight, Modifiers::NONE);
    assert_ne!(on_page(&w, a), frame, "an arrow key moves the member as ever");
    // The group itself is dragged by a drag that starts while it is the selection.
    select(&mut w, &[g]);
    let (before_a, before_b) = (on_page(&w, a), on_page(&w, b));
    let end = drag_and_hold(&mut w, (2.0, 6.0), (2.0, 4.0), Modifiers::NONE);
    release(&mut w, end);
    assert!(
        (on_page(&w, a).1 - (before_a.1 - 2.0)).abs() < 1e-6 && (on_page(&w, b).1 - (before_b.1 - 2.0)).abs() < 1e-6,
        "both members went down with the group"
    );
    assert_eq!(w.state().ui_panics(), 0);
}

/// A member of a group that does not hold its members is dragged as ever.
#[test]
fn a_member_a_plain_group_does_not_hold_is_dragged_as_ever() {
    let (mut w, g, a, ..) = drawing();
    select(&mut w, &[a]);
    let frame = on_page(&w, a);
    let end = drag_and_hold(&mut w, (2.0, 6.0), (2.0, 4.0), Modifiers::NONE);
    release(&mut w, end);
    assert_ne!(on_page(&w, a), frame, "it moved");
    assert_eq!(members(&w, g).len(), 2);
}

/// The connection point of the first shape that is nearest (`x`, `y`), on page 1.
fn point_near(w: &Window, id: u32, x: f64, y: f64) -> (f64, f64) {
    let points = diacraft_engine::draw::connection_points(doc(w), 1, id);
    let near =
        points.iter().min_by(|p, q| (p.x - x).hypot(p.y - y).total_cmp(&(q.x - x).hypot(q.y - y))).expect("the rectangle has connection points");
    (near.x, near.y)
}

/// The `Connect` rows of the first page: the connector, its end's cell and the shape it is glued to.
fn glued(w: &Window) -> Vec<(String, u32)> {
    let page = doc(w).pages.get(0).unwrap();
    page.connects.iter().map(|c| (c.from_cell.clone().unwrap_or_default().to_string(), c.to_sheet)).collect()
}

/// A connector's end let go on a member's connection point is glued to the member while the group reads `IsSnapTarget` 1 (the cell no group holds reads 1), and to the group with 0.
#[test]
fn a_connector_end_let_go_on_a_members_point_is_glued_to_the_member_unless_the_group_says_no() {
    for (snap_cell, want_member) in [(None, true), (Some("1"), true), (Some("0"), false)] {
        let (mut w, g, a, _, r) = drawing();
        if let Some(formula) = snap_cell {
            run_command(&mut w, "sheet.set_cell", json!({"id": g, "cell": "IsSnapTarget", "formula": formula}));
        }
        let point = point_near(&w, a, 3.0, 6.0);
        run_command(&mut w, "tool.connector", json!({}));
        w.rest();
        let end = drag_and_hold(&mut w, (9.0, 3.0), point, Modifiers::NONE);
        release(&mut w, end);
        let rows = glued(&w);
        let to_member = rows.iter().any(|(cell, shape)| cell == "EndX" && *shape == a);
        let to_group = rows.iter().any(|(cell, shape)| cell == "EndX" && *shape == g);
        assert_eq!((to_member, to_group), (want_member, !want_member), "IsSnapTarget {snap_cell:?}: {rows:?} (member {a}, group {g}, begin {r})");
        assert_eq!(w.state().ui_panics(), 0);
    }
}

/// Pictures of the dialog for a group, a lone shape and a mixed selection, and of the mark during a drag, written to the folder `GROUPBEHAV_SHOTS` names. Not a test of anything.
#[test]
#[ignore = "writes pictures of the Behavior dialog and the mark of a group to GROUPBEHAV_SHOTS, for a person to look at"]
fn a_look_at_the_dialog_and_the_mark() {
    use crate::stencils::stencils::{Textures, paint, save_png};
    let dir = std::path::PathBuf::from(std::env::var_os("GROUPBEHAV_SHOTS").expect("GROUPBEHAV_SHOTS names the folder to write to"));
    std::fs::create_dir_all(&dir).unwrap();
    let textures = Textures::default();
    let app = diacraft_ui_egui::DiacraftApp::new(diacraft_testkit::fixtures::landscape_session(), None)
        .with_inline_pictures(diacraft_ui_egui::render_worker::bundled_drawer());
    let mut w = crate::support::fast_window_with(app, [1280.0, 900.0], textures.clone());
    w.rest();
    run_command(&mut w, "view.zoom", json!({"percent": 100}));
    let (a, b) = (rect(&mut w, 4.5, 5.0, 2.0, 1.0), rect(&mut w, 5.5, 5.0, 2.0, 1.0));
    let g = group(&mut w, &[a, b]);
    let s = rect(&mut w, 9.0, 3.0, 1.0, 1.0);
    run_command(&mut w, "shape.set_behavior", json!({"ids": [g], "takes_drops": true, "snap_to_members": false}));
    run_command(&mut w, "shape.set_behavior", json!({"ids": [s], "joins_groups": true}));
    let shot = |w: &Window, name: &str| save_png(&dir.join(format!("{name}.png")), paint(w, &textures));
    for (name, ids) in [("group", vec![g]), ("lone-shape", vec![s]), ("mixed-selection", vec![g, s])] {
        select(&mut w, &ids);
        open(&mut w);
        shot(&w, &format!("dialog-{name}"));
        press(&mut w, "behavior.cancel");
    }
    select(&mut w, &[]);
    let end = drag_and_hold(&mut w, (9.0, 3.0), (5.0, 5.0), Modifiers::NONE);
    w.step();
    shot(&w, "mark-during-the-drag");
    release(&mut w, end);
    shot(&w, "after-the-drop");
    let names: Vec<String> = elements_named(&w, "behavior.").into_iter().map(|(name, ..)| name).collect();
    assert!(names.is_empty(), "the dialog is closed: {names:?}");
    assert_eq!(w.state().ui_panics(), 0);
}

/// Half a second of frames: the next click is not the second of a double click.
fn pause(w: &mut Window) {
    for _ in 0..30 {
        w.step();
    }
}

/// Group only never reaches a member, group first picks the group and then the member, and members first picks the member, then on a second click its group, and a
/// click on the group's own paths the group at once.
#[test]
fn a_click_picks_by_the_groups_select_mode() {
    let (mut w, g, a, b, _) = drawing();
    run_command(&mut w, "shape.set_behavior", json!({"ids": [g], "select": "group_only"}));
    crate::edit::text::editing::click_at(&mut w, 2.0, 6.0);
    assert_eq!(w.state().selection(), [g], "group only: the click picks the group");
    pause(&mut w);
    crate::edit::text::editing::click_at(&mut w, 2.0, 6.0);
    assert_eq!(w.state().selection(), [g], "group only: no click reaches a member");
    run_command(&mut w, "shape.set_behavior", json!({"ids": [g], "select": "group_first"}));
    select(&mut w, &[]);
    pause(&mut w);
    crate::edit::text::editing::click_at(&mut w, 2.0, 6.0);
    assert_eq!(w.state().selection(), [g], "group first: the group");
    pause(&mut w);
    crate::edit::text::editing::click_at(&mut w, 2.0, 6.0);
    assert_eq!(w.state().selection(), [a], "group first: a second click, the member");
    run_command(&mut w, "shape.set_behavior", json!({"ids": [g], "select": "members_first"}));
    select(&mut w, &[]);
    pause(&mut w);
    crate::edit::text::editing::click_at(&mut w, 5.0, 6.0);
    assert_eq!(w.state().selection(), [b], "members first: the member under the pointer");
    pause(&mut w);
    crate::edit::text::editing::click_at(&mut w, 5.0, 6.0);
    assert_eq!(w.state().selection(), [g], "members first: a second click on it, the group");
    // A click where no member is (between the two rectangles of the group's box) picks the group at once.
    select(&mut w, &[]);
    pause(&mut w);
    crate::edit::text::editing::click_at(&mut w, 3.5, 6.0);
    assert_eq!(w.state().selection(), [g], "members first: the group's box, at once");
    assert_eq!(w.state().ui_panics(), 0);
}

/// The stencil and the id of each master of the stencils whose id holds `stencil` whose name holds `name`, in any case, the stencils opened first.
fn masters_named(w: &mut Window, stencil: &str, name: &str) -> Vec<(String, String)> {
    let first = w.state_mut().execute("stencil.list", &json!({})).unwrap();
    let wanted: Vec<String> = first["available"]
        .as_array()
        .map(|list| list.iter().filter_map(|e| e["id"].as_str()).filter(|id| id.contains(stencil)).map(str::to_owned).collect())
        .unwrap_or_default();
    for id in &wanted {
        let _ = w.state_mut().execute("stencil.open", &json!({"id": id}));
    }
    let listing = w.state_mut().execute("stencil.list", &json!({})).unwrap();
    let mut out = Vec::new();
    for entry in listing["stencils"].as_array().into_iter().flatten() {
        let Some(id) = entry["id"].as_str().filter(|id| id.contains(stencil)) else { continue };
        for master in entry["masters"].as_array().into_iter().flatten() {
            if let (Some(found), Some(key)) = (master["name"].as_str(), master["id"].as_str())
                && found.to_lowercase().contains(name)
            {
                out.push((id.to_owned(), key.to_owned()));
            }
        }
    }
    out
}

/// Pictures of a small rectangle dragged beside a BPMN event, a network shape and a wireframe control, with the members of their groups as snap targets, written to the folder
/// `GROUPBEHAV_SHOTS` names: what the dynamic grid shows there. Not a test of anything.
#[test]
#[ignore = "writes pictures of a drag beside shapes whose members are drawn parts to GROUPBEHAV_SHOTS, for a person to look at"]
fn a_look_at_a_drag_beside_drawn_parts() {
    use crate::stencils::stencils::{Textures, paint, save_png};
    let dir = std::path::PathBuf::from(std::env::var_os("GROUPBEHAV_SHOTS").expect("GROUPBEHAV_SHOTS names the folder to write to"));
    std::fs::create_dir_all(&dir).unwrap();
    for (label, stencil, name) in [("bpmn-event", "bpmn", "event"), ("network-shape", "network", ""), ("wireframe-control", "wireframe", "button")] {
        let textures = Textures::default();
        let app = diacraft_ui_egui::DiacraftApp::new(diacraft_testkit::fixtures::landscape_session(), None)
            .with_inline_pictures(diacraft_ui_egui::render_worker::bundled_drawer());
        let mut w = crate::support::fast_window_with(app, [1280.0, 900.0], textures.clone());
        w.rest();
        run_command(&mut w, "view.zoom", json!({"percent": 100}));
        // The first master of that name that is a group: its parts are the members.
        let mut found = None;
        for (stencil_id, master) in masters_named(&mut w, stencil, name) {
            let dropped =
                w.state_mut().execute("shape.drop", &json!({"master": master, "stencil": stencil_id, "page": 1, "x": 5.0, "y": 6.0})).unwrap();
            let id = u32::try_from(dropped["id"].as_u64().unwrap()).unwrap();
            if !members(&w, id).is_empty() {
                found = Some((stencil_id, master, id));
                break;
            }
            run_command(&mut w, "edit.undo", json!({}));
        }
        let Some((stencil_id, master, id)) = found else {
            println!("NO GROUP MASTER {label}");
            continue;
        };
        let members = members(&w, id).len();
        let reads = crate::edit::text::editing::frame_of(&w, id);
        println!("DRAWN PARTS {label}: master {master} of {stencil_id}, {members} members, frame {reads:?}");
        let small = rect(&mut w, 9.0, 3.0, 0.5, 0.5);
        select(&mut w, &[]);
        let to = (reads.0 + reads.2 + 0.6, reads.1 + reads.3 / 2.0);
        let end = drag_and_hold(&mut w, (9.0, 3.0), to, Modifiers::NONE);
        w.step();
        save_png(&dir.join(format!("{label}.png")), paint(&w, &textures));
        release(&mut w, end);
        println!("DRAWN PARTS {label}: the small rectangle {small} landed at {:?}", crate::edit::text::editing::frame_of(&w, small));
    }
}
