//! A dictionary added in the browser: the page chooses one file at a time, an `.aff` or a `.dic` waits for the
//! other, the pair is used at once and the window says it is kept until the page is closed. An archive goes whole, and what is no dictionary is refused in words.
//!
//! The host is the test's own, standing in for the page; its files live in the engine's memory as the page's do, and each is let go of when the window is done with it.

use std::collections::VecDeque;
use std::path::{Path, PathBuf};
use std::sync::mpsc::{Receiver, channel};
use std::sync::{Arc, Mutex};

use diacraft_engine::memfs::{self, Keep};
use diacraft_ui_egui::render_worker::bundled_drawer;
use diacraft_ui_egui::{Delivered, DiacraftApp, DroppedFile, FileHost, Want, place};
use egui::Context;
use egui_kittest::kittest::Queryable;
use serde_json::json;

use crate::host::file_host::Memory;
use crate::stencils::stencils::{Textures, paint, save_png};
use crate::support::{Rest, Window, click, fast_window, fast_window_with, press, run_command};

const AFF: &[u8] = b"SET UTF-8\n";
const DIC: &[u8] = b"2\nzorp\nflim\n";

/// The page: it answers each choice with the next file the test put in it, and lets go of the files the window says it is done with.
#[derive(Default)]
struct Hosted {
    picks: Mutex<VecDeque<(String, Vec<u8>)>>,
    wants: Mutex<Vec<Want>>,
    placed: Mutex<Vec<PathBuf>>,
    released: Mutex<Vec<PathBuf>>,
}

impl Hosted {
    fn will_pick(&self, name: &str, bytes: &[u8]) {
        self.picks.lock().unwrap().push_back((name.to_owned(), bytes.to_vec()));
    }

    fn wants(&self) -> Vec<Want> {
        self.wants.lock().unwrap().clone()
    }

    fn released(&self) -> usize {
        self.released.lock().unwrap().len()
    }

    /// Whether the page holds a file the window did not let go of.
    fn holds_any(&self) -> bool {
        self.placed.lock().unwrap().iter().any(|path| memfs::contains(path))
    }
}

impl FileHost for Hosted {
    fn choose(&self, ctx: &Context, want: Want) -> Receiver<Option<PathBuf>> {
        self.wants.lock().unwrap().push(want);
        let (tx, rx) = channel();
        let path = self.picks.lock().unwrap().pop_front().map(|(name, bytes)| {
            let path = place(&name);
            memfs::put(&path, bytes, Keep::Once).unwrap();
            self.placed.lock().unwrap().push(path.clone());
            path
        });
        tx.send(path).unwrap();
        ctx.request_repaint();
        rx
    }

    fn deliver(&self, _ctx: &Context, _path: &Path) -> Receiver<Result<Delivered, String>> {
        channel().1
    }

    fn dropped(&self) -> Vec<DroppedFile> {
        Vec::new()
    }

    fn refusals(&self) -> Vec<String> {
        Vec::new()
    }

    fn release(&self, path: &Path) {
        self.released.lock().unwrap().push(path.to_path_buf());
        memfs::remove(path);
    }
}

/// A browser's window with Options, Language open on a language that has no dictionary.
fn window(host: &Arc<Hosted>) -> Window {
    let mut session = diacraft_testkit::fixtures::landscape_session();
    session.add_dictionaries_for_the_visit(true);
    let app = DiacraftApp::new(session, None).with_inline_pictures(bundled_drawer()).with_file_host(host.clone());
    let mut w = fast_window(app, [1280.0, 900.0]);
    w.rest();
    run_command(&mut w, "language.editing", json!({"languages": ["fy-NL"]}));
    run_command(&mut w, "window.languagePreferences", json!({}));
    w
}

fn add_button(w: &mut Window) {
    press(w, "options.editing.dictionary");
    w.rest();
}

fn notice(w: &Window) -> String {
    w.state().notice().unwrap_or_default().to_owned()
}

#[test]
fn an_aff_and_a_dic_chosen_one_after_the_other_are_added_used_at_once_and_said_to_last_a_visit() {
    let _memory = Memory::on();
    let host = Arc::new(Hosted::default());
    let mut w = window(&host);
    assert!(w.query_by_label_contains("Proofing not installed").is_some(), "the language has no dictionary");
    host.will_pick("fy_NL.aff", AFF);
    add_button(&mut w);
    assert!(notice(&w).contains("needs its .dic file"), "{}", notice(&w));
    assert!(w.query_by_label_contains("Proofing not installed").is_some(), "nothing is added yet");
    host.will_pick("fy_NL.dic", DIC);
    add_button(&mut w);
    assert!(notice(&w).starts_with("Added the dictionary for "), "{}", notice(&w));
    assert!(notice(&w).ends_with("It is kept until this page is closed."), "{}", notice(&w));
    assert!(w.query_by_label_contains("Proofing ready: added by you").is_some(), "the page lists it as the person's own");
    assert!(w.state().element("options.editing.dictionary").is_none(), "the language has a dictionary now");
    let suggested = w.state_mut().execute("spelling.suggest", &json!({"word": "zorq", "language": "fy-NL"})).unwrap();
    assert_eq!(suggested["ready"], true);
    assert_eq!(host.wants(), [Want::Dictionary, Want::Dictionary]);
    assert_eq!(host.released(), 2);
    assert!(!host.holds_any(), "the page keeps no file of it");
    assert_eq!(w.state().ui_panics(), 0);
}

#[test]
fn the_dic_may_come_first_and_two_files_of_one_kind_do_not_make_a_pair() {
    let _memory = Memory::on();
    let host = Arc::new(Hosted::default());
    let mut w = window(&host);
    host.will_pick("fy_NL.dic", DIC);
    add_button(&mut w);
    assert!(notice(&w).contains("needs its .aff file"), "{}", notice(&w));
    host.will_pick("fy.dic", DIC);
    add_button(&mut w);
    assert!(notice(&w).contains("needs its .aff file"), "{}", notice(&w));
    assert_eq!(host.released(), 1, "the first .dic is let go of, the second waits");
    host.will_pick("fy.aff", AFF);
    add_button(&mut w);
    assert!(notice(&w).starts_with("Added the dictionary"), "{}", notice(&w));
    assert!(!host.holds_any());
}

#[test]
fn a_file_that_is_no_archive_is_refused_in_words_and_let_go_of() {
    let _memory = Memory::on();
    let host = Arc::new(Hosted::default());
    let mut w = window(&host);
    host.will_pick("words.zip", b"this is not an archive");
    add_button(&mut w);
    assert!(notice(&w).contains("archive"), "{}", notice(&w));
    assert!(w.query_by_label_contains("Proofing not installed").is_some());
    assert_eq!(host.released(), 1);
    assert!(!host.holds_any());
}

#[test]
fn a_file_that_waits_for_its_pair_is_let_go_of_when_the_dialog_closes() {
    let _memory = Memory::on();
    let host = Arc::new(Hosted::default());
    let mut w = window(&host);
    host.will_pick("fy_NL.aff", AFF);
    add_button(&mut w);
    assert!(host.holds_any(), "the .aff waits");
    let at = w.state().element("options.cancel").expect("Cancel").rect.center();
    click(&mut w, at);
    w.rest();
    assert!(!host.holds_any(), "closing the dialog lets go of it");
    assert_eq!(host.released(), 1);
}

#[test]
fn a_chooser_that_is_closed_adds_nothing() {
    let _memory = Memory::on();
    let host = Arc::new(Hosted::default());
    let mut w = window(&host);
    add_button(&mut w);
    assert_eq!(host.wants(), [Want::Dictionary]);
    assert!(w.query_by_label_contains("Proofing not installed").is_some());
    assert_eq!(host.released(), 0);
}

/// Pictures of Options, Language after a dictionary was added, and of the status bar after it closes, written to the folder `WEB_LOOK` names, for a person to look at. Not a
/// test of anything.
#[test]
#[ignore = "writes pictures of the added dictionary to WEB_LOOK, for a person to look at"]
fn a_look_at_the_options_page_after_adding_a_dictionary() {
    let _memory = Memory::on();
    let dir = PathBuf::from(std::env::var_os("WEB_LOOK").expect("WEB_LOOK names the folder to write to"));
    let host = Arc::new(Hosted::default());
    let textures = Textures::default();
    let mut session = diacraft_testkit::fixtures::landscape_session();
    session.add_dictionaries_for_the_visit(true);
    let app = DiacraftApp::new(session, None).with_inline_pictures(bundled_drawer()).with_file_host(host.clone());
    let mut w = fast_window_with(app, [1280.0, 760.0], textures.clone());
    w.rest();
    run_command(&mut w, "language.editing", json!({"languages": ["fy-NL"]}));
    run_command(&mut w, "window.languagePreferences", json!({}));
    save_png(&dir.join("options-before.png"), paint(&w, &textures));
    host.will_pick("fy_NL.aff", AFF);
    add_button(&mut w);
    save_png(&dir.join("options-half.png"), paint(&w, &textures));
    host.will_pick("fy_NL.dic", DIC);
    add_button(&mut w);
    save_png(&dir.join("options-added.png"), paint(&w, &textures));
    let at = w.state().element("options.cancel").expect("Cancel").rect.center();
    click(&mut w, at);
    w.rest();
    save_png(&dir.join("status-bar-after.png"), paint(&w, &textures));
}
