//! The Text dialog's Tabs tab on **one selected shape that holds several**: a group, and a text with several `Tabs` rows ("Stops inside one selected shape: a group,
//! and a text with two `Tabs` rows").
//!
//! * **A group** shows its own stops (`text.settings`), and a whole list (`tabs`) goes to the group itself and to every shape inside it, at every depth, wordless ones included: each holds one `Tabs` row
//!   with the list alone, in one undo step. A stop added to a group (`tabs_add`) makes the group's own list plus the stop the whole list.
//! * **A text with several `Tabs` rows** keeps one row, the first its text names, when the whole list changes, and every paragraph names it; with no stops every row goes out.

use diacraft_doc::{Owner, RowKey, SectionKey, TextPart};
use diacraft_engine::Session;
use diacraft_testkit::build::{DocBuilder, MasterBuilder, PageBuilder, ShapeBuilder};
use serde_json::{Value, json};

use crate::draw::shapes::edit::{doc, drop_shape, id_of};
use crate::support::odg_build::Dir;
use crate::{blank_session, check_session, run};

// ---- helpers --------------------------------------------------------------------------------------------------------------------------------------

/// A rectangle with the words "Hello" and nothing of its own formatted.
fn labelled(s: &mut Session, x: f64, words: &str) -> u32 {
    let id = drop_shape(s, "rectangle", x, 4.0);
    run(s, "shape.set_text", json!({ "id": id, "text": words }));
    id
}

fn stop(position: f64, alignment: &str) -> Value {
    json!({ "position": position, "alignment": alignment })
}

/// A stop list as `text.settings` gives it.
fn stops(list: &[(f64, &str)]) -> Value {
    Value::Array(list.iter().map(|(position, alignment)| stop(*position, alignment)).collect())
}

/// The stops `text.settings` gives for shape `id`, with no character named.
fn shown(s: &mut Session, id: u32) -> Value {
    run(s, "text.settings", json!({ "ids": [id] }))["shapes"][0]["tabs"].clone()
}

/// The stops `text.settings` gives for shape `id` at character `start`.
fn shown_at(s: &mut Session, id: u32, start: usize) -> Value {
    run(s, "text.settings", json!({ "ids": [id], "start": start }))["shapes"][0]["tabs"].clone()
}

fn undo_steps(s: &Session) -> usize {
    s.history().map_or(0, |h| h.undo_len())
}

/// The first page that is not a background (a file opened again may number its pages as it likes).
fn page_of(s: &Session) -> u32 {
    s.document().and_then(|d| d.pages.iter().find(|p| !p.background)).map_or(1, |p| p.id)
}

/// The `IX` of each `Tabs` row the shape holds itself that is not marked deleted, in order.
fn rows_held(s: &Session, id: u32) -> Vec<u32> {
    let d = doc(s);
    let Some(shape) = d.find_shape(Owner::Page(page_of(s)), id).and_then(|at| d.shape(&at)) else { return Vec::new() };
    let Some(section) = shape.sheet.section(&SectionKey::new("Tabs", None)) else { return Vec::new() };
    if section.del {
        return Vec::new();
    }
    section.rows.iter().filter(|row| !row.del).filter_map(|row| if let Some(RowKey::Ix(ix)) = row.key("Tabs") { Some(ix) } else { None }).collect()
}

/// Whether the shape holds the row `ix` of `Tabs` marked deleted (a row a master gives, taken out here).
fn row_deleted(s: &Session, id: u32, ix: u32) -> bool {
    let d = doc(s);
    let Some(shape) = d.find_shape(Owner::Page(page_of(s)), id).and_then(|at| d.shape(&at)) else { return false };
    shape
        .sheet
        .section(&SectionKey::new("Tabs", None))
        .is_some_and(|section| section.rows.iter().any(|row| row.del && row.key("Tabs") == Some(RowKey::Ix(ix))))
}

/// The `Tabs` rows the markers of the shape's own text name, in order of the markers (each marker, even a repeat).
fn markers(s: &Session, id: u32) -> Vec<u32> {
    let d = doc(s);
    let Some(shape) = d.find_shape(Owner::Page(page_of(s)), id).and_then(|at| d.shape(&at)) else { return Vec::new() };
    shape.text.as_ref().map(|t| t.parts.iter().filter_map(|p| if let TextPart::Tp(ix) = p { Some(*ix) } else { None }).collect()).unwrap_or_default()
}

/// Two rectangles with text, the first with one Left stop at 1 in and the second with one at 2 in, grouped: → the session, the group, the first and the second.
fn grouped_pair() -> (Session, u32, u32, u32) {
    let mut s = blank_session();
    let first = labelled(&mut s, 3.0, "Rectangle 1");
    let second = labelled(&mut s, 6.0, "Rectangle 2");
    run(&mut s, "text.format", json!({ "ids": [first], "tabs": [stop(1.0, "left")] }));
    run(&mut s, "text.format", json!({ "ids": [second], "tabs": [stop(2.0, "left")] }));
    let group = id_of(&run(&mut s, "shape.group", json!({ "ids": [first, second] })));
    (s, group, first, second)
}

/// A rectangle whose text has two paragraphs, on `Tabs` rows `a` and `b`, holding one Left stop each at `1 in` and `2 in`: → the document's session and the shape (1).
fn two_rows(a: u32, b: u32) -> Session {
    let shape = ShapeBuilder::new(1)
        .text_parts(vec![
            TextPart::Pp(0),
            TextPart::Tp(a),
            TextPart::Chars("one\n".into()),
            TextPart::Pp(0),
            TextPart::Tp(b),
            TextPart::Chars("two".into()),
        ])
        .row_cell("Tabs", None, RowKey::Ix(a), "Position0", "1")
        .row_cell("Tabs", None, RowKey::Ix(a), "Alignment0", "0")
        .row_cell("Tabs", None, RowKey::Ix(b), "Position0", "2")
        .row_cell("Tabs", None, RowKey::Ix(b), "Alignment0", "0");
    Session::with_test_document(DocBuilder::new().page(1, PageBuilder::new().shape(shape)).build()).unwrap()
}

// ---- a group: its own list ------------------------------------------------------------------------------------------------------------------------

/// A selected group shows its own stops, which are none here: the rectangles' 1 in and 2 in are theirs. A click inside the group on one rectangle shows that one's.
#[test]
fn a_selected_group_shows_its_own_stops_and_not_its_first_members() {
    let (mut s, group, first, second) = grouped_pair();
    assert_eq!(shown(&mut s, group), json!([]), "the group holds no stop of its own");
    assert_eq!(shown_at(&mut s, group, 0), json!([]), "and none at its first character");
    assert_eq!(shown(&mut s, first), stops(&[(1.0, "left")]));
    assert_eq!(shown(&mut s, second), stops(&[(2.0, "left")]), "Rectangle 2 selected alone shows its own 2 in");
    // The group's own row, once it has one, is what the list shows.
    run(&mut s, "text.format", json!({ "ids": [group], "tabs": [stop(4.0, "right")] }));
    assert_eq!(shown(&mut s, group), stops(&[(4.0, "right")]));
}

/// A group whose own sheet holds a row (a file's, say) shows it, whatever its members hold.
#[test]
fn a_group_with_a_row_of_its_own_shows_that_row() {
    let group = ShapeBuilder::new(1)
        .group()
        .row_cell("Tabs", None, RowKey::Ix(0), "Position0", "0.75")
        .row_cell("Tabs", None, RowKey::Ix(0), "Alignment0", "2")
        .child(ShapeBuilder::new(2).text("a").row_cell("Tabs", None, RowKey::Ix(0), "Position0", "1").row_cell(
            "Tabs",
            None,
            RowKey::Ix(0),
            "Alignment0",
            "0",
        ));
    let mut s = Session::with_test_document(DocBuilder::new().page(1, PageBuilder::new().shape(group)).build()).unwrap();
    assert_eq!(shown(&mut s, 1), stops(&[(0.75, "right")]));
    assert_eq!(shown(&mut s, 2), stops(&[(1.0, "left")]));
}

// ---- a group: the whole list ----------------------------------------------------------------------------------------------------------------------

/// Add 3 in Left and OK on the group: the group and both rectangles each hold one `Tabs` row with 3 in Left alone, in one undo step, and one undo gives back the group's empty section
/// and each rectangle's own stop. Then 1 in Right: each holds that alone.
#[test]
fn a_whole_list_on_a_group_goes_to_the_group_and_every_member_in_one_undo_step() {
    let (mut s, group, first, second) = grouped_pair();
    let before = doc(&s).clone();
    let steps = undo_steps(&s);
    let made = run(&mut s, "text.format", json!({ "ids": [group], "tabs": [stop(3.0, "left")] }));
    assert_eq!(made["formatted"], json!(3), "the group and both rectangles: {made}");
    assert_eq!(undo_steps(&s), steps + 1, "one undo step");
    for id in [group, first, second] {
        assert_eq!(rows_held(&s, id), vec![0], "shape {id} holds one row");
        assert_eq!(shown(&mut s, id), stops(&[(3.0, "left")]), "shape {id} holds 3 in Left alone");
    }
    run(&mut s, "edit.undo", json!({}));
    assert_eq!(doc(&s), &before, "one undo gives back the group's empty section and each rectangle's own stop");
    assert_eq!(rows_held(&s, group), Vec::<u32>::new());
    assert_eq!(shown(&mut s, first), stops(&[(1.0, "left")]));
    assert_eq!(shown(&mut s, second), stops(&[(2.0, "left")]));
    // A place Rectangle 1 held, with another alignment: each holds that stop alone.
    let steps = undo_steps(&s);
    run(&mut s, "text.format", json!({ "ids": [group], "tabs": [stop(1.0, "right")] }));
    assert_eq!(undo_steps(&s), steps + 1);
    for id in [group, first, second] {
        assert_eq!(rows_held(&s, id), vec![0], "shape {id}");
        assert_eq!(shown(&mut s, id), stops(&[(1.0, "right")]), "shape {id} holds 1 in Right alone");
    }
    assert_eq!(check_session(&s), Ok(()));
}

/// Remove All on a group takes every row out of the group and its members; the same list again is no change and no undo step.
#[test]
fn an_empty_list_on_a_group_takes_every_row_out_and_the_same_list_again_is_no_change() {
    let (mut s, group, first, second) = grouped_pair();
    let made = run(&mut s, "text.format", json!({ "ids": [group], "tabs": [] }));
    assert_eq!(made["formatted"], json!(2), "the two rectangles held a row, the group none: {made}");
    for id in [group, first, second] {
        assert_eq!(rows_held(&s, id), Vec::<u32>::new(), "shape {id}");
        assert_eq!(shown(&mut s, id), json!([]));
    }
    let steps = undo_steps(&s);
    let again = run(&mut s, "text.format", json!({ "ids": [group], "tabs": [] }));
    assert_eq!(again["formatted"], json!(0), "{again}");
    assert_eq!(undo_steps(&s), steps);
    run(&mut s, "text.format", json!({ "ids": [group], "tabs": [stop(3.0, "left")] }));
    let steps = undo_steps(&s);
    let again = run(&mut s, "text.format", json!({ "ids": [group], "tabs": [stop(3.0, "left")] }));
    assert_eq!(again["formatted"], json!(0), "{again}");
    assert_eq!(undo_steps(&s), steps);
}

/// Our reading: a group inside the group and a member with no text take the list too, at every depth.
#[test]
fn a_nested_group_and_a_wordless_member_take_the_list_too() {
    let inner = ShapeBuilder::new(2)
        .group()
        .child(ShapeBuilder::new(3).text("a").row_cell("Tabs", None, RowKey::Ix(0), "Position0", "1").row_cell(
            "Tabs",
            None,
            RowKey::Ix(0),
            "Alignment0",
            "0",
        ))
        .child(ShapeBuilder::new(4).text("b").row_cell("Tabs", None, RowKey::Ix(0), "Position0", "2").row_cell(
            "Tabs",
            None,
            RowKey::Ix(0),
            "Alignment0",
            "0",
        ));
    let outer = ShapeBuilder::new(1).group().child(inner).child(ShapeBuilder::new(5));
    let mut s = Session::with_test_document(DocBuilder::new().page(1, PageBuilder::new().shape(outer)).build()).unwrap();
    assert_eq!(shown(&mut s, 1), json!([]), "the outer group shows its own, none");
    let made = run(&mut s, "text.format", json!({ "ids": [1], "tabs": [stop(4.0, "center")] }));
    assert_eq!(made["formatted"], json!(5), "the outer group, the inner group, three rectangles: {made}");
    for id in 1..=5 {
        assert_eq!(rows_held(&s, id), vec![0], "shape {id} holds one row");
        assert_eq!(shown(&mut s, id), stops(&[(4.0, "center")]), "shape {id}");
    }
    assert_eq!(check_session(&s), Ok(()));
}

/// A member with `LockFromGroupFormat` is passed over by a list given to its group, and keeps its own stops.
#[test]
fn a_member_that_keeps_its_format_from_the_group_keeps_its_own_stops() {
    let group = ShapeBuilder::new(1)
        .group()
        .child(ShapeBuilder::new(2).text("a").row_cell("Tabs", None, RowKey::Ix(0), "Position0", "1").row_cell(
            "Tabs",
            None,
            RowKey::Ix(0),
            "Alignment0",
            "0",
        ))
        .child(ShapeBuilder::new(3).text("b").cell("LockFromGroupFormat", "1").row_cell("Tabs", None, RowKey::Ix(0), "Position0", "2").row_cell(
            "Tabs",
            None,
            RowKey::Ix(0),
            "Alignment0",
            "0",
        ));
    let mut s = Session::with_test_document(DocBuilder::new().page(1, PageBuilder::new().shape(group)).build()).unwrap();
    run(&mut s, "text.format", json!({ "ids": [1], "tabs": [stop(3.0, "left")] }));
    assert_eq!(shown(&mut s, 1), stops(&[(3.0, "left")]));
    assert_eq!(shown(&mut s, 2), stops(&[(3.0, "left")]));
    assert_eq!(shown(&mut s, 3), stops(&[(2.0, "left")]), "the locked member keeps its 2 in");
}

/// Other formats on a group go where they did: the leaves and the groups that show words, and no wordless group. A `size` and `tabs` together: the size reaches the two rectangles, the list the group as well.
#[test]
fn a_size_given_with_a_list_still_goes_to_the_leaves_alone() {
    let (mut s, group, first, second) = grouped_pair();
    let made = run(&mut s, "text.format", json!({ "ids": [group], "size": 20, "tabs": [stop(3.0, "left")] }));
    assert_eq!(made["formatted"], json!(3), "{made}");
    let sizes = run(&mut s, "shape.formatting", json!({ "ids": [first, second] }));
    assert_eq!(sizes["shapes"][0]["size"], json!(20.0), "{sizes}");
    assert_eq!(sizes["shapes"][1]["size"], json!(20.0), "{sizes}");
    // A size alone on the group formats the two rectangles and writes no row to the group.
    let made = run(&mut s, "text.format", json!({ "ids": [group], "size": 14 }));
    assert_eq!(made["formatted"], json!(2), "{made}");
}

// ---- a group: a stop added ------------------------------------------------------------------------------------------------------------------------

/// Our reading: a stop added to a group makes the group's own list plus the stop the whole list, which goes to the group and everything inside it.
/// The group here holds no stop, so the list is 3 in.
#[test]
fn a_stop_added_to_a_group_makes_its_own_list_plus_the_stop_the_whole_list_of_every_member() {
    let (mut s, group, first, second) = grouped_pair();
    let steps = undo_steps(&s);
    let made = run(&mut s, "text.format", json!({ "ids": [group], "tabs_add": [stop(3.0, "left")] }));
    assert_eq!(made["formatted"], json!(3), "{made}");
    assert_eq!(undo_steps(&s), steps + 1);
    for id in [group, first, second] {
        assert_eq!(rows_held(&s, id), vec![0], "shape {id}");
        assert_eq!(shown(&mut s, id), stops(&[(3.0, "left")]), "shape {id} holds the group's own list (none) and 3 in");
    }
    // Now the group holds 3 in: 5 in added makes 3 and 5 in for each, and 5 in added at a place the group holds takes its alignment.
    run(&mut s, "text.format", json!({ "ids": [group], "tabs_add": [stop(5.0, "right")] }));
    for id in [group, first, second] {
        assert_eq!(shown(&mut s, id), stops(&[(3.0, "left"), (5.0, "right")]), "shape {id}");
    }
    run(&mut s, "text.format", json!({ "ids": [group], "tabs_add": [stop(3.0, "center")] }));
    for id in [group, first, second] {
        assert_eq!(shown(&mut s, id), stops(&[(3.0, "center"), (5.0, "right")]), "shape {id}");
    }
    // A stop the group holds as it is: no change.
    let steps = undo_steps(&s);
    let again = run(&mut s, "text.format", json!({ "ids": [group], "tabs_add": [stop(3.0, "center")] }));
    assert_eq!(again["formatted"], json!(0), "{again}");
    assert_eq!(undo_steps(&s), steps);
}

/// A group beside a shape (the fresh-stop branch): the group's whole list goes to everything inside it, and the shape outside keeps, its own stops and the new one.
#[test]
fn a_stop_added_to_a_group_and_a_shape_outside_it_gives_the_group_a_whole_list_and_the_shape_the_stop_beside_its_own() {
    let (mut s, group, first, second) = grouped_pair();
    let free = labelled(&mut s, 9.0, "Rectangle 4");
    run(&mut s, "text.format", json!({ "ids": [free], "tabs": [stop(4.0, "left")] }));
    let steps = undo_steps(&s);
    let made = run(&mut s, "text.format", json!({ "ids": [group, free], "tabs_add": [stop(5.0, "left")] }));
    assert_eq!(made["formatted"], json!(4), "{made}");
    assert_eq!(undo_steps(&s), steps + 1);
    for id in [group, first, second] {
        assert_eq!(shown(&mut s, id), stops(&[(5.0, "left")]), "shape {id} inside the group: its own list (none) and 5 in");
    }
    assert_eq!(shown(&mut s, free), stops(&[(4.0, "left"), (5.0, "left")]), "the shape outside keeps its 4 in and gains 5 in");
}

/// A group whose whole list would pass 60 stops refuses the command, and nothing changes.
#[test]
fn a_stop_added_to_a_group_past_60_stops_refuses_and_changes_nothing() {
    let (mut s, group, _first, _second) = grouped_pair();
    let sixty: Vec<Value> = (1..=60).map(|n| json!({ "position": f64::from(n) * 0.1 })).collect();
    run(&mut s, "text.format", json!({ "ids": [group], "tabs": sixty }));
    let before = doc(&s).clone();
    let steps = undo_steps(&s);
    let e = s.execute("text.format", &json!({ "ids": [group], "tabs_add": [{ "position": 9 }] })).expect_err("refused");
    assert!(e.to_string().contains("60"), "{e}");
    assert_eq!(doc(&s), &before);
    assert_eq!(undo_steps(&s), steps);
}

// ---- a text with several rows ---------------------------------------------------------------------------------------------------------------------

/// With no character named the list is the first paragraph's stops, and with the caret in the second paragraph its own.
#[test]
fn the_list_of_a_text_with_two_rows_is_the_first_paragraphs_and_at_a_character_that_paragraphs() {
    let mut s = two_rows(0, 1);
    assert_eq!(shown(&mut s, 1), stops(&[(1.0, "left")]));
    assert_eq!(shown_at(&mut s, 1, 0), stops(&[(1.0, "left")]));
    assert_eq!(shown_at(&mut s, 1, 4), stops(&[(2.0, "left")]), "the second paragraph's");
}

/// The shape selected, Add 3 in Left (the list is 1 in and 3 in), then OK: both paragraphs hold 1 in and 3 in Left, in **one** `Tabs` row they both use; one undo gives the two rows back.
#[test]
fn a_whole_list_on_a_text_with_two_rows_leaves_one_row_both_paragraphs_use() {
    let mut s = two_rows(0, 1);
    let before = doc(&s).clone();
    let steps = undo_steps(&s);
    let made = run(&mut s, "text.format", json!({ "ids": [1], "tabs": [stop(1.0, "left"), stop(3.0, "left")] }));
    assert_eq!(made["formatted"], json!(1), "{made}");
    assert_eq!(undo_steps(&s), steps + 1, "one undo step");
    assert_eq!(rows_held(&s, 1), vec![0], "one row, the first the text named");
    assert_eq!(markers(&s, 1), vec![0, 0], "both paragraphs name it");
    assert_eq!(shown_at(&mut s, 1, 0), stops(&[(1.0, "left"), (3.0, "left")]));
    assert_eq!(shown_at(&mut s, 1, 4), stops(&[(1.0, "left"), (3.0, "left")]));
    run(&mut s, "edit.undo", json!({}));
    assert_eq!(doc(&s), &before, "one undo gives the two rows and the paragraphs' own stops back");
    assert_eq!(rows_held(&s, 1), vec![0, 1]);
    assert_eq!(markers(&s, 1), vec![0, 1]);
}

/// The one row is the first the text names, which need not be row 0: rows 3 and 5 leave row 3, and row 5 goes.
#[test]
fn the_row_kept_is_the_first_the_text_names() {
    let mut s = two_rows(3, 5);
    run(&mut s, "text.format", json!({ "ids": [1], "tabs": [stop(2.0, "right")] }));
    assert_eq!(rows_held(&s, 1), vec![3]);
    assert_eq!(markers(&s, 1), vec![3, 3]);
    assert_eq!(shown_at(&mut s, 1, 4), stops(&[(2.0, "right")]));
    assert_eq!(check_session(&s), Ok(()));
}

/// The shape selected, Remove the shown 1 in and OK (the list is empty): neither paragraph holds a stop and the shape holds no `Tabs` row; one undo step.
#[test]
fn an_empty_list_on_a_text_with_two_rows_takes_every_row_out() {
    let mut s = two_rows(0, 1);
    let before = doc(&s).clone();
    let steps = undo_steps(&s);
    let made = run(&mut s, "text.format", json!({ "ids": [1], "tabs": [] }));
    assert_eq!(made["formatted"], json!(1), "{made}");
    assert_eq!(undo_steps(&s), steps + 1);
    assert_eq!(rows_held(&s, 1), Vec::<u32>::new(), "no row");
    assert_eq!(shown_at(&mut s, 1, 0), json!([]));
    assert_eq!(shown_at(&mut s, 1, 4), json!([]));
    run(&mut s, "edit.undo", json!({}));
    assert_eq!(doc(&s), &before);
}

/// A list that is the first row's already still folds the text into that row: the other row goes and its paragraph names the first.
#[test]
fn the_first_rows_own_list_still_leaves_one_row() {
    let mut s = two_rows(0, 1);
    let made = run(&mut s, "text.format", json!({ "ids": [1], "tabs": [stop(1.0, "left")] }));
    assert_eq!(made["formatted"], json!(1), "{made}");
    assert_eq!(rows_held(&s, 1), vec![0]);
    assert_eq!(markers(&s, 1), vec![0, 0]);
    assert_eq!(shown_at(&mut s, 1, 4), stops(&[(1.0, "left")]));
    // And the same list again is no change.
    let steps = undo_steps(&s);
    let again = run(&mut s, "text.format", json!({ "ids": [1], "tabs": [stop(1.0, "left")] }));
    assert_eq!(again["formatted"], json!(0), "{again}");
    assert_eq!(undo_steps(&s), steps);
}

/// A text naming one row is as it was: the row is written in place and the markers stay.
#[test]
fn a_text_with_one_row_is_written_in_place() {
    let shape = ShapeBuilder::new(1)
        .text_parts(vec![TextPart::Tp(2), TextPart::Chars("one\n".into()), TextPart::Tp(2), TextPart::Chars("two".into())])
        .row_cell("Tabs", None, RowKey::Ix(2), "Position0", "1")
        .row_cell("Tabs", None, RowKey::Ix(2), "Alignment0", "0");
    let mut s = Session::with_test_document(DocBuilder::new().page(1, PageBuilder::new().shape(shape)).build()).unwrap();
    run(&mut s, "text.format", json!({ "ids": [1], "tabs": [stop(3.0, "left")] }));
    assert_eq!(rows_held(&s, 1), vec![2]);
    assert_eq!(markers(&s, 1), vec![2, 2]);
    assert_eq!(shown(&mut s, 1), stops(&[(3.0, "left")]));
}

/// A row a master gives is deleted here (`Del`), as a row that is not the shape's own is: the master keeps it, and the shape's text names the first row alone.
#[test]
fn a_row_a_master_gives_is_deleted_when_the_text_folds_into_one() {
    let master = MasterBuilder::new().shape(
        ShapeBuilder::new(5)
            .row_cell("Tabs", None, RowKey::Ix(0), "Position0", "1")
            .row_cell("Tabs", None, RowKey::Ix(0), "Alignment0", "0")
            .row_cell("Tabs", None, RowKey::Ix(1), "Position0", "2")
            .row_cell("Tabs", None, RowKey::Ix(1), "Alignment0", "0"),
    );
    let shape = ShapeBuilder::new(10).master(1).text_parts(vec![
        TextPart::Tp(0),
        TextPart::Chars("one\n".into()),
        TextPart::Tp(1),
        TextPart::Chars("two".into()),
    ]);
    let mut s = Session::with_test_document(DocBuilder::new().master(1, master).page(1, PageBuilder::new().shape(shape)).build()).unwrap();
    assert_eq!(shown_at(&mut s, 10, 4), stops(&[(2.0, "left")]), "row 1 of the master");
    run(&mut s, "text.format", json!({ "ids": [10], "tabs": [stop(1.0, "left"), stop(3.0, "left")] }));
    assert_eq!(markers(&s, 10), vec![0, 0]);
    assert!(row_deleted(&s, 10, 1), "the master's row 1 is deleted on the shape");
    assert_eq!(shown_at(&mut s, 10, 0), stops(&[(1.0, "left"), (3.0, "left")]));
    assert_eq!(shown_at(&mut s, 10, 4), stops(&[(1.0, "left"), (3.0, "left")]));
}

/// A stop added (`tabs_add`) keeps its per-row rule on a text with several rows: each row gains the stop beside its own, and the markers stay (not measured for several rows).
#[test]
fn a_stop_added_to_a_text_with_two_rows_still_goes_to_each_row() {
    let mut s = two_rows(0, 1);
    run(&mut s, "text.format", json!({ "ids": [1], "tabs_add": [stop(3.0, "left")] }));
    assert_eq!(rows_held(&s, 1), vec![0, 1]);
    assert_eq!(markers(&s, 1), vec![0, 1]);
    assert_eq!(shown_at(&mut s, 1, 0), stops(&[(1.0, "left"), (3.0, "left")]));
    assert_eq!(shown_at(&mut s, 1, 4), stops(&[(2.0, "left"), (3.0, "left")]));
}

/// A range of characters with `tabs` (the dialog over selected text) writes the whole text as a whole list does: one row.
#[test]
fn a_list_given_with_a_range_still_leaves_the_text_one_row() {
    let mut s = two_rows(0, 1);
    run(&mut s, "text.format", json!({ "ids": [1], "start": 4, "end": 7, "tabs": [stop(3.0, "left")] }));
    assert_eq!(rows_held(&s, 1), vec![0]);
    assert_eq!(markers(&s, 1), vec![0, 0]);
}

/// A shape that holds several rows and is also inside a group that is given a whole list is folded to one row, as the shape on its own is.
#[test]
fn a_member_with_two_rows_inside_a_group_is_folded_to_one() {
    let member = ShapeBuilder::new(2)
        .text_parts(vec![TextPart::Tp(0), TextPart::Chars("one\n".into()), TextPart::Tp(1), TextPart::Chars("two".into())])
        .row_cell("Tabs", None, RowKey::Ix(0), "Position0", "1")
        .row_cell("Tabs", None, RowKey::Ix(0), "Alignment0", "0")
        .row_cell("Tabs", None, RowKey::Ix(1), "Position0", "2")
        .row_cell("Tabs", None, RowKey::Ix(1), "Alignment0", "0");
    let group = ShapeBuilder::new(1).group().child(member).child(ShapeBuilder::new(3).text("b"));
    let mut s = Session::with_test_document(DocBuilder::new().page(1, PageBuilder::new().shape(group)).build()).unwrap();
    run(&mut s, "text.format", json!({ "ids": [1], "tabs": [stop(3.0, "left")] }));
    assert_eq!(rows_held(&s, 2), vec![0]);
    assert_eq!(markers(&s, 2), vec![0, 0]);
    assert_eq!(rows_held(&s, 1), vec![0]);
    assert_eq!(rows_held(&s, 3), vec![0]);
}

// ---- saved and opened again -----------------------------------------------------------------------------------------------------------------------

/// Opens the file `path` in a session of its own.
fn reopened(path: &str) -> Session {
    let mut s = Session::isolated();
    run(&mut s, "file.open", json!({ "path": path }));
    s
}

/// **Round trip**: the group case and the two-row case, saved as `.vsdx` and opened again, read back the same rows: one row on each shape of the group, one row on the text.
#[test]
fn a_group_and_a_text_with_two_rows_are_read_back_from_a_vsdx_file_as_one_row_each() {
    let dir = Dir::new();
    let (mut s, group, first, second) = grouped_pair();
    run(&mut s, "text.format", json!({ "ids": [group], "tabs": [stop(3.0, "left")] }));
    let path = dir.path("group.vsdx");
    run(&mut s, "file.save_as", json!({ "path": path }));
    let mut back = reopened(&path);
    for id in [group, first, second] {
        assert_eq!(rows_held(&back, id), vec![0], "shape {id} holds one row");
        assert_eq!(shown(&mut back, id), stops(&[(3.0, "left")]), "shape {id} holds 3 in Left alone");
    }
    let mut rows = two_rows(0, 1);
    run(&mut rows, "text.format", json!({ "ids": [1], "tabs": [stop(1.0, "left"), stop(3.0, "left")] }));
    let path = dir.path("rows.vsdx");
    run(&mut rows, "file.save_as", json!({ "path": path }));
    let mut back = reopened(&path);
    assert_eq!(rows_held(&back, 1), vec![0], "one row on the text");
    assert_eq!(markers(&back, 1), vec![0, 0], "both paragraphs name it");
    assert_eq!(shown_at(&mut back, 1, 0), stops(&[(1.0, "left"), (3.0, "left")]));
    assert_eq!(shown_at(&mut back, 1, 4), stops(&[(1.0, "left"), (3.0, "left")]));
}
