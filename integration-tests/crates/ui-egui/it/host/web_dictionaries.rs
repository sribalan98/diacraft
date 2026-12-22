//! The English dictionaries of a window whose host fetches them (the web build carries none): no mark and a line
//! that says loading while they are on their way, marks by the fetched words once they have come, and a line in words when they cannot be had.
//!
//! The host is the test's own and answers when the test says; the dictionaries are made here (nextest runs each test in its own process).

use std::collections::HashMap;
use std::sync::{Arc, Mutex};

use diacraft_engine::proof::English;
use diacraft_ui_egui::render_worker::bundled_drawer;
use diacraft_ui_egui::{Asset, AssetHost, Bytes, DiacraftApp, DictionaryFile, EnglishDictionaries, Fetch};
use egui::Context;
use egui_kittest::kittest::Queryable;
use serde_json::json;

use crate::edit::text::editing::edit_window_with;
use crate::features::proof::proof_marks::{boxed, marked, open_box};
use crate::stencils::stencils::{Textures, paint, save_png};
use crate::support::{Rest, Window, fast_window_with, run_command};

const WORDS: &[&str] = &["the", "cat", "dog", "a", "sat"];

/// A host of a program with no English of its own: it answers what the test put in it, and records what the window asked for and let go of.
#[derive(Default)]
struct Fetching {
    answers: Mutex<HashMap<Asset, Fetch>>,
    wanted: Mutex<Vec<Asset>>,
    taken: Mutex<Vec<Asset>>,
}

impl Fetching {
    fn answer(&self, asset: Asset, fetch: Fetch) {
        self.answers.lock().unwrap().insert(asset, fetch);
    }

    fn wanted(&self, asset: Asset) -> usize {
        self.wanted.lock().unwrap().iter().filter(|a| **a == asset).count()
    }

    fn taken(&self, asset: Asset) -> usize {
        self.taken.lock().unwrap().iter().filter(|a| **a == asset).count()
    }

    /// Both files of the American dictionary, made of [`WORDS`].
    fn deliver(&self) {
        let dic = format!("{}\n{}\n", WORDS.len(), WORDS.join("\n"));
        self.answer(us(DictionaryFile::Aff), bytes("SET UTF-8\n"));
        self.answer(us(DictionaryFile::Dic), bytes(&dic));
    }
}

impl AssetHost for Fetching {
    fn want(&self, _ctx: &Context, asset: Asset) {
        self.wanted.lock().unwrap().push(asset);
    }

    fn state(&self, asset: Asset) -> Fetch {
        self.answers.lock().unwrap().get(&asset).cloned().unwrap_or(Fetch::Waiting)
    }

    fn english_dictionaries(&self) -> EnglishDictionaries {
        EnglishDictionaries::Fetched
    }

    fn release(&self, asset: Asset) {
        self.taken.lock().unwrap().push(asset);
    }
}

fn us(file: DictionaryFile) -> Asset {
    Asset::Dictionary(English::UnitedStates, file)
}

fn bytes(text: &str) -> Fetch {
    Fetch::Ready(Bytes::Shared(Arc::from(text.as_bytes())))
}

fn window_with(host: &Arc<Fetching>) -> Window {
    edit_window_with([1280.0, 800.0], |app| app.with_inline_dictionaries().with_asset_host(host.clone()))
}

fn says(w: &Window, words: &str) -> bool {
    w.query_by_label_contains(words).is_some()
}

/// The line is in the language of the window. The language of the dictionary keeps the name the engine's table gives it.
#[test]
fn the_line_of_a_dictionary_on_its_way_is_in_the_windows_language() {
    let host = Arc::new(Fetching::default());
    let mut w = window_with(&host);
    run_command(&mut w, "window.displayLanguage", json!({"code": "de"}));
    boxed(&mut w, "teh cat");
    open_box(&mut w);
    assert!(says(&w, "Wörterbuch für English (United States) wird geladen..."));
    assert!(!says(&w, "Loading the dictionary"));
}

#[test]
fn a_dictionary_on_its_way_marks_nothing_and_says_it_is_loading() {
    let host = Arc::new(Fetching::default());
    let mut w = window_with(&host);
    boxed(&mut w, "teh cat");
    assert_eq!(host.wanted(us(DictionaryFile::Dic)), 0, "nothing is fetched until text is edited or checked");
    open_box(&mut w);
    assert!(marked(&w).is_empty(), "{:?}", marked(&w));
    assert!(says(&w, "Loading the dictionary for English (United States)"));
    assert!(host.wanted(us(DictionaryFile::Aff)) >= 1 && host.wanted(us(DictionaryFile::Dic)) >= 1);
    assert_eq!(host.wanted(Asset::Dictionary(English::Britain, DictionaryFile::Dic)), 0, "and no dictionary the text does not use");
}

#[test]
fn the_fetched_dictionary_marks_the_words_once_it_has_come() {
    let host = Arc::new(Fetching::default());
    let mut w = window_with(&host);
    boxed(&mut w, "teh cat sat");
    open_box(&mut w);
    host.deliver();
    w.step();
    w.rest();
    assert_eq!(marked(&w), ["teh"]);
    assert!(!says(&w, "Loading the dictionary"), "the line goes");
    assert_eq!((host.taken(us(DictionaryFile::Aff)), host.taken(us(DictionaryFile::Dic))), (1, 1), "the host may let the bytes go");
    let asked = host.wanted(us(DictionaryFile::Dic));
    w.step();
    w.rest();
    assert_eq!(host.wanted(us(DictionaryFile::Dic)), asked, "it is not asked for again");
    assert_eq!(w.state().ui_panics(), 0);
}

/// The program of this test carries English, so an English the host could not give is read as the program has it; a build with none (the browser) says why instead, which the
/// unit tests of `dictionary_note` hold.
#[test]
fn a_dictionary_that_cannot_be_had_is_given_up_on_and_not_asked_for_again() {
    let host = Arc::new(Fetching::default());
    let mut w = window_with(&host);
    boxed(&mut w, "teh cat");
    open_box(&mut w);
    host.answer(us(DictionaryFile::Aff), bytes("SET UTF-8\n"));
    host.answer(us(DictionaryFile::Dic), Fetch::Failed("the English dictionary could not be fetched (the server answered 404)".to_owned()));
    w.step();
    w.rest();
    assert!(!says(&w, "Loading the dictionary"), "the line goes");
    assert_eq!(marked(&w), ["teh"], "the English the program carries is read");
    let asked = host.wanted(us(DictionaryFile::Dic));
    w.step();
    w.rest();
    assert_eq!(host.wanted(us(DictionaryFile::Dic)), asked, "a dictionary that failed is not asked for again");
    assert_eq!(w.state().ui_panics(), 0);
}

#[test]
fn a_dictionary_that_is_no_dictionary_is_refused_and_asked_for_once() {
    let host = Arc::new(Fetching::default());
    let mut w = window_with(&host);
    boxed(&mut w, "teh cat");
    open_box(&mut w);
    host.answer(us(DictionaryFile::Aff), bytes("SET UTF-8\n"));
    host.answer(us(DictionaryFile::Dic), bytes("0\n"));
    w.step();
    w.rest();
    assert!(!says(&w, "Loading the dictionary"), "a pair with no word is refused: the line goes");
    let asked = host.wanted(us(DictionaryFile::Dic));
    w.step();
    w.rest();
    assert_eq!(host.wanted(us(DictionaryFile::Dic)), asked);
    assert_eq!(w.state().ui_panics(), 0);
}

#[test]
fn a_window_whose_program_has_its_own_englishes_fetches_none() {
    struct Plain(Fetching);
    impl AssetHost for Plain {
        fn want(&self, ctx: &Context, asset: Asset) {
            self.0.want(ctx, asset);
        }
        fn state(&self, asset: Asset) -> Fetch {
            self.0.state(asset)
        }
    }
    let host = Arc::new(Plain(Fetching::default()));
    let mut w = edit_window_with([1280.0, 800.0], |app| app.with_inline_dictionaries().with_asset_host(host.clone()));
    boxed(&mut w, "teh cat");
    open_box(&mut w);
    assert_eq!(host.0.wanted(us(DictionaryFile::Dic)), 0);
}

/// Pictures of the line under a box that waits for its English dictionary and of the one that says it will not come, written to the folder `WEB_LOOK` names, for a person
/// to look at. Not a test of anything.
#[test]
#[ignore = "writes pictures of the dictionary lines to WEB_LOOK, for a person to look at"]
fn a_look_at_the_dictionary_lines() {
    let dir = std::path::PathBuf::from(std::env::var_os("WEB_LOOK").expect("WEB_LOOK names the folder to write to"));
    for (name, fails) in [("dictionary-loading", false), ("dictionary-not-available", true)] {
        let host = Arc::new(Fetching::default());
        let textures = Textures::default();
        let session = diacraft_testkit::fixtures::landscape_session();
        let app = DiacraftApp::new(session, None).with_inline_pictures(bundled_drawer()).with_inline_dictionaries().with_asset_host(host.clone());
        let mut w = fast_window_with(app, [900.0, 520.0], textures.clone());
        w.rest();
        run_command(&mut w, "view.zoom", json!({"percent": 100}));
        boxed(&mut w, "teh cat sat");
        open_box(&mut w);
        if fails {
            host.answer(us(DictionaryFile::Aff), bytes("SET UTF-8\n"));
            host.answer(us(DictionaryFile::Dic), Fetch::Failed("the English dictionary could not be fetched (the server answered 404)".to_owned()));
            w.step();
        }
        w.rest();
        save_png(&dir.join(format!("{name}.png")), paint(&w, &textures));
    }
}
