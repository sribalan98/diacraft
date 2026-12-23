//! `text.format` with `tabs_slots {from, to}` gives each shape the dialog's changed stop slots.
//!
//! The stops of the list the dialog opened with (`from`) and of the list at OK (`to`) are numbered from the left, slot 1, slot 2 and so on. Every shape the edit reaches (each shape named,
//! and for a group the group and every shape inside it) takes `to`'s stop in each slot where `to` differs from `from` or has a stop `from` had not, loses the stop of each slot past `to`'s
//! length that `from` had, and keeps its own stop in every other slot. The stops are then in order of their place, and no place holds two.

use diacraft_doc::{RowKey, TextPart};
use diacraft_engine::Session;
use diacraft_testkit::build::{DocBuilder, PageBuilder, ShapeBuilder};
use serde_json::{Value, json};

use crate::draw::shapes::edit::{doc, drop_shape, id_of};
use crate::{bad_params_msg, blank_session, check_session, run};

// ---- helpers --------------------------------------------------------------------------------------------------------------------------------------

/// A rectangle with the words `words` and nothing of its own formatted.
fn labelled(s: &mut Session, x: f64, words: &str) -> u32 {
    let id = drop_shape(s, "rectangle", x, 4.0);
    run(s, "shape.set_text", json!({ "id": id, "text": words }));
    id
}

fn stop(position: f64, alignment: &str) -> Value {
    json!({ "position": position, "alignment": alignment })
}

/// A stop list as `text.settings` gives it, and as `tabs_slots` takes it.
fn stops(list: &[(f64, &str)]) -> Value {
    Value::Array(list.iter().map(|(position, alignment)| stop(*position, alignment)).collect())
}

/// The stops `text.settings` gives for shape `id`.
fn shown(s: &mut Session, id: u32) -> Value {
    run(s, "text.settings", json!({ "ids": [id] }))["shapes"][0]["tabs"].clone()
}

fn undo_steps(s: &Session) -> usize {
    s.history().map_or(0, |h| h.undo_len())
}

/// A rectangle holding `list` as its own stops → its id.
fn with_stops(s: &mut Session, x: f64, list: &[(f64, &str)]) -> u32 {
    let id = labelled(s, x, "Hello");
    run(s, "text.format", json!({ "ids": [id], "tabs": stops(list) }));
    id
}

/// Two rectangles with text, the first with one Left stop at 1 in and the second with one at 2 in (the drawing): → the session and the two.
fn two_with_stops() -> (Session, u32, u32) {
    let mut s = blank_session();
    let first = with_stops(&mut s, 3.0, &[(1.0, "left")]);
    let second = with_stops(&mut s, 6.0, &[(2.0, "left")]);
    (s, first, second)
}

/// The slot change `from` to `to`, as `text.format` takes it.
fn slots(from: &[(f64, &str)], to: &[(f64, &str)]) -> Value {
    json!({ "from": stops(from), "to": stops(to) })
}

/// Runs `tabs_slots` on `ids` → the result.
fn change(s: &mut Session, ids: &[u32], from: &[(f64, &str)], to: &[(f64, &str)]) -> Value {
    run(s, "text.format", json!({ "ids": ids, "tabs_slots": slots(from, to) }))
}

fn refused(s: &mut Session, params: Value) -> String {
    let before = doc(s).clone();
    let e = s.execute("text.format", &params).expect_err("refused");
    assert_eq!(doc(s), &before, "a refusal changes nothing");
    bad_params_msg(&e).to_owned()
}

// ---- the cases -----------------------------------------------------------------------------------------------------------------------------

/// [2 in] became [2 in, 3 in]. Slot 2 is new: Rectangle 1 holds 1 in and 3 in, Rectangle 2 2 in and 3 in, in one undo step.
#[test]
fn cm16_73_a_new_slot_goes_beside_each_shapes_own_stops() {
    let (mut s, first, second) = two_with_stops();
    let before = doc(&s).clone();
    let steps = undo_steps(&s);
    let made = change(&mut s, &[second, first], &[(2.0, "left")], &[(2.0, "left"), (3.0, "left")]);
    assert_eq!(made["formatted"], json!(2), "{made}");
    assert_eq!(undo_steps(&s), steps + 1, "one undo step for both shapes");
    assert_eq!(shown(&mut s, first), stops(&[(1.0, "left"), (3.0, "left")]));
    assert_eq!(shown(&mut s, second), stops(&[(2.0, "left"), (3.0, "left")]));
    run(&mut s, "edit.undo", json!({}));
    assert_eq!(doc(&s), &before, "one undo gives each shape its own list back");
    assert_eq!(check_session(&s), Ok(()));
}

/// From a list showing 2 in Left, Remove empties slot 1, so both shapes hold no stop.
#[test]
fn cm16_90_remove_empties_the_slot_on_every_shape() {
    let (mut s, first, second) = two_with_stops();
    change(&mut s, &[second, first], &[(2.0, "left")], &[]);
    assert_eq!(shown(&mut s, first), json!([]));
    assert_eq!(shown(&mut s, second), json!([]));
}

/// Modify of the stop shown to 2 in Right changes slot 1: both shapes hold 2 in Right alone, so Rectangle 1 loses its 1 in.
#[test]
fn cm16_90_modify_changes_the_slot_on_every_shape() {
    let (mut s, first, second) = two_with_stops();
    change(&mut s, &[second, first], &[(2.0, "left")], &[(2.0, "right")]);
    assert_eq!(shown(&mut s, first), stops(&[(2.0, "right")]));
    assert_eq!(shown(&mut s, second), stops(&[(2.0, "right")]));
}

/// Add 1 in Right gives [1 in Right, 2 in Left]: slot 1 changes and slot 2 is new, so both shapes hold 1 in Right and 2 in Left.
#[test]
fn cm16_90_add_before_the_shown_stop_changes_slot_one_and_adds_slot_two() {
    let (mut s, first, second) = two_with_stops();
    change(&mut s, &[second, first], &[(2.0, "left")], &[(1.0, "right"), (2.0, "left")]);
    assert_eq!(shown(&mut s, first), stops(&[(1.0, "right"), (2.0, "left")]));
    assert_eq!(shown(&mut s, second), stops(&[(1.0, "right"), (2.0, "left")]));
}

/// [2 in] became [0.5 in, 2 in]: slot 1 changes and slot 2 is new, so both shapes hold 0.5 in and 2 in, and Rectangle 1's own 1 in is gone.
#[test]
fn cm16_96_a_stop_added_before_the_shown_one_takes_the_shapes_own_slot() {
    let (mut s, first, second) = two_with_stops();
    let made = change(&mut s, &[second, first], &[(2.0, "left")], &[(0.5, "left"), (2.0, "left")]);
    assert_eq!(made["formatted"], json!(2), "{made}");
    assert_eq!(shown(&mut s, first), stops(&[(0.5, "left"), (2.0, "left")]));
    assert_eq!(shown(&mut s, second), stops(&[(0.5, "left"), (2.0, "left")]));
}

/// The group's own list [] became [5 in]: slot 1 is new, so the group, both members and the free rectangle (which held 4 in) hold 5 in alone, one row each, in one undo step.
#[test]
fn cm16_118_c_a_group_beside_a_free_shape_gives_everything_one_stop() {
    let mut s = blank_session();
    let one = with_stops(&mut s, 3.0, &[(1.0, "left")]);
    let two = with_stops(&mut s, 6.0, &[(2.0, "left")]);
    let free = with_stops(&mut s, 9.0, &[(4.0, "left")]);
    let group = id_of(&run(&mut s, "shape.group", json!({ "ids": [one, two] })));
    let before = doc(&s).clone();
    let steps = undo_steps(&s);
    change(&mut s, &[group, free], &[], &[(5.0, "left")]);
    assert_eq!(undo_steps(&s), steps + 1, "one undo step");
    for id in [group, one, two, free] {
        assert_eq!(shown(&mut s, id), stops(&[(5.0, "left")]), "shape {id}");
        assert_eq!(rows_held(&s, id), [0], "shape {id}: one `Tabs` row");
    }
    run(&mut s, "edit.undo", json!({}));
    assert_eq!(doc(&s), &before, "one undo gives back 1, 2 and 4 in and the group's empty section");
    assert_eq!(check_session(&s), Ok(()));
}

/// The `IX` of each `Tabs` row the shape holds itself that is not marked deleted, in order.
fn rows_held(s: &Session, id: u32) -> Vec<u32> {
    use diacraft_doc::{Owner, SectionKey};
    let d = doc(s);
    let Some(shape) = d.find_shape(Owner::Page(1), id).and_then(|at| d.shape(&at)) else { return Vec::new() };
    let Some(section) = shape.sheet.section(&SectionKey::new("Tabs", None)) else { return Vec::new() };
    section.rows.iter().filter(|row| !row.del).filter_map(|row| if let Some(RowKey::Ix(ix)) = row.key("Tabs") { Some(ix) } else { None }).collect()
}

// ---- the law itself -------------------------------------------------------------------------------------------------------------------------------

/// A shape holding 1 in and 7 in, with the slot change [2] to [3]: slot 1 takes 3 in and slot 2 keeps 7 in.
#[test]
fn a_slot_the_change_does_not_touch_keeps_the_shapes_own_stop() {
    let mut s = blank_session();
    let id = with_stops(&mut s, 3.0, &[(1.0, "left"), (7.0, "left")]);
    change(&mut s, &[id], &[(2.0, "left")], &[(3.0, "left")]);
    assert_eq!(shown(&mut s, id), stops(&[(3.0, "left"), (7.0, "left")]));
}

/// A slot past `to`'s length that `from` had is emptied; a slot past both is kept.
#[test]
fn a_slot_past_the_new_lists_end_that_the_old_had_is_emptied() {
    let mut s = blank_session();
    let id = with_stops(&mut s, 3.0, &[(1.0, "left"), (2.0, "left"), (4.0, "left"), (7.0, "left")]);
    // [2, 5] became [3]: slot 1 takes 3 in, slot 2 is emptied, slots 3 and 4 are past both and stay.
    change(&mut s, &[id], &[(2.0, "left"), (5.0, "left")], &[(3.0, "left")]);
    assert_eq!(shown(&mut s, id), stops(&[(3.0, "left"), (4.0, "left"), (7.0, "left")]));
}

/// The alignment alone changing is a change of the slot: every shape takes it in that slot.
#[test]
fn a_slot_whose_alignment_alone_changed_is_a_changed_slot() {
    let (mut s, first, second) = two_with_stops();
    change(&mut s, &[first, second], &[(1.0, "left")], &[(1.0, "center")]);
    assert_eq!(shown(&mut s, first), stops(&[(1.0, "center")]));
    assert_eq!(shown(&mut s, second), stops(&[(1.0, "center")]), "the second's slot 1 gives way to it, with its 2 in");
}

/// A stop written at a place a shape keeps a stop of takes that stop's place: no place holds two stops.
#[test]
fn a_written_stop_takes_the_place_of_a_kept_stop_at_its_place() {
    let (mut s, first, second) = two_with_stops();
    // [1 in] became [1 in, 2 in Right]: slot 2 is new. The second shape keeps its own 2 in Left in slot 1, and slot 2 writes 2 in Right at that place.
    change(&mut s, &[first, second], &[(1.0, "left")], &[(1.0, "left"), (2.0, "right")]);
    assert_eq!(shown(&mut s, first), stops(&[(1.0, "left"), (2.0, "right")]));
    assert_eq!(shown(&mut s, second), stops(&[(2.0, "right")]));
    assert_eq!(check_session(&s), Ok(()));
}

/// `from` equal to `to` changes nothing: no shape is formatted and there is no undo step. A list is read as it is sorted by place, whatever order it was given in.
#[test]
fn the_same_list_at_the_start_and_the_end_is_no_change() {
    let (mut s, first, second) = two_with_stops();
    let before = doc(&s).clone();
    let steps = undo_steps(&s);
    let made = change(&mut s, &[first, second], &[(2.0, "left")], &[(2.0, "left")]);
    assert_eq!(made["formatted"], json!(0), "{made}");
    let made = change(&mut s, &[first, second], &[], &[]);
    assert_eq!(made["formatted"], json!(0), "{made}");
    let made = run(
        &mut s,
        "text.format",
        json!({ "ids": [first, second], "tabs_slots": { "from": [stop(3.0, "left"), stop(1.0, "left")], "to": [stop(1.0, "left"), stop(3.0, "left")] } }),
    );
    assert_eq!(made["formatted"], json!(0), "{made}");
    assert_eq!(undo_steps(&s), steps);
    assert_eq!(doc(&s), &before);
}

/// A shape that already holds what the slots give writes nothing: only the shapes that change are counted.
#[test]
fn a_shape_that_already_holds_the_result_is_not_counted() {
    let (mut s, first, second) = two_with_stops();
    change(&mut s, &[first, second], &[(2.0, "left")], &[(0.5, "left"), (2.0, "left")]);
    let steps = undo_steps(&s);
    let made = change(&mut s, &[first, second], &[(2.0, "left")], &[(0.5, "left"), (2.0, "left")]);
    assert_eq!(made["formatted"], json!(0), "{made}");
    assert_eq!(undo_steps(&s), steps);
}

/// A shape holding 60 stops takes a new slot in place of its own: it holds 60 still, and nothing is refused.
#[test]
fn a_slot_in_place_of_a_stop_never_passes_60_stops() {
    let mut s = blank_session();
    let sixty: Vec<Value> = (1..=60).map(|n| json!({"position": f64::from(n) * 0.1})).collect();
    let full = labelled(&mut s, 3.0, "Hello");
    run(&mut s, "text.format", json!({ "ids": [full], "tabs": sixty }));
    let other = with_stops(&mut s, 6.0, &[(2.0, "left")]);
    change(&mut s, &[other, full], &[(2.0, "left")], &[(2.0, "left"), (9.0, "left")]);
    let held = shown(&mut s, full);
    assert_eq!(held.as_array().map(Vec::len), Some(60), "slot 2 took the place of the second stop");
    assert!(
        held.as_array().is_some_and(|list| list.iter().any(|s| s["position"] == json!(9.0)) && list.iter().all(|s| s["position"] != json!(0.2))),
        "{held}"
    );
    assert_eq!(shown(&mut s, other), stops(&[(2.0, "left"), (9.0, "left")]));
    assert_eq!(check_session(&s), Ok(()));
}

// ---- a group --------------------------------------------------------------------------------------------------------------------------------------

/// A group takes the slot law on its own stops and gives it to every member, each keeping what the slots do not reach ("the slot law reaches inside a group as well").
#[test]
fn a_group_and_every_member_take_the_changed_slots_and_keep_the_rest() {
    let mut s = blank_session();
    let one = with_stops(&mut s, 3.0, &[(1.0, "left")]);
    let two = with_stops(&mut s, 6.0, &[(2.0, "left")]);
    let group = id_of(&run(&mut s, "shape.group", json!({ "ids": [one, two] })));
    run(&mut s, "text.format", json!({ "ids": [group], "tabs": stops(&[(3.0, "left")]) }));
    // Rectangle 1 then holds a second stop of its own.
    run(&mut s, "text.format", json!({ "ids": [one], "tabs": stops(&[(3.0, "left"), (6.0, "left")]) }));
    // The group's list [3] became [4]: every shape's slot 1 takes 4 in; Rectangle 1's slot 2 (6 in) stays.
    change(&mut s, &[group], &[(3.0, "left")], &[(4.0, "left")]);
    assert_eq!(shown(&mut s, group), stops(&[(4.0, "left")]));
    assert_eq!(shown(&mut s, one), stops(&[(4.0, "left"), (6.0, "left")]));
    assert_eq!(shown(&mut s, two), stops(&[(4.0, "left")]));
}

/// A group inside a group, a member with no text and a member with none of its own stops all take the slots.
#[test]
fn the_slots_reach_every_shape_inside_a_group_at_every_depth() {
    let mut s = blank_session();
    let one = with_stops(&mut s, 3.0, &[(1.0, "left")]);
    let two = with_stops(&mut s, 6.0, &[(2.0, "left")]);
    let bare = drop_shape(&mut s, "rectangle", 9.0, 4.0);
    let inner = id_of(&run(&mut s, "shape.group", json!({ "ids": [one, two] })));
    let outer = id_of(&run(&mut s, "shape.group", json!({ "ids": [inner, bare] })));
    change(&mut s, &[outer], &[], &[(4.0, "left")]);
    for id in [outer, inner, one, two, bare] {
        assert_eq!(shown(&mut s, id), stops(&[(4.0, "left")]), "shape {id}");
    }
}

// ---- a text with several rows ---------------------------------------------------------------------------------------------------------------------

/// A rectangle whose text has two paragraphs, on `Tabs` rows 0 and 1, holding one Left stop each at 1 in and 2 in → the session.
fn two_rows() -> Session {
    let shape = ShapeBuilder::new(1)
        .text_parts(vec![
            TextPart::Pp(0),
            TextPart::Tp(0),
            TextPart::Chars("one\n".into()),
            TextPart::Pp(0),
            TextPart::Tp(1),
            TextPart::Chars("two".into()),
        ])
        .row_cell("Tabs", None, RowKey::Ix(0), "Position0", "1")
        .row_cell("Tabs", None, RowKey::Ix(0), "Alignment0", "0")
        .row_cell("Tabs", None, RowKey::Ix(1), "Position0", "2")
        .row_cell("Tabs", None, RowKey::Ix(1), "Alignment0", "0");
    Session::with_test_document(DocBuilder::new().page(1, PageBuilder::new().shape(shape)).build()).unwrap()
}

/// A text with two `Tabs` rows is given the slots on the first row its text names, and ends with that one row, which both paragraphs name (one row for the text).
#[test]
fn a_text_with_two_rows_takes_the_slots_on_its_first_row_and_keeps_one_row() {
    let mut s = two_rows();
    change(&mut s, &[1], &[(1.0, "left")], &[(1.0, "left"), (3.0, "left")]);
    assert_eq!(shown(&mut s, 1), stops(&[(1.0, "left"), (3.0, "left")]));
    assert_eq!(rows_held(&s, 1), [0], "the other row is taken out");
    let d = doc(&s);
    let at = d.find_shape(diacraft_doc::Owner::Page(1), 1).expect("the shape");
    let markers: Vec<u32> = d
        .shape(&at)
        .and_then(|shape| shape.text.as_ref())
        .map(|t| t.parts.iter().filter_map(|p| if let TextPart::Tp(ix) = p { Some(*ix) } else { None }).collect())
        .unwrap_or_default();
    assert_eq!(markers, [0, 0], "both paragraphs name the one row");
}

/// With no stop at the end, every row goes out.
#[test]
fn the_slots_emptied_take_every_row_of_a_text_out() {
    let mut s = two_rows();
    change(&mut s, &[1], &[(1.0, "left")], &[]);
    assert_eq!(shown(&mut s, 1), json!([]));
    assert!(rows_held(&s, 1).is_empty());
}

/// A row that names more stops than are read refuses the change in words that name the shape, and nothing changes.
#[test]
fn a_row_with_more_stops_than_are_read_refuses_in_words() {
    let mut shape = ShapeBuilder::new(1).text_parts(vec![TextPart::Tp(0), TextPart::Chars("one".into())]);
    for j in 0..61 {
        shape = shape.row_cell("Tabs", None, RowKey::Ix(0), &format!("Position{j}"), &format!("{}", f64::from(j) * 0.1 + 0.1));
    }
    let mut s = Session::with_test_document(DocBuilder::new().page(1, PageBuilder::new().shape(shape)).build()).unwrap();
    let before = doc(&s).clone();
    // A failure of the shape, not a bad parameter: the words are the error's own.
    let e = s
        .execute("text.format", &json!({ "ids": [1], "tabs_slots": slots(&[(1.0, "left")], &[(1.0, "left"), (9.0, "left")]) }))
        .expect_err("refused");
    let words = e.to_string();
    assert!(words.contains("shape 1") && words.contains("60"), "{words}");
    assert_eq!(doc(&s), &before, "nothing changed");
}

// ---- a range, and what is refused -----------------------------------------------------------------------------------------------------------------

/// With a range of characters the one shape takes the slots as it takes `tabs`: for the whole text.
#[test]
fn a_range_takes_the_slots_for_the_whole_text() {
    let mut s = blank_session();
    let id = with_stops(&mut s, 3.0, &[(1.0, "left")]);
    run(&mut s, "text.format", json!({ "ids": [id], "start": 0, "end": 2, "tabs_slots": slots(&[(1.0, "left")], &[(1.0, "left"), (3.0, "left")]) }));
    assert_eq!(shown(&mut s, id), stops(&[(1.0, "left"), (3.0, "left")]));
}

/// `tabs_slots` is refused beside `tabs` or `tabs_add`, and checked as `tabs` is: at most 60 stops in each list, each from 0 to 100 in, no place twice.
#[test]
fn tabs_slots_is_refused_beside_tabs_and_checked_as_tabs_are() {
    let mut s = blank_session();
    let id = with_stops(&mut s, 3.0, &[(1.0, "left")]);
    let ok = slots(&[(1.0, "left")], &[(2.0, "left")]);
    assert!(refused(&mut s, json!({ "ids": [id], "tabs_slots": ok, "tabs": [] })).contains("not both"));
    assert!(refused(&mut s, json!({ "ids": [id], "tabs_slots": ok, "tabs_add": [{"position": 1}] })).contains("not both"));
    assert!(refused(&mut s, json!({ "ids": [id], "tabs_slots": [] })).contains("`tabs_slots` must be an object"));
    assert!(refused(&mut s, json!({ "ids": [id], "tabs_slots": { "from": [] } })).contains("`tabs_slots` must have a `to`"));
    assert!(refused(&mut s, json!({ "ids": [id], "tabs_slots": { "to": [] } })).contains("`tabs_slots` must have a `from`"));
    assert!(
        refused(&mut s, json!({ "ids": [id], "tabs_slots": { "from": [], "to": [{"position": 1}, {"position": 1}] } }))
            .contains("`tabs_slots.to` names the place 1 twice")
    );
    assert!(refused(&mut s, json!({ "ids": [id], "tabs_slots": { "from": [{"position": -1}], "to": [] } })).contains("0 to 100"));
    assert!(refused(&mut s, json!({ "ids": [id], "tabs_slots": { "from": [], "to": [{"position": 101}] } })).contains("0 to 100"));
    assert!(
        refused(&mut s, json!({ "ids": [id], "tabs_slots": { "from": [], "to": [{"position": 1, "alignment": "middle"}] } })).contains("decimal")
    );
    let sixty_one: Vec<Value> = (1..=61).map(|n| json!({"position": f64::from(n) * 0.1})).collect();
    assert!(refused(&mut s, json!({ "ids": [id], "tabs_slots": { "from": sixty_one, "to": [] } })).contains("`tabs_slots.from` holds at most 60"));
    assert!(refused(&mut s, json!({ "ids": [id], "tabs_slots": { "from": [], "to": sixty_one } })).contains("`tabs_slots.to` holds at most 60"));
    assert_eq!(check_session(&s), Ok(()));
}

/// `tabs` and `tabs_add` keep working as they did, for callers that name stops.
#[test]
fn tabs_and_tabs_add_are_as_they_were() {
    let (mut s, first, second) = two_with_stops();
    run(&mut s, "text.format", json!({ "ids": [first, second], "tabs_add": [{"position": 3}] }));
    assert_eq!(shown(&mut s, first), stops(&[(1.0, "left"), (3.0, "left")]));
    run(&mut s, "text.format", json!({ "ids": [first, second], "tabs": [{"position": 5}] }));
    assert_eq!(shown(&mut s, second), stops(&[(5.0, "left")]));
}
