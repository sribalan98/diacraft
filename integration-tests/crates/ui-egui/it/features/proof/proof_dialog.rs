//! F7 and the Spelling window, with Options, Proofing and the
//! Custom Dictionaries window.
//!
//! The dictionaries are made here and given to the spelling engine as bytes, for the whole process (nextest runs each test in its own): no test reads the system's.

use std::sync::Arc;

use diacraft_engine::doc::Owner;
use diacraft_engine::draw::shown_text_view;
use diacraft_proof::{Load, Sources};
use diacraft_ui_egui::DiacraftApp;
use diacraft_ui_egui::prefs_host::{LocaleSource, MemoryHost, Profile, WindowPrefs};
use diacraft_ui_egui::render_worker::bundled_drawer;
use egui::{Key, Modifiers};
use egui_kittest::kittest::Queryable;
use serde_json::{Value, json};

use crate::edit::text::editing::{edit_window, edit_window_with, key, type_text};
use crate::support::{Rest, TempDir, Window, click, run_command};
use crate::window::mini_toolbar::mini_toolbar::right_click;

const ENGLISH: &[&str] = &["the", "cat", "dog", "a", "this", "is", "and", "one", "two", "of", "sat", "on", "mat", "there"];

/// Registers a dictionary of `words` for `language`, for the whole process.
fn dictionary(language: &str, words: &[&str]) {
    let tag = diacraft_engine::doc::lang::parse(language).unwrap();
    let dic = format!("{}\n{}\n", words.len(), words.join("\n"));
    Sources::new(Load::Now).register(&tag, b"SET UTF-8\n", dic.as_bytes()).unwrap();
}

/// A window on a new drawing with a text box for each of `texts`, the last at the right, nothing selected, and an English of [`ENGLISH`].
fn open(texts: &[&str]) -> Window {
    open_with(texts, |app| app)
}

fn open_with(texts: &[&str], build: impl FnOnce(DiacraftApp) -> DiacraftApp) -> Window {
    dictionary("en-US", ENGLISH);
    let mut w = edit_window_with([1280.0, 800.0], build);
    for (n, text) in texts.iter().enumerate() {
        add_box(&mut w, n, text);
    }
    run_command(&mut w, "edit.select", json!({"ids": []}));
    w
}

/// Puts the box number `n` on the page on view, holding `text`. → its `ID`.
fn add_box(w: &mut Window, n: usize, text: &str) -> u32 {
    let page = page_of(w);
    let answer = w
        .state_mut()
        .execute("text.box", &json!({"page": page, "x": 2.0 + 2.0 * n as f64, "y": 4.0, "width": 1.8, "height": 0.6, "text": text}))
        .unwrap();
    w.rest();
    u32::try_from(answer["id"].as_u64().unwrap()).unwrap()
}

/// The id of the first page.
fn first_page(w: &Window) -> u32 {
    w.state().session().document().unwrap().pages.get(0).unwrap().id
}

fn page_of(w: &Window) -> u32 {
    w.state().window_state()["page"].as_u64().and_then(|n| u32::try_from(n).ok()).unwrap_or_else(|| first_page(w))
}

/// The text of shape `id` of the first page.
fn text_of(w: &Window, id: u32) -> String {
    let doc = w.state().session().document().unwrap();
    shown_text_view(doc, first_page(w), id).unwrap().chars
}

/// The ids of the boxes of the first page, in the order made.
fn boxes(w: &Window) -> Vec<u32> {
    let doc = w.state().session().document().unwrap();
    doc.shapes_of(Owner::Page(first_page(w))).map_or_else(Vec::new, |shapes| shapes.iter().map(|s| s.id).collect())
}

fn f7(w: &mut Window) {
    key(w, Key::F7, Modifiers::NONE);
    w.rest();
}

fn word(w: &Window) -> Option<String> {
    w.state().spelling_dialog_word().map(str::to_owned)
}

fn enabled(w: &Window, name: &str) -> bool {
    w.state().element(&format!("spelling.{name}")).unwrap_or_else(|| panic!("spelling.{name} is not drawn")).enabled
}

fn drawn(w: &Window, name: &str) -> bool {
    w.state().element(name).is_some()
}

/// Clicks the control noted as `name`, then lets the window rest.
fn pick(w: &mut Window, name: &str) {
    let element = w.state().element(name).unwrap_or_else(|| panic!("{name} is not drawn")).clone();
    assert!(element.enabled, "{name} is greyed");
    click(w, element.rect.center());
    w.rest();
}

fn undo_steps(w: &Window) -> usize {
    w.state().session().history().map_or(0, |history| history.undo_len())
}

fn refusal(w: &mut Window, id: &str, params: Value) -> String {
    w.state_mut().execute(id, &params).expect_err("refused").to_string()
}

/// F7 opens the window at the first word; Shift+F7 does not.
#[test]
fn f7_opens_the_window_at_the_first_misspelled_word_and_shift_f7_does_not() {
    let mut w = open(&["teh cat", "a teh dog"]);
    key(&mut w, Key::F7, Modifiers::SHIFT);
    w.rest();
    assert!(!w.state().spelling_dialog_open());
    f7(&mut w);
    assert!(w.state().spelling_dialog_open());
    assert_eq!(word(&w).as_deref(), Some("teh"));
    assert_eq!(w.state().spelling_dialog_change_to(), Some("the"), "the first suggestion is picked");
    w.get_by_label("teh cat");
    w.get_by_label("Not in dictionary");
    let ids = boxes(&w);
    assert_eq!(w.state().edited_text_shape(), Some(ids[0]), "the shape's text is open for reading");
    assert_eq!(w.state().edited_text_selection(), Some((0, 3)), "with the word selected");
    assert_eq!(w.state().edited_text_marks().iter().map(|(word, _)| word.as_str()).collect::<Vec<_>>(), ["teh"], "and marked");
    for name in ["ignore", "ignoreAll", "add", "change", "changeAll"] {
        assert!(enabled(&w, name), "{name}");
    }
    assert!(!enabled(&w, "delete") && !enabled(&w, "deleteAll"), "only a repeated word is deleted");
    assert!(!drawn(&w, "spelling.addTo"), "one dictionary asks no question");
}

/// Review, Spelling opens it too.
#[test]
fn the_review_tabs_spelling_button_opens_the_window() {
    let mut w = open(&["teh"]);
    run_command(&mut w, "window.tab", json!({"tab": "Review"}));
    pick(&mut w, "ribbon.Review.Spelling");
    assert_eq!(word(&w).as_deref(), Some("teh"));
}

/// While it is open the drawing takes no edit, and the box is not typed into; Escape closes it.
#[test]
fn the_window_takes_no_key_to_the_drawing_and_escape_closes_it() {
    let mut w = open(&["teh cat"]);
    let ids = boxes(&w);
    f7(&mut w);
    let steps = undo_steps(&w);
    type_text(&mut w, "zzz");
    key(&mut w, Key::Delete, Modifiers::NONE);
    assert_eq!(text_of(&w, ids[0]), "teh cat");
    assert_eq!(undo_steps(&w), steps);
    assert!(boxes(&w) == ids, "no shape was deleted");
    key(&mut w, Key::Escape, Modifiers::NONE);
    w.rest();
    assert!(!w.state().spelling_dialog_open());
    assert!(w.state().edited_text().is_none(), "the reading view closed with it");
    assert_eq!(text_of(&w, ids[0]), "teh cat");
}

/// Change makes one step and the walk goes on; Ignore passes; the end says the check is complete.
#[test]
fn change_and_ignore_walk_the_drawing_to_the_end() {
    let mut w = open(&["teh cat", "a teh dog"]);
    let ids = boxes(&w);
    f7(&mut w);
    let steps = undo_steps(&w);
    pick(&mut w, "spelling.change");
    assert_eq!(text_of(&w, ids[0]), "the cat");
    assert_eq!(undo_steps(&w), steps + 1);
    assert_eq!(w.state().session().history().unwrap().next_undo_label(), Some("Change Spelling"));
    assert_eq!(word(&w).as_deref(), Some("teh"));
    assert_eq!(w.state().edited_text_shape(), Some(ids[1]));
    pick(&mut w, "spelling.ignore");
    assert!(word(&w).is_none(), "the walk is at its end");
    w.get_by_label("The spelling check is complete.");
    assert_eq!(text_of(&w, ids[1]), "a teh dog", "Ignore changes nothing");
    assert_eq!(undo_steps(&w), steps + 1, "and is no undo step");
    pick(&mut w, "spelling.ok");
    assert!(!w.state().spelling_dialog_open());
}

/// Ignore is remembered while the drawing is open: the check does not stop at that place again, its mark in the editor is gone, and nothing is saved.
#[test]
fn ignore_is_remembered_while_the_drawing_is_open() {
    let mut w = open(&["teh cat", "a teh dog"]);
    let ids = boxes(&w);
    run_command(&mut w, "edit.select", json!({"ids": [ids[0]]}));
    f7(&mut w);
    assert_eq!(w.state().edited_text_shape(), Some(ids[0]));
    pick(&mut w, "spelling.ignore");
    assert_eq!(w.state().edited_text_shape(), Some(ids[1]), "on to the other copy");
    pick(&mut w, "spelling.cancel");
    // The check again from the first shape: it passes the place Ignore passed over and stops at the other.
    run_command(&mut w, "edit.select", json!({"ids": [ids[0]]}));
    f7(&mut w);
    assert_eq!(w.state().edited_text_shape(), Some(ids[1]), "the first place is not a stop");
    pick(&mut w, "spelling.ignore");
    w.get_by_label("The spelling check is complete.");
    pick(&mut w, "spelling.ok");
    f7(&mut w);
    w.get_by_label("The spelling check is complete.");
    pick(&mut w, "spelling.ok");
    // Its mark is gone from the open editor too.
    run_command(&mut w, "edit.select", json!({"ids": [ids[0]]}));
    key(&mut w, Key::F2, Modifiers::NONE);
    assert!(w.state().edited_text().is_some());
    assert!(w.state().edited_text_marks().is_empty(), "no mark under a place that was passed over");
    assert_eq!(text_of(&w, ids[0]), "teh cat");
}

/// Change All corrects both shapes in one step and the check ends.
#[test]
fn change_all_is_one_step_and_the_check_ends() {
    let mut w = open(&["teh cat", "a teh dog"]);
    let ids = boxes(&w);
    f7(&mut w);
    let steps = undo_steps(&w);
    pick(&mut w, "spelling.changeAll");
    assert_eq!((text_of(&w, ids[0]).as_str(), text_of(&w, ids[1]).as_str()), ("the cat", "a the dog"));
    assert_eq!(undo_steps(&w), steps + 1);
    w.get_by_label("The spelling check is complete.");
    run_command(&mut w, "window.spellingAct", json!({"action": "cancel"}));
    run_command(&mut w, "edit.undo", json!({}));
    assert_eq!((text_of(&w, ids[0]).as_str(), text_of(&w, ids[1]).as_str()), ("teh cat", "a teh dog"), "one undo takes both back");
}

/// What Change All leaves on a locked layer is said.
#[test]
fn change_all_says_how_many_words_it_left_on_locked_layers() {
    let mut w = open(&["teh cat", "a teh dog"]);
    let ids = boxes(&w);
    let page = page_of(&w);
    run_command(&mut w, "layer.add", json!({"page": page, "name": "Kept"}));
    run_command(&mut w, "layer.assign", json!({"page": page, "ids": [ids[1]], "layers": ["Kept"]}));
    run_command(&mut w, "layer.set", json!({"page": page, "layer": "Kept", "lock": true}));
    f7(&mut w);
    pick(&mut w, "spelling.changeAll");
    assert_eq!(text_of(&w, ids[1]), "a teh dog");
    w.get_by_label_contains("1 word on a locked layer was left as it is");
}

/// Ignore All ends the walk and keeps it for the session.
#[test]
fn ignore_all_passes_every_copy_until_another_drawing() {
    let mut w = open(&["teh cat", "a teh dog"]);
    f7(&mut w);
    pick(&mut w, "spelling.ignoreAll");
    w.get_by_label("The spelling check is complete.");
    pick(&mut w, "spelling.ok");
    f7(&mut w);
    w.get_by_label("The spelling check is complete.");
}

/// Add writes the person's dictionary, makes no step and passes on.
#[test]
fn add_writes_the_word_to_the_persons_dictionary() {
    let mut w = open(&["teh cat"]);
    f7(&mut w);
    let steps = undo_steps(&w);
    pick(&mut w, "spelling.add");
    w.get_by_label("The spelling check is complete.");
    assert_eq!(undo_steps(&w), steps);
    let words = w.state_mut().execute("dictionary.words", &json!({})).unwrap();
    assert_eq!(words["words"], json!(["teh"]));
}

#[test]
fn add_words_to_picks_the_dictionary_with_more_than_one() {
    let mut w = open(&["teh cat"]);
    run_command(&mut w, "dictionary.new", json!({"name": "First"}));
    run_command(&mut w, "dictionary.new", json!({"name": "Second"}));
    f7(&mut w);
    assert!(drawn(&w, "spelling.addTo"));
    pick(&mut w, "spelling.addTo");
    w.get_by_label("Second").click();
    w.rest();
    pick(&mut w, "spelling.add");
    let words = w.state_mut().execute("dictionary.words", &json!({"dictionary": "Second"})).unwrap();
    assert_eq!(words["words"], json!(["teh"]));
    let first = w.state_mut().execute("dictionary.words", &json!({"dictionary": "First"})).unwrap();
    assert_eq!(first["words"], json!([]));
}

/// V9, second half: a repeated word has Delete and not Change.
#[test]
fn a_repeated_word_is_deleted_and_not_changed() {
    let mut w = open(&["the the cat"]);
    let ids = boxes(&w);
    f7(&mut w);
    assert_eq!(word(&w).as_deref(), Some("the"));
    w.get_by_label("Repeated word");
    assert_eq!(w.state().spelling_dialog_change_to(), Some(""));
    assert!(enabled(&w, "delete") && enabled(&w, "deleteAll"));
    assert!(!enabled(&w, "change") && !enabled(&w, "changeAll") && !enabled(&w, "changeTo"));
    assert!(refusal(&mut w, "window.spellingAct", json!({"action": "change"})).contains("a repeated word is deleted"));
    pick(&mut w, "spelling.delete");
    assert_eq!(text_of(&w, ids[0]), "the cat");
    w.get_by_label("The spelling check is complete.");
}

#[test]
fn delete_all_takes_every_repeat() {
    let mut w = open(&["the the cat", "the the dog"]);
    let ids = boxes(&w);
    f7(&mut w);
    pick(&mut w, "spelling.deleteAll");
    assert_eq!((text_of(&w, ids[0]).as_str(), text_of(&w, ids[1]).as_str()), ("the cat", "the dog"));
    w.get_by_label("The spelling check is complete.");
}

/// A locked text is read, and only Ignore, Ignore All and Add are offered; a hidden shape is not read.
#[test]
fn a_locked_shape_offers_ignore_and_add_only() {
    let mut w = open(&["teh"]);
    let ids = boxes(&w);
    run_command(&mut w, "shape.protect", json!({"ids": ids, "locks": {"text_edit": true}}));
    f7(&mut w);
    assert_eq!(word(&w).as_deref(), Some("teh"));
    for name in ["ignore", "ignoreAll", "add"] {
        assert!(enabled(&w, name), "{name}");
    }
    for name in ["change", "changeAll", "delete", "deleteAll", "changeTo"] {
        assert!(!enabled(&w, name), "{name}");
    }
}

/// The check starts on the page on view, at the first selected shape.
#[test]
fn the_check_starts_at_the_first_shape_selected() {
    let mut w = open(&["wrod one", "teh two"]);
    let ids = boxes(&w);
    run_command(&mut w, "edit.select", json!({"ids": [ids[1]]}));
    f7(&mut w);
    assert_eq!(word(&w).as_deref(), Some("teh"));
    pick(&mut w, "spelling.ignore");
    assert_eq!(word(&w).as_deref(), Some("wrod"), "it wraps to the first shape");
    pick(&mut w, "spelling.ignore");
    w.get_by_label("The spelling check is complete.");
}

/// The end names a language with no dictionary.
#[test]
fn the_end_names_a_language_that_was_not_checked() {
    let mut w = open(&["cat"]);
    let ids = boxes(&w);
    run_command(&mut w, "text.format", json!({"ids": ids, "language": "fr-FR"}));
    f7(&mut w);
    w.get_by_label("The spelling check is complete.");
    w.get_by_label_contains("French (France): no dictionary");
}

/// V11, second half: with the errors hidden no word is marked in the box, and Spelling still stops at it.
#[test]
fn spelling_stops_at_a_word_whose_mark_is_hidden() {
    let mut w = open(&["teh cat"]);
    run_command(&mut w, "proofing.options", json!({"hide_errors": true}));
    f7(&mut w);
    assert_eq!(word(&w).as_deref(), Some("teh"));
    assert_eq!(w.state().edited_text_marks().len(), 1, "the word the window is at is marked whatever the setting says");
}

/// The drawing is read in more than one call, and the card says where it is.
#[test]
fn a_long_drawing_is_read_over_frames() {
    // Eleven texts of 96,000 characters are past the 1 MiB one call reads.
    let long = "the cat ".repeat(12_000);
    let texts: Vec<&str> = std::iter::repeat_n(long.as_str(), 11).chain(["teh"]).collect();
    let mut w = open(&texts);
    w.state_mut().execute("window.spelling", &json!({})).unwrap();
    w.step();
    assert!(drawn(&w, "spelling.progress"), "the first frame reads part of the drawing");
    assert_eq!(word(&w), None, "it has not found the word yet");
    w.rest();
    assert_eq!(word(&w).as_deref(), Some("teh"));
}

#[test]
fn the_window_needs_a_drawing_and_the_buttons_need_the_window() {
    let mut w = open(&["cat"]);
    assert!(refusal(&mut w, "window.spellingAct", json!({"action": "ignore"})).contains("the Spelling window is not open"));
    run_command(&mut w, "window.spelling", json!({}));
    assert!(refusal(&mut w, "window.spellingAct", json!({"action": "nothing"})).contains("`action` is one of"));
    assert!(refusal(&mut w, "window.spelling", json!({"id": 1})).contains("takes no parameters"));
    assert!(refusal(&mut w, "window.spellingAct", json!({"action": "change"})).contains("not at a word"));
}

/// Words typed in an open text are sent before the check reads them.
#[test]
fn f7_in_an_open_text_sends_it_first() {
    let mut w = open(&["cat"]);
    let ids = boxes(&w);
    run_command(&mut w, "edit.select", json!({"ids": ids}));
    key(&mut w, Key::F2, Modifiers::NONE);
    key(&mut w, Key::End, Modifiers::NONE);
    type_text(&mut w, " teh");
    f7(&mut w);
    assert_eq!(text_of(&w, ids[0]), "cat teh", "what was typed is sent");
    assert_eq!(word(&w).as_deref(), Some("teh"));
}

/// The menu's Spelling... opens the window at the word.
#[test]
fn the_menu_opens_the_window_at_its_word() {
    let mut w = open(&["wrod teh"]);
    let ids = boxes(&w);
    run_command(&mut w, "edit.select", json!({"ids": ids}));
    key(&mut w, Key::F2, Modifiers::NONE);
    let at = w.state().edited_text_marks().iter().find(|(word, _)| word == "teh").map(|(_, rect)| rect.center()).expect("marked");
    right_click(&mut w, at);
    pick(&mut w, "menu.spelling.window");
    assert_eq!(word(&w).as_deref(), Some("teh"));
}

/// Options opens on the Proofing page over the window; a change there is read when it closes.
#[test]
fn options_from_the_window_change_what_it_stops_at() {
    let mut w = open(&["ACME teh"]);
    f7(&mut w);
    assert_eq!(word(&w).as_deref(), Some("teh"));
    pick(&mut w, "spelling.options");
    assert_eq!(w.state().options_dialog_tab(), Some("Proofing"));
    pick(&mut w, "options.proofing.ignore_uppercase");
    pick(&mut w, "options.ok");
    assert_eq!(w.state().options_dialog_tab(), None);
    assert!(w.state().spelling_dialog_open(), "the window stays");
    assert_eq!(word(&w).as_deref(), Some("teh"), "the word it was at is checked again");
    pick(&mut w, "spelling.ignore");
    assert_eq!(word(&w), None);
}

/// Options, Proofing: each box is one setting and OK sends the changed ones.
#[test]
fn the_proofing_page_sends_the_settings_that_changed() {
    let mut w = open(&[]);
    run_command(&mut w, "window.proofingOptions", json!({}));
    let grammar = w.state().element("options.proofing.grammar").expect("drawn");
    assert!(!grammar.enabled);
    let autocorrect = w.state().element("options.proofing.autocorrect").expect("drawn");
    assert!(!autocorrect.enabled);
    assert!(w.state().element("options.proofing.hide_errors").unwrap().enabled);
    pick(&mut w, "options.proofing.check_as_you_type");
    assert!(!w.state().element("options.proofing.hide_errors").unwrap().enabled, "Hide spelling errors is part of checking as you type");
    pick(&mut w, "options.proofing.flag_repeated");
    pick(&mut w, "options.proofing.main_dictionary_only");
    assert!(!w.state().element("options.proofing.dictionaries").unwrap().enabled);
    pick(&mut w, "options.ok");
    let options = w.state_mut().execute("proofing.options", &json!({})).unwrap();
    assert_eq!(
        (
            options["check_as_you_type"].as_bool(),
            options["flag_repeated"].as_bool(),
            options["main_dictionary_only"].as_bool(),
            options["ignore_numbers"].as_bool()
        ),
        (Some(false), Some(false), Some(true), Some(true))
    );
    assert!(refusal(&mut w, "window.customDictionaries", json!({})).contains("Suggest from main dictionary only"));
}

/// Cancel sends nothing.
#[test]
fn cancel_on_the_proofing_page_changes_nothing() {
    let mut w = open(&[]);
    run_command(&mut w, "window.proofingOptions", json!({}));
    pick(&mut w, "options.proofing.ignore_numbers");
    pick(&mut w, "options.cancel");
    let options = w.state_mut().execute("proofing.options", &json!({})).unwrap();
    assert_eq!(options["ignore_numbers"], json!(true));
}

fn dictionaries(w: &mut Window) -> Value {
    w.state_mut().execute("dictionary.list", &json!({})).unwrap()
}

/// New, Change Default, Dictionary language, Remove, Edit Word List.
#[test]
fn the_custom_dictionaries_window_makes_changes_and_removes_lists() {
    let mut w = open(&[]);
    // English (United Kingdom) stands near the top of the list of languages when it is an editing language, and the status bar keeps naming the drawing's English (United States).
    run_command(&mut w, "language.editing", json!({"languages": ["en-US", "en-GB"]}));
    run_command(&mut w, "window.customDictionaries", json!({}));
    assert!(w.state().custom_dictionaries_open());
    for name in ["Plants", "Parts"] {
        pick(&mut w, "dictionaries.new");
        type_text(&mut w, name);
        pick(&mut w, "dictionaries.create");
    }
    let list = dictionaries(&mut w);
    assert_eq!(list.as_array().map(Vec::len), Some(2));
    assert_eq!(list[0]["name"], "Plants", "the first made is the default");
    pick(&mut w, "dictionaries.row.1");
    pick(&mut w, "dictionaries.default");
    assert_eq!(dictionaries(&mut w)[0]["name"], "Plants");
    assert!(dictionaries(&mut w).as_array().unwrap().iter().any(|d| d["name"] == "Parts" && d["default"] == true));
    pick(&mut w, "dictionaries.row.0");
    pick(&mut w, "dictionaries.language");
    w.get_by_label("English (United Kingdom)").click();
    w.rest();
    assert!(dictionaries(&mut w).as_array().unwrap().iter().any(|d| d["language"] == "en-GB"));
    pick(&mut w, "dictionaries.edit");
    for word in ["sorrel", "tansy"] {
        type_text(&mut w, word);
        pick(&mut w, "dictionaries.addWord");
    }
    let shown = w.state_mut().execute("dictionary.words", &json!({"dictionary": "Parts"})).unwrap();
    assert_eq!(shown["words"], json!(["sorrel", "tansy"]));
    pick(&mut w, "dictionaries.item.0");
    pick(&mut w, "dictionaries.deleteWord");
    let shown = w.state_mut().execute("dictionary.words", &json!({"dictionary": "Parts"})).unwrap();
    assert_eq!(shown["words"], json!(["tansy"]));
    pick(&mut w, "dictionaries.clear");
    let kept = w.state_mut().execute("dictionary.words", &json!({"dictionary": "Parts"})).unwrap();
    assert_eq!(kept["words"], json!(["tansy"]), "the first press only arms Delete All");
    pick(&mut w, "dictionaries.clear");
    let kept = w.state_mut().execute("dictionary.words", &json!({"dictionary": "Parts"})).unwrap();
    assert_eq!(kept["words"], json!([]));
    pick(&mut w, "dictionaries.back");
    pick(&mut w, "dictionaries.remove");
    assert_eq!(dictionaries(&mut w).as_array().map(Vec::len), Some(1));
    key(&mut w, Key::Escape, Modifiers::NONE);
    w.rest();
    assert!(!w.state().custom_dictionaries_open());
}

/// Add takes a word list the chooser gives.
#[test]
fn add_attaches_the_word_list_chosen() {
    let dir = TempDir::new("herbs");
    let path = dir.file("Herbs.dic");
    std::fs::write(&path, "sorrel\ntansy\n").unwrap();
    let chosen = path.clone();
    let mut w = open_with(&[], move |app| app.with_dictionary_picker(Arc::new(move || Some(chosen.clone()))));
    run_command(&mut w, "window.customDictionaries", json!({}));
    pick(&mut w, "dictionaries.add");
    w.rest();
    let list = dictionaries(&mut w);
    assert_eq!(list[0]["name"], "Herbs", "{list}");
    assert_eq!(list[0]["words"], json!(2));
    w.get_by_label_contains("Herbs");
}

/// A settings store keeps what the window changes.
#[test]
fn the_words_and_options_of_the_window_are_the_persons_settings() {
    let host = Arc::new(MemoryHost::default());
    let (profile, _) = Profile::<WindowPrefs>::open_host(host.clone(), LocaleSource::Fixed(None));
    let mut w = open_with(&["teh cat"], |app| app.with_prefs(profile));
    f7(&mut w);
    pick(&mut w, "spelling.add");
    run_command(&mut w, "window.proofingOptions", json!({}));
    pick(&mut w, "options.proofing.ignore_numbers");
    pick(&mut w, "options.ok");
    w.rest();
    let config = host.config_text().unwrap_or_default();
    assert!(config.contains("ignore_numbers = false"), "{config}");
    assert!(config.contains("Custom"), "the dictionary Add made is listed: {config}");
}

/// The cards fit a narrow and a wide window and name every widget.
#[test]
fn the_windows_fit_narrow_and_wide() {
    for width in [640.0_f32, 1024.0, 1920.0] {
        dictionary("en-US", ENGLISH);
        let mut w = edit_window([width, 600.0]);
        add_box(&mut w, 0, "teh cat");
        f7(&mut w);
        let card = w.state().element("spelling.card").expect("drawn").rect;
        assert!(card.left() >= 0.0 && card.right() <= width && card.top() >= 0.0 && card.bottom() <= 600.0, "{width}: {card:?}");
        pick(&mut w, "spelling.options");
        pick(&mut w, "options.proofing.dictionaries");
        assert!(w.state().custom_dictionaries_open());
    }
}

/// Pictures of the Spelling window at a word, at its end and at the Proofing page and the Custom Dictionaries window, light and dark, at three widths, written to
/// the folder `LANG_DUMP` names, for a person to look at. Not a test of anything.
#[test]
#[ignore = "writes pictures of the spelling windows to LANG_DUMP, for a person to look at"]
fn a_look_at_the_spelling_windows() {
    use crate::stencils::stencils::{Textures, paint, save_png};
    let dir = std::path::PathBuf::from(std::env::var_os("LANG_DUMP").expect("LANG_DUMP names the folder to write to"));
    dictionary("en-US", ENGLISH);
    for theme in ["light", "dark"] {
        for width in [640.0_f32, 1024.0, 1920.0] {
            for view in ["word", "repeated", "complete", "options", "dictionaries", "words"] {
                let textures = Textures::default();
                let session = diacraft_testkit::fixtures::landscape_session();
                let app = DiacraftApp::new(session, None).with_inline_pictures(bundled_drawer());
                let height = if width < 700.0 { 480.0 } else { 768.0 };
                let mut w: Window = egui_kittest::Harness::builder()
                    .with_size(egui::Vec2::new(width, height))
                    .with_pixels_per_point(1.0)
                    .with_step_dt(1.0 / 60.0)
                    .renderer(textures.clone())
                    .build_eframe(|_| app.with_clock(diacraft_ui_egui::clock::Clock::manual()));
                w.rest();
                run_command(&mut w, "window.theme", json!({"theme": theme}));
                let text = if view == "repeated" { "the the cat" } else { "a teh dog sat on the mat" };
                add_box(&mut w, 1, text);
                run_command(&mut w, "edit.select", json!({"ids": []}));
                match view {
                    "word" | "repeated" => run_command(&mut w, "window.spelling", json!({})),
                    "complete" => {
                        let ids = boxes(&w);
                        run_command(&mut w, "text.format", json!({"ids": ids, "language": "fr-FR"}));
                        run_command(&mut w, "window.spelling", json!({}));
                    }
                    "options" => run_command(&mut w, "window.proofingOptions", json!({})),
                    _ => {
                        for name in ["Custom", "Plant names"] {
                            run_command(&mut w, "dictionary.new", json!({"name": name}));
                        }
                        for word in ["sorrel", "tansy", "yarrow"] {
                            run_command(&mut w, "dictionary.add_word", json!({"word": word}));
                        }
                        run_command(&mut w, "window.customDictionaries", json!({}));
                        if view == "words" {
                            pick(&mut w, "dictionaries.edit");
                        }
                    }
                }
                w.rest();
                save_png(&dir.join(format!("{view}-{theme}-{width}.png")), paint(&w, &textures));
            }
        }
    }
}
