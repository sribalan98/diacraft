//! Marks while a text is edited: the wavy line under a misspelled word of the text
//! open for editing and nowhere else, the word being typed left alone until the caret leaves it, a dictionary that is on its way, and a right-to-left text.
//!
//! The dictionaries are made here and given to the spelling engine as bytes, for the whole process (nextest runs each test in its own): no test reads the system's.

use std::path::PathBuf;
use std::sync::Arc;
use std::time::Duration;

use diacraft_fonts::FontDb;
use diacraft_proof::{Load, Sources};
use diacraft_ui_egui::DiacraftApp;
use diacraft_ui_egui::clock::Clock;
use diacraft_ui_egui::fonts::font_definitions_with;
use diacraft_ui_egui::prefs_host::{LocaleSource, MemoryHost, Profile, WindowPrefs};
use diacraft_ui_egui::render_worker::bundled_drawer;
use diacraft_ui_egui::theme::Tokens;
use egui::{Key, Modifiers, Rect, Shape};
use egui_kittest::Harness;
use egui_kittest::kittest::Queryable;
use serde_json::json;

use crate::edit::text::editing::{click_at, drag_tile_to, edit_window, edit_window_with, key, shape_ids, type_text};
use crate::files::fixture;
use crate::files::saving::ctrl;
use crate::stencils::stencils::{Textures, paint, save_png};
use crate::support::{Rest, TempDir, Window, as_shipped, fast_window_with, run_command};
use crate::window::mini_toolbar::mini_toolbar::right_click;

const ENGLISH: &[&str] = &["the", "cat", "dog", "a", "this", "is", "and", "one", "two", "of", "sat", "on", "mat"];
const HEBREW: &[&str] = &["שלום", "עולם", "חתול"];

/// Registers a dictionary of `words` for `language`, for the whole process.
fn dictionary(language: &str, words: &[&str]) {
    let tag = diacraft_engine::doc::lang::parse(language).unwrap();
    let dic = format!("{}\n{}\n", words.len(), words.join("\n"));
    Sources::new(Load::Now).register(&tag, b"SET UTF-8\n", dic.as_bytes()).unwrap();
}

/// A rectangle on a new drawing holding `text`, selected.
pub(crate) fn boxed(w: &mut Window, text: &str) -> u32 {
    drag_tile_to(w, "Rectangle", 4.0, 4.0);
    let id = shape_ids(w)[0];
    run_command(w, "shape.set_text", json!({"id": id, "text": text}));
    run_command(w, "edit.select", json!({"ids": [id]}));
    id
}

pub(crate) fn open_box(w: &mut Window) {
    key(w, Key::F2, Modifiers::NONE);
    assert!(w.state().edited_text().is_some(), "the text box is open");
}

/// The words marked in the open box, in order.
pub(crate) fn marked(w: &Window) -> Vec<String> {
    let mut words: Vec<String> = Vec::new();
    for (word, _) in w.state().edited_text_marks() {
        if words.last() != Some(&word) {
            words.push(word);
        }
    }
    words
}

/// How many lines the last frame painted in the colour of a mark, in either theme.
fn painted(w: &Window) -> usize {
    fn count(shape: &Shape, colour: egui::Color32) -> usize {
        match shape {
            Shape::Path(path) => usize::from(matches!(&path.stroke.color, egui::epaint::ColorMode::Solid(c) if *c == colour)),
            Shape::Vec(shapes) => shapes.iter().map(|s| count(s, colour)).sum(),
            _ => 0,
        }
    }
    let colour = Tokens::for_theme(w.ctx.theme()).proof_mark;
    w.output().shapes.iter().map(|clipped| count(&clipped.shape, colour)).sum()
}

#[test]
fn only_the_misspelled_word_is_marked_while_the_text_is_edited() {
    dictionary("en-US", ENGLISH);
    let mut w = edit_window([1280.0, 800.0]);
    boxed(&mut w, "teh cat");
    assert!(marked(&w).is_empty() && painted(&w) == 0, "a shape that is selected has no mark");
    open_box(&mut w);
    assert_eq!(marked(&w), ["teh"]);
    assert_eq!(painted(&w), 1, "one wavy line");
    key(&mut w, Key::Escape, Modifiers::NONE);
    assert!(w.state().edited_text().is_none());
    assert!(marked(&w).is_empty() && painted(&w) == 0, "closed: no mark");
}

#[test]
fn check_as_you_type_off_and_hide_spelling_errors_mark_nothing() {
    dictionary("en-US", ENGLISH);
    let mut w = edit_window([1280.0, 800.0]);
    boxed(&mut w, "teh cat");
    for options in [json!({"check_as_you_type": false}), json!({"check_as_you_type": true, "hide_errors": true})] {
        run_command(&mut w, "proofing.options", options.clone());
        open_box(&mut w);
        assert!(marked(&w).is_empty() && painted(&w) == 0, "{options}");
        key(&mut w, Key::Escape, Modifiers::NONE);
    }
    run_command(&mut w, "proofing.options", json!({"hide_errors": false}));
    open_box(&mut w);
    assert_eq!(marked(&w), ["teh"]);
}

#[test]
fn a_shape_that_is_not_checked_has_no_mark() {
    dictionary("en-US", ENGLISH);
    let mut w = edit_window([1280.0, 800.0]);
    let id = boxed(&mut w, "teh cat");
    run_command(&mut w, "text.format", json!({"ids": [id], "no_proofing": true}));
    open_box(&mut w);
    assert!(marked(&w).is_empty() && painted(&w) == 0);
}

/// The word being typed is not marked until the caret leaves it.
#[test]
fn the_word_being_typed_is_marked_when_the_caret_leaves_it() {
    dictionary("en-US", ENGLISH);
    let mut w = edit_window([1280.0, 800.0]);
    boxed(&mut w, "cat");
    open_box(&mut w);
    key(&mut w, Key::End, Modifiers::NONE);
    type_text(&mut w, " teh");
    assert_eq!(w.state().edited_text(), Some("cat teh"));
    assert!(marked(&w).is_empty(), "still being typed");
    type_text(&mut w, " ");
    assert_eq!(marked(&w), ["teh"], "a space ends the word");
    type_text(&mut w, "wrod");
    assert_eq!(marked(&w), ["teh"], "the next word is being typed");
    key(&mut w, Key::Home, Modifiers::NONE);
    assert_eq!(marked(&w), ["teh", "wrod"], "the caret left");
    key(&mut w, Key::End, Modifiers::NONE);
    assert_eq!(marked(&w), ["teh", "wrod"], "coming back does not hide it");
    type_text(&mut w, "s");
    assert_eq!(marked(&w), ["teh"], "typing into it makes it the word being typed again");
}

#[test]
fn an_edit_changes_the_marks_and_a_shape_that_is_typed_into_keeps_them() {
    dictionary("en-US", ENGLISH);
    let mut w = edit_window([1280.0, 800.0]);
    boxed(&mut w, "teh cat");
    open_box(&mut w);
    assert_eq!(marked(&w), ["teh"]);
    // The label is all selected as the box opens: typing replaces it.
    type_text(&mut w, "the dog ");
    assert!(marked(&w).is_empty(), "{:?}", marked(&w));
    type_text(&mut w, "zzqx ");
    assert_eq!(marked(&w), ["zzqx"]);
}

/// A box the Text tool is making is no shape yet, and its words are marked as they are typed all the same.
#[test]
fn a_new_text_box_is_marked_as_it_is_typed() {
    dictionary("en-US", ENGLISH);
    let mut w = edit_window([1280.0, 800.0]);
    key(&mut w, Key::Num2, ctrl());
    click_at(&mut w, 3.0, 6.0);
    assert!(w.state().edited_text().is_some(), "the box is open");
    type_text(&mut w, "teh cat ");
    assert_eq!(marked(&w), ["teh"]);
    assert!(shape_ids(&w).is_empty(), "nothing is made until the edit ends");
}

/// Ignore All and Add to Dictionary change no drawing: the box stays open and the mark goes.
#[test]
fn a_word_ignored_or_added_while_the_box_is_open_is_marked_no_longer() {
    dictionary("en-US", ENGLISH);
    let mut w = edit_window([1280.0, 800.0]);
    boxed(&mut w, "teh wrod");
    open_box(&mut w);
    assert_eq!(marked(&w), ["teh", "wrod"]);
    run_command(&mut w, "spelling.ignore_all", json!({"word": "teh"}));
    assert_eq!(w.state().edited_text(), Some("teh wrod"), "the box is open");
    assert_eq!(marked(&w), ["wrod"]);
    run_command(&mut w, "dictionary.add_word", json!({"word": "wrod"}));
    assert!(w.state().edited_text().is_some());
    assert!(marked(&w).is_empty());
}

/// A window waits for no dictionary: nothing is marked while it loads, the editor says so, and the marks come when it is ready.
#[test]
fn a_dictionary_on_its_way_shows_no_mark_and_says_it_is_loading() {
    dictionary("en-US", ENGLISH);
    let session = diacraft_testkit::fixtures::landscape_session();
    let app = DiacraftApp::new(session, None).with_inline_pictures(bundled_drawer()).with_clock(Clock::manual());
    let mut w: Window = Harness::builder().with_size([1280.0, 800.0]).build_eframe(|_| app);
    w.rest();
    run_command(&mut w, "view.zoom", json!({"percent": 100}));
    let id = boxed(&mut w, "teh cat");
    // Not through `run_command`, which lets the window rest: the frames are stepped one at a time to see the line while the dictionary is on its way.
    w.state_mut().execute("window.editText", &json!({"id": id})).unwrap();
    let mut said = false;
    for _ in 0..4000 {
        w.step();
        said |= w.query_by_label_contains("Loading the dictionary for English (United States)").is_some();
        if !marked(&w).is_empty() {
            break;
        }
        std::thread::sleep(Duration::from_millis(5));
    }
    assert!(said, "the editor says which dictionary is on its way");
    assert_eq!(marked(&w), ["teh"]);
    w.step();
    assert!(w.query_by_label_contains("Loading the dictionary").is_none(), "the line goes");
}

/// A long text, as long as the box lays out (16,384 characters), is marked to its end, and the window comes to rest.
#[test]
fn a_long_text_is_marked_and_the_window_rests() {
    dictionary("en-US", ENGLISH);
    let mut w = edit_window([1280.0, 800.0]);
    let text = format!("{}teh", "the cat sat on the mat\n".repeat(600));
    boxed(&mut w, &text);
    open_box(&mut w);
    assert_eq!(marked(&w), ["teh"]);
}

/// The mark follows the letters as they stand on the screen: in a text that reads right to left the second word is left of the first.
#[test]
fn a_right_to_left_text_is_marked_where_its_letters_are() {
    dictionary("he-IL", HEBREW);
    let mut w = edit_window([1280.0, 800.0]);
    // The box's own layout of letters that are never seen is egui's, whose bundled faces may lack a letter.
    as_shipped(&w);
    let id = boxed(&mut w, "שלום שלנם חתולל");
    run_command(&mut w, "text.format", json!({"ids": [id], "language": "he-IL", "direction": "rtl"}));
    open_box(&mut w);
    assert_eq!(marked(&w), ["שלנם", "חתולל"]);
    let boxes: Vec<Rect> = w.state().edited_text_marks().into_iter().map(|(_, rect)| rect).collect();
    let first_word = w.state().edited_text_caret_rect(0).unwrap();
    assert!(boxes[0].right() < first_word.left() + 1.0, "the second word is left of the first: {boxes:?} {first_word:?}");
    assert!(boxes[1].right() < boxes[0].left() + 1.0, "and the third left of the second: {boxes:?}");
    assert_eq!(painted(&w), 2);
}

/// A drawing the window opens takes the place of the session: the person's settings go with it, so that their words and options still hold.
#[test]
fn a_drawing_opened_keeps_the_persons_proofing_settings() {
    let host = Arc::new(MemoryHost::default());
    host.set_config("[proofing]\ncheck_as_you_type = false\nignore_numbers = false\n");
    let (profile, report) = Profile::<WindowPrefs>::open_host(host, LocaleSource::Fixed(None));
    assert!(report.notes.is_empty(), "{:?}", report.notes);
    let mut w = edit_window_with([1280.0, 800.0], |app| app.with_prefs(profile));
    let options = |w: &mut Window| w.state_mut().execute("proofing.options", &json!({})).unwrap();
    assert_eq!(options(&mut w)["check_as_you_type"], false);
    let dir = TempDir::new("proof-open");
    let path = fixture::write(dir.path(), "a.vsdx", &fixture::labelled_vsdx());
    let ctx = w.ctx.clone();
    w.state_mut().open_path(&ctx, path);
    w.rest();
    assert!(!shape_ids(&w).is_empty(), "the file is open");
    let after = options(&mut w);
    assert_eq!((&after["check_as_you_type"], &after["ignore_numbers"]), (&json!(false), &json!(false)));
}

/// Pictures of the marks in the light and the dark theme, a right-to-left text and a vertical one among them, written to the folder `PROOF_DUMP` names, for a person to
/// look at. Not a test of anything.
#[test]
#[ignore = "writes pictures to PROOF_DUMP, for a person to look at"]
fn a_look_at_the_spelling_marks() {
    let out = PathBuf::from(std::env::var_os("PROOF_DUMP").expect("PROOF_DUMP names the folder to write to"));
    dictionary("en-US", ENGLISH);
    dictionary("he-IL", HEBREW);
    // The desktop app's interface faces, those of the machine among them: the menu draws a Hebrew suggestion in them.
    let faces = font_definitions_with(&FontDb::system_and_bundled());
    for theme in ["light", "dark"] {
        let textures = Textures::default();
        let app = DiacraftApp::new(diacraft_testkit::fixtures::landscape_session(), None).with_inline_pictures(bundled_drawer());
        let mut w: Window = fast_window_with(app, [1280.0, 800.0], textures.clone());
        as_shipped(&w);
        w.ctx.set_fonts(faces.clone());
        w.ctx.set_theme(if theme == "dark" { egui::Theme::Dark } else { egui::Theme::Light });
        w.rest();
        run_command(&mut w, "view.zoom", json!({"percent": 200}));
        let shot = |w: &Window, what: &str| save_png(&out.join(format!("{theme}-{what}.png")), paint(w, &textures));
        for (what, text, format) in [
            ("marks", "This is teh cat and the the dgo sat on the mta", json!({"size": 14})),
            ("rtl", "שלום שלנם חתולל עולם", json!({"language": "he-IL", "direction": "rtl", "size": 18})),
            ("vertical", "teh cat sat", json!({"vertical": true, "size": 18})),
        ] {
            let id = boxed(&mut w, text);
            let mut params = format.clone();
            params["ids"] = json!([id]);
            run_command(&mut w, "text.format", params);
            open_box(&mut w);
            shot(&w, what);
            if let Some((_, word)) = w.state().edited_text_marks().first().cloned() {
                right_click(&mut w, word.center());
                shot(&w, &format!("{what}-menu"));
            }
            while w.state().edited_text().is_some() {
                key(&mut w, Key::Escape, Modifiers::NONE);
            }
            run_command(&mut w, "shape.delete", json!({"ids": [id]}));
        }
    }
}
