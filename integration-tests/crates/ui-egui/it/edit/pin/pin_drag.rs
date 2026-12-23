//! The pin shown on a selection and dragged. The pointer is given to egui as a person's would be;
//! what is checked is what the window says it shows of the pin and the document the drag's one command changed.

use std::time::Duration;

use diacraft_engine::Session;
use diacraft_engine::draw::shape_corners;
use diacraft_ui_egui::DiacraftApp;
use diacraft_ui_egui::edit::Tool;
use diacraft_ui_egui::render_worker::bundled_drawer;
use diacraft_ui_egui::theme::select;
use diacraft_ui_egui::work;
use egui::{Key, Modifiers, Pos2, vec2};
use serde_json::{Value, json};

use crate::edit::guides::guides::{add_guide, bounds};
use crate::edit::text::editing::{at, click_at, edit_window, hold, key};
use crate::files::fixture;
use crate::support::{Rest, TempDir, Window, button, fast_window, move_to, run_command};

type P = (f64, f64);

fn is(got: f64, want: f64) -> bool {
    (got - want).abs() < 1.0e-6
}

/// Where the pin is on the page when the window shows it, to a millionth of an inch.
fn shown(w: &Window) -> Option<P> {
    w.state().pin_shown().map(|p| ((p.0 * 1.0e6).round() / 1.0e6, (p.1 * 1.0e6).round() / 1.0e6))
}

fn page_of(w: &Window) -> u32 {
    w.state().session().document().unwrap().pages.get(0).unwrap().id
}

fn undo_steps(w: &Window) -> usize {
    w.state().session().history().map_or(0, |h| h.undo_len())
}

/// A rectangle `size` inches (width, height) centred on `centre`, with its pin in the middle. → its `ID`.
fn rectangle(w: &mut Window, centre: P, size: P) -> u32 {
    let page = page_of(w);
    let answer = w.state_mut().execute("shape.drop", &json!({"master": "rectangle", "page": page, "x": centre.0, "y": centre.1})).unwrap();
    let id = u32::try_from(answer["id"].as_u64().unwrap()).unwrap();
    run_command(w, "shape.size", json!({"ids": [id], "width": size.0, "height": size.1, "page": page}));
    run_command(w, "shape.pin", json!({"ids": [id], "at": "center", "page": page}));
    w.rest();
    id
}

/// What Size & Position shows of shape `id`: `x`, `y` (the pin on the page), `pin` (its place in the shape's own frame), `pin_at`, `angle`.
fn placement(w: &mut Window, id: u32) -> Value {
    let page = page_of(w);
    let answer = w.state_mut().execute("shape.placement", &json!({"ids": [id], "page": page})).unwrap();
    answer["shapes"][0].clone()
}

fn num(v: &Value, key: &str) -> f64 {
    v[key].as_f64().unwrap()
}

fn corners_of(w: &Window, id: u32) -> [P; 4] {
    shape_corners(w.state().session().document().unwrap(), page_of(w), id).unwrap()
}

fn same_corners(a: [P; 4], b: [P; 4]) -> bool {
    a.iter().zip(&b).all(|(p, q)| (p.0 - q.0).abs() < 1.0e-9 && (p.1 - q.1).abs() < 1.0e-9)
}

/// Where the rotation handle of shape `id` is on the screen: 36 points above the middle of its top edge, the way the shape's own up points.
fn glyph_of(w: &Window, id: u32) -> Pos2 {
    let c = corners_of(w, id);
    let up = (c[3].0 - c[0].0, c[3].1 - c[0].1);
    let height = up.0.hypot(up.1);
    let top = ((c[2].0 + c[3].0) / 2.0, (c[2].1 + c[3].1) / 2.0);
    at(w, top.0, top.1) + vec2((up.0 / height) as f32, -(up.1 / height) as f32) * select::ROTATE_CENTRE
}

/// The pin of shape `id` on the screen.
fn pin_of(w: &mut Window, id: u32) -> Pos2 {
    let s = placement(w, id);
    at(w, num(&s, "x"), num(&s, "y"))
}

fn hover(w: &mut Window, p: Pos2) {
    for _ in 0..3 {
        move_to(w, p);
    }
}

/// The pointer on a point of the page, a few frames.
fn hover_at(w: &mut Window, x: f64, y: f64) {
    let p = at(w, x, y);
    hover(w, p);
}

/// Presses on `from`, drags to the point (x, y) of the page moved by `off` screen points, and lets go.
fn drag_pin_to(w: &mut Window, from: Pos2, (x, y): P, off: egui::Vec2, modifiers: Modifiers) {
    let to = at(w, x, y) + off;
    drag_pin(w, from, to, modifiers);
}

/// The pointer on the rotation handle and then on the pin.
fn show(w: &mut Window, glyph: Pos2, pin: Pos2) {
    hover(w, glyph);
    hover(w, pin);
}

/// Presses on `from`, drags to `to` in steps with `modifiers` held and lets go.
fn drag_pin(w: &mut Window, from: Pos2, to: Pos2, modifiers: Modifiers) {
    hold(w, modifiers);
    button(w, from, true);
    for step in 1..=5 {
        move_to(w, from + (to - from) * (step as f32 / 5.0));
    }
    button(w, to, false);
    hold(w, Modifiers::NONE);
    w.rest();
}

/// A rectangle 2 by 1 centred on (3, 5) with another to its right and a connector between them; the first is selected. → (rectangle, connector).
fn with_connector(w: &mut Window) -> (u32, u32) {
    let a = rectangle(w, (3.0, 5.0), (2.0, 1.0));
    let b = rectangle(w, (7.0, 5.0), (1.0, 1.0));
    let page = page_of(w);
    let answer = w.state_mut().execute("connector.add", &json!({"from": {"id": a}, "to": {"id": b}, "page": page})).unwrap();
    let connector = u32::try_from(answer["id"].as_u64().unwrap()).unwrap();
    w.state_mut().select(&[a]);
    w.rest();
    (a, connector)
}

/// The pin let go within 10 pixels of the lower left corner lands on it: the four cells change, the shape, its text block and what is glued to its
/// points stay where they are, Pin Pos names the place, and one Undo puts the cells back.
#[test]
fn v18_the_pin_let_go_near_the_lower_left_corner_lands_on_it() {
    let mut w = edit_window([1280.0, 900.0]);
    let (a, connector) = with_connector(&mut w);
    let (before, corners, line) = (placement(&mut w, a), corners_of(&w, a), bounds(&w, connector));
    let (glyph, pin) = (glyph_of(&w, a), at(&w, 3.0, 5.0));
    show(&mut w, glyph, pin);
    assert_eq!(shown(&w), Some((3.0, 5.0)), "the handle and then the pin: the pin shows");
    let steps = undo_steps(&w);
    drag_pin_to(&mut w, pin, (2.0, 4.5), vec2(3.0, -4.0), Modifiers::NONE);
    let after = placement(&mut w, a);
    assert!(is(num(&after["pin"], "x"), 0.0) && is(num(&after["pin"], "y"), 0.0), "LocPinX and LocPinY: {after}");
    assert!(is(num(&after, "x"), 2.0) && is(num(&after, "y"), 4.5), "PinX and PinY: {after}");
    assert_eq!(after["pin_at"], "bottom-left", "the Pin Pos list reads the place: {after}");
    assert!(same_corners(corners, corners_of(&w, a)), "the rectangle stays where it is");
    assert_eq!(line, bounds(&w, connector), "and so does what is glued to it");
    assert_eq!(undo_steps(&w), steps + 1, "one undo step");
    run_command(&mut w, "edit.undo", json!({}));
    w.rest();
    let back = placement(&mut w, a);
    assert_eq!(
        (&back["pin"], num(&back, "x"), num(&back, "y"), &back["pin_at"]),
        (&before["pin"], 3.0, 5.0, &json!("center")),
        "one Undo puts all four cells back"
    );
}

/// The same drag on the rectangle turned 30 degrees: `PinX` 2.383975 and `PinY` 4.066987, the angle and the rectangle as they were; a drag of the rotation
/// handle by 60 degrees afterwards leaves the pin where it is.
#[test]
fn v19_a_turned_shape_keeps_its_angle_and_turns_about_the_new_pin() {
    let mut w = edit_window([1280.0, 900.0]);
    let (a, _) = with_connector(&mut w);
    let page = page_of(&w);
    run_command(&mut w, "shape.rotate", json!({"ids": [a], "angle": 30.0, "page": page}));
    w.rest();
    let corners = corners_of(&w, a);
    let (glyph, pin) = (glyph_of(&w, a), at(&w, 3.0, 5.0));
    show(&mut w, glyph, pin);
    let corner = corners[0];
    drag_pin_to(&mut w, pin, corner, vec2(3.0, -4.0), Modifiers::NONE);
    let after = placement(&mut w, a);
    assert!(is(num(&after, "x"), 2.383975) && is(num(&after, "y"), 4.066987), "PinX and PinY: {after}");
    assert!(is(num(&after, "angle"), 30.0), "the angle is as it was: {after}");
    assert!(same_corners(corners, corners_of(&w, a)), "the rectangle is unmoved");
    // A turn by the handle: the pin is the corner now. 60 degrees counterclockwise on the screen: the vector from the pin to the handle turned by 60 degrees.
    let (glyph, pin) = (glyph_of(&w, a), at(&w, 2.383975, 4.066987));
    let (s, c) = (60f32.to_radians().sin(), 60f32.to_radians().cos());
    let v = glyph - pin;
    let to = pin + vec2(v.x * c + v.y * s, -v.x * s + v.y * c);
    drag_pin(&mut w, glyph, to, Modifiers::NONE);
    let turned = placement(&mut w, a);
    assert!(is(num(&turned, "angle"), 90.0), "30 and 60 degrees: {turned}");
    assert!(is(num(&turned, "x"), 2.383975) && is(num(&turned, "y"), 4.066987), "the corner stays where it is: {turned}");
}

/// The pin let go at (3, 5.8) with Alt held lands there, outside the shape: `LocPinX` 1 and `LocPinY` 1.3, and no place of Pin Pos is named.
#[test]
fn v20_alt_lets_the_pin_go_anywhere() {
    let mut w = edit_window([1280.0, 900.0]);
    let (a, _) = with_connector(&mut w);
    let corners = corners_of(&w, a);
    let (glyph, pin) = (glyph_of(&w, a), at(&w, 3.0, 5.0));
    show(&mut w, glyph, pin);
    drag_pin_to(&mut w, pin, (3.0, 5.8), vec2(0.0, 0.0), Modifiers::ALT);
    let after = placement(&mut w, a);
    assert!(is(num(&after["pin"], "x"), 1.0) && is(num(&after["pin"], "y"), 1.3), "{after}");
    assert!(is(num(&after, "x"), 3.0) && is(num(&after, "y"), 5.8), "{after}");
    assert_eq!(after["pin_at"], "custom", "no place of the list is named");
    assert!(same_corners(corners, corners_of(&w, a)));
}

/// The pin shows from the rotation handle, stays on the way to it and half a second after the pointer has gone; inside the box alone it does not show; a shape with
/// `LockRotate` and a connector never show it; a change of the selection, Escape and another tool take it away.
#[test]
fn v21_when_the_pin_shows() {
    let mut w = edit_window([1280.0, 900.0]);
    let (a, connector) = with_connector(&mut w);
    let (glyph, pin) = (glyph_of(&w, a), at(&w, 3.0, 5.0));
    hover_at(&mut w, 2.5, 5.2);
    assert_eq!(shown(&w), None, "the pointer inside the rectangle: no pin");
    hover(&mut w, glyph);
    assert_eq!(shown(&w), Some((3.0, 5.0)), "on the rotation handle: the pin");
    hover(&mut w, pin);
    assert_eq!(shown(&w), Some((3.0, 5.0)), "from the handle to the pin: still the pin");
    hover_at(&mut w, 2.5, 5.2);
    assert!(shown(&w).is_some(), "inside the box the way to the pin stays open");
    // Away from the rectangle: half a second.
    hover_at(&mut w, 9.0, 2.0);
    assert!(shown(&w).is_some(), "it goes after half a second, not at once");
    w.advance(Duration::from_millis(400));
    w.step();
    assert!(shown(&w).is_some(), "after 0.4 s it is still there");
    w.advance(Duration::from_millis(200));
    w.step();
    assert_eq!(shown(&w), None, "after 0.6 s it is gone");
    // Escape, another selection and another tool.
    show(&mut w, glyph, pin);
    key(&mut w, Key::Escape, Modifiers::NONE);
    assert_eq!(shown(&w), None, "Escape takes it away");
    w.state_mut().select(&[a]);
    w.rest();
    show(&mut w, glyph, pin);
    w.state_mut().select(&[connector]);
    w.rest();
    assert_eq!(shown(&w), None, "another selection takes it away");
    w.state_mut().select(&[a]);
    w.rest();
    show(&mut w, glyph, pin);
    w.state_mut().set_tool(Tool::Connector);
    w.step();
    assert_eq!(shown(&w), None, "another tool takes it away");
    w.state_mut().set_tool(Tool::Pointer);
    // A connector never shows it, at any of its places.
    w.state_mut().select(&[connector]);
    w.rest();
    let (x0, y0, x1, y1) = bounds(&w, connector);
    for p in [((x0 + x1) / 2.0, (y0 + y1) / 2.0), (x0, y0), (x1, y1)] {
        hover_at(&mut w, p.0, p.1);
        assert_eq!(shown(&w), None, "a connector has no pin");
    }
    // A shape locked against turning has no rotation handle, so no pin.
    run_command(&mut w, "sheet.set_cell", json!({"id": a, "cell": "LockRotate", "formula": "1"}));
    w.state_mut().select(&[a]);
    w.rest();
    show(&mut w, glyph, pin);
    assert_eq!(shown(&w), None, "LockRotate 1: never");
}

/// The places of the box come before a guide or the grid: a pin let go four pixels from the corner and one pixel from a guide lands on the corner.
#[test]
fn the_places_of_the_box_come_first() {
    let mut w = edit_window([1280.0, 900.0]);
    let (a, _) = with_connector(&mut w);
    add_guide(&mut w, "vertical", 2.0 + 3.0 / 96.0);
    w.state_mut().select(&[a]);
    w.rest();
    let (glyph, pin) = (glyph_of(&w, a), at(&w, 3.0, 5.0));
    show(&mut w, glyph, pin);
    drag_pin_to(&mut w, pin, (2.0, 4.5), vec2(4.0, 0.0), Modifiers::NONE);
    let after = placement(&mut w, a);
    assert!(is(num(&after, "x"), 2.0) && is(num(&after, "y"), 4.5), "on the corner and not on the guide: {after}");
    assert_eq!(after["pin_at"], "bottom-left");
}

/// A place of the box is found at every one of the nine, so that each is the name Pin Pos has for it; a point far from them is a place of the page, turned into the shape's
/// own frame.
#[test]
fn each_of_the_nine_places_is_named_as_pin_pos_names_it() {
    let places = [
        ("top-left", (2.0, 5.5)),
        ("top-center", (3.0, 5.5)),
        ("top-right", (4.0, 5.5)),
        ("middle-left", (2.0, 5.0)),
        ("center", (3.0, 5.0)),
        ("middle-right", (4.0, 5.0)),
        ("bottom-left", (2.0, 4.5)),
        ("bottom-center", (3.0, 4.5)),
        ("bottom-right", (4.0, 4.5)),
    ];
    let mut w = edit_window([1280.0, 900.0]);
    let (a, _) = with_connector(&mut w);
    for (name, want) in places {
        let (glyph, pin) = (glyph_of(&w, a), pin_of(&mut w, a));
        show(&mut w, glyph, pin);
        drag_pin_to(&mut w, pin, want, vec2(-2.0, 3.0), Modifiers::NONE);
        let after = placement(&mut w, a);
        assert_eq!(after["pin_at"], name, "{after}");
        assert!(is(num(&after, "x"), want.0) && is(num(&after, "y"), want.1), "{name}: {after}");
    }
}

/// Shift holds the pin to the line through its old place that the drag went along.
#[test]
fn shift_holds_the_pin_level_with_its_old_place() {
    let mut w = edit_window([1280.0, 900.0]);
    let (a, _) = with_connector(&mut w);
    let (glyph, pin) = (glyph_of(&w, a), at(&w, 3.0, 5.0));
    show(&mut w, glyph, pin);
    drag_pin_to(&mut w, pin, (3.7, 5.15), vec2(0.0, 0.0), Modifiers::SHIFT);
    let after = placement(&mut w, a);
    assert!(is(num(&after, "y"), 5.0), "the height is kept: {after}");
    assert!(num(&after, "x") > 3.4, "and it went along: {after}");
}

/// Escape in the middle of the drag puts the pin back and sends nothing; a pin let go where it was makes no undo step.
#[test]
fn escape_and_a_pin_let_go_where_it_was_change_nothing() {
    let mut w = edit_window([1280.0, 900.0]);
    let (a, _) = with_connector(&mut w);
    let (glyph, pin, corners) = (glyph_of(&w, a), at(&w, 3.0, 5.0), corners_of(&w, a));
    show(&mut w, glyph, pin);
    assert_eq!(shown(&w), Some((3.0, 5.0)), "the pin is there to be dragged");
    let steps = undo_steps(&w);
    button(&mut w, pin, true);
    for step in 1..=5 {
        move_to(&mut w, pin + vec2(10.0 * step as f32, 0.0));
    }
    key(&mut w, Key::Escape, Modifiers::NONE);
    button(&mut w, pin + vec2(50.0, 0.0), false);
    w.rest();
    let after = placement(&mut w, a);
    assert!(is(num(&after, "x"), 3.0) && is(num(&after, "y"), 5.0), "{after}");
    assert!(same_corners(corners, corners_of(&w, a)), "the shape did not move either");
    assert_eq!(undo_steps(&w), steps, "nothing was sent");
    // A drag out by 40 pixels (past the nine places) is one step that changes the pin alone, and the way back to where it was is another.
    show(&mut w, glyph, pin);
    drag_pin(&mut w, pin, pin + vec2(40.0, 0.0), Modifiers::ALT);
    let out = placement(&mut w, a);
    assert!(num(&out, "x") > 3.3 && is(num(&out, "y"), 5.0), "the pin went along: {out}");
    assert!(same_corners(corners, corners_of(&w, a)), "and the shape stayed");
    assert_eq!(undo_steps(&w), steps + 1);
    let moved = at(&w, num(&out, "x"), num(&out, "y"));
    show(&mut w, glyph, moved);
    drag_pin(&mut w, moved, pin, Modifiers::ALT);
    let again = placement(&mut w, a);
    assert!((num(&again, "x") - 3.0).abs() < 1.0e-4 && (num(&again, "y") - 5.0).abs() < 1.0e-4, "to the pixel: {again}");
    assert_eq!(undo_steps(&w), steps + 2, "the way back is a step of its own");
    // Let go where it was, with a wiggle of a few pixels inside the Points strength: no step.
    show(&mut w, glyph, pin);
    drag_pin(&mut w, pin, pin + vec2(4.0, 3.0), Modifiers::NONE);
    assert_eq!(undo_steps(&w), steps + 2, "a pin that comes back to the place it started from sends nothing");
    assert!(same_corners(corners, corners_of(&w, a)));
}

/// The nine places are those of the shape's own frame, which a flip carries: the lower right corner of a shape flipped across is its own bottom left.
#[test]
fn the_places_of_a_flipped_shape_are_those_of_its_own_frame() {
    let mut w = edit_window([1280.0, 900.0]);
    let (a, _) = with_connector(&mut w);
    let page = page_of(&w);
    run_command(&mut w, "shape.flip", json!({"ids": [a], "axis": "horizontal", "page": page}));
    w.rest();
    let corners = corners_of(&w, a);
    let (glyph, pin) = (glyph_of(&w, a), at(&w, 3.0, 5.0));
    show(&mut w, glyph, pin);
    let corner = corners[0];
    assert!(is(corner.0, 4.0) && is(corner.1, 4.5), "the flip put the own bottom left at the lower right: {corner:?}");
    drag_pin_to(&mut w, pin, corner, vec2(3.0, -2.0), Modifiers::NONE);
    let after = placement(&mut w, a);
    assert_eq!(after["pin_at"], "bottom-left", "{after}");
    assert!(is(num(&after, "x"), 4.0) && is(num(&after, "y"), 4.5), "{after}");
    assert!(same_corners(corners, corners_of(&w, a)));
}

/// While the pin is dragged the status bar says where it would land; once it is let go the size words are back.
#[test]
fn the_status_bar_says_where_the_pin_lands() {
    let mut w = edit_window([1280.0, 900.0]);
    let (a, _) = with_connector(&mut w);
    let (glyph, pin) = (glyph_of(&w, a), at(&w, 3.0, 5.0));
    show(&mut w, glyph, pin);
    assert!(!w.state().selection_summary().unwrap_or_default().contains("Pin"), "nothing is said of the pin while it is not dragged");
    button(&mut w, pin, true);
    for step in 1..=5 {
        move_to(&mut w, pin + vec2(8.0 * step as f32, 0.0));
    }
    let words = w.state().selection_summary().unwrap_or_default();
    assert!(words.starts_with("Pin X:") && words.contains("Y:"), "{words}");
    button(&mut w, pin + vec2(40.0, 0.0), false);
    w.rest();
    assert!(!w.state().selection_summary().unwrap_or_default().contains("Pin"), "the size words are back");
}

/// With two squares selected the pin is in the middle of their box; dragged to (2, 5) and with the handle turned 90 degrees the first stays and the second goes
/// to (2, 7), both turned 90 degrees, one undo step and no pin cell written; the pin is back in the middle after the selection changes.
#[test]
fn v22_the_pin_of_several_shapes_is_where_the_next_turn_is_about() {
    let mut w = edit_window([1280.0, 900.0]);
    let (a, b) = (rectangle(&mut w, (2.0, 5.0), (1.0, 1.0)), rectangle(&mut w, (4.0, 5.0), (1.0, 1.0)));
    w.state_mut().select(&[a, b]);
    w.rest();
    let glyph = at(&w, 3.0, 5.5) - vec2(0.0, select::BOX_MARGIN + select::ROTATE_CENTRE);
    let (pin, aim) = (at(&w, 3.0, 5.0), at(&w, 2.0, 5.0));
    show(&mut w, glyph, pin);
    assert_eq!(shown(&w), Some((3.0, 5.0)), "in the middle of the combined box");
    let (revision, steps) = (w.state().session().revision(), undo_steps(&w));
    drag_pin(&mut w, pin, aim, Modifiers::NONE);
    assert_eq!((w.state().session().revision(), undo_steps(&w)), (revision, steps), "no cell changes and no step is made");
    assert_eq!(shown(&w), Some((2.0, 5.0)));
    // The handle turned a quarter counterclockwise about it.
    let v = glyph - aim;
    drag_pin(&mut w, glyph, aim + vec2(v.y, -v.x), Modifiers::NONE);
    assert_eq!(undo_steps(&w), steps + 1, "one undo step: the turn");
    let (first, second) = (placement(&mut w, a), placement(&mut w, b));
    assert!(is(num(&first, "x"), 2.0) && is(num(&first, "y"), 5.0) && is(num(&first, "angle"), 90.0), "{first}");
    assert!(is(num(&second, "x"), 2.0) && is(num(&second, "y"), 7.0) && is(num(&second, "angle"), 90.0), "{second}");
    assert!(is(num(&first["pin"], "x"), 0.5) && is(num(&second["pin"], "x"), 0.5), "no pin cell was written");
    // A click on an empty place, the same selection again: the middle.
    click_at(&mut w, 9.0, 1.5);
    assert!(w.state().selection().is_empty());
    w.state_mut().select(&[a, b]);
    // The squares stand 7.5 inches up the page now: half the zoom keeps their handle on the drawing area.
    run_command(&mut w, "view.zoom", json!({"percent": 50}));
    w.rest();
    let joint_top = {
        let (c, d) = (corners_of(&w, a), corners_of(&w, b));
        let top = c.iter().chain(&d).map(|p| p.1).fold(f64::NEG_INFINITY, f64::max);
        let (x0, x1) =
            (c.iter().chain(&d).map(|p| p.0).fold(f64::INFINITY, f64::min), c.iter().chain(&d).map(|p| p.0).fold(f64::NEG_INFINITY, f64::max));
        ((x0 + x1) / 2.0, top)
    };
    let glyph = at(&w, joint_top.0, joint_top.1) - vec2(0.0, select::BOX_MARGIN + select::ROTATE_CENTRE);
    hover(&mut w, glyph);
    let middle = shown(&w).expect("the pin shows on the handle");
    assert!((middle.0 - joint_top.0).abs() < 1.0e-6, "in the middle of the joint box again, not at (2, 5): {middle:?}");
}

/// The pin of a member of a group selected alone is its own, and moving it changes the member's cells only.
#[test]
fn a_member_of_a_group_has_its_own_pin() {
    let mut w = edit_window([1280.0, 900.0]);
    let (a, b) = (rectangle(&mut w, (3.0, 5.0), (2.0, 1.0)), rectangle(&mut w, (6.0, 5.0), (1.0, 1.0)));
    let page = page_of(&w);
    run_command(&mut w, "shape.group", json!({"ids": [a, b], "page": page}));
    let member = a;
    w.state_mut().select(&[member]);
    w.rest();
    let before = placement(&mut w, member);
    let (glyph, pin) = (glyph_of(&w, member), pin_of(&mut w, member));
    show(&mut w, glyph, pin);
    assert!(shown(&w).is_some(), "a member selected alone shows its pin");
    let corner = corners_of(&w, member)[0];
    drag_pin_to(&mut w, pin, corner, vec2(2.0, -2.0), Modifiers::NONE);
    let after = placement(&mut w, member);
    assert!(is(num(&after["pin"], "x"), 0.0) && is(num(&after["pin"], "y"), 0.0), "{before} then {after}");
    assert_eq!(after["pin_at"], "bottom-left");
}

/// A selection of thousands of shapes: the pin reads the selection once for each revision, and none of it for the frames in between.
#[test]
fn the_pin_of_a_big_selection_costs_nothing_when_it_does_not_show() {
    let dir = TempDir::new("pin-big");
    let path = fixture::write(dir.path(), "big.vsdx", &fixture::detailed_vsdx(2_000, 4));
    let mut session = Session::new();
    session.execute("file.open", &json!({"path": path.to_str().unwrap()})).unwrap();
    let mut w = fast_window(DiacraftApp::new(session, None).with_inline_pictures(bundled_drawer()), [1280.0, 900.0]);
    w.rest();
    let all: Vec<u32> = (1..=2_000).collect();
    work::reset();
    w.state_mut().select(&all);
    w.rest();
    for _ in 0..20 {
        move_to(&mut w, Pos2::new(300.0, 400.0));
    }
    let idle = work::work();
    assert_eq!(idle.pin_reads, 1, "the selection was read once for twenty frames of the pointer on the drawing: {idle:?}");
    assert_eq!(shown(&w), None, "and the pin is not shown with the pointer elsewhere");
}
