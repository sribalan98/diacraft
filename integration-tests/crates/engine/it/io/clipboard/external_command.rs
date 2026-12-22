//! `edit.paste_external`: what a window read from another program, received by the session, goes on the page as one undo step,
//! through `Session::execute` as the control channel calls it. Numbers are paper inches on pages of the default scale.

use std::sync::Arc;

use diacraft_doc::{Owner, Resolver, ShapeType, TextPart};
use diacraft_engine::draw::shown_parts_with;
use diacraft_engine::external::{self, External, Kind, Read};
use diacraft_engine::{ClipboardOffer, EngineError, Received, Session};
use serde_json::{Value, json};

use crate::draw::shapes::edit::{doc, num, paste_step};
use crate::io::clipboard::external_paste::{Scratch, jpeg_header, png_bytes};
use crate::{blank_session, run, snapshot};

/// A rectangle at the top left, and a group of a rectangle and a label at the bottom right, on a drawing of 2 in by 1 in.
const DRAWING: &str = "<svg xmlns='http://www.w3.org/2000/svg' width='192' height='96'>\
    <rect width='96' height='48' fill='#cc0000'/>\
    <g transform='translate(96 48)'><rect width='96' height='48' fill='#0000cc'/>\
    <text x='48' y='30' font-size='12' text-anchor='middle'>Label</text></g></svg>";

pub(crate) fn read_of(kind: Kind, bytes: &[u8]) -> Arc<External> {
    match external::read(kind, bytes) {
        Ok(Read::Content(external)) => Arc::from(external),
        other => panic!("{kind:?}: {other:?}"),
    }
}

fn receive(s: &mut Session, content: &Arc<External>) {
    assert_eq!(s.receive_clipboard(ClipboardOffer::External(content)).unwrap(), Received::External);
}

fn ids(answer: &Value) -> Vec<u32> {
    answer["ids"].as_array().unwrap().iter().map(|v| u32::try_from(v.as_u64().unwrap()).unwrap()).collect()
}

fn paste(s: &mut Session, params: Value) -> Vec<u32> {
    ids(&run(s, "edit.paste_external", params))
}

fn page_cell(s: &Session, name: &str) -> f64 {
    let page = &doc(s).page(1).unwrap().sheet;
    page.cells.get(name).and_then(|c| c.value.as_ref()).and_then(diacraft_doc::Value::number).unwrap()
}

fn assert_cells(s: &Session, id: u32, want: [(&str, f64); 4]) {
    for (name, value) in want {
        let got = num(doc(s), id, name);
        assert!((got - value).abs() < 1e-9, "{id} {name}: {got}, want {value}");
    }
}

fn words(s: &Session, id: u32) -> String {
    let d = doc(s);
    let res = Resolver::new(d);
    let at = d.find_shape(Owner::Page(1), id).unwrap();
    shown_parts_with(&res, &at).iter().filter_map(|p| if let TextPart::Chars(t) = p { Some(t.to_string()) } else { None }).collect()
}

#[test]
fn a_picture_goes_where_asked_at_its_own_size_in_one_undo_step() {
    let mut s = blank_session();
    let before = snapshot(&s);
    let picture = png_bytes(192, 96);
    receive(&mut s, &read_of(Kind::Png, &picture));
    let made = paste(&mut s, json!({"page": 1, "x": 3.0, "y": 2.0}));
    assert_eq!(made.len(), 1);
    let id = made[0];
    assert_cells(&s, id, [("PinX", 3.0), ("PinY", 2.0), ("Width", 2.0), ("Height", 1.0)]);
    let shape = doc(&s).page(1).unwrap().shapes.iter().find(|sh| sh.id == id).unwrap().clone();
    assert_eq!(shape.kind, ShapeType::Foreign);
    assert_eq!(shape.foreign.as_ref().unwrap().picture.as_ref().unwrap().bytes.as_ref(), picture.as_slice());
    run(&mut s, "edit.undo", json!({}));
    assert_eq!(snapshot(&s).document, before.document, "one undo step");
    run(&mut s, "edit.redo", json!({}));
    assert_eq!(doc(&s).page(1).unwrap().shapes.len(), 1);
}

#[test]
fn with_no_place_it_goes_to_the_middle_and_each_paste_of_the_same_content_steps_on() {
    let mut s = blank_session();
    let (w, h) = (page_cell(&s, "PageWidth"), page_cell(&s, "PageHeight"));
    let jpeg = jpeg_header(96, 96);
    receive(&mut s, &read_of(Kind::Jpeg, &jpeg));
    let first = paste(&mut s, json!({}))[0];
    // The same content read again (a second press of the key) is the same content.
    receive(&mut s, &read_of(Kind::Jpeg, &jpeg));
    let second = paste(&mut s, json!({}))[0];
    assert_cells(&s, first, [("PinX", w / 2.0), ("PinY", h / 2.0), ("Width", 1.0), ("Height", 1.0)]);
    let step = paste_step(doc(&s), 1);
    assert_cells(&s, second, [("PinX", w / 2.0 + step), ("PinY", h / 2.0 - step), ("Width", 1.0), ("Height", 1.0)]);
    // Other content starts again in the middle.
    receive(&mut s, &read_of(Kind::Jpeg, &jpeg_header(48, 96)));
    let other = paste(&mut s, json!({}))[0];
    assert_cells(&s, other, [("PinX", w / 2.0), ("PinY", h / 2.0), ("Width", 0.5), ("Height", 1.0)]);
}

#[test]
#[expect(clippy::cast_precision_loss, reason = "the test's three pastes are exact in f64")]
fn content_pasted_at_a_place_is_stepped_on_from_it() {
    // As a copy of DiaCraft's: the next paste of the same content with no place goes a step from where the one before put it.
    let mut s = blank_session();
    let step = paste_step(doc(&s), 1);
    let jpeg = read_of(Kind::Jpeg, &jpeg_header(96, 96));
    receive(&mut s, &jpeg);
    let first = paste(&mut s, json!({"x": 2.0, "y": 6.0}))[0];
    receive(&mut s, &jpeg);
    let second = paste(&mut s, json!({}))[0];
    receive(&mut s, &jpeg);
    let third = paste(&mut s, json!({}))[0];
    for (n, id) in [first, second, third].iter().enumerate() {
        let on = step * n as f64;
        assert_cells(&s, *id, [("PinX", 2.0 + on), ("PinY", 6.0 - on), ("Width", 1.0), ("Height", 1.0)]);
    }
}

#[test]
fn text_becomes_a_text_box_that_holds_its_lines() {
    let mut s = blank_session();
    let before = snapshot(&s);
    let long = "A line of some length that is longer than one inch of letters";
    receive(&mut s, &read_of(Kind::Text, format!("{long}\r\nÜnïcødé ✓").as_bytes()));
    let id = paste(&mut s, json!({"x": 4.0, "y": 5.0}))[0];
    assert_eq!(words(&s, id), format!("{long}\nÜnïcødé ✓"));
    let (width, height) = (num(doc(&s), id, "Width"), num(doc(&s), id, "Height"));
    assert!(width > 3.0 && width <= 8.0, "wide enough for the line: {width}");
    assert!(height >= 0.5 - 1e-9, "tall enough for both lines: {height}");
    assert_cells(&s, id, [("PinX", 4.0), ("PinY", 5.0), ("FillPattern", 0.0), ("LinePattern", 0.0)]);
    run(&mut s, "edit.undo", json!({}));
    assert_eq!(snapshot(&s).document, before.document, "one undo step");
    // A very long line is held to eight inches or four fifths of the page, and made taller.
    receive(&mut s, &read_of(Kind::Text, "x".repeat(2_000).as_bytes()));
    let id = paste(&mut s, json!({}))[0];
    let (width, height) = (num(doc(&s), id, "Width"), num(doc(&s), id, "Height"));
    assert!(width <= 8.0 && height > 1.0 && height <= 0.8 * page_cell(&s, "PageHeight") + 1e-9, "{width} {height}");
}

#[test]
#[expect(clippy::cast_precision_loss, reason = "the test's three pictures are exact in f64")]
fn the_pictures_of_a_list_of_files_come_a_step_apart_in_one_undo_step() {
    let scratch = Scratch::new("paste-command");
    for name in ["a.png", "b.png", "c.png"] {
        std::fs::write(scratch.0.join(name), png_bytes(96, 96)).unwrap();
    }
    std::fs::write(scratch.0.join("plan.odg"), b"drawing").unwrap();
    let list: String = ["a.png", "b.png", "c.png", "plan.odg"].iter().map(|n| format!("file://{}\n", scratch.0.join(n).display())).collect();
    let mut s = blank_session();
    let before = snapshot(&s);
    receive(&mut s, &read_of(Kind::UriList, list.as_bytes()));
    let answer = run(&mut s, "edit.paste_external", json!({"x": 2.0, "y": 6.0}));
    let made = ids(&answer);
    assert_eq!(made.len(), 3);
    // For another program's content: each picture of a list goes a step right and down of the one before, 3% of the page's width.
    let step = paste_step(doc(&s), 1);
    for (n, id) in made.iter().enumerate() {
        let on = step * n as f64;
        assert_cells(&s, *id, [("PinX", 2.0 + on), ("PinY", 6.0 - on), ("Width", 1.0), ("Height", 1.0)]);
    }
    let notes = answer["notes"].to_string();
    assert!(notes.contains("plan.odg") && notes.contains("File, Open"), "{notes}");
    run(&mut s, "edit.undo", json!({}));
    assert_eq!(snapshot(&s).document, before.document, "one undo step");
    // A list of drawings alone changes nothing and says so: no undo step.
    receive(&mut s, &read_of(Kind::UriList, list.lines().last().unwrap().as_bytes()));
    let history = snapshot(&s);
    let answer = run(&mut s, "edit.paste_external", json!({}));
    assert_eq!(ids(&answer), Vec::<u32>::new());
    let after = snapshot(&s);
    assert_eq!((after.document, after.undo_steps, after.revision), (history.document, history.undo_steps, history.revision), "nothing changed");
}

#[test]
fn it_is_enabled_only_while_something_received_waits_and_a_refusal_changes_nothing() {
    let mut s = blank_session();
    let disabled = |s: &mut Session| matches!(s.execute("edit.paste_external", &json!({})), Err(EngineError::Disabled { .. }));
    assert!(disabled(&mut s));
    let text = read_of(Kind::Text, b"Alpha");
    receive(&mut s, &text);
    let before = snapshot(&s);
    for params in [json!({"x": 1.0}), json!({"page": 77}), json!({"x": 1.0e9, "y": 0.0}), json!({"ids": [1]})] {
        assert!(s.execute("edit.paste_external", &params).is_err(), "{params}");
        assert_eq!(snapshot(&s), before, "{params}");
    }
    // Another answer of the system clipboard takes its place: nothing received waits.
    for offer in [ClipboardOffer::Empty, ClipboardOffer::Other, ClipboardOffer::Unavailable] {
        receive(&mut s, &text);
        s.receive_clipboard(offer).unwrap();
        assert!(disabled(&mut s), "{offer:?}");
    }
    receive(&mut s, &text);
    let why = s.receive_clipboard(ClipboardOffer::Refused("the PNG picture is broken")).unwrap_err().to_string();
    assert!(why.contains("nothing was pasted: the PNG picture is broken"), "{why}");
    assert_eq!(doc(&s).page(1).unwrap().shapes.len(), 0);
    receive(&mut s, &text);
    run(&mut s, "file.new", json!({}));
    assert!(disabled(&mut s), "another drawing starts with nothing received");
}

#[test]
fn a_refused_or_unreadable_offer_leaves_what_was_received_waiting() {
    for offer in [ClipboardOffer::Refused("the PNG picture is broken"), ClipboardOffer::Unreadable("it did not answer in time")] {
        let mut s = blank_session();
        let text = read_of(Kind::Text, b"Alpha");
        receive(&mut s, &text);
        let first = paste(&mut s, json!({}))[0];
        let (x, y) = (num(doc(&s), first, "PinX"), num(doc(&s), first, "PinY"));
        receive(&mut s, &text);
        let want = match offer {
            ClipboardOffer::Refused(why) => format!("`edit.paste` failed: nothing was pasted: {why}"),
            ClipboardOffer::Unreadable(why) => format!("`edit.paste` failed: the system clipboard could not be read: {why}"),
            other => panic!("{other:?}"),
        };
        let why = s.receive_clipboard(offer).unwrap_err().to_string();
        assert_eq!(why, want, "{offer:?}");
        let second = paste(&mut s, json!({}))[0];
        let (x2, y2) = (num(doc(&s), second, "PinX"), num(doc(&s), second, "PinY"));
        let step = paste_step(doc(&s), 1);
        assert!((x2 - (x + step)).abs() < 1e-9 && (y2 - (y - step)).abs() < 1e-9, "{offer:?}: {first} at {x},{y} then {second} at {x2},{y2}");
    }
}

#[test]
fn what_another_program_puts_there_leaves_the_sessions_own_copy_but_not_its_claim() {
    let mut s = blank_session();
    run(&mut s, "shape.drop", json!({"master": "rectangle", "page": 1, "x": 2, "y": 2}));
    run(&mut s, "edit.copy", json!({"ids": [1]}));
    let fragment = s.clipboard_fragment().unwrap().unwrap().fragment;
    s.clipboard_offered(&fragment).expect("a fragment");
    s.clipboard_published(&fragment).expect("a fragment");
    assert!(s.holds_published_copy());
    receive(&mut s, &read_of(Kind::Text, b"theirs"));
    assert!(!s.holds_published_copy(), "the system clipboard holds another program's data");
    let made = ids(&run(&mut s, "edit.paste", json!({})));
    assert_eq!(made.len(), 1, "the shapes copied are the session's still");
    assert_eq!(doc(&s).page(1).unwrap().shapes.len(), 2);
}

#[test]
fn an_svg_goes_on_the_page_as_editable_shapes_at_its_size_on_paper_whatever_the_drawing_scale() {
    for k in [1.0, 10.0] {
        let mut s = blank_session();
        if k != 1.0 {
            run(&mut s, "page.scale", json!({"paper": 1.0, "drawing": k}));
        }
        let before = snapshot(&s);
        receive(&mut s, &read_of(Kind::Svg, DRAWING.as_bytes()));
        let made = paste(&mut s, json!({"x": 4.0, "y": 3.0}));
        assert_eq!(made.len(), 2, "scale {k}");
        let (rect, group) = (made[0], made[1]);
        // The drawing's two inches by one, its middle at (4, 3) on paper: cells are in drawing units, `k` to a paper inch.
        assert_cells(&s, rect, [("PinX", 3.5 * k), ("PinY", 3.25 * k), ("Width", k), ("Height", 0.5 * k)]);
        assert_cells(&s, group, [("PinX", 4.5 * k), ("PinY", 2.75 * k), ("Width", k), ("Height", 0.5 * k)]);
        let d = doc(&s);
        let shape = d.page(1).unwrap().shapes.iter().find(|sh| sh.id == group).unwrap();
        assert_eq!((shape.kind.clone(), shape.children.len()), (ShapeType::Group, 2), "scale {k}");
        let members: Vec<u32> = shape.children.iter().map(|m| m.id).collect();
        let res = Resolver::new(d);
        let label = members
            .iter()
            .find(|id| {
                let at = d.find_shape(Owner::Page(1), **id).unwrap();
                shown_parts_with(&res, &at).iter().any(|p| matches!(p, TextPart::Chars(t) if t.contains("Label")))
            })
            .copied()
            .expect("the label is a text of a member");
        // The rectangle inside fills the group: it scaled with it.
        let inner = members.iter().copied().find(|id| *id != label).unwrap();
        assert!((num(doc(&s), inner, "Width") - k).abs() < 1e-6, "{}", num(doc(&s), inner, "Width"));
        run(&mut s, "shape.set_text", json!({"id": label, "text": "Edited"}));
        run(&mut s, "edit.undo", json!({}));
        run(&mut s, "edit.undo", json!({}));
        assert_eq!(snapshot(&s).document, before.document, "one undo step for the paste, scale {k}");
    }
}

#[test]
fn with_no_place_an_svg_goes_to_the_middle_of_the_page() {
    let mut s = blank_session();
    let (w, h) = (page_cell(&s, "PageWidth"), page_cell(&s, "PageHeight"));
    receive(&mut s, &read_of(Kind::Svg, DRAWING.as_bytes()));
    let made = paste(&mut s, json!({}));
    assert_cells(&s, made[0], [("PinX", w / 2.0 - 0.5), ("PinY", h / 2.0 + 0.25), ("Width", 1.0), ("Height", 0.5)]);
}
