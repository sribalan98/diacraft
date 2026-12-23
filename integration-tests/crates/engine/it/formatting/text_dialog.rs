//! The Text dialog's cells: `text.format` writes the Character tab's and the Font tab's new
//! boxes (`Pos`, `LangID`, `ColorTrans`, `FontScale`, `Letterspace`), the Paragraph tab's indents and spacing (`IndLeft`, `IndRight`, `IndFirst`, `SpBefore`,
//! `SpAfter`, `SpLine`), the Tabs tab's stops (`Tabs` row `Position<j>` and `Alignment<j>`, and `DefaultTabStop`), the Bullets tab's boxes (`BulletStr`,
//! `BulletFontSize`, `TextPosAfterBullet`) and the Text Block tab's margins; `text.settings` reads them back as the dialog shows them. Each call is one undo
//! step, and a value out of range is refused in words with the drawing untouched.

use diacraft_doc::{CellAddr, Lookup, Owner, RowKey, TextPart};
use diacraft_engine::Session;
use diacraft_testkit::build::{DocBuilder, PageBuilder, ShapeBuilder};
use serde_json::{Value, json};

use crate::draw::shapes::edit::{doc, drop_shape};
use crate::{bad_params_msg, blank_session, check_session, run};

/// A rectangle with the text "Hello" and nothing of its own formatted.
/// A rectangle drawn with the Rectangle tool, which holds the document's default cells (the Basic Shapes
/// Rectangle holds its own text size), with the words "Hello" → the session and its id.
fn drawn_labelled() -> (Session, u32) {
    let mut s = blank_session();
    let made = run(&mut s, "shape.draw", json!({ "page": 1, "tool": "rectangle", "points": [[3.0, 4.0], [5.0, 5.0]] }));
    let id = u32::try_from(made["id"].as_u64().unwrap()).unwrap();
    run(&mut s, "shape.set_text", json!({ "id": id, "text": "Hello" }));
    (s, id)
}

fn labelled() -> (Session, u32) {
    let mut s = blank_session();
    let id = drop_shape(&mut s, "rectangle", 3.0, 4.0);
    run(&mut s, "shape.set_text", json!({ "id": id, "text": "Hello" }));
    (s, id)
}

/// The value the shape holds itself in row `ix` of `section` (`None` for a cell directly under the shape), as text.
fn held(s: &Session, id: u32, section: Option<&str>, ix: u32, name: &str) -> Option<String> {
    let d = doc(s);
    let shape = d.shape(&d.find_shape(Owner::Page(1), id)?)?;
    let addr = match section {
        Some(section) => CellAddr::in_row(section, None, RowKey::Ix(ix), name),
        None => CellAddr::direct(name),
    };
    match shape.sheet.lookup(&addr) {
        Lookup::Found(c) => c.value.as_ref().map(|v| v.text().to_owned()),
        _ => None,
    }
}

fn held_number(s: &Session, id: u32, section: Option<&str>, ix: u32, name: &str) -> Option<f64> {
    held(s, id, section, ix, name).and_then(|t| t.parse::<f64>().ok())
}

fn near(a: Option<f64>, b: f64) -> bool {
    a.is_some_and(|a| (a - b).abs() < 1.0e-6)
}

/// What `text.settings` says of the one shape.
fn settings(s: &mut Session, id: u32) -> Value {
    run(s, "text.settings", json!({ "ids": [id] }))["shapes"][0].clone()
}

fn refused(s: &mut Session, params: Value) -> String {
    let before = doc(s).clone();
    let e = s.execute("text.format", &params).expect_err("refused");
    assert_eq!(doc(s), &before, "a refusal changes nothing");
    bad_params_msg(&e).to_owned()
}

fn undo_steps(s: &Session) -> usize {
    s.history().map_or(0, |h| h.undo_len())
}

// ---- V5: what the dialog shows for a rectangle whose text has the default cells ------------------------------------------------------------------

/// A rectangle whose text has the default cells shows 12 pt, Scale 100%, Spacing Normal (0), Alignment Centered, indents 0, Before and After 0 pt,
/// Line 120%, the vertical alignment Middle, margins 4 pt and Bullets None.
#[test]
fn v5_a_rectangle_with_default_cells_reads_as_the_census_saw_it() {
    // The rectangle has the default cells: one drawn with the Rectangle tool.
    let (mut s, id) = drawn_labelled();
    let got = settings(&mut s, id);
    assert_eq!(got["position"], json!("normal"), "{got}");
    assert!(near(got["scale"].as_f64(), 100.0), "{got}");
    assert!(near(got["spacing"].as_f64(), 0.0), "{got}");
    assert!(near(got["transparency"].as_f64(), 0.0), "{got}");
    for key in ["ind_left", "ind_right", "ind_first", "space_before", "space_after"] {
        assert!(near(got[key].as_f64(), 0.0), "{key}: {got}");
    }
    assert!(near(got["line_spacing"].as_f64(), 120.0), "{got}");
    assert!(got["line_height"].is_null(), "{got}");
    assert_eq!(got["bullet"], json!(0), "{got}");
    assert_eq!(got["bullet_chars"], json!(""), "{got}");
    assert!(near(got["bullet_size"].as_f64(), 100.0), "{got}");
    assert!(near(got["text_position"].as_f64(), 0.0), "{got}");
    assert_eq!(got["tabs"], json!([]), "{got}");
    assert!(near(got["default_tab"].as_f64(), 0.5), "{got}");
    for key in ["margin_left", "margin_right", "margin_top", "margin_bottom"] {
        assert!(near(got[key].as_f64(), 4.0), "{key}: {got}");
    }
    let look = run(&mut s, "shape.formatting", json!({ "ids": [id] }))["shapes"][0].clone();
    // The root holds 0.1666667 inch: 12 points to a few millionths.
    assert!(
        look["size"].as_f64().is_some_and(|size| (size - 12.0).abs() < 1.0e-3)
            && look["align"] == json!("center")
            && look["valign"] == json!("middle"),
        "{look}"
    );
}

// ---- the Character tab and the Font tab's new boxes ----------------------------------------------------------------------------------------------

#[test]
fn position_language_transparency_scale_and_spacing_write_their_character_cells_in_one_undo_step() {
    let (mut s, id) = labelled();
    let steps = undo_steps(&s);
    let before = doc(&s).clone();
    run(
        &mut s,
        "text.format",
        json!({ "ids": [id], "position": "superscript", "language": "fr-fr", "transparency": 50, "scale": 150, "spacing": 2 }),
    );
    assert_eq!(undo_steps(&s), steps + 1, "one undo step");
    assert_eq!(held(&s, id, Some("Character"), 0, "Pos").as_deref(), Some("1"));
    assert_eq!(held(&s, id, Some("Character"), 0, "LangID").as_deref(), Some("fr-FR"), "the tag in its canonical case");
    assert!(near(held_number(&s, id, Some("Character"), 0, "ColorTrans"), 0.5));
    assert!(near(held_number(&s, id, Some("Character"), 0, "FontScale"), 1.5));
    assert!(near(held_number(&s, id, Some("Character"), 0, "Letterspace"), 2.0 / 72.0), "Letterspace holds paper inches");
    let got = settings(&mut s, id);
    assert_eq!(got["position"], json!("superscript"), "{got}");
    assert_eq!(got["language"], json!("fr-FR"), "{got}");
    assert!(near(got["transparency"].as_f64(), 50.0) && near(got["scale"].as_f64(), 150.0) && near(got["spacing"].as_f64(), 2.0), "{got}");
    run(&mut s, "text.format", json!({ "ids": [id], "position": "subscript" }));
    assert_eq!(held(&s, id, Some("Character"), 0, "Pos").as_deref(), Some("2"));
    run(&mut s, "edit.undo", json!({}));
    run(&mut s, "edit.undo", json!({}));
    assert_eq!(doc(&s), &before, "two undo steps take both calls back");
    assert_eq!(check_session(&s), Ok(()));
}

/// Spacing Expanded by 1584 points and Condensed by 1584 are both accepted as the ends of the range; past them is refused.
#[test]
fn v3_spacing_takes_1584_points_either_way_and_no_more() {
    let (mut s, id) = labelled();
    run(&mut s, "text.format", json!({ "ids": [id], "spacing": 1584 }));
    assert!(near(held_number(&s, id, Some("Character"), 0, "Letterspace"), 22.0));
    run(&mut s, "text.format", json!({ "ids": [id], "spacing": -1584 }));
    assert!(near(held_number(&s, id, Some("Character"), 0, "Letterspace"), -22.0));
    assert!(refused(&mut s, json!({ "ids": [id], "spacing": 1584.5 })).contains("spacing"));
    assert!(refused(&mut s, json!({ "ids": [id], "spacing": -1600 })).contains("1584"));
}

#[test]
fn the_character_boxes_refuse_what_is_out_of_range_in_words() {
    let (mut s, id) = labelled();
    assert!(refused(&mut s, json!({ "ids": [id], "scale": 0 })).contains("scale"));
    assert!(refused(&mut s, json!({ "ids": [id], "scale": 601 })).contains("600"));
    assert!(refused(&mut s, json!({ "ids": [id], "transparency": 101 })).contains("transparency"));
    assert!(refused(&mut s, json!({ "ids": [id], "position": "up" })).contains("superscript"));
    assert!(refused(&mut s, json!({ "ids": [id], "language": "not a tag" })).contains("language"));
}

// ---- the Paragraph tab: indents and spacing ------------------------------------------------------------------------------------------------------

#[test]
fn indents_and_spacing_write_their_paragraph_cells() {
    let (mut s, id) = labelled();
    run(
        &mut s,
        "text.format",
        json!({ "ids": [id], "ind_left": 0.5, "ind_right": 0.25, "ind_first": -0.25, "space_before": 6, "space_after": 3, "line_spacing": 150 }),
    );
    assert!(near(held_number(&s, id, Some("Paragraph"), 0, "IndLeft"), 0.5));
    assert!(near(held_number(&s, id, Some("Paragraph"), 0, "IndRight"), 0.25));
    assert!(near(held_number(&s, id, Some("Paragraph"), 0, "IndFirst"), -0.25));
    assert!(near(held_number(&s, id, Some("Paragraph"), 0, "SpBefore"), 6.0 / 72.0), "SpBefore holds paper inches");
    assert!(near(held_number(&s, id, Some("Paragraph"), 0, "SpAfter"), 3.0 / 72.0));
    assert!(near(held_number(&s, id, Some("Paragraph"), 0, "SpLine"), -1.5), "a percentage is a negative share");
    let got = settings(&mut s, id);
    assert!(near(got["ind_left"].as_f64(), 0.5) && near(got["ind_first"].as_f64(), -0.25) && near(got["space_before"].as_f64(), 6.0), "{got}");
    assert!(near(got["line_spacing"].as_f64(), 150.0) && got["line_height"].is_null(), "{got}");
    run(&mut s, "text.format", json!({ "ids": [id], "line_height": 14 }));
    assert!(near(held_number(&s, id, Some("Paragraph"), 0, "SpLine"), 14.0 / 72.0), "an exact height is a positive distance");
    let got = settings(&mut s, id);
    assert!(near(got["line_height"].as_f64(), 14.0) && got["line_spacing"].is_null(), "{got}");
    assert!(refused(&mut s, json!({ "ids": [id], "line_spacing": 120, "line_height": 12 })).contains("not both"));
    assert!(refused(&mut s, json!({ "ids": [id], "indent": "increase", "ind_left": 1 })).contains("not both"));
    assert!(refused(&mut s, json!({ "ids": [id], "space_before": -1 })).contains("space_before"));
    assert!(refused(&mut s, json!({ "ids": [id], "line_spacing": 0 })).contains("line_spacing"));
    assert!(refused(&mut s, json!({ "ids": [id], "ind_left": 101 })).contains("ind_left"));
    assert_eq!(check_session(&s), Ok(()));
}

/// An indent given with a bullet wins over the hanging form a bullet brings (keeps a paragraph's own indent).
#[test]
fn an_indent_given_with_a_bullet_is_the_one_written() {
    let (mut s, id) = labelled();
    run(&mut s, "text.format", json!({ "ids": [id], "bullet": 1, "ind_left": 0.5, "ind_first": -0.5 }));
    assert!(near(held_number(&s, id, Some("Paragraph"), 0, "IndLeft"), 0.5));
    assert!(near(held_number(&s, id, Some("Paragraph"), 0, "IndFirst"), -0.5));
}

// ---- the Text Block tab: margins -----------------------------------------------------------------------------------------------------------------

#[test]
fn margins_write_the_block_cells_in_paper_inches() {
    let (mut s, id) = labelled();
    run(&mut s, "text.format", json!({ "ids": [id], "margin_left": 8, "margin_top": 2 }));
    assert!(near(held_number(&s, id, None, 0, "LeftMargin"), 8.0 / 72.0));
    assert!(near(held_number(&s, id, None, 0, "TopMargin"), 2.0 / 72.0));
    let got = settings(&mut s, id);
    assert!(near(got["margin_left"].as_f64(), 8.0) && near(got["margin_right"].as_f64(), 4.0), "{got}");
    assert!(refused(&mut s, json!({ "ids": [id], "margin_left": -1 })).contains("margin_left"));
}

// ---- the Tabs tab --------------------------------------------------------------------------------------------------------------------------------

#[test]
fn tab_stops_are_written_as_one_row_and_the_default_distance_as_the_block_cell() {
    let (mut s, id) = labelled();
    run(
        &mut s,
        "text.format",
        json!({ "ids": [id], "tabs": [{"position": 3, "alignment": "decimal"}, {"position": 1, "alignment": "left"}], "default_tab": 0.75 }),
    );
    // The stops in order of their place (positions rise).
    assert!(near(held_number(&s, id, Some("Tabs"), 0, "Position0"), 1.0));
    assert_eq!(held(&s, id, Some("Tabs"), 0, "Alignment0").as_deref(), Some("0"));
    assert!(near(held_number(&s, id, Some("Tabs"), 0, "Position1"), 3.0));
    assert_eq!(held(&s, id, Some("Tabs"), 0, "Alignment1").as_deref(), Some("3"));
    assert!(near(held_number(&s, id, None, 0, "DefaultTabStop"), 0.75));
    let got = settings(&mut s, id);
    assert_eq!(got["tabs"], json!([{"position": 1.0, "alignment": "left"}, {"position": 3.0, "alignment": "decimal"}]), "{got}");
    assert!(near(got["default_tab"].as_f64(), 0.75), "{got}");
    // Remove one: the row holds the one left and no cell of the other.
    run(&mut s, "text.format", json!({ "ids": [id], "tabs": [{"position": 1, "alignment": "center"}] }));
    assert_eq!(held(&s, id, Some("Tabs"), 0, "Alignment0").as_deref(), Some("1"));
    assert_eq!(held(&s, id, Some("Tabs"), 0, "Position1"), None);
    // Remove All.
    run(&mut s, "text.format", json!({ "ids": [id], "tabs": [] }));
    assert_eq!(settings(&mut s, id)["tabs"], json!([]));
    let sixty_one: Vec<Value> = (1..=61).map(|n| json!({"position": f64::from(n) * 0.1, "alignment": "left"})).collect();
    assert!(refused(&mut s, json!({ "ids": [id], "tabs": sixty_one })).contains("60"));
    assert!(refused(&mut s, json!({ "ids": [id], "tabs": [{"position": 1, "alignment": "middle"}] })).contains("decimal"));
    assert!(refused(&mut s, json!({ "ids": [id], "tabs": [{"position": 1}, {"position": 1}] })).contains("twice"));
    assert!(refused(&mut s, json!({ "ids": [id], "default_tab": 0 })).contains("default_tab"));
    assert_eq!(check_session(&s), Ok(()));
}

/// Stops that are already as asked write nothing, and so make no undo step.
#[test]
fn the_same_stops_again_are_no_change() {
    let (mut s, id) = labelled();
    run(&mut s, "text.format", json!({ "ids": [id], "tabs": [{"position": 1, "alignment": "right"}] }));
    let steps = undo_steps(&s);
    run(&mut s, "text.format", json!({ "ids": [id], "tabs": [{"position": 1, "alignment": "right"}] }));
    assert_eq!(undo_steps(&s), steps);
}

// ---- tabs_add: a stop added to each shape's own list -----------------------------------------------------

/// The stops of shape `id` as `text.settings` gives them.
fn stops_of(s: &mut Session, id: u32) -> Value {
    settings(s, id)["tabs"].clone()
}

/// A stop list as `text.settings` gives it: a place and an alignment each.
fn stops(list: &[(f64, &str)]) -> Value {
    Value::Array(list.iter().map(|(position, align)| json!({"position": position, "alignment": align})).collect())
}

/// Two rectangles with text, the first with one Left stop at 1 in and the second with one at 2 in (the drawing).
fn two_with_stops() -> (Session, u32, u32) {
    let (mut s, first) = labelled();
    let second = drop_shape(&mut s, "rectangle", 6.0, 4.0);
    run(&mut s, "shape.set_text", json!({ "id": second, "text": "World" }));
    run(&mut s, "text.format", json!({ "ids": [first], "tabs": [{"position": 1, "alignment": "left"}] }));
    run(&mut s, "text.format", json!({ "ids": [second], "tabs": [{"position": 2, "alignment": "left"}] }));
    (s, first, second)
}

/// A stop added to a selection goes to each shape's own list, in one undo step.
#[test]
fn tabs_add_gives_each_shape_the_stop_beside_its_own_in_one_undo_step() {
    let (mut s, first, second) = two_with_stops();
    let before = doc(&s).clone();
    let steps = undo_steps(&s);
    let made = run(&mut s, "text.format", json!({ "ids": [second, first], "tabs_add": [{"position": 3}] }));
    assert_eq!(made["formatted"], json!(2), "{made}");
    assert_eq!(undo_steps(&s), steps + 1, "one undo step for both shapes");
    assert_eq!(stops_of(&mut s, first), stops(&[(1.0, "left"), (3.0, "left")]), "the first shape keeps its 1 in and gains 3 in");
    assert_eq!(stops_of(&mut s, second), stops(&[(2.0, "left"), (3.0, "left")]), "the second keeps its 2 in and gains 3 in");
    run(&mut s, "edit.undo", json!({}));
    assert_eq!(doc(&s), &before, "one undo gives each shape its own list back");
    assert_eq!(stops_of(&mut s, first), stops(&[(1.0, "left")]));
    assert_eq!(stops_of(&mut s, second), stops(&[(2.0, "left")]));
    assert_eq!(check_session(&s), Ok(()));
}

/// A stop at a place a shape already holds takes that stop's place on that shape: no place holds two stops.
#[test]
fn tabs_add_at_a_place_a_shape_holds_takes_that_stops_place_on_it() {
    let (mut s, first, second) = two_with_stops();
    run(&mut s, "text.format", json!({ "ids": [first, second], "tabs_add": [{"position": 2, "alignment": "right"}] }));
    assert_eq!(stops_of(&mut s, first), stops(&[(1.0, "left"), (2.0, "right")]), "the first gains the stop");
    assert_eq!(stops_of(&mut s, second), stops(&[(2.0, "right")]), "the second's stop at 2 in takes the new alignment");
    assert_eq!(check_session(&s), Ok(()));
}

/// Stops a shape has already, as they are, are no change: no undo step, and an empty list adds nothing.
#[test]
fn tabs_add_of_what_every_shape_has_is_no_change() {
    let (mut s, first, second) = two_with_stops();
    run(&mut s, "text.format", json!({ "ids": [first, second], "tabs_add": [{"position": 3}] }));
    let before = doc(&s).clone();
    let steps = undo_steps(&s);
    for params in [json!({ "ids": [first, second], "tabs_add": [{"position": 3}] }), json!({ "ids": [first, second], "tabs_add": [] })] {
        let made = run(&mut s, "text.format", params);
        assert_eq!(made["formatted"], json!(0), "{made}");
    }
    assert_eq!(undo_steps(&s), steps);
    assert_eq!(doc(&s), &before);
}

/// A shape that would pass 60 stops refuses the whole command, in words that name it, and nothing changes.
#[test]
fn tabs_add_past_60_stops_on_one_shape_refuses_the_command_and_changes_nothing() {
    let (mut s, first, second) = two_with_stops();
    let sixty: Vec<Value> = (1..=60).map(|n| json!({"position": f64::from(n) * 0.1})).collect();
    run(&mut s, "text.format", json!({ "ids": [first], "tabs": sixty }));
    let before = doc(&s).clone();
    let steps = undo_steps(&s);
    let e = s.execute("text.format", &json!({ "ids": [second, first], "tabs_add": [{"position": 9}] })).expect_err("refused");
    let words = e.to_string();
    assert!(words.contains(&format!("shape {first}")) && words.contains("60"), "{words}");
    assert_eq!(doc(&s), &before, "the second shape, named first, is not changed either");
    assert_eq!(undo_steps(&s), steps);
    // A stop at a place the full shape holds replaces it: it holds 60 still, and the other shape gains it.
    run(&mut s, "text.format", json!({ "ids": [second, first], "tabs_add": [{"position": 0.1, "alignment": "center"}] }));
    assert_eq!(stops_of(&mut s, first).as_array().map(Vec::len), Some(60));
    assert_eq!(stops_of(&mut s, first)[0]["alignment"], json!("center"));
    assert_eq!(stops_of(&mut s, second), stops(&[(0.1, "center"), (2.0, "left")]));
    assert_eq!(check_session(&s), Ok(()));
}

/// `tabs` and `tabs_add` together are refused, and each stop of `tabs_add` is checked as a stop of `tabs` is.
#[test]
fn tabs_add_is_refused_with_tabs_and_checked_as_tabs_are() {
    let (mut s, id) = labelled();
    assert!(refused(&mut s, json!({ "ids": [id], "tabs": [], "tabs_add": [{"position": 1}] })).contains("not both"));
    assert!(refused(&mut s, json!({ "ids": [id], "tabs_add": [{"position": 1}, {"position": 1}] })).contains("`tabs_add` names the place 1 twice"));
    assert!(refused(&mut s, json!({ "ids": [id], "tabs_add": [{"position": -1}] })).contains("0 to 100"));
    assert!(refused(&mut s, json!({ "ids": [id], "tabs_add": [{"position": 101}] })).contains("0 to 100"));
    assert!(refused(&mut s, json!({ "ids": [id], "tabs_add": {"position": 1} })).contains("`tabs_add` must be an array"));
    assert!(refused(&mut s, json!({ "ids": [id], "tabs_add": [{"alignment": "left"}] })).contains("`tabs_add` must have a `position`"));
    assert!(refused(&mut s, json!({ "ids": [id], "tabs_add": [{"position": 1, "alignment": "middle"}] })).contains("decimal"));
    let sixty_one: Vec<Value> = (1..=61).map(|n| json!({"position": f64::from(n) * 0.1})).collect();
    assert!(refused(&mut s, json!({ "ids": [id], "tabs_add": sixty_one })).contains("`tabs_add` holds at most 60"));
}

/// A text from a file that names two `Tabs` rows: each row gains the stop beside its own.
#[test]
fn tabs_add_gives_the_stop_to_every_tabs_row_the_text_names() {
    let shape = ShapeBuilder::new(1)
        .text_parts(vec![TextPart::Tp(0), TextPart::Chars("a".into()), TextPart::Tp(1), TextPart::Chars("b".into())])
        .row_cell("Tabs", None, RowKey::Ix(0), "Position0", "1")
        .row_cell("Tabs", None, RowKey::Ix(0), "Alignment0", "0")
        .row_cell("Tabs", None, RowKey::Ix(1), "Position0", "2")
        .row_cell("Tabs", None, RowKey::Ix(1), "Alignment0", "2");
    let mut s = Session::with_test_document(DocBuilder::new().page(1, PageBuilder::new().shape(shape)).build()).unwrap();
    run(&mut s, "text.format", json!({ "ids": [1], "tabs_add": [{"position": 3}] }));
    for (ix, own, align) in [(0, 1.0, "0"), (1, 2.0, "2")] {
        assert!(near(held_number(&s, 1, Some("Tabs"), ix, "Position0"), own), "row {ix} keeps its stop");
        assert_eq!(held(&s, 1, Some("Tabs"), ix, "Alignment0").as_deref(), Some(align), "row {ix} keeps its alignment");
        assert!(near(held_number(&s, 1, Some("Tabs"), ix, "Position1"), 3.0), "row {ix} gains the stop");
        assert_eq!(held(&s, 1, Some("Tabs"), ix, "Alignment1").as_deref(), Some("0"));
    }
}

/// A row from a file with more than 60 stops is read as 60: writing it again would drop the rest, so adding to it is refused.
#[test]
fn tabs_add_refuses_a_row_holding_more_stops_than_a_text_has() {
    let mut shape = ShapeBuilder::new(1).text("a");
    for j in 0..61 {
        shape = shape.row_cell("Tabs", None, RowKey::Ix(0), &format!("Position{j}"), &format!("{}", f64::from(j) * 0.1));
    }
    let mut s = Session::with_test_document(DocBuilder::new().page(1, PageBuilder::new().shape(shape)).build()).unwrap();
    let before = doc(&s).clone();
    let e = s.execute("text.format", &json!({ "ids": [1], "tabs_add": [{"position": 0.1, "alignment": "right"}] })).expect_err("refused");
    assert!(e.to_string().contains("shape 1") && e.to_string().contains("60"), "{e}");
    assert_eq!(doc(&s), &before);
}

// ---- the Bullets tab -----------------------------------------------------------------------------------------------------------------------------

#[test]
fn bullet_characters_size_and_text_position_write_their_paragraph_cells() {
    let (mut s, id) = labelled();
    run(&mut s, "text.format", json!({ "ids": [id], "bullet": 1, "bullet_chars": "»", "bullet_size": 80, "text_position": 0.3 }));
    assert_eq!(held(&s, id, Some("Paragraph"), 0, "Bullet").as_deref(), Some("1"));
    assert_eq!(held(&s, id, Some("Paragraph"), 0, "BulletStr").as_deref(), Some("»"));
    assert!(near(held_number(&s, id, Some("Paragraph"), 0, "BulletFontSize"), -0.8), "a percentage is a negative share");
    assert!(near(held_number(&s, id, Some("Paragraph"), 0, "TextPosAfterBullet"), 0.3));
    let got = settings(&mut s, id);
    assert_eq!(got["bullet_chars"], json!("»"), "{got}");
    assert!(near(got["bullet_size"].as_f64(), 80.0) && got["bullet_points"].is_null() && near(got["text_position"].as_f64(), 0.3), "{got}");
    run(&mut s, "text.format", json!({ "ids": [id], "bullet_points": 14 }));
    assert!(near(held_number(&s, id, Some("Paragraph"), 0, "BulletFontSize"), 14.0 / 72.0));
    let got = settings(&mut s, id);
    assert!(near(got["bullet_points"].as_f64(), 14.0) && got["bullet_size"].is_null(), "{got}");
    assert!(refused(&mut s, json!({ "ids": [id], "bullet_size": 80, "bullet_points": 12 })).contains("not both"));
    assert!(refused(&mut s, json!({ "ids": [id], "bullet_chars": "x".repeat(40) })).contains("bullet_chars"));
    assert!(refused(&mut s, json!({ "ids": [id], "text_position": -1 })).contains("text_position"));
    assert_eq!(check_session(&s), Ok(()));
}

/// `text.settings` with `start` reads the run and the paragraph that hold that character.
#[test]
fn settings_with_start_read_the_run_that_holds_the_character() {
    let (mut s, id) = labelled();
    run(&mut s, "text.format", json!({ "ids": [id], "start": 2, "end": 4, "scale": 50 }));
    assert!(near(settings(&mut s, id)["scale"].as_f64(), 100.0), "the first run is as it was");
    let at = run(&mut s, "text.settings", json!({ "ids": [id], "start": 2 }))["shapes"][0].clone();
    assert!(near(at["scale"].as_f64(), 50.0), "{at}");
}

/// The characters of a custom bullet are read back as they were given, also when they are digits, a truth value or the text of a colour.
#[test]
fn a_custom_bullet_of_any_characters_is_read_back_as_it_was_given() {
    let (mut s, id) = labelled();
    let given = ["*", "12)", "1", "true", "#ff0000"];
    let read = given.map(|chars| {
        run(&mut s, "text.format", json!({ "ids": [id], "bullet": 1, "bullet_chars": chars }));
        settings(&mut s, id)["bullet_chars"].clone()
    });
    assert_eq!(read, given.map(|chars| json!(chars)), "the bullets as the settings give them");
}

/// The last `pp` marker before the end of a paragraph sets the whole paragraph, and it is drawn so. A letter typed at the start of a paragraph stands ahead of the paragraph's
/// marker, and the paragraph reads as it did: one paragraph never has two alignments, and its indent is not that of the paragraph above.
#[test]
fn a_paragraph_reads_the_same_after_a_letter_is_typed_at_its_start() {
    let (mut s, id) = labelled();
    run(&mut s, "shape.set_text", json!({ "id": id, "text": "one\ntwo" }));
    run(&mut s, "text.format", json!({ "ids": [id], "start": 0, "end": 2, "align": "right", "ind_left": 0.5, "space_before": 12.0, "bullet": 1 }));
    let read = |s: &mut Session| {
        let look = run(s, "shape.formatting", json!({ "ids": [id], "start": 4, "end": 5 }))["shapes"][0].clone();
        let set = run(s, "text.settings", json!({ "ids": [id], "start": 4 }))["shapes"][0].clone();
        json!({
            "formatting": { "align": look["align"], "bullet": look["bullet"], "ind_left": look["ind_left"] },
            "settings": { "bullet": set["bullet"], "ind_left": set["ind_left"], "space_before": set["space_before"] },
        })
    };
    let before = read(&mut s);
    run(&mut s, "text.insert", json!({ "id": id, "at": 4, "text": "X" }));
    assert_eq!(read(&mut s), before, "the second paragraph after a letter is typed at its start");
}

/// A range over two paragraphs reads both, a point reads the paragraph it is in, the very end after a final line break reads the empty last one, and a text
/// with no paragraph marker reads the defaults.
#[test]
fn each_place_of_a_text_reads_the_paragraph_it_is_in() {
    let (mut s, id) = labelled();
    run(&mut s, "shape.set_text", json!({ "id": id, "text": "one\ntwo\n" }));
    let read = |s: &mut Session, start: usize, end: usize| {
        let look = run(s, "shape.formatting", json!({ "ids": [id], "start": start, "end": end }))["shapes"][0].clone();
        json!([look["align"], look["ind_left"], settings_at(s, id, start)["ind_left"]])
    };
    assert_eq!(read(&mut s, 0, 8), json!(["center", 0.0, 0.0]), "no marker at all");
    run(&mut s, "text.format", json!({ "ids": [id], "start": 0, "end": 2, "align": "right", "ind_left": 0.5, "bullet": 1 }));
    assert_eq!(read(&mut s, 3, 3), json!(["right", 0.5, 0.5]), "a point at the end of the first line");
    assert_eq!(read(&mut s, 0, 6)[0], json!("mixed"), "a range over both lines");
    assert_eq!(read(&mut s, 8, 8), json!(["center", 0.0, 0.0]), "the very end, after the last line break");
}

/// What `text.settings` gives for the character `start`.
fn settings_at(s: &mut Session, id: u32, start: usize) -> Value {
    run(s, "text.settings", json!({ "ids": [id], "start": start }))["shapes"][0].clone()
}
