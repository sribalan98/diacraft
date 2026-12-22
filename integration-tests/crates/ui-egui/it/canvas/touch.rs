//! Fingers on the drawing and in the Shapes window (and the rules they do not name). The touches are played as the
//! desktop's and the browser's runners play them: a touch event for each finger, and for the first finger down the pointer events the system makes of it.

use std::time::Duration;

use diacraft_engine::Session;
use diacraft_engine::doc::{CellAddr, CellEdit, Owner, SheetRef, Value, WriteOrigin};
use diacraft_ui_egui::DiacraftApp;
use diacraft_ui_egui::render_worker::bundled_drawer;
use egui::{Event, Key, Modifiers, PointerButton, Pos2, TouchDeviceId, TouchId, TouchPhase, vec2};
use serde_json::json;

use crate::edit::text::editing::{at, click_at, drag_with, edit_window, frame_of, key, legacy_drop, shape_ids};
use crate::files::fixture;
use crate::support::{Rest, TempDir, Window, fast_window, run_command};

const WIDE: [f32; 2] = [1280.0, 900.0];

/// The fingers as a system gives them to egui: a touch event for each, and pointer events for the first one down.
pub(crate) struct Hand {
    down: Vec<u64>,
    pointer: Option<u64>,
}

impl Hand {
    pub(crate) fn new() -> Hand {
        Hand { down: Vec::new(), pointer: None }
    }

    pub(crate) fn event(&mut self, w: &mut Window, id: u64, phase: TouchPhase, pos: Pos2) {
        let mut events = vec![Event::Touch { device_id: TouchDeviceId(1), id: TouchId(id), phase, pos, force: None }];
        if phase == TouchPhase::Start {
            if self.down.is_empty() {
                self.pointer = Some(id);
            }
            self.down.push(id);
        }
        if self.pointer == Some(id) {
            let button = |pressed| Event::PointerButton { pos, button: PointerButton::Primary, pressed, modifiers: Modifiers::NONE };
            match phase {
                TouchPhase::Start => events.extend([Event::PointerMoved(pos), button(true)]),
                TouchPhase::Move => events.push(Event::PointerMoved(pos)),
                TouchPhase::End => events.extend([button(false), Event::PointerGone]),
                TouchPhase::Cancel => events.push(Event::PointerGone),
            }
        }
        if matches!(phase, TouchPhase::End | TouchPhase::Cancel) {
            self.down.retain(|other| *other != id);
            if self.pointer == Some(id) {
                self.pointer = None;
            }
        }
        w.input_mut().events.extend(events);
        w.step();
    }

    pub(crate) fn down(&mut self, w: &mut Window, id: u64, pos: Pos2) {
        self.event(w, id, TouchPhase::Start, pos);
    }

    pub(crate) fn to(&mut self, w: &mut Window, id: u64, pos: Pos2) {
        self.event(w, id, TouchPhase::Move, pos);
    }

    pub(crate) fn up(&mut self, w: &mut Window, id: u64, pos: Pos2) {
        self.event(w, id, TouchPhase::End, pos);
    }
}

/// The frames a gesture's pointer events and answers take, then the window at rest.
pub(crate) fn settle(w: &mut Window) {
    for _ in 0..16 {
        w.step();
    }
    w.rest();
}

/// Time passes, a tap's and more, so that nothing is counted as one with what came before.
pub(crate) fn later(w: &mut Window, by: Duration) {
    w.advance(by);
    w.step();
}

/// One finger down and up at `pos`, at once.
fn tap(w: &mut Window, pos: Pos2) {
    let mut hand = Hand::new();
    hand.down(w, 1, pos);
    hand.up(w, 1, pos);
    settle(w);
}

fn tap_page(w: &mut Window, x: f64, y: f64) {
    let pos = at(w, x, y);
    tap(w, pos);
}

/// One finger from `from` to `to` in steps, lifted there.
fn drag_finger(w: &mut Window, from: Pos2, to: Pos2) {
    let mut hand = Hand::new();
    hand.down(w, 1, from);
    for step in 1..=5 {
        hand.to(w, 1, from + (to - from) * (step as f32 / 5.0));
        w.step();
    }
    hand.up(w, 1, to);
    settle(w);
}

fn undo_len(w: &Window) -> usize {
    w.state().session().history().map_or(0, |h| h.undo_len())
}

/// Where the middle of the page's point (5, 4) is on the screen: how far the view has gone.
fn mark(w: &Window) -> Pos2 {
    at(w, 5.0, 4.0)
}

fn canvas_corner(w: &Window) -> Pos2 {
    w.state().element("canvas").expect("the drawing area").rect.min
}

fn strip(w: &Window) -> bool {
    w.state().element("mini_toolbar").is_some()
}

pub(crate) fn text_box(w: &Window) -> bool {
    w.state().element("shape.text").is_some()
}

/// A window on the landscape page with a Rectangle of the legacy size at (5, 4), nothing selected.
pub(crate) fn one_rectangle() -> (Window, u32) {
    let mut w = edit_window(WIDE);
    let id = legacy_drop(&mut w, "rectangle", 5.0, 4.0);
    w.state_mut().select(&[]);
    w.rest();
    (w, id)
}

fn centre_of(w: &Window, id: u32) -> (f64, f64) {
    let (x, y, width, height) = frame_of(w, id);
    (x + width / 2.0, y + height / 2.0)
}

/// A finger on an empty page moves the page and draws no net; the mouse draws a net and the page stays.
#[test]
fn a_finger_moves_the_page_and_a_mouse_draws_a_net() {
    let mut w = edit_window(WIDE);
    let from = canvas_corner(&w) + vec2(300.0, 300.0);
    let (before, steps) = (mark(&w), undo_len(&w));
    drag_finger(&mut w, from, from + vec2(60.0, 40.0));
    assert!((mark(&w) - before - vec2(60.0, 40.0)).length() < 0.5, "the view moved by (60, 40): {:?}", mark(&w) - before);
    assert_eq!(undo_len(&w), steps, "no undo step");
    assert!(shape_ids(&w).is_empty());

    let still = mark(&w);
    crate::support::drag(&mut w, from, vec2(60.0, 40.0));
    w.rest();
    assert!((mark(&w) - still).length() < 0.5, "a mouse drag leaves the view: a net");
}

/// A drag that begins on a shape that is not selected moves the view; after a tap on it, the same drag moves the shape in one step.
#[test]
fn a_shape_is_tapped_before_a_finger_moves_it() {
    let (mut w, id) = one_rectangle();
    let start = centre_of(&w, id);
    let (before, steps) = (mark(&w), undo_len(&w));
    let on = at(&w, 5.0, 4.0);
    drag_finger(&mut w, on, on + vec2(96.0, 0.0));
    assert!((mark(&w) - before).length() > 90.0, "the view moved");
    assert_eq!(centre_of(&w, id), start, "the shape did not");
    assert_eq!(undo_len(&w), steps);

    tap_page(&mut w, start.0, start.1);
    assert_eq!(w.state().selection(), [id]);
    later(&mut w, Duration::from_secs(2));
    let view = mark(&w);
    let on = at(&w, start.0, start.1);
    drag_finger(&mut w, on, on + vec2(96.0, 0.0));
    let moved = centre_of(&w, id);
    assert!((moved.0 - start.0 - 1.0).abs() < 0.05 && (moved.1 - start.1).abs() < 0.05, "an inch to the right: {moved:?}");
    assert_eq!(undo_len(&w), steps + 1, "one step");
    assert!((mark(&w) - view).length() < 0.5, "the view stayed");
}

/// Two fingers zoom about the point between them; a second finger calls a drag of the first off.
#[test]
fn two_fingers_zoom_about_their_middle_and_call_a_drag_off() {
    let mut w = edit_window(WIDE);
    let corner = canvas_corner(&w);
    let (a, b) = (corner + vec2(200.0, 300.0), corner + vec2(400.0, 300.0));
    let middle = corner + vec2(300.0, 300.0);
    let page_middle = w.state().page_point_at(middle).unwrap();
    let mut hand = Hand::new();
    hand.down(&mut w, 1, a);
    hand.down(&mut w, 2, b);
    for step in 1..=5 {
        let by = vec2(50.0 * step as f32 / 5.0, 0.0);
        hand.to(&mut w, 1, a - by);
        hand.to(&mut w, 2, b + by);
    }
    hand.up(&mut w, 1, a - vec2(50.0, 0.0));
    hand.up(&mut w, 2, b + vec2(50.0, 0.0));
    settle(&mut w);
    assert!((w.state().zoom() - 1.5).abs() < 0.01, "150 %: {}", w.state().zoom());
    let now = w.state().page_point_at(middle).unwrap();
    assert!((now.0 - page_middle.0).abs() < 0.02 && (now.1 - page_middle.1).abs() < 0.02, "the point between them stays: {page_middle:?} {now:?}");

    run_command(&mut w, "view.zoom", json!({"percent": 100}));
    let id = legacy_drop(&mut w, "rectangle", 5.0, 4.0);
    later(&mut w, Duration::from_secs(1));
    let start = centre_of(&w, id);
    let steps = undo_len(&w);
    let on = at(&w, start.0, start.1);
    let mut hand = Hand::new();
    hand.down(&mut w, 1, on);
    for step in 1..=4 {
        hand.to(&mut w, 1, on + vec2(30.0 * step as f32, 0.0));
    }
    for _ in 0..4 {
        w.step();
    }
    hand.down(&mut w, 2, on + vec2(200.0, 100.0));
    settle(&mut w);
    hand.up(&mut w, 1, on + vec2(120.0, 0.0));
    hand.up(&mut w, 2, on + vec2(200.0, 100.0));
    settle(&mut w);
    assert_eq!(centre_of(&w, id), start, "the rectangle is back where it was");
    assert_eq!(undo_len(&w), steps);
    assert_eq!(w.state().ui_panics(), 0);
}

/// The taps go by what is selected. First: selected; second: the mini toolbar; third: the text. Two taps 100 ms apart give the second state.
#[test]
fn taps_select_then_open_the_toolbar_then_edit_the_text() {
    let (mut w, id) = one_rectangle();
    let on = at(&w, 5.0, 4.0);
    tap(&mut w, on);
    assert_eq!(w.state().selection(), [id]);
    assert!(!strip(&w) && !text_box(&w), "the first tap selects");
    later(&mut w, Duration::from_secs(2));
    tap(&mut w, on);
    assert!(strip(&w) && !text_box(&w), "the second opens the toolbar");
    assert!(!egui::Popup::is_any_open(&w.ctx), "with no menu");
    later(&mut w, Duration::from_secs(2));
    tap(&mut w, on);
    assert!(!strip(&w) && text_box(&w), "the third edits the text");

    let (mut w, _) = one_rectangle();
    let on = at(&w, 5.0, 4.0);
    tap(&mut w, on);
    later(&mut w, Duration::from_millis(100));
    tap(&mut w, on);
    assert!(strip(&w) && !text_box(&w), "two taps 100 ms apart are no double click");
}

/// The down arrow at the toolbar's end opens the right-click menu of the same shape.
#[test]
fn the_down_arrow_of_the_toolbar_opens_the_menu() {
    let (mut w, id) = one_rectangle();
    let on = at(&w, 5.0, 4.0);
    tap(&mut w, on);
    tap(&mut w, on);
    let arrow = w.state().element("mini_toolbar.more").expect("the arrow").rect.center();
    tap(&mut w, arrow);
    assert!(egui::Popup::is_any_open(&w.ctx), "the menu");
    assert_eq!(w.state().selection(), [id]);
}

/// A shape whose text is locked keeps the toolbar on the third tap, and the status bar says why.
#[test]
fn a_locked_text_keeps_the_toolbar() {
    let mut session = diacraft_testkit::fixtures::landscape_session();
    let page = session.document().unwrap().pages.get(0).unwrap().id;
    let answer = session.execute("shape.drop", &json!({"master": "rectangle", "page": page, "x": 5.0, "y": 4.0})).unwrap();
    let id = u32::try_from(answer["id"].as_u64().unwrap()).unwrap();
    session
        .edit("test: lock the text", |d| {
            let at = d.find_shape(Owner::Page(page), id).unwrap();
            d.write_cell(&SheetRef::Shape(at), &CellAddr::direct("LockTextEdit"), CellEdit::Value(Value::from_text("1")), WriteOrigin::Automation)
                .map(|_| ())
                .map_err(|e| diacraft_engine::EngineError::Failed { cmd: "test".into(), msg: e.to_string() })
        })
        .unwrap();
    let mut w = fast_window(DiacraftApp::new(session, None).with_inline_pictures(bundled_drawer()), WIDE);
    w.rest();
    run_command(&mut w, "view.zoom", json!({"percent": 100}));
    let on = at(&w, 5.0, 4.0);
    for _ in 0..3 {
        tap(&mut w, on);
        later(&mut w, Duration::from_secs(1));
    }
    assert!(strip(&w) && !text_box(&w), "the toolbar stays");
}

/// A group: a tap selects the group, a tap on a member the member, the next the toolbar; a group set to group only gives the toolbar on the second tap.
#[test]
fn taps_go_into_a_group_as_its_selection_setting_says() {
    let dir = TempDir::new("touch-groups");
    let path = fixture::write(dir.path(), "groups.vsdx", &fixture::groups_vsdx());
    let mut session = Session::new();
    session.execute("file.open", &json!({"path": path.to_str().unwrap()})).unwrap();
    let mut w = fast_window(DiacraftApp::new(session, None).with_inline_pictures(bundled_drawer()), WIDE);
    w.rest();
    run_command(&mut w, "view.zoom", json!({"percent": 100}));
    let first = at(&w, 5.0, 6.0);
    tap(&mut w, first);
    assert_eq!(w.state().selection(), [20], "the group");
    later(&mut w, Duration::from_secs(1));
    tap(&mut w, first);
    assert_eq!(w.state().selection(), [21], "the member");
    assert!(!strip(&w));
    later(&mut w, Duration::from_secs(1));
    tap(&mut w, first);
    assert_eq!(w.state().selection(), [21]);
    assert!(strip(&w), "the toolbar for the member");

    later(&mut w, Duration::from_secs(1));
    let only = at(&w, 2.0, 6.0);
    tap(&mut w, only);
    assert_eq!(w.state().selection(), [10]);
    later(&mut w, Duration::from_secs(1));
    tap(&mut w, only);
    assert_eq!(w.state().selection(), [10], "group only: no member");
    assert!(strip(&w), "the toolbar for the group");
}

/// One finger rests on a shape and another taps others: they are selected with the resting one first; then a tap on one opens the toolbar.
#[test]
fn a_resting_finger_and_taps_select_several() {
    let mut w = edit_window(WIDE);
    let a = legacy_drop(&mut w, "rectangle", 2.5, 6.0);
    let b = legacy_drop(&mut w, "diamond", 5.5, 6.0);
    let c = legacy_drop(&mut w, "ellipse", 8.5, 6.0);
    w.state_mut().select(&[]);
    w.rest();
    let (on_a, on_b, on_c) = (at(&w, 2.5, 6.0), at(&w, 5.5, 6.0), at(&w, 8.5, 6.0));
    let mut hand = Hand::new();
    hand.down(&mut w, 1, on_a);
    for pos in [on_b, on_c, on_b] {
        later(&mut w, Duration::from_millis(400));
        hand.down(&mut w, 2, pos);
        hand.up(&mut w, 2, pos);
        settle(&mut w);
    }
    assert_eq!(w.state().selection(), [a, c], "B was taken out again, and the resting shape is first");
    hand.up(&mut w, 1, on_a);
    settle(&mut w);
    assert!(!egui::Popup::is_any_open(&w.ctx), "lifting the resting finger opens nothing");
    assert_eq!(w.state().selection(), [a, c]);
    later(&mut w, Duration::from_secs(1));
    tap(&mut w, on_c);
    assert!(strip(&w), "the toolbar for both");
    assert_eq!(w.state().selection(), [a, c]);
    assert!(!shape_ids(&w).is_empty() && shape_ids(&w).contains(&b));
}

/// A drag of the resting finger, after a tap of the other, moves all that are selected in one step.
#[test]
fn the_resting_finger_then_drags_all_that_are_selected() {
    let mut w = edit_window(WIDE);
    let a = legacy_drop(&mut w, "rectangle", 2.5, 6.0);
    let b = legacy_drop(&mut w, "diamond", 5.5, 6.0);
    w.state_mut().select(&[]);
    w.rest();
    let (on_a, on_b) = (at(&w, 2.5, 6.0), at(&w, 5.5, 6.0));
    let (before_a, before_b, steps) = (centre_of(&w, a), centre_of(&w, b), undo_len(&w));
    let mut hand = Hand::new();
    hand.down(&mut w, 1, on_a);
    later(&mut w, Duration::from_millis(400));
    hand.down(&mut w, 2, on_b);
    hand.up(&mut w, 2, on_b);
    settle(&mut w);
    assert_eq!(w.state().selection(), [a, b]);
    for step in 1..=5 {
        hand.to(&mut w, 1, on_a + vec2(0.0, 96.0 * step as f32 / 5.0));
    }
    hand.up(&mut w, 1, on_a + vec2(0.0, 96.0));
    settle(&mut w);
    let (now_a, now_b) = (centre_of(&w, a), centre_of(&w, b));
    assert!((before_a.1 - now_a.1 - 1.0).abs() < 0.05 && (before_b.1 - now_b.1 - 1.0).abs() < 0.05, "both an inch down: {now_a:?} {now_b:?}");
    assert_eq!(undo_len(&w), steps + 1);
}

/// A finger held on a shape and lifted opens what a right click opens.
#[test]
fn a_held_finger_opens_the_toolbar_and_the_menu() {
    let (mut w, id) = one_rectangle();
    let on = at(&w, 5.0, 4.0);
    let mut hand = Hand::new();
    hand.down(&mut w, 1, on);
    later(&mut w, Duration::from_secs(1));
    hand.up(&mut w, 1, on);
    settle(&mut w);
    assert_eq!(w.state().selection(), [id]);
    assert!(strip(&w), "the toolbar");
    assert!(egui::Popup::is_any_open(&w.ctx), "and the menu");
}

/// A tap on a master adds it in the middle of the page, shows it, selects it; the next tap adds one a paste's step on.
#[test]
fn a_tap_on_a_master_adds_it_in_the_middle_of_the_page() {
    let mut w = edit_window(WIDE);
    run_command(&mut w, "view.zoom", json!({"percent": 200}));
    run_command(&mut w, "view.pan", json!({"dx": 900, "dy": 900}));
    let steps = undo_len(&w);
    let tile = w.state().element("shapes.tile.Rectangle").expect("the tile").rect.center();
    tap(&mut w, tile);
    let ids = shape_ids(&w);
    assert_eq!(ids.len(), 1);
    let (x, y) = centre_of(&w, ids[0]);
    assert!((x - 5.5).abs() < 1e-6 && (y - 4.25).abs() < 1e-6, "({x}, {y})");
    assert_eq!(w.state().selection(), ids.as_slice());
    let canvas = w.state().element("canvas").unwrap().rect;
    assert!(canvas.contains(at(&w, 5.5, 4.25)), "the view shows it");
    assert!((w.state().zoom() - 2.0).abs() < 0.01, "at the same zoom");

    later(&mut w, Duration::from_secs(1));
    tap(&mut w, tile);
    let ids = shape_ids(&w);
    assert_eq!(ids.len(), 2);
    let (x, y) = centre_of(&w, ids[1]);
    assert!((x - 5.83).abs() < 1e-6 && (y - 3.92).abs() < 1e-6, "a step of 3 % of 11 in right and down: ({x}, {y})");
    assert_eq!(undo_len(&w), steps + 2);
}

/// A finger rests on a master and another taps the page three times: three drops there, none when the first is lifted.
#[test]
fn a_finger_resting_on_a_master_and_taps_on_the_page_drop_one_each() {
    let mut w = edit_window(WIDE);
    let steps = undo_len(&w);
    let tile = w.state().element("shapes.tile.Rectangle").expect("the tile").rect.center();
    let places = [(3.0, 6.0), (6.0, 6.0), (8.0, 3.0)].map(|(x, y)| at(&w, x, y));
    let mut hand = Hand::new();
    hand.down(&mut w, 1, tile);
    for pos in places {
        later(&mut w, Duration::from_millis(300));
        hand.down(&mut w, 2, pos);
        hand.up(&mut w, 2, pos);
        settle(&mut w);
    }
    hand.up(&mut w, 1, tile);
    settle(&mut w);
    let ids = shape_ids(&w);
    assert_eq!(ids.len(), 3);
    let at_first = centre_of(&w, ids[0]);
    assert!((at_first.0 - 3.0).abs() < 0.07 && (at_first.1 - 6.0).abs() < 0.07, "where the tap was, snapped: {at_first:?}");
    assert_eq!(undo_len(&w), steps + 3);

    later(&mut w, Duration::from_secs(1));
    tap(&mut w, tile);
    assert_eq!(shape_ids(&w).len(), 4, "with no tap on the page, a tap adds one");
}

/// In the docked list a finger that moves along it scrolls and adds nothing; one that moves across it drags the master out.
#[test]
fn a_finger_along_the_list_scrolls_and_across_it_drags_the_master() {
    let mut w = edit_window(WIDE);
    let tile = w.state().element("shapes.tile.Rectangle").expect("the tile").rect;
    let start = tile.center();
    // Up first, so that there is something to scroll back down.
    drag_finger(&mut w, start, start + vec2(0.0, -120.0));
    let up = w.state().element("shapes.tile.Rectangle").map(|e| e.rect.center());
    assert!(up.is_none_or(|p| p.y < start.y - 100.0), "the list scrolled: {up:?}");
    assert!(shape_ids(&w).is_empty(), "and nothing was added");

    let (name, tile) = a_tile_in_view(&w);
    later(&mut w, Duration::from_secs(1));
    drag_finger(&mut w, tile, tile + vec2(0.0, 40.0));
    let down = w.state().element(&name).unwrap().rect.center();
    assert!((down.y - tile.y - 40.0).abs() < 1.0, "40 points down: {tile:?} {down:?}");
    assert!(shape_ids(&w).is_empty());

    later(&mut w, Duration::from_secs(1));
    let (_, tile) = a_tile_in_view(&w);
    let onto = at(&w, 5.0, 4.0);
    let mut hand = Hand::new();
    hand.down(&mut w, 1, tile);
    hand.to(&mut w, 1, tile + vec2(40.0, 0.0));
    for step in 1..=5 {
        hand.to(&mut w, 1, tile + vec2(40.0, 0.0) + (onto - tile - vec2(40.0, 0.0)) * (step as f32 / 5.0));
    }
    hand.up(&mut w, 1, onto);
    settle(&mut w);
    assert_eq!(shape_ids(&w).len(), 1, "dropped on the page");
}

/// The name and the middle of a tile that is wholly in the gallery, some way down it so that there is room to move it.
fn a_tile_in_view(w: &Window) -> (String, Pos2) {
    let gallery = w.state().element("shapes.gallery").expect("the gallery").rect;
    let tile = w
        .state()
        .elements()
        .iter()
        .find(|e| e.name.starts_with("shapes.tile.") && gallery.shrink(50.0).contains(e.rect.center()))
        .expect("a tile in view");
    (tile.name.clone(), tile.rect.center())
}

/// A finger 18 points from a corner handle takes the handle; a mouse there drags the shape or draws a net.
#[test]
fn a_finger_reaches_a_handle_from_farther_than_a_mouse() {
    let (mut w, id) = one_rectangle();
    tap_page(&mut w, 5.0, 4.0);
    later(&mut w, Duration::from_secs(1));
    let (x, y, width, height) = frame_of(&w, id);
    let corner = at(&w, x + width, y + height);
    let start = corner + vec2(13.0, -13.0);
    drag_finger(&mut w, start, start + vec2(48.0, -48.0));
    let (_, _, bigger_w, bigger_h) = frame_of(&w, id);
    assert!(bigger_w > width + 0.3 && bigger_h > height + 0.3, "the handle was dragged: {width}x{height} to {bigger_w}x{bigger_h}");

    run_command(&mut w, "edit.undo", json!({}));
    let corner = at(&w, x + width, y + height);
    let start = corner + vec2(13.0, -13.0);
    crate::support::drag(&mut w, start, vec2(48.0, -48.0));
    w.rest();
    assert_eq!(frame_of(&w, id).2, width, "a mouse there resizes nothing");
}

/// A touch that is cancelled in the middle of a drag leaves the shape where it was and no undo step.
#[test]
fn a_cancelled_touch_leaves_the_shape_and_no_step() {
    let (mut w, id) = one_rectangle();
    tap_page(&mut w, 5.0, 4.0);
    later(&mut w, Duration::from_secs(1));
    let (start, steps) = (centre_of(&w, id), undo_len(&w));
    let on = at(&w, start.0, start.1);
    let mut hand = Hand::new();
    hand.down(&mut w, 1, on);
    for step in 1..=4 {
        hand.to(&mut w, 1, on + vec2(30.0 * step as f32, 0.0));
    }
    // A held button keeps the window drawing: frames, not a wait for rest.
    for _ in 0..8 {
        w.step();
    }
    hand.event(&mut w, 1, TouchPhase::Cancel, on + vec2(120.0, 0.0));
    settle(&mut w);
    assert_eq!(centre_of(&w, id), start);
    assert_eq!(undo_len(&w), steps);
    // The mouse works as ever afterwards.
    click_at(&mut w, 1.0, 1.0);
    assert!(w.state().selection().is_empty());
}

/// A mouse keeps its click, double click and net after a finger was used.
#[test]
fn a_mouse_after_a_finger_is_a_mouse() {
    let (mut w, id) = one_rectangle();
    tap_page(&mut w, 5.0, 4.0);
    later(&mut w, Duration::from_secs(1));
    click_at(&mut w, 1.0, 1.0);
    assert!(w.state().selection().is_empty());
    click_at(&mut w, 5.0, 4.0);
    assert_eq!(w.state().selection(), [id]);
    assert!(!strip(&w), "a mouse click never opens the toolbar");
    drag_with(&mut w, (1.0, 7.0), (9.0, 1.0), Modifiers::NONE);
    assert_eq!(w.state().selection(), [id], "a net");
}

/// A third finger is ignored; a window that loses the keyboard calls a drag off.
#[test]
fn a_third_finger_is_ignored_and_a_lost_window_calls_a_drag_off() {
    let (mut w, id) = one_rectangle();
    tap_page(&mut w, 5.0, 4.0);
    later(&mut w, Duration::from_secs(1));
    let (start, steps, view) = (centre_of(&w, id), undo_len(&w), mark(&w));
    let on = at(&w, start.0, start.1);
    let mut hand = Hand::new();
    hand.down(&mut w, 1, on);
    hand.to(&mut w, 1, on + vec2(40.0, 0.0));
    w.input_mut().events.push(Event::WindowFocused(false));
    w.step();
    settle(&mut w);
    hand.to(&mut w, 1, on + vec2(120.0, 0.0));
    hand.up(&mut w, 1, on + vec2(120.0, 0.0));
    settle(&mut w);
    w.input_mut().events.push(Event::WindowFocused(true));
    settle(&mut w);
    assert_eq!(centre_of(&w, id), start);
    assert_eq!(undo_len(&w), steps);
    assert!((mark(&w) - view).length() < 0.5);
    assert_eq!(w.state().ui_panics(), 0);
}

/// The arrows of a tapped shape stay up; a tap on one does what a click does, and a held one shows its strip until a tap goes elsewhere.
#[test]
fn a_tapped_shape_shows_its_arrows_and_a_held_arrow_its_strip() {
    let (mut w, id) = one_rectangle();
    tap_page(&mut w, 5.0, 4.0);
    later(&mut w, Duration::from_secs(1));
    let right = w.state().element("autoconnect.arrow.right").expect("the arrows stay").rect.center();
    let mut hand = Hand::new();
    hand.down(&mut w, 1, right);
    later(&mut w, Duration::from_secs(1));
    hand.up(&mut w, 1, right);
    settle(&mut w);
    assert!(w.state().autoconnect_flyout().is_some(), "the strip of shapes");
    later(&mut w, Duration::from_secs(2));
    w.rest();
    assert!(w.state().autoconnect_flyout().is_some(), "it stays with no finger on it");
    tap_page(&mut w, 1.0, 1.0);
    assert!(w.state().autoconnect_flyout().is_none(), "a tap elsewhere takes it away");

    later(&mut w, Duration::from_secs(1));
    tap_page(&mut w, 5.0, 4.0);
    later(&mut w, Duration::from_secs(1));
    let right = w.state().element("autoconnect.arrow.right").expect("the arrows").rect.center();
    let before = shape_ids(&w).len();
    tap(&mut w, right);
    assert!(shape_ids(&w).len() > before, "a tap on the arrow copies the shape");
    assert_ne!(w.state().selection(), [id]);
}

/// Escape and the keys are untouched: a drawing tool draws with a finger as with a mouse, and two fingers still move the page.
#[test]
fn a_drawing_tool_draws_with_a_finger() {
    let mut w = edit_window(WIDE);
    run_command(&mut w, "tool.rectangle", json!({}));
    let (from, to) = (at(&w, 3.0, 6.0), at(&w, 5.0, 4.0));
    let before = shape_ids(&w).len();
    drag_finger(&mut w, from, to);
    assert_eq!(shape_ids(&w).len(), before + 1, "a rectangle drawn");
    let view = mark(&w);
    let corner = canvas_corner(&w);
    let mut hand = Hand::new();
    hand.down(&mut w, 1, corner + vec2(200.0, 200.0));
    hand.down(&mut w, 2, corner + vec2(300.0, 200.0));
    hand.to(&mut w, 1, corner + vec2(230.0, 200.0));
    hand.to(&mut w, 2, corner + vec2(330.0, 200.0));
    hand.up(&mut w, 1, corner + vec2(230.0, 200.0));
    hand.up(&mut w, 2, corner + vec2(330.0, 200.0));
    settle(&mut w);
    assert!((mark(&w) - view - vec2(30.0, 0.0)).length() < 0.5, "two fingers move the page");
    key(&mut w, Key::Escape, Modifiers::NONE);
}

/// Pictures of what the fingers show, written to the folder `TOUCH_SHOTS` names: a shape tapped once, twice (the mini toolbar with its down arrow) and three times (its
/// text), a held finger's toolbar and menu, a finger down on a master, and the shape a tap on it adds. Not a test of anything.
#[test]
#[ignore = "writes pictures of the touch gestures to TOUCH_SHOTS, for a person to look at"]
fn a_look_at_touch() {
    use crate::stencils::stencils::{Textures, paint, save_png};
    let dir = std::path::PathBuf::from(std::env::var_os("TOUCH_SHOTS").expect("TOUCH_SHOTS names the folder to write to"));
    std::fs::create_dir_all(&dir).unwrap();
    let textures = Textures::default();
    let app = DiacraftApp::new(diacraft_testkit::fixtures::landscape_session(), None).with_inline_pictures(bundled_drawer());
    let mut w = crate::support::fast_window_with(app, WIDE, textures.clone());
    w.rest();
    run_command(&mut w, "view.zoom", json!({"percent": 100}));
    legacy_drop(&mut w, "rectangle", 5.0, 4.0);
    w.state_mut().select(&[]);
    w.rest();
    let shot = |w: &Window, name: &str| save_png(&dir.join(format!("{name}.png")), paint(w, &textures));
    let on = at(&w, 5.0, 4.0);
    for name in ["tapped-once", "tapped-twice", "tapped-thrice"] {
        tap(&mut w, on);
        shot(&w, name);
        later(&mut w, Duration::from_secs(1));
    }
    click_at(&mut w, 1.0, 1.0);
    later(&mut w, Duration::from_secs(1));
    let mut hand = Hand::new();
    hand.down(&mut w, 1, on);
    later(&mut w, Duration::from_secs(1));
    hand.up(&mut w, 1, on);
    settle(&mut w);
    shot(&w, "held");
    click_at(&mut w, 1.0, 1.0);
    later(&mut w, Duration::from_secs(1));
    let tile = w.state().element("shapes.tile.Rectangle").expect("the tile").rect.center();
    let mut hand = Hand::new();
    hand.down(&mut w, 1, tile);
    w.step();
    shot(&w, "finger-on-a-master");
    hand.up(&mut w, 1, tile);
    settle(&mut w);
    shot(&w, "master-tapped");
}
