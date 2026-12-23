//! Insert, Diagram Parts, Callout in the window. The gallery has fourteen tiles in rows of four, four, four and two, and under them the eighteen
//! decorative designs, three to a row; a press on one adds a callout tied to the shape selected, or one tied to nothing at the middle of the view; a callout selected shows a yellow
//! handle at the end of its leader, and a drag of it onto a shape ties it and onto bare page unties it. The pointer and the keyboard are given to egui as a person's would be; what is checked is the
//! drawing the commands changed and what the window drew.

use egui::{Key, Modifiers, Pos2, Rect};
use egui_kittest::kittest::{By, NodeT, Queryable};
use serde_json::{Value as Json, json};

use crate::edit::text::editing::{at, edit_window, key, type_text};
use crate::support::{Rest, Window, button, click, move_to, press, run_command};
use crate::window::widgets::tall_menus::bring_into_view;

/// The decorative designs, in the order of the two boards (`docs/design/decorative-sets/0.2.6/MANIFEST.md`): id and name.
const DECORATIVE: [(&str, &str); 18] = [
    ("tern_whisper", "Tern Whisper"),
    ("pebble_reply", "Pebble Reply"),
    ("reed_leader", "Reed Leader"),
    ("salt_bracket", "Salt Bracket"),
    ("folded_husk", "Folded Husk"),
    ("lantern_pin", "Lantern Pin"),
    ("quay_elbow", "Quay Elbow"),
    ("shell_murmur", "Shell Murmur"),
    ("tide_pennant", "Tide Pennant"),
    ("ink_spur", "Ink Spur"),
    ("mooring_tag", "Mooring Tag"),
    ("split_sprig", "Split Sprig"),
    ("bay_aperture", "Bay Aperture"),
    ("net_float", "Net Float"),
    ("pearl_slip", "Pearl Slip"),
    ("crease_flag", "Crease Flag"),
    ("marsh_post", "Marsh Post"),
    ("cove_brace", "Cove Brace"),
];

/// Opens the Callout menu of the Insert tab.
fn open_gallery(w: &mut Window) {
    press(w, "ribbon.Insert.CalloutGallery");
    w.rest();
}

/// The place of a tile of the open gallery.
fn tile(w: &Window, id: &str) -> Rect {
    w.state().element(&format!("menu.callout.{id}")).unwrap_or_else(|| panic!("tile {id} is not drawn")).rect
}

/// The label of the widget with the keyboard's focus.
fn focused(w: &Window) -> Option<String> {
    w.query_all(By::new().predicate(|node| node.is_focused())).next().and_then(|node| node.accesskit_node().label())
}

/// What the last frame painted on and just round a tile: each stroked rectangle and each line segment inside `around` the tile, written out.
fn marks(w: &Window, id: &str) -> Vec<String> {
    fn open(shape: &egui::Shape, around: Rect, out: &mut Vec<String>) {
        match shape {
            egui::Shape::Vec(inner) => inner.iter().for_each(|s| open(s, around, out)),
            egui::Shape::Rect(r) if around.contains_rect(r.rect) && r.stroke.width > 0.0 => out.push(format!(
                "rect {:.1} {:?} at {:.1} {:.1}",
                r.stroke.width,
                r.stroke.color,
                r.rect.left() - around.left(),
                r.rect.top() - around.top()
            )),
            egui::Shape::LineSegment { points, stroke } if points.iter().all(|p| around.contains(*p)) => {
                out.push(format!("line {:.1} {:?}", stroke.width, stroke.color))
            }
            egui::Shape::Path(path) if !path.points.is_empty() && path.points.iter().all(|p| around.contains(*p)) => {
                out.push(format!("path {:?} {:?}", path.fill, path.stroke))
            }
            _ => {}
        }
    }
    let around = tile(w, id).expand(4.0);
    let mut out = Vec::new();
    for clipped in &w.output().shapes {
        open(&clipped.shape, around, &mut out);
    }
    out.sort();
    out
}

fn doc_shapes(w: &Window) -> Vec<u32> {
    w.state().session().document().unwrap().pages.get(0).unwrap().shapes.iter().map(|s| s.id).collect()
}

fn undo_steps(w: &Window) -> usize {
    w.state().session().history().map_or(0, |h| h.undo_len())
}

/// A window on a new drawing with rectangles at (3, 4) and (7, 4), on the Insert tab. → the window and the two shapes.
fn window_with_two() -> (Window, u32, u32) {
    let mut w = edit_window([1400.0, 900.0]);
    let mut drop = |x: f64, y: f64| {
        w.state_mut().execute("shape.drop", &json!({"master": "rectangle", "page": 1, "x": x, "y": y})).unwrap()["id"].as_u64().unwrap() as u32
    };
    let (a, b) = (drop(3.0, 4.0), drop(7.0, 4.0));
    run_command(&mut w, "window.tab", json!({"tab": "Insert"}));
    (w, a, b)
}

fn list(w: &mut Window, id: u32) -> Json {
    w.state_mut().execute("callout.list", &json!({"id": id})).unwrap()
}

fn enabled(w: &Window, name: &str) -> bool {
    w.state().element(name).unwrap_or_else(|| panic!("{name} is not drawn")).enabled
}

fn click_on(w: &mut Window, name: &str) {
    let pos = w.state().element(name).unwrap_or_else(|| panic!("{name} is not drawn")).rect.center();
    click(w, pos);
    w.rest();
}

#[test]
fn the_callout_control_is_live_with_a_drawing_and_opens_the_fourteen_basic_tiles_in_rows_of_four() {
    let (mut w, _, _) = window_with_two();
    assert!(enabled(&w, "ribbon.Insert.CalloutGallery"), "the Callout control works");
    press(&mut w, "ribbon.Insert.CalloutGallery");
    w.rest();
    let styles = w.state_mut().execute("callout.styles", &json!({})).unwrap();
    let ids: Vec<String> =
        styles["styles"].as_array().unwrap().iter().filter(|t| t["collection"] == "basic").map(|t| t["id"].as_str().unwrap().to_owned()).collect();
    assert_eq!(ids.len(), 14);
    let rects: Vec<egui::Rect> =
        ids.iter().map(|id| w.state().element(&format!("menu.callout.{id}")).unwrap_or_else(|| panic!("tile {id} is not drawn")).rect).collect();
    // Rows of four, four, four and two: tiles of a row share a top and a row is below the last.
    for row in rects.chunks(4) {
        assert!(row.iter().all(|r| (r.top() - row[0].top()).abs() < 0.5), "a row shares a top: {row:?}");
        assert!(row.windows(2).all(|p| p[1].left() > p[0].right() - 0.5), "left to right");
    }
    for (a, b) in [(0, 4), (4, 8), (8, 12)] {
        assert!(rects[b].top() > rects[a].bottom() - 0.5, "the next row is below");
    }
    assert!(ids.iter().all(|id| enabled(&w, &format!("menu.callout.{id}"))), "every tile works");
}

#[test]
fn a_tile_adds_a_callout_for_the_shape_selected_and_it_becomes_the_selection_with_its_handle() {
    let (mut w, a, _) = window_with_two();
    w.state_mut().select(&[a]);
    w.rest();
    press(&mut w, "ribbon.Insert.CalloutGallery");
    w.rest();
    let steps = undo_steps(&w);
    click_on(&mut w, "menu.callout.speech_round_box");
    let shapes = doc_shapes(&w);
    assert_eq!(shapes.len(), 3, "a callout was added");
    let c = *shapes.last().unwrap();
    assert_eq!(undo_steps(&w), steps + 1, "one undo step");
    assert_eq!(list(&mut w, c)["target"], a);
    assert_eq!(list(&mut w, c)["style"], "speech_round_box");
    assert_eq!(w.state().selection(), [c], "the callout is the selection");
    // Its yellow handle is drawn at the end of its leader, where `callout_tip_point` says, and on the target's edge.
    let handle = w.state().callout_tip_point(c).expect("the selected callout has a handle");
    let element = w.state().element("callout.tip").expect("the handle is a named element");
    assert!((element.rect.center() - handle).length() < 0.5);
    let tip = list(&mut w, c)["tip"].clone();
    let want = at(&w, tip[0].as_f64().unwrap(), tip[1].as_f64().unwrap());
    assert!((handle - want).length() < 0.5, "{handle:?} {want:?}");
    // With another shape selected there is no handle.
    w.state_mut().select(&[a]);
    w.rest();
    assert!(w.state().callout_tip_point(c).is_none());
    assert!(w.state().element("callout.tip").is_none());
}

#[test]
fn with_nothing_selected_a_tile_adds_one_callout_tied_to_nothing_at_the_middle_of_the_view() {
    let (mut w, _, _) = window_with_two();
    w.state_mut().select(&[]);
    w.rest();
    run_command(&mut w, "window.callout", json!({"style": "oval_line"}));
    let shapes = doc_shapes(&w);
    let c = *shapes.last().unwrap();
    assert_eq!(shapes.len(), 3);
    assert_eq!(list(&mut w, c)["target"], Json::Null);
    assert_eq!(list(&mut w, c)["style"], "oval_line");
    // Its pin is the page point under the middle of the drawing area.
    let area = w.state().element("canvas").expect("the drawing area has been drawn").rect;
    let (x, y) = w.state().page_point_at(area.center()).expect("the page has been drawn");
    let pin = diacraft_engine::draw::shape_frame(w.state().session().document().unwrap(), 1, c).unwrap();
    assert!((pin.pin_x - x).abs() < 0.05 && (pin.pin_y - y).abs() < 0.05, "({}, {}) at ({x}, {y})", pin.pin_x, pin.pin_y);
    assert_eq!(w.state().selection(), [c]);
}

#[test]
fn a_style_that_is_not_one_is_refused_in_words_and_changes_nothing() {
    let (mut w, a, _) = window_with_two();
    w.state_mut().select(&[a]);
    let steps = undo_steps(&w);
    let e = w.state_mut().execute("window.callout", &json!({"style": "nothing"})).expect_err("a style that is not a tile");
    assert!(e.to_string().contains("no callout style"), "{e}");
    assert_eq!(undo_steps(&w), steps);
    assert_eq!(doc_shapes(&w).len(), 2);
}

/// Presses the handle of callout `c`, moves to the page point `to` in steps and stops there with the button still down.
fn drag_handle(w: &mut Window, c: u32, to: (f64, f64)) -> Pos2 {
    let from = w.state().callout_tip_point(c).expect("the callout has a handle");
    for _ in 0..3 {
        move_to(w, from);
    }
    button(w, from, true);
    let target = at(w, to.0, to.1);
    for step in 1..=6 {
        move_to(w, from + (target - from) * (step as f32 / 6.0));
    }
    target
}

fn release(w: &mut Window, pos: Pos2) {
    button(w, pos, false);
    w.rest();
}

#[test]
fn dropping_the_handle_on_another_shape_ties_the_callout_to_it_in_one_undo_step() {
    let (mut w, a, b) = window_with_two();
    w.state_mut().select(&[a]);
    w.rest();
    run_command(&mut w, "window.callout", json!({"style": "box_line"}));
    let c = *doc_shapes(&w).last().unwrap();
    assert_eq!(list(&mut w, c)["target"], a);
    let steps = undo_steps(&w);
    let target = drag_handle(&mut w, c, (7.0, 4.0));
    release(&mut w, target);
    assert_eq!(list(&mut w, c)["target"], b, "tied to the shape the handle was dropped on");
    assert!(list(&mut w, a)["callouts"].as_array().unwrap().is_empty(), "and not to the first");
    assert_eq!(list(&mut w, b)["callouts"], json!([c]));
    assert_eq!(undo_steps(&w), steps + 1, "one undo step");
    // The callout is still the selection and its handle is on the new target's edge.
    assert_eq!(w.state().selection(), [c]);
    run_command(&mut w, "edit.undo", json!({}));
    assert_eq!(list(&mut w, c)["target"], a, "undo ties it back");
}

#[test]
fn the_handle_over_a_line_the_line_tool_drew_shows_a_place_on_it_and_the_release_ties_the_callout_to_the_line() {
    let (mut w, a, _) = window_with_two();
    run_command(&mut w, "shape.draw", json!({"page": 1, "tool": "line", "points": [[5.0, 7.0], [8.0, 7.0]]}));
    let line = *doc_shapes(&w).last().unwrap();
    w.state_mut().select(&[a]);
    w.rest();
    run_command(&mut w, "window.callout", json!({"style": "box_line"}));
    let c = *doc_shapes(&w).last().unwrap();
    let target = drag_handle(&mut w, c, (6.5, 7.02));
    let preview = w.state().drag_preview().expect("the drag is on");
    assert_eq!(preview.end_on, Some(line), "the end would be on the line");
    let end = preview.end.expect("the end is shown");
    assert!((end.0 - 6.5).abs() < 0.02 && (end.1 - 7.0).abs() < 1.0e-6, "at the nearest place of the line's path: {end:?}");
    release(&mut w, target);
    assert_eq!(list(&mut w, c)["target"], line);
}

#[test]
fn dropping_the_handle_on_bare_page_unties_the_callout_and_leaves_its_end_there() {
    let (mut w, a, _) = window_with_two();
    w.state_mut().select(&[a]);
    w.rest();
    run_command(&mut w, "window.callout", json!({}));
    let c = *doc_shapes(&w).last().unwrap();
    let steps = undo_steps(&w);
    let target = drag_handle(&mut w, c, (5.0, 8.0));
    release(&mut w, target);
    assert_eq!(list(&mut w, c)["target"], Json::Null, "tied to nothing");
    assert!(list(&mut w, a)["callouts"].as_array().unwrap().is_empty());
    let tip = list(&mut w, c)["tip"].clone();
    assert!((tip[0].as_f64().unwrap() - 5.0).abs() < 0.02 && (tip[1].as_f64().unwrap() - 8.0).abs() < 0.02, "the end is where it was let go: {tip}");
    assert_eq!(undo_steps(&w), steps + 1);
}

#[test]
fn escape_in_the_middle_of_the_drag_and_a_press_that_goes_nowhere_change_nothing() {
    let (mut w, a, b) = window_with_two();
    w.state_mut().select(&[a]);
    w.rest();
    run_command(&mut w, "window.callout", json!({}));
    let c = *doc_shapes(&w).last().unwrap();
    let steps = undo_steps(&w);
    // Escape while the button is down drops the drag: nothing is sent when the button comes up.
    let target = drag_handle(&mut w, c, (7.0, 4.0));
    key(&mut w, Key::Escape, Modifiers::NONE);
    release(&mut w, target);
    assert_eq!(list(&mut w, c)["target"], a);
    assert_eq!(undo_steps(&w), steps);
    // A click on the handle with no drag sends nothing.
    let handle = w.state().callout_tip_point(c).expect("still selected");
    click(&mut w, handle);
    w.rest();
    assert_eq!(undo_steps(&w), steps);
    assert_eq!(list(&mut w, b)["callouts"], json!([]));
}

#[test]
fn the_gallery_and_the_handle_are_drawn_in_the_light_and_the_dark_theme() {
    for theme in ["light", "dark"] {
        let (mut w, a, _) = window_with_two();
        run_command(&mut w, "window.theme", json!({"theme": theme}));
        w.state_mut().select(&[a]);
        w.rest();
        press(&mut w, "ribbon.Insert.CalloutGallery");
        w.rest();
        assert!(w.state().element("menu.callout.speech_box").is_some(), "{theme}: the gallery is drawn");
        click_on(&mut w, "menu.callout.speech_box");
        let c = *doc_shapes(&w).last().unwrap();
        assert!(w.state().callout_tip_point(c).is_some(), "{theme}: the handle is drawn");
    }
}

// ---- the decorative designs ------------------------------------------------------------------------------------------

#[test]
fn the_decorative_designs_stand_under_the_basic_tiles_three_to_a_row_each_with_its_name() {
    let (mut w, _, _) = window_with_two();
    open_gallery(&mut w);
    let rects: Vec<Rect> = DECORATIVE.iter().map(|(id, _)| tile(&w, id)).collect();
    assert!(rects[0].top() > tile(&w, "header_box").bottom() + 8.0, "the designs are under the basic ones, with room for a heading");
    for row in rects.chunks(3) {
        assert!(row.iter().all(|r| (r.top() - row[0].top()).abs() < 0.5), "three share a top: {row:?}");
        assert!(row.windows(2).all(|p| p[1].left() > p[0].right() - 0.5), "left to right");
    }
    for n in 0..5 {
        assert!(rects[(n + 1) * 3].top() > rects[n * 3].bottom() - 0.5, "the next row is below");
    }
    assert!(rects[0].width() > tile(&w, "text_line").width(), "a design has more room than a basic tile");
    for (id, name) in DECORATIVE {
        assert!(enabled(&w, &format!("menu.callout.{id}")), "{id} works");
        assert!(w.query_all_by_label(name).next().is_some(), "{id} is named {name}");
    }
    assert!(w.query_all_by_label("Decorative").next().is_some(), "the collection has a heading");
}

#[test]
fn a_click_on_a_design_inserts_that_callout_for_the_selected_shape_with_its_handle_in_one_step() {
    for id in ["quay_elbow", "reed_leader"] {
        let (mut w, a, _) = window_with_two();
        w.state_mut().select(&[a]);
        w.rest();
        open_gallery(&mut w);
        let steps = undo_steps(&w);
        let place = bring_into_view(&mut w, &format!("menu.callout.{id}")).expect("the tile can be brought on the screen");
        click(&mut w, place.center());
        w.rest();
        let shapes = doc_shapes(&w);
        assert_eq!(shapes.len(), 3, "{id}: one shape on the page is added, a design of several paints too");
        let c = *shapes.last().unwrap();
        assert_eq!(undo_steps(&w), steps + 1, "{id}: one undo step");
        assert_eq!(list(&mut w, c)["target"], a, "{id}");
        assert_eq!(list(&mut w, c)["style"], id);
        assert_eq!(w.state().selection(), [c], "{id}: the callout is the selection");
        let handle = w.state().callout_tip_point(c).unwrap_or_else(|| panic!("{id}: the selected callout has a handle"));
        let tip = list(&mut w, c)["tip"].clone();
        let want = at(&w, tip[0].as_f64().unwrap(), tip[1].as_f64().unwrap());
        assert!((handle - want).length() < 0.5, "{id}: {handle:?} {want:?}");
    }
}

#[test]
fn dragging_a_design_s_handle_onto_a_shape_ties_the_callout_and_a_double_click_types_in_it() {
    let (mut w, a, b) = window_with_two();
    w.state_mut().select(&[a]);
    w.rest();
    run_command(&mut w, "window.callout", json!({"style": "lantern_pin"}));
    let c = *doc_shapes(&w).last().unwrap();
    let steps = undo_steps(&w);
    let target = drag_handle(&mut w, c, (7.0, 4.0));
    release(&mut w, target);
    assert_eq!(list(&mut w, c)["target"], b, "tied to the shape the handle was dropped on");
    assert_eq!(undo_steps(&w), steps + 1, "one undo step");
    // A double click on the callout types in it: the words go to the member that holds them.
    let pin = diacraft_engine::draw::shape_frame(w.state().session().document().unwrap(), 1, c).unwrap();
    w.state_mut().select(&[]);
    for _ in 0..40 {
        w.step();
    }
    let point = at(&w, pin.pin_x, pin.pin_y);
    click(&mut w, point);
    click(&mut w, point);
    w.rest();
    key(&mut w, Key::A, Modifiers::COMMAND);
    type_text(&mut w, "Check this");
    key(&mut w, Key::Escape, Modifiers::NONE);
    // The words are the member's on top, which the callout names, and the group holds none of its own.
    let words = list(&mut w, c)["text_shape"].as_u64().unwrap() as u32;
    let doc = w.state().session().document().unwrap();
    assert_eq!(diacraft_engine::draw::text_view(doc, 1, words).unwrap().chars, "Check this");
    let at_shape = doc.find_shape(diacraft_engine::doc::Owner::Page(1), c).unwrap();
    let group = doc.shape(&at_shape).unwrap();
    assert!(group.text.is_none() && words != c, "the words are on a member");
    assert_eq!(group.children.iter().filter(|m| m.text.is_some()).count(), 1);
}

#[test]
fn the_arrow_keys_reach_a_design_and_enter_inserts_it() {
    let (mut w, a, _) = window_with_two();
    w.state_mut().select(&[a]);
    w.rest();
    open_gallery(&mut w);
    let mut found = false;
    for _ in 0..60 {
        key(&mut w, Key::ArrowDown, Modifiers::NONE);
        if focused(&w).as_deref() == Some("Net Float") {
            found = true;
            break;
        }
    }
    assert!(found, "the arrows walk to Net Float: {:?}", focused(&w));
    key(&mut w, Key::Enter, Modifiers::NONE);
    let c = *doc_shapes(&w).last().unwrap();
    assert_eq!(list(&mut w, c)["style"], "net_float");
}

#[test]
fn in_a_short_window_the_gallery_scrolls_to_the_last_design_and_a_click_there_inserts_it() {
    let mut w = edit_window([900.0, 420.0]);
    run_command(&mut w, "window.tab", json!({"tab": "Insert"}));
    open_gallery(&mut w);
    let screen = w.ctx.content_rect();
    assert!(!screen.contains_rect(tile(&w, "cove_brace")), "the last tile starts out of reach: {:?}", tile(&w, "cove_brace"));
    let place = bring_into_view(&mut w, "menu.callout.cove_brace").expect("the wheel brings it into view");
    assert!(screen.contains_rect(place), "{place:?}");
    click(&mut w, place.center());
    w.rest();
    let c = *doc_shapes(&w).last().unwrap();
    assert_eq!(list(&mut w, c)["style"], "cove_brace");
}

#[test]
fn the_tile_of_the_selected_callout_a_hovered_tile_and_a_focused_tile_are_drawn_differently_in_both_themes() {
    for theme in ["light", "dark"] {
        let (mut w, a, _) = window_with_two();
        run_command(&mut w, "window.theme", json!({"theme": theme}));
        w.state_mut().select(&[a]);
        w.rest();
        run_command(&mut w, "window.callout", json!({"style": "net_float"}));
        open_gallery(&mut w);
        // The tile of the callout selected says so, to a person and to a screen reader.
        bring_into_view(&mut w, "menu.callout.net_float").unwrap();
        let (selected, plain) = (marks(&w, "net_float"), marks(&w, "bay_aperture"));
        assert_ne!(selected, plain, "{theme}: the tile of the selected callout's design is marked");
        let said = w.query_all_by_label("Net Float").next().expect("the tile is named");
        assert_eq!(said.accesskit_node().toggled(), Some(egui::accesskit::Toggled::True), "{theme}: and says it is the chosen one");
        // Hover.
        let over = tile(&w, "bay_aperture").center();
        move_to(&mut w, over);
        move_to(&mut w, over);
        let hovered = marks(&w, "bay_aperture");
        assert_ne!(hovered, plain, "{theme}: a hovered tile is marked");
        move_to(&mut w, Pos2::new(5.0, 5.0));
        // Keyboard focus: walk the arrows to the tile beside it.
        let mut reached = false;
        for _ in 0..60 {
            key(&mut w, Key::ArrowDown, Modifiers::NONE);
            if focused(&w).as_deref() == Some("Pearl Slip") {
                reached = true;
                break;
            }
        }
        assert!(reached, "{theme}: {:?}", focused(&w));
        let focused_marks = marks(&w, "pearl_slip");
        let still = marks(&w, "crease_flag");
        assert_ne!(focused_marks, still, "{theme}: a focused tile is marked");
        let kinds = |v: &Vec<String>| v.iter().map(|m| m.split(" at ").next().unwrap_or_default().to_owned()).collect::<Vec<_>>();
        assert!(
            kinds(&focused_marks) != kinds(&hovered) && kinds(&focused_marks) != kinds(&selected) && kinds(&hovered) != kinds(&selected),
            "{theme}: three looks: {focused_marks:?} {hovered:?} {selected:?}"
        );
    }
}
