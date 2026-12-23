//! The **Configure Callout** dialog: `window.calloutFields` opens it on a data callout, a box for each Shape Data row of the shape the callout points
//! at, **Show labels** and the separator; OK sends one `callout.fields`, Cancel and Escape change nothing, the keyboard reaches every control, and a callout tied to no shape opens none and
//! says why. The pointer and the keyboard are given to egui as a person's would be.

use egui::{Event, Key, Modifiers, PointerButton, Pos2};
use egui_kittest::kittest::Queryable;
use serde_json::{Value as Json, json};

use crate::edit::text::editing::{at, drag_tile_to, edit_window, key, shape_ids};
use crate::support::{Rest, Window, move_to, press, run_command};

/// A window on a drawing with a rectangle that holds the rows Owner and Cost, and Custom callout 1, tied to it when `tied`.
pub(crate) fn window_with_a_data_callout(tied: bool) -> (Window, u32, u32) {
    let mut w = edit_window([1200.0, 800.0]);
    let mut run = |command: &str, params: Json| w.state_mut().execute(command, &params).unwrap_or_else(|e| panic!("{command}: {e}"));
    let shape = run("shape.drop", json!({"master": "rectangle", "page": 1, "x": 3.0, "y": 4.0}))["id"].as_u64().unwrap() as u32;
    run("shapedata.define", json!({"id": shape, "fields": [{"label": "Owner", "value": "Ada"}, {"label": "Cost", "type": "number", "value": 12.5}]}));
    let callout = run("shape.drop", json!({"master": "callouts.custom-callout-1", "page": 1, "x": 6.0, "y": 6.0}))["id"].as_u64().unwrap() as u32;
    if tied {
        run("callout.attach", json!({"id": callout, "target": shape}));
    }
    w.rest();
    (w, shape, callout)
}

fn dialog(w: &Window) -> Json {
    w.state().window_state()["calloutFields"].clone()
}

/// What the callout shows as its text: its characters with each field's shown value in its place.
fn words(w: &mut Window, callout: u32) -> String {
    let view = diacraft_engine::draw::shown_text_view(w.state().session().document().unwrap(), 1, callout).expect("the callout");
    let (mut out, mut chars, mut at) = (String::new(), view.chars.chars(), 0);
    for field in &view.fields {
        while at < field.at {
            out.extend(chars.next());
            at += 1;
        }
        out.push_str(&field.text);
    }
    out.extend(chars);
    out
}

fn chosen(w: &mut Window, callout: u32) -> Json {
    w.state_mut().execute("callout.fields", &json!({"id": callout})).unwrap()["chosen"].clone()
}

#[test]
fn the_dialog_lists_the_rows_and_ok_puts_the_ticked_ones_on_the_callout() {
    let (mut w, _, c) = window_with_a_data_callout(true);
    run_command(&mut w, "window.calloutFields", json!({"id": c}));
    assert_eq!(dialog(&w)["rows"], json!([]), "nothing is ticked yet");
    assert!(w.state().element("callout_fields.row0").is_some() && w.state().element("callout_fields.row1").is_some());
    // The boxes are named by the rows and what they show now, for a person who cannot see them.
    w.get_by_label("Cost (12.5)").click();
    w.rest();
    w.get_by_label("Owner (Ada)").click();
    w.rest();
    assert_eq!(dialog(&w)["rows"], json!(["Owner", "Cost"]), "the boxes ticked, in the order of the list");
    press(&mut w, "callout_fields.ok");
    assert!(dialog(&w).is_null(), "OK closes it");
    assert_eq!(words(&mut w, c), "Owner: Ada\nCost: 12.5");
    // It opens again on what the callout shows, and one undo takes the choice back.
    run_command(&mut w, "window.calloutFields", json!({"id": c}));
    assert_eq!(dialog(&w)["rows"], json!(["Owner", "Cost"]));
    press(&mut w, "callout_fields.labels");
    press(&mut w, "callout_fields.ok");
    assert_eq!(words(&mut w, c), "Ada\n12.5");
    run_command(&mut w, "edit.undo", json!({}));
    assert_eq!(words(&mut w, c), "Owner: Ada\nCost: 12.5");
}

#[test]
fn cancel_and_escape_change_nothing_and_enter_is_ok() {
    let (mut w, _, c) = window_with_a_data_callout(true);
    for close in [None, Some("callout_fields.cancel")] {
        run_command(&mut w, "window.calloutFields", json!({"id": c}));
        w.get_by_label("Owner (Ada)").click();
        w.rest();
        match close {
            Some(button) => press(&mut w, button),
            None => key(&mut w, Key::Escape, Modifiers::NONE),
        }
        assert!(dialog(&w).is_null(), "{close:?}");
        assert_eq!(chosen(&mut w, c), json!([]), "{close:?}: nothing was set");
    }
    // The selected data callout is the one the window command asks about, and Enter with no control focused is OK.
    run_command(&mut w, "edit.select", json!({"ids": [c]}));
    run_command(&mut w, "window.calloutFields", json!({}));
    assert_eq!(dialog(&w)["id"], json!(c));
    key(&mut w, Key::Enter, Modifiers::NONE);
    assert!(dialog(&w).is_null());
}

#[test]
fn close_true_closes_the_dialog() {
    let (mut w, _, c) = window_with_a_data_callout(true);
    run_command(&mut w, "window.calloutFields", json!({"id": c}));
    assert_eq!(dialog(&w)["id"], json!(c));
    run_command(&mut w, "window.calloutFields", json!({"close": true}));
    assert!(dialog(&w).is_null(), "close: true closes the dialog");
}

#[test]
fn a_callout_tied_to_no_shape_opens_no_dialog_and_says_why() {
    let (mut w, _, c) = window_with_a_data_callout(false);
    let refused = w.state_mut().execute("window.calloutFields", &json!({"id": c})).unwrap_err().to_string();
    assert!(refused.contains("points at no shape"), "the words say what to do: {refused}");
    assert!(dialog(&w).is_null());
}

/// A right click of the pointer at a place of the window, as a person gives it.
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

#[test]
fn a_gallery_drag_asks_nothing_and_the_shape_menu_opens_configure_callout_and_hides_the_leader() {
    let (mut w, _, callout) = window_with_a_data_callout(true);
    w.state_mut().execute("stencil.open", &json!({"id": "callouts"})).unwrap();
    assert!(w.state_mut().show_stencil("callouts"));
    w.rest();
    let before = shape_ids(&w).len();
    drag_tile_to(&mut w, "Side box callout", 8.0, 3.0);
    assert_eq!(shape_ids(&w).len(), before + 1, "the tile dropped a shape");
    assert!(dialog(&w).is_null(), "a drop of an Extras master asks nothing");
    run_command(&mut w, "edit.select", json!({"ids": [callout]}));
    let on_callout = at(&w, 6.0, 6.0);
    right_click(&mut w, on_callout);
    press(&mut w, "menu.ShapeAction.Configure");
    assert_eq!(dialog(&w)["id"], json!(callout), "the menu opens the dialog");
    key(&mut w, Key::Escape, Modifiers::NONE);
    assert!(dialog(&w).is_null());
    let hidden = |w: &mut Window| w.state_mut().execute("sheet.cell", &json!({"id": callout, "cell": "User.HideLeader"})).unwrap()["value"].clone();
    let shown = hidden(&mut w);
    right_click(&mut w, on_callout);
    press(&mut w, "menu.ShapeAction.HideLeader");
    assert_ne!(hidden(&mut w), shown, "the menu turned the leader over");
}

/// A program's new drawing under the open Configure Callout dialog closes it: its OK would write on the shape that has that number in the new drawing.
#[test]
fn another_drawing_closes_the_configure_callout_dialog() {
    let (mut w, _, c) = window_with_a_data_callout(true);
    run_command(&mut w, "window.calloutFields", json!({"id": c}));
    assert_eq!(dialog(&w)["id"], json!(c), "the dialog is open");
    run_command(&mut w, "file.new", json!({}));
    assert!(dialog(&w).is_null(), "the dialog is about the drawing that was replaced");
}
