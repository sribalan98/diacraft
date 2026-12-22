//! The check of the text open in an editor: the words it marks, what it leaves alone, that
//! it never waits for a dictionary and that of a long text it reads so much a call.

use std::time::Duration;

use diacraft_engine::Session;
use diacraft_engine::proof::{DictionaryLoad, EditorCheck, EditorFinding, English, LIVE_CHECK_BYTES};
use diacraft_testkit::package::{MasterSpec, VsdxBuilder, shape_with};
use serde_json::json;

use crate::proof::proof_common::{dictionary, drawing, english, page, shape, tag, texts};
use crate::run;
use crate::support::native_common::Dir;

/// The check of shape `id` of page 1, its dictionaries read at once.
fn checked(s: &mut Session, id: u32, budget: usize) -> EditorCheck {
    let doc = s.document().unwrap().clone();
    s.check_editor_text(&doc, 1, id, budget, DictionaryLoad::Now)
}

fn marked(found: &[EditorFinding]) -> Vec<(&str, usize, usize)> {
    found.iter().map(|f| (f.word.as_str(), f.start, f.end)).collect()
}

#[test]
fn only_the_misspelled_word_is_marked_and_nothing_is_changed() {
    english();
    let (mut s, _dir) = drawing(&texts(&["teh cat"]));
    let before = s.revision();
    let got = checked(&mut s, 1, LIVE_CHECK_BYTES);
    assert_eq!(marked(&got.findings), [("teh", 0, 3)]);
    assert_eq!(got.findings[0].language, Some(tag("en-US")));
    assert!(!got.findings[0].repeated && !got.more);
    assert_eq!(s.revision(), before, "a check changes nothing");
}

#[test]
fn a_window_never_waits_for_a_dictionary() {
    english();
    let (mut s, _dir) = drawing(&texts(&["teh cat"]));
    let doc = s.document().unwrap().clone();
    let first = s.check_editor_text(&doc, 1, 1, LIVE_CHECK_BYTES, DictionaryLoad::InBackground);
    assert_eq!(first.loading, [tag("en-US")], "the dictionary is asked for and named");
    assert!(first.findings.is_empty(), "nothing is marked while it loads");
    for _ in 0..2000 {
        let next = s.check_editor_text(&doc, 1, 1, LIVE_CHECK_BYTES, DictionaryLoad::InBackground);
        if next.loading.is_empty() {
            assert_eq!(marked(&next.findings), [("teh", 0, 3)]);
            return;
        }
        std::thread::sleep(Duration::from_millis(5));
    }
    panic!("the dictionary did not load");
}

#[test]
fn a_language_with_no_dictionary_is_left_alone_without_a_word() {
    english();
    let (mut s, _dir) = drawing(&texts(&["teh cat"]));
    run(&mut s, "text.format", json!({"ids": [1], "language": "xx-XX"}));
    let got = checked(&mut s, 1, LIVE_CHECK_BYTES);
    assert!(got.findings.is_empty() && got.loading.is_empty(), "{got:?}");
}

#[test]
fn each_run_is_checked_in_its_own_language() {
    english();
    dictionary("de-DE", &["Katze", "die"]);
    let (mut s, _dir) = drawing(&texts(&["die Katze teh"]));
    run(&mut s, "text.format", json!({"ids": [1], "language": "de-DE", "start": 0, "end": 9}));
    assert_eq!(marked(&checked(&mut s, 1, LIVE_CHECK_BYTES).findings), [("teh", 10, 13)]);
}

#[test]
fn a_field_does_not_move_the_places_of_the_words() {
    english();
    let extra = r#"<Section N="Field"><Row IX="0"><Cell N="Value" V="3"/></Row></Section>"#;
    let (mut s, _dir) = drawing(&shape(1, extra, r#"the <fld IX="0">3</fld> teh"#));
    assert_eq!(diacraft_engine::draw::shown_text_view(s.document().unwrap(), 1, 1).unwrap().chars, "the  teh");
    assert_eq!(marked(&checked(&mut s, 1, LIVE_CHECK_BYTES).findings), [("teh", 5, 8)]);
}

#[test]
fn a_word_written_twice_is_marked_as_repeated() {
    english();
    let (mut s, _dir) = drawing(&texts(&["the the cat"]));
    let got = checked(&mut s, 1, LIVE_CHECK_BYTES);
    assert_eq!(marked(&got.findings), [("the", 4, 7)]);
    assert!(got.findings[0].repeated);
}

#[test]
fn a_shape_that_is_not_checked_has_no_marks() {
    english();
    let shapes =
        format!("{}{}{}", shape(1, r#"<Cell N="NoProofing" V="1"/>"#, "teh"), shape(2, r#"<Cell N="HideText" V="1"/>"#, "teh"), shape(3, "", "teh"));
    let (mut s, _dir) = drawing(&shapes);
    assert_eq!(marked(&checked(&mut s, 3, LIVE_CHECK_BYTES).findings), [("teh", 0, 3)]);
    assert!(checked(&mut s, 1, LIVE_CHECK_BYTES).findings.is_empty(), "NoProofing");
    assert!(checked(&mut s, 2, LIVE_CHECK_BYTES).findings.is_empty(), "HideText");
    assert!(checked(&mut s, 9, LIVE_CHECK_BYTES).findings.is_empty(), "no shape");
}

#[test]
fn no_proofing_is_inherited_from_the_master() {
    english();
    let master = MasterSpec::new(1, "Quiet").shapes(&shape(1, r#"<Cell N="NoProofing" V="1"/>"#, "quiet"));
    let instance = shape_with(1, r#" Type="Shape" Master="1""#, "<Text>teh</Text>");
    let dir = Dir::new();
    let mut s = Session::isolated();
    let package = VsdxBuilder::new().master(master).page(page(1, &instance)).build();
    run(&mut s, "file.open", json!({ "path": dir.write("a.vsdx", &package) }));
    assert!(checked(&mut s, 1, LIVE_CHECK_BYTES).findings.is_empty());
}

#[test]
fn check_as_you_type_off_and_hide_spelling_errors_give_no_marks() {
    english();
    let (mut s, _dir) = drawing(&texts(&["teh cat"]));
    assert!(!checked(&mut s, 1, LIVE_CHECK_BYTES).findings.is_empty());
    run(&mut s, "proofing.options", json!({"check_as_you_type": false}));
    assert!(checked(&mut s, 1, LIVE_CHECK_BYTES).findings.is_empty());
    run(&mut s, "proofing.options", json!({"check_as_you_type": true, "hide_errors": true}));
    assert!(checked(&mut s, 1, LIVE_CHECK_BYTES).findings.is_empty());
    run(&mut s, "proofing.options", json!({"hide_errors": false}));
    assert_eq!(marked(&checked(&mut s, 1, LIVE_CHECK_BYTES).findings), [("teh", 0, 3)]);
}

#[test]
fn a_word_added_or_ignored_is_marked_no_longer() {
    english();
    let (mut s, _dir) = drawing(&texts(&["teh wrod"]));
    assert_eq!(marked(&checked(&mut s, 1, LIVE_CHECK_BYTES).findings), [("teh", 0, 3), ("wrod", 4, 8)]);
    run(&mut s, "dictionary.add_word", json!({"word": "teh"}));
    assert_eq!(marked(&checked(&mut s, 1, LIVE_CHECK_BYTES).findings), [("wrod", 4, 8)]);
    run(&mut s, "spelling.ignore_all", json!({"word": "wrod"}));
    assert!(checked(&mut s, 1, LIVE_CHECK_BYTES).findings.is_empty());
}

/// Of the text not checked before, one call reads about its budget; what was checked before costs nothing.
#[test]
fn a_call_reads_so_much_and_says_there_is_more() {
    english();
    let (mut s, _dir) = drawing(&texts(&["the teh\nthe wrod\nthe dgo"]));
    let doc = s.document().unwrap().clone();
    let mut calls = 0;
    let words: Vec<String> = loop {
        let got = s.check_editor_text(&doc, 1, 1, 1, DictionaryLoad::Now);
        calls += 1;
        if !got.more {
            break got.findings.into_iter().map(|f| f.word).collect();
        }
        assert!(calls < 10, "the check ends");
    };
    assert_eq!(words, ["teh", "wrod", "dgo"]);
    assert!(calls <= 3, "a paragraph a call at least: {calls}");
}

/// A paragraph longer than one piece is read in pieces, and a word after the first piece stands where it stands in the text.
#[test]
fn a_long_paragraph_is_read_in_pieces() {
    english();
    let text = format!("{}teh", "the cat ".repeat(6_000));
    let (mut s, _dir) = drawing(&texts(&[&text]));
    let mut got = checked(&mut s, 1, LIVE_CHECK_BYTES);
    while got.more {
        got = checked(&mut s, 1, LIVE_CHECK_BYTES);
    }
    assert_eq!(marked(&got.findings), [("teh", 48_000, 48_003)]);
}

/// A host that carries no English (the web build) offers the ones it fetches: each is loading until its pair is given, and is asked of the host only once something
/// has met text in it.
#[test]
fn an_offered_english_is_loading_until_the_host_gives_it() {
    let (mut s, _dir) = drawing(&texts(&["teh cat"]));
    s.offer_dictionaries(&English::ALL);
    assert!(s.wanted_dictionaries().is_empty(), "nothing has met English text");
    let got = checked(&mut s, 1, LIVE_CHECK_BYTES);
    assert_eq!(got.loading, [tag("en-US")]);
    assert!(got.findings.is_empty() && got.missing.is_empty(), "{got:?}");
    assert_eq!(s.wanted_dictionaries(), [English::UnitedStates], "and no other English");
    let words = format!("{}\n{}\n", crate::proof::proof_common::ENGLISH.len(), crate::proof::proof_common::ENGLISH.join("\n"));
    s.register_dictionary(English::UnitedStates, b"SET UTF-8\n", words.as_bytes()).unwrap();
    let got = checked(&mut s, 1, LIVE_CHECK_BYTES);
    assert!(got.loading.is_empty());
    assert_eq!(marked(&got.findings), [("teh", 0, 3)]);
    assert!(s.wanted_dictionaries().is_empty(), "it is here");
}

#[test]
fn a_command_that_meets_offered_english_asks_for_it_too() {
    let (mut s, _dir) = drawing(&texts(&["teh cat"]));
    s.offer_dictionaries(&English::ALL);
    let answer = run(&mut s, "spelling.check", json!({}));
    assert_eq!(answer["unchecked"][0]["why"], "its dictionary is loading", "{answer}");
    assert_eq!(s.wanted_dictionaries(), [English::UnitedStates]);
}

/// The Language window says a language the program can get as ready, before it was fetched.
#[test]
fn an_offered_english_reads_as_ready_until_something_needs_it() {
    let (mut s, _dir) = drawing(&texts(&["cat"]));
    s.offer_dictionaries(&English::ALL);
    let listed = run(&mut s, "language.list", json!({"filter": "en-GB"}));
    let british = listed["languages"].as_array().unwrap().iter().find(|l| l["tag"] == "en-GB").expect("en-GB is listed");
    assert_eq!((british["proofing"].as_str(), british["source"].as_str()), (Some("ready"), Some("built-in")), "{british}");
}

#[test]
fn a_withdrawn_english_is_read_as_the_program_has_it() {
    let (mut s, _dir) = drawing(&texts(&["teh cat"]));
    s.offer_dictionaries(&English::ALL);
    assert_eq!(checked(&mut s, 1, LIVE_CHECK_BYTES).loading, [tag("en-US")]);
    s.withdraw_dictionary(English::UnitedStates);
    assert!(checked(&mut s, 1, LIVE_CHECK_BYTES).loading.is_empty());
    assert!(s.wanted_dictionaries().is_empty());
}

#[test]
fn a_bad_pair_is_refused_in_words() {
    let mut s = Session::isolated();
    let refused = s.register_dictionary(English::Canada, b"SET UTF-8\n", b"0\n").unwrap_err();
    assert!(refused.contains("no words"), "{refused}");
}

#[test]
fn a_language_with_no_dictionary_is_named_as_missing() {
    english();
    let (mut s, _dir) = drawing(&texts(&["teh cat"]));
    run(&mut s, "text.format", json!({"ids": [1], "language": "xx-XX"}));
    assert_eq!(checked(&mut s, 1, LIVE_CHECK_BYTES).missing, [tag("xx-XX")]);
}
