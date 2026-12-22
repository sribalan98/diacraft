use std::path::Path;
use std::sync::Arc;
use std::time::Duration;

use diacraft_engine::Session;
use egui::Context;
use serde_json::json;

use super::*;

#[test]
fn a_hunspell_file_goes_with_the_file_beside_it_and_an_archive_goes_whole() {
    let pair = json!({"aff": "/d/de_DE.aff", "dic": "/d/de_DE.dic"});
    assert_eq!(add_params(Path::new("/d/de_DE.aff")), Some(pair.clone()));
    assert_eq!(add_params(Path::new("/d/de_DE.dic")), Some(pair));
    assert_eq!(add_params(Path::new("/d/de.oxt")), Some(json!({"file": "/d/de.oxt"})));
    assert_eq!(add_params(Path::new("/d/words.ZIP")), Some(json!({"file": "/d/words.ZIP"})));
    assert_eq!(add_params(Path::new("/d/README")), Some(json!({"file": "/d/README"})));
}

#[test]
fn two_files_a_host_chose_one_at_a_time_are_a_pair_only_when_there_is_one_of_each_kind() {
    let (aff, dic) = (Path::new("/web/1/de_DE.aff"), Path::new("/web/2/de_DE.DIC"));
    let pair = json!({"aff": "/web/1/de_DE.aff", "dic": "/web/2/de_DE.DIC"});
    assert_eq!(pair_params(aff, dic), Some(pair.clone()));
    assert_eq!(pair_params(dic, aff), Some(pair));
    assert_eq!(pair_params(aff, aff), None);
    assert_eq!(pair_params(dic, Path::new("/web/3/de.oxt")), None);
}

#[test]
fn a_dictionary_that_lasts_a_visit_says_so_and_one_in_a_folder_says_nothing() {
    let one = json!({"added": [{"name": "de_DE", "language": "de-DE"}], "folder": null, "kept": "visit"});
    assert_eq!(kept_words(&one).as_deref(), Some("Added the dictionary for German (Germany). It is kept until this page is closed."));
    let two = json!({"added": [{"name": "a", "language": "de-DE"}, {"name": "b", "language": "fr-FR"}], "kept": "visit"});
    assert_eq!(kept_words(&two).as_deref(), Some("Added 2 dictionaries. It is kept until this page is closed."));
    assert_eq!(kept_words(&json!({"added": [], "kept": "visit"})).as_deref(), Some("Added the dictionary. It is kept until this page is closed."));
    assert_eq!(kept_words(&json!({"added": [{"name": "de_DE", "language": "de-DE"}], "folder": "/d", "kept": "folder"})), None);
    assert_eq!(kept_words(&json!({})), None);
}

fn frames_until_the_chooser_answers(app: &mut DiacraftApp) {
    let ctx = Context::default();
    for _ in 0..500 {
        app.advance_dictionary(&ctx);
        if app.ui.proof.dictionary.pick.is_none() {
            return;
        }
        std::thread::sleep(Duration::from_millis(10));
    }
    panic!("the chooser did not answer");
}

#[test]
fn a_dictionary_chooser_that_fails_is_said_and_does_not_look_like_cancel() {
    let failing: FilePicker = Arc::new(|| panic!("the dialog could not be started"));
    let mut app = DiacraftApp::new(Session::new(), None).with_dictionary_picker(failing);
    app.ask_for_dictionary();
    frames_until_the_chooser_answers(&mut app);
    assert_eq!(app.notice(), Some(crate::features::data::file::chooser_closed()));
}

#[test]
fn a_dictionary_chooser_that_answers_none_gives_no_notice() {
    let cancelled: FilePicker = Arc::new(|| None);
    let mut app = DiacraftApp::new(Session::new(), None).with_dictionary_picker(cancelled);
    app.ask_for_dictionary();
    frames_until_the_chooser_answers(&mut app);
    assert_eq!(app.notice(), None);
}
