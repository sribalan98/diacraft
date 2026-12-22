//! The spelling rows of the menu of an open text: up to five suggestions first, then Ignore All and Add to
//! Dictionary, then the text's own rows; a greyed line where there is no suggestion; one row, Delete Repeated Word, for a word written twice. A right click and Shift+F10
//! open the menu, and what is checked is the menu, the box, its marks and the drawing.

use diacraft_proof::{Load, Sources};
use egui::{Key, Modifiers, Pos2, Rect};
use egui_kittest::kittest::Queryable;
use serde_json::json;

use crate::edit::text::editing::{drag_tile_to, edit_window, key, shape_ids};
use crate::files::saving::ctrl;
use crate::support::{Rest, Window, click, run_command};
use crate::window::mini_toolbar::mini_toolbar::right_click;

const WORDS: &[&str] = &["the", "cat", "dog", "a", "this", "is"];

/// A window with a box holding `text`, open for editing with all of it selected, and an English of [`WORDS`].
fn open(text: &str) -> (Window, u32) {
    let tag = diacraft_engine::doc::lang::parse("en-US").unwrap();
    let dic = format!("{}\n{}\n", WORDS.len(), WORDS.join("\n"));
    Sources::new(Load::Now).register(&tag, b"SET UTF-8\n", dic.as_bytes()).unwrap();
    let mut w = edit_window([1280.0, 900.0]);
    drag_tile_to(&mut w, "Rectangle", 4.0, 4.0);
    let id = shape_ids(&w)[0];
    run_command(&mut w, "shape.set_text", json!({"id": id, "text": text}));
    run_command(&mut w, "edit.select", json!({"ids": [id]}));
    key(&mut w, Key::F2, Modifiers::NONE);
    assert!(w.state().edited_text().is_some(), "the text box is open");
    (w, id)
}

/// The middle of the box of the last word `word` that is marked: for a word written twice, the second one.
fn mark_of(w: &Window, word: &str) -> Pos2 {
    let marks = w.state().edited_text_marks();
    marks.iter().rev().find(|(w, _)| w == word).unwrap_or_else(|| panic!("`{word}` is not marked: {marks:?}")).1.center()
}

/// A spelling row of the open menu, by its name: where it is and whether it can be picked.
fn row(w: &Window, name: &str) -> Option<(Rect, bool)> {
    w.state().element(&format!("menu.spelling.{name}")).map(|e| (e.rect, e.enabled))
}

/// The names of the spelling rows that are drawn, from the top.
fn rows(w: &Window) -> Vec<String> {
    let mut found: Vec<(f32, String)> =
        w.state().elements().iter().filter_map(|e| e.name.strip_prefix("menu.spelling.").map(|name| (e.rect.top(), name.to_owned()))).collect();
    found.sort_by(|a, b| a.0.total_cmp(&b.0));
    found.into_iter().map(|(_, name)| name).collect()
}

fn menu_open(w: &Window) -> bool {
    w.state().element("menu.TextFont").is_some()
}

/// Clicks the spelling row `name`.
fn pick(w: &mut Window, name: &str) {
    let (rect, enabled) = row(w, name).unwrap_or_else(|| panic!("no row {name}: {:?}", rows(w)));
    assert!(enabled, "{name} is greyed");
    click(w, rect.center());
    w.rest();
}

/// Ends the edit of the box by Escape, which first closes a menu or a strip that is open.
fn close_box(w: &mut Window) {
    for _ in 0..3 {
        if w.state().edited_text().is_some() {
            key(w, Key::Escape, Modifiers::NONE);
        }
    }
    assert!(w.state().edited_text().is_none(), "the box is closed");
}

fn text(w: &Window) -> String {
    w.state().edited_text().expect("the box is open").to_owned()
}

fn undo_steps(w: &Window) -> usize {
    w.state().session().history().expect("a drawing").undo_len()
}

fn shape_text(w: &Window, id: u32) -> String {
    let doc = w.state().session().document().unwrap();
    let page = doc.pages.get(0).unwrap().id;
    diacraft_engine::draw::shown_text_view(doc, page, id).unwrap().chars
}

/// Suggestions first, `the` among them, then Ignore All, then Add to Dictionary, then the text's own menu.
#[test]
fn v13_a_marked_words_rows_stand_above_the_text_rows_in_order() {
    let (mut w, _) = open("teh cat");
    let at = mark_of(&w, "teh");
    right_click(&mut w, at);
    assert!(menu_open(&w), "the menu of the text");
    let names = rows(&w);
    let suggestions = names.iter().filter(|n| n.starts_with("suggestion.")).count();
    assert!((1..=5).contains(&suggestions), "{names:?}");
    assert_eq!(&names[suggestions..], ["ignoreAll", "addToDictionary", "window"], "{names:?}");
    assert!(w.query_by_label("the").is_some(), "the is offered");
    let (add, _) = row(&w, "addToDictionary").unwrap();
    let cut = w.state().element("menu.CanvasCut").expect("the text rows").rect;
    assert!(add.bottom() <= cut.top(), "the spelling rows stand above Cut: {add:?} {cut:?}");
    assert_eq!(text(&w), "teh cat", "the box stays open");
}

/// The suggestion corrects the word as one step of the editor's undo, and the whole edit is one step of the drawing.
#[test]
fn v13_choosing_a_suggestion_corrects_the_word_in_one_undo_step() {
    let (mut w, id) = open("teh cat");
    let steps = undo_steps(&w);
    let at = mark_of(&w, "teh");
    right_click(&mut w, at);
    assert!(w.query_by_label("the").is_some());
    pick(&mut w, "suggestion.0");
    assert_eq!(text(&w), "the cat");
    assert!(!menu_open(&w), "picking closes the menu");
    assert!(w.state().edited_text_marks().is_empty(), "the word is right now");
    assert_eq!(undo_steps(&w), steps, "nothing is sent while the box is open");
    key(&mut w, Key::Z, ctrl());
    assert_eq!(text(&w), "teh cat", "Ctrl+Z in the editor puts the word back");
    let at = mark_of(&w, "teh");
    right_click(&mut w, at);
    pick(&mut w, "suggestion.0");
    close_box(&mut w);
    assert_eq!(shape_text(&w, id), "the cat");
    assert_eq!(undo_steps(&w), steps + 1, "one step of the drawing");
}

#[test]
fn a_word_with_no_suggestion_says_so_in_a_grey_line() {
    let (mut w, _) = open("zzqxvvj cat");
    let at = mark_of(&w, "zzqxvvj");
    right_click(&mut w, at);
    assert_eq!(rows(&w), ["none", "ignoreAll", "addToDictionary", "window"]);
    assert!(!row(&w, "none").unwrap().1, "greyed");
}

#[test]
fn ignore_all_and_add_to_dictionary_take_the_mark_and_leave_the_box_open() {
    for name in ["ignoreAll", "addToDictionary"] {
        let (mut w, _) = open("teh cat");
        let steps = undo_steps(&w);
        let at = mark_of(&w, "teh");
        right_click(&mut w, at);
        pick(&mut w, name);
        assert_eq!(text(&w), "teh cat", "{name}: the text is as it was");
        assert!(w.state().edited_text_marks().is_empty(), "{name}: no mark");
        assert_eq!(undo_steps(&w), steps, "{name}: no undo step");
    }
}

#[test]
fn a_repeated_word_has_a_row_that_takes_the_second_word_and_one_that_passes_over_it() {
    let (mut w, _) = open("the the cat");
    let at = mark_of(&w, "the");
    right_click(&mut w, at);
    assert_eq!(rows(&w), ["delete", "ignore", "window"]);
    pick(&mut w, "delete");
    assert_eq!(text(&w), "the cat");
    key(&mut w, Key::Z, ctrl());
    assert_eq!(text(&w), "the the cat");
}

#[test]
fn a_right_click_off_a_marked_word_gives_the_text_rows_alone() {
    let (mut w, _) = open("teh cat");
    let at = w.state().edited_text_caret_rect(5).expect("the box is drawn").center();
    right_click(&mut w, at);
    assert!(menu_open(&w), "the menu of the text");
    assert!(rows(&w).is_empty(), "{:?}", rows(&w));
}

/// Shift+F10 opens the menu about the word at the caret.
#[test]
fn shift_f10_offers_the_rows_of_the_word_at_the_caret() {
    let (mut w, _) = open("teh cat");
    key(&mut w, Key::Home, Modifiers::NONE);
    key(&mut w, Key::F10, Modifiers::SHIFT);
    assert!(menu_open(&w));
    assert!(row(&w, "addToDictionary").is_some(), "{:?}", rows(&w));
    close_box(&mut w);
}

/// Ignore on a repeated word passes that place over until the drawing is closed: no mark, no change, no step, the box stays open, and the Spelling window does not stop there.
#[test]
fn ignore_on_a_repeated_word_passes_that_place_over_and_the_spelling_window_skips_it() {
    let (mut w, id) = open("the the cat");
    let steps = undo_steps(&w);
    let at = mark_of(&w, "the");
    right_click(&mut w, at);
    pick(&mut w, "ignore");
    assert_eq!(text(&w), "the the cat", "the text is as it was");
    assert!(w.state().edited_text_marks().is_empty(), "the mark is gone");
    assert_eq!(undo_steps(&w), steps, "no undo step");
    assert!(w.state().edited_text().is_some(), "the box stays open");
    close_box(&mut w);
    assert_eq!(shape_text(&w, id), "the the cat");
    run_command(&mut w, "window.spelling", json!({}));
    w.get_by_label("The spelling check is complete.");
}

/// A word that is not repeated has no Ignore row: its rows are Ignore All and Add to Dictionary.
#[test]
fn a_misspelled_word_has_no_ignore_row() {
    let (mut w, _) = open("teh cat");
    let at = mark_of(&w, "teh");
    right_click(&mut w, at);
    assert!(row(&w, "ignore").is_none(), "{:?}", rows(&w));
}
