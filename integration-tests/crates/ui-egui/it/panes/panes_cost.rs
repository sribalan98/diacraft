//! The work the panes do on big drawings, **counted** and never timed (`diacraft_ui_egui::work`): a page of detailed shapes selected as a whole, and a
//! document with thousands of masters. What each frame does is bounded by what the pane shows, and what depends on the drawing is done once for each revision.

use egui::{Event, Key, Modifiers, MouseWheelSource, MouseWheelUnit, TouchPhase, vec2};

use diacraft_engine::Session;
use diacraft_ui_egui::DiacraftApp;
use diacraft_ui_egui::render_worker::bundled_drawer;
use diacraft_ui_egui::work;
use serde_json::json;

use crate::edit::text::editing::{edit_window, key, type_text};
use crate::files::fixture;
use crate::support::{Rest, TempDir, Window, click, elements_named, fast_window, move_to, run_command};

const THUMB_POINT_BUDGET: usize = work::THUMB_POINT_BUDGET;

fn window_of(dir: &TempDir, bytes: &[u8]) -> Window {
    window_sized(dir, bytes, [1280.0, 900.0])
}

fn window_sized(dir: &TempDir, bytes: &[u8], size: [f32; 2]) -> Window {
    let path = fixture::write(dir.path(), "big.vsdx", bytes);
    let mut session = Session::new();
    session.execute("file.open", &json!({"path": path.to_str().unwrap()})).unwrap();
    let mut w = fast_window(DiacraftApp::new(session, None).with_inline_pictures(bundled_drawer()), size);
    w.rest();
    w
}

fn open(w: &mut Window, pane: &str) {
    run_command(w, "window.pane", json!({"pane": pane, "shown": true}));
}

fn frames(w: &mut Window, n: usize) {
    for _ in 0..n {
        w.step();
    }
}

/// 3,000 shapes of 100 points each (the scene keeps about 16 of them: 48,000 points, over the budget) selected as a whole, with Size & Position and Pan & Zoom
/// open: each frame does work bounded by the shapes (never the points), the lines of the picture are made once for a revision of the drawing within a budget of
/// points with every shape in it (some simplified, none left out, and the picture says so), and the engine is asked once.
#[test]
fn size_and_position_and_pan_and_zoom_do_bounded_work_on_a_page_of_detailed_shapes() {
    let dir = TempDir::new("detailed");
    let mut w = window_of(&dir, &fixture::detailed_vsdx(3_000, 100));
    let all: Vec<u32> = (1..=3_000).collect();
    work::reset();
    w.state_mut().select(&all);
    open(&mut w, "size_position");
    open(&mut w, "pan_zoom");
    w.rest();
    let first = work::work();
    assert_eq!(first.thumb_builds, 1, "the picture's lines were made once: {first:?}");
    assert_eq!(first.placement_queries, 1, "and the engine asked once for the selection: {first:?}");
    assert!(first.thumb_points <= THUMB_POINT_BUDGET && first.thumb_points > THUMB_POINT_BUDGET - 3_000, "within the budget and near it: {first:?}");
    assert_eq!(first.thumb_left_out, 0, "every shape has its box: none is left out: {first:?}");
    assert!(first.thumb_simplified > 0, "and the detail is shared, so some are drawn simplified: {first:?}");
    // The picture says so under itself.
    {
        use egui_kittest::kittest::Queryable;
        w.get_by_label_contains("shapes are drawn simplified");
    }
    assert!(w.state().element("pane.pan_zoom.note").is_some());
    // Many frames of a still drawing: nothing is made again, and what each frame draws and looks up is bounded.
    let before = work::work();
    frames(&mut w, 20);
    let after = work::work();
    assert_eq!(after.thumb_builds, before.thumb_builds, "no new picture for a still drawing");
    assert_eq!(after.placement_queries, before.placement_queries, "no new question to the engine");
    assert!(after.thumb_painted <= THUMB_POINT_BUDGET, "a frame draws at most the budget: {after:?}");
    assert!(
        after.caps_built - before.caps_built <= 20 * 3_000,
        "each frame looks at the shapes selected and never at their points ({} lookups in 20 frames)",
        after.caps_built - before.caps_built
    );
    // A new revision: one new picture and one new question.
    run_command(&mut w, "shape.move", json!({"ids": [1], "dx": 0.1, "dy": 0.0}));
    w.rest();
    frames(&mut w, 10);
    let moved = work::work();
    assert_eq!(moved.thumb_builds, after.thumb_builds + 1, "{moved:?}");
    assert_eq!(moved.placement_queries, after.placement_queries + 1, "{moved:?}");
    // A new selection with the drawing as it is: a new question, and the same picture.
    w.state_mut().select(&[1, 2, 3]);
    w.rest();
    let picked = work::work();
    assert_eq!(picked.thumb_builds, moved.thumb_builds, "the selection does not make the picture again");
    assert_eq!(picked.placement_queries, moved.placement_queries + 1);
    assert_eq!(w.state().ui_panics(), 0);
}

/// A document with 6,000 masters: the tree is counted once for each revision in one pass that builds no name, only the branches that are open read names (to
/// sort them), and a caption is built for the rows in view alone, once for each revision.
#[test]
fn drawing_explorer_builds_only_the_rows_it_shows_and_once_for_each_revision() {
    let dir = TempDir::new("masters");
    let mut w = window_of(&dir, &fixture::many_masters_vsdx(6_000));
    work::reset();
    open(&mut w, "drawing_explorer");
    w.rest();
    frames(&mut w, 20);
    let folded = work::work();
    assert_eq!(folded.explorer_scans, 1, "{folded:?}");
    assert_eq!(folded.explorer_names, 1, "only the page's name was built: the masters are folded");
    assert_eq!(folded.explorer_sorted, 0, "{folded:?}");
    assert!(w.state().element("explorer.branch.masters").is_some());
    run_command(&mut w, "window.explorerBranch", json!({"branch": "masters", "open": true}));
    w.rest();
    frames(&mut w, 20);
    let open_now = work::work();
    assert_eq!(open_now.explorer_scans, 1, "unfolding a branch does not count the tree again: {open_now:?}");
    assert_eq!(open_now.explorer_sorted, 6_000, "the names of the open branch are read once to sort them: {open_now:?}");
    assert!(open_now.explorer_names > 10 && open_now.explorer_names < 80, "captions for the rows in view alone: {open_now:?}");
    // A new revision: counted and sorted again once, and the captions of the rows in view built again.
    run_command(&mut w, "page.add", json!({"name": "Second"}));
    w.rest();
    frames(&mut w, 10);
    let next = work::work();
    assert_eq!(next.explorer_scans, 2, "{next:?}");
    assert_eq!(next.explorer_sorted, 12_000, "{next:?}");
    assert!(next.explorer_names < open_now.explorer_names + 80, "{next:?}");
    assert_eq!(w.state().ui_panics(), 0);
}

/// Every master of a long branch is listed and none is left out: the last by name comes into view when the pane is scrolled to its end.
#[test]
fn a_long_branch_lists_every_row_and_draws_the_ones_in_view() {
    let dir = TempDir::new("long");
    let mut w = window_of(&dir, &fixture::many_masters_vsdx(325));
    open(&mut w, "drawing_explorer");
    run_command(&mut w, "window.explorerBranch", json!({"branch": "masters", "open": true}));
    w.rest();
    // "Master 99" sorts last as text.
    assert!(w.state().element("explorer.master.99").is_none(), "out of view");
    let at = w.state().element("pane.drawing_explorer").expect("the pane").rect.center();
    for _ in 0..3 {
        move_to(&mut w, at);
    }
    for _ in 0..80 {
        w.input_mut().events.push(Event::MouseWheel {
            unit: MouseWheelUnit::Line,
            delta: vec2(0.0, -40.0),
            modifiers: Modifiers::NONE,
            phase: TouchPhase::Move,
            source: MouseWheelSource::Unknown,
        });
        w.step();
    }
    // The scroll eases to its end over many frames, more than `rest` allows for a window that has stopped asking for one.
    for _ in 0..60 {
        w.step();
    }
    w.rest();
    assert!(w.state().element("explorer.master.99").is_some(), "the last row is reached");
    assert_eq!(w.state().ui_panics(), 0);
}

/// A page of 5,000 shapes (the most the scene reads): every one has a box in the picture, whatever their detail, and a drawing of simple shapes says nothing
/// under the picture.
#[test]
fn every_shape_has_a_box_in_the_picture_and_a_simple_drawing_is_not_called_simplified() {
    let dir = TempDir::new("boxes");
    let mut w = window_of(&dir, &fixture::detailed_vsdx(5_000, 2));
    work::reset();
    open(&mut w, "pan_zoom");
    w.rest();
    let drawn = work::work();
    assert_eq!(drawn.thumb_left_out, 0, "{drawn:?}");
    assert!(drawn.thumb_points >= 5_000 * 2, "each of the 5,000 shapes has its line: {drawn:?}");
    assert_eq!(drawn.thumb_simplified, 0, "two-point shapes are drawn whole: {drawn:?}");
    assert!(w.state().element("pane.pan_zoom.note").is_none(), "so nothing is said");
}

/// A shape of nine paths is drawn with eight (the cut of a shape's paths), which is less than its whole outline: the picture counts it as simplified and
/// says so in the singular.
#[test]
fn a_shape_cut_to_eight_paths_is_counted_as_simplified_and_the_note_is_singular() {
    use egui_kittest::kittest::Queryable;
    let dir = TempDir::new("nine-paths");
    let mut w = window_of(&dir, &fixture::nine_paths_vsdx());
    work::reset();
    open(&mut w, "pan_zoom");
    w.rest();
    let drawn = work::work();
    assert_eq!(drawn.thumb_simplified, 1, "{drawn:?}");
    assert_eq!(drawn.thumb_left_out, 0);
    w.get_by_label("1 shape is drawn simplified.");
}

/// The Drawing Explorer draws 200 rows of shapes and reads their icons with one resolver of the drawing.
#[test]
fn drawing_explorer_reads_the_icons_of_its_rows_with_one_resolver_a_frame() {
    let dir = TempDir::new("explorer-rows");
    let mut w = window_sized(&dir, &fixture::detailed_vsdx(250, 4), [1280.0, 6000.0]);
    open(&mut w, "drawing_explorer");
    run_command(&mut w, "window.explorerBranch", json!({"branch": "page", "page": 1, "open": true}));
    run_command(&mut w, "window.explorerBranch", json!({"branch": "shapes", "page": 1, "open": true}));
    let drawn = elements_named(&w, "explorer.shape.1.").len();
    assert!(drawn >= 200, "{drawn} rows of shapes in view");
    work::reset();
    w.step();
    let now = work::work();
    assert_eq!(now.explorer_resolvers_made, 1, "{now:?}");
}

/// A window on a rectangle with `fields` fields of shape data, the Shape Data window open on it: the first is a fixed list, the others are text.
fn shape_of_many_fields(fields: usize) -> (Window, u32) {
    let mut w = edit_window([1280.0, 900.0]);
    let id =
        w.state_mut().execute("shape.drop", &json!({"master": "rectangle", "page": 1, "x": 4.0, "y": 4.0})).unwrap()["id"].as_u64().unwrap() as u32;
    let list: Vec<serde_json::Value> = (0..fields)
        .map(|n| {
            let mut field = json!({"label": format!("F{n:02}"), "name": format!("F{n:02}"), "type": "string", "sort_key": format!("{n:03}")});
            if n == 0 {
                (field["type"], field["format"]) = (json!("fixed_list"), json!("Red;Green;Blue"));
            }
            field
        })
        .collect();
    run_command(&mut w, "shapedata.define", json!({"id": id, "fields": list}));
    run_command(&mut w, "edit.select", json!({"ids": [id]}));
    open(&mut w, "shape_data");
    (w, id)
}

fn value_of(w: &mut Window, id: u32, row: &str) -> String {
    let listed = w.state_mut().execute("shapedata.list", &json!({"id": id, "page": 1})).unwrap();
    let field = listed["fields"].as_array().unwrap().iter().find(|f| f["row"] == row).unwrap().clone();
    field["shown"].as_str().unwrap().to_owned()
}

/// Each frame lays out the fields near the view and makes the choices of the list that is open, and of no other.
#[test]
fn the_shape_data_window_lays_out_the_fields_near_the_view_and_makes_the_choices_of_an_open_list_alone() {
    let (mut w, _) = shape_of_many_fields(80);
    work::reset();
    w.step();
    let closed = work::work();
    assert!(closed.data_rows_laid > 5 && closed.data_rows_laid < 60, "the fields near the view of the 80: {closed:?}");
    assert_eq!(closed.choice_lists_made, 0, "the list is closed: {closed:?}");
    let combo = w.state().element("pane.data.F00").expect("the first field").rect.center();
    click(&mut w, combo);
    w.rest();
    work::reset();
    w.step();
    assert_eq!(work::work().choice_lists_made, 1, "the open list alone");
    assert!(w.state().element("pane.data.F00.item.1").is_some());
}

/// Tab goes from a field to the next one past the bottom of the view, and what is typed in it is its value.
#[test]
fn tab_goes_from_field_to_field_past_the_bottom_of_the_view() {
    let (mut w, id) = shape_of_many_fields(80);
    let first = w.state().element("pane.data.F01").expect("the second field").rect.center();
    click(&mut w, first);
    w.rest();
    for _ in 0..78 {
        key(&mut w, Key::Tab, Modifiers::NONE);
    }
    type_text(&mut w, "Last");
    key(&mut w, Key::Enter, Modifiers::NONE);
    assert_eq!(value_of(&mut w, id, "F79"), "Last");
    assert_eq!(w.state().ui_panics(), 0);
}
