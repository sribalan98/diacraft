//! The person's editing languages as a command, `language.editing`, and the preferred one a drawing that states no language is read in.

use diacraft_engine::{EngineError, Session};
use diacraft_testkit::package::{PageSpec, VsdxBuilder, shape_with};
use serde_json::{Value, json};

use crate::run;
use crate::stencil::store::stencil_open::box_cells;
use crate::support::native_common::Dir;

fn tags(answer: &Value) -> Vec<String> {
    answer["editing"].as_array().expect("a list").iter().map(|l| l["tag"].as_str().expect("a tag").to_owned()).collect()
}

fn refused(s: &mut Session, languages: Value) -> String {
    let e = s.execute("language.editing", &json!({"languages": languages})).expect_err("refused");
    assert!(matches!(e, EngineError::BadParams { .. }), "{e}");
    e.to_string()
}

#[test]
fn the_command_tells_and_replaces_the_editing_languages() {
    let mut s = Session::isolated();
    let none = run(&mut s, "language.editing", json!({}));
    assert_eq!((tags(&none), none["preferred"].clone(), none["changed"].clone()), (Vec::new(), Value::Null, json!(false)));
    let set = run(&mut s, "language.editing", json!({"languages": ["fr-fr", " de-DE "]}));
    assert_eq!(tags(&set), ["fr-FR", "de-DE"], "in canonical case, in order");
    assert_eq!(set["editing"][0]["name"], "French (France)");
    assert_eq!((set["preferred"].as_str(), set["changed"].as_bool()), (Some("fr-FR"), Some(true)));
    let again = run(&mut s, "language.editing", json!({"languages": ["fr-FR", "de-DE"]}));
    assert_eq!(again["changed"], false, "the same list changes nothing");
    assert_eq!(tags(&run(&mut s, "language.editing", json!({}))), ["fr-FR", "de-DE"]);
}

#[test]
fn a_program_takes_the_change_once_to_save_it_and_the_list_it_gave_is_no_change() {
    let mut s = Session::isolated();
    s.set_editing_languages(&["en-US".to_owned()]);
    assert_eq!(s.take_editing_change(), None, "what the program gave the session is its own");
    run(&mut s, "language.editing", json!({"languages": ["ja-JP"]}));
    assert_eq!(s.take_editing_change(), Some(vec!["ja-JP".to_owned()]));
    assert_eq!(s.take_editing_change(), None, "once");
}

#[test]
fn a_new_drawing_is_made_in_the_first_editing_language_and_the_command_is_no_undo_step() {
    let mut s = Session::isolated();
    run(&mut s, "file.new", json!({}));
    let steps = s.history().expect("a drawing").undo_len();
    run(&mut s, "language.editing", json!({"languages": ["fr-FR"]}));
    assert_eq!(s.history().expect("a drawing").undo_len(), steps, "a setting of the person");
    run(&mut s, "file.new", json!({}));
    assert_eq!(run(&mut s, "language.at", json!({}))["language"], "fr-FR");
}

#[test]
fn a_list_that_is_no_list_of_languages_is_refused_and_changes_nothing() {
    let mut s = Session::isolated();
    s.set_editing_languages(&["en-US".to_owned()]);
    let many: Vec<String> = (0..33).map(|n| format!("x-{n}")).collect();
    for (given, words) in [
        (json!([]), "at least one"),
        (json!("fr-FR"), "array"),
        (json!([1]), "language tag"),
        (json!(["not a tag"]), "language tag"),
        (json!(["x-none"]), "x-none"),
        (json!(["fr-FR", "fr-fr"]), "twice"),
        (json!(many), "32"),
    ] {
        let said = refused(&mut s, given.clone());
        assert!(said.contains(words), "{given}: {said}");
    }
    assert_eq!(tags(&run(&mut s, "language.editing", json!({}))), ["en-US"]);
}

/// A VSDX drawing that states no language, with one shape that holds text, opened.
fn unstated() -> (Session, Dir, u32) {
    let shape = shape_with(1, r#" Type="Shape""#, &format!("{}<Text>word</Text>", box_cells(2.0, 1.0)));
    let sheet = r#"<Cell N="PageWidth" V="8.5"/><Cell N="PageHeight" V="11"/>"#;
    let bytes = VsdxBuilder::new().page(PageSpec::new(1, "Page-1").sheet(sheet).shapes(&shape)).build();
    let dir = Dir::new();
    let mut s = Session::isolated();
    run(&mut s, "file.open", json!({ "path": dir.write("a.vsdx", &bytes) }));
    (s, dir, 1)
}

#[test]
fn a_drawing_that_states_no_language_is_read_in_the_preferred_one() {
    let (mut s, _dir, id) = unstated();
    assert_eq!(run(&mut s, "language.at", json!({}))["language"], "en-US", "a program with no profile");
    s.set_editing_languages(&["fr-FR".to_owned()]);
    assert_eq!(run(&mut s, "language.at", json!({}))["language"], "fr-FR", "the drawing");
    assert_eq!(run(&mut s, "language.at", json!({"ids": [id]}))["language"], "fr-FR", "its shape");
    let settings = run(&mut s, "text.settings", json!({"ids": [id]}));
    assert_eq!(settings["shapes"][0]["language"], "fr-FR", "the Text dialog's");
    assert_eq!(run(&mut s, "document.language", json!({"language": "de-DE"}))["language"], "de-DE");
    assert_eq!(run(&mut s, "language.at", json!({}))["language"], "de-DE", "what the drawing states wins");
}

/// The picture of a drawing with no language of its own follows the preferred one too: the capital of the Turkish `i` is the dotted one.
#[test]
fn the_picture_of_a_drawing_with_no_language_follows_the_preferred_one() {
    let (mut s, dir, id) = unstated();
    run(&mut s, "text.format", json!({"ids": [id], "case": "all_caps"}));
    run(&mut s, "shape.set_text", json!({"id": id, "text": "iii"}));
    let svg = |s: &mut Session, name: &str| {
        let path = dir.path(name);
        run(s, "file.export", json!({"path": path}));
        std::fs::read(&path).expect("the export")
    };
    let english = svg(&mut s, "english.svg");
    s.set_editing_languages(&["tr-TR".to_owned()]);
    let turkish = svg(&mut s, "turkish.svg");
    assert_ne!(english, turkish, "the dotted capital is drawn");
}
