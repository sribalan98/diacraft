//! A dictionary a person adds where the program keeps no folder, the browser's way: the pair is given to the
//! checker as bytes, is used at once, is listed as the person's own, lasts as long as the session, and is taken out again. A desktop test turns it on with
//! `Session::add_dictionaries_for_the_visit`.

use diacraft_engine::Session;
use diacraft_engine::proof::English;
use serde_json::{Value, json};

use crate::proof::proof_common::*;
use crate::run;
use crate::support::native_common::Dir;

fn suggest(s: &mut Session, word: &str, language: &str) -> Value {
    run(s, "spelling.suggest", json!({ "word": word, "language": language }))
}

fn listed(s: &mut Session, language: &str) -> (Option<String>, Option<String>) {
    let all = run(s, "language.list", json!({ "filter": language }));
    let entry = all["languages"].as_array().and_then(|l| l.iter().find(|e| e["tag"] == language)).cloned().unwrap_or(Value::Null);
    (entry["proofing"].as_str().map(str::to_owned), entry["source"].as_str().map(str::to_owned))
}

/// The two files of a pair of the words `zorp` and `flim`.
fn files(dir: &Dir) -> (String, String) {
    (dir.write("src.aff", b"SET UTF-8\n"), dir.write("words.dic", b"2\nzorp\nflim\n"))
}

#[test]
fn a_pair_is_given_to_the_checker_listed_as_the_persons_and_taken_out_again() {
    let dir = Dir::new();
    let (aff, dic) = files(&dir);
    let mut s = Session::isolated();
    s.add_dictionaries_for_the_visit(true);
    assert_eq!(suggest(&mut s, "zorq", "fy-NL")["ready"], false);
    let added = run(&mut s, "language.add_dictionary", json!({ "aff": aff, "dic": dic, "language": "fy-NL" }));
    assert_eq!(added["added"][0], json!({ "name": "fy_NL", "language": "fy-NL" }));
    assert_eq!((added["kept"].as_str(), added["folder"].is_null()), (Some("visit"), true), "{added}");
    assert_eq!(suggest(&mut s, "zorq", "fy-NL")["ready"], true, "used at once");
    assert_eq!(listed(&mut s, "fy-NL"), (Some("ready".to_owned()), Some("added".to_owned())));
    assert!(run(&mut s, "language.dictionaries", json!({}))["folders"]["person"].is_null());
    assert_eq!(run(&mut s, "language.remove_dictionary", json!({ "language": "fy-NL" }))["removed"], 1);
    assert_eq!(suggest(&mut s, "zorq", "fy-NL")["ready"], false, "taken out");
    assert_eq!(run(&mut s, "language.remove_dictionary", json!({ "language": "fy-NL" }))["removed"], 0, "twice is none");
}

#[test]
fn what_is_no_dictionary_or_names_no_language_is_refused_in_words_and_nothing_is_added() {
    let dir = Dir::new();
    let (aff, dic) = files(&dir);
    let empty = dir.write("empty.dic", b"0\n");
    let mut s = Session::isolated();
    s.add_dictionaries_for_the_visit(true);
    assert!(refused(&mut s, "language.add_dictionary", json!({ "aff": aff, "dic": empty, "language": "fy-NL" })).contains("no words"));
    assert!(refused(&mut s, "language.add_dictionary", json!({ "aff": aff, "dic": dic })).contains("does not say its language"));
    assert!(refused(&mut s, "language.add_dictionary", json!({ "aff": aff })).contains("`aff` and `dic`"));
    assert_eq!(suggest(&mut s, "zorq", "fy-NL")["ready"], false);
    assert!(refused(&mut s, "language.remove_dictionary", json!({ "language": "not a tag" })).contains("language tag"));
}

#[test]
fn a_dictionary_added_for_an_english_the_host_gives_takes_its_place_and_gives_it_back() {
    let dir = Dir::new();
    let (aff, dic) = files(&dir);
    let mut s = Session::isolated();
    s.add_dictionaries_for_the_visit(true);
    s.offer_dictionaries(&[English::Britain]);
    assert_eq!(suggest(&mut s, "zorq", "en-GB")["ready"], false, "the host's English is on its way");
    assert_eq!(s.wanted_dictionaries(), [English::Britain]);
    run(&mut s, "language.add_dictionary", json!({ "aff": aff, "dic": dic, "language": "en-GB" }));
    assert_eq!(suggest(&mut s, "zorq", "en-GB")["ready"], true);
    assert!(s.wanted_dictionaries().is_empty(), "the person's pair is the English now: none is fetched");
    assert_eq!(run(&mut s, "language.remove_dictionary", json!({ "language": "en-GB" }))["removed"], 1);
    assert_eq!(suggest(&mut s, "zorq", "en-GB")["ready"], false);
    assert_eq!(s.wanted_dictionaries(), [English::Britain], "the host's English is wanted again");
}

#[test]
fn the_english_a_host_gave_is_not_the_persons_to_remove() {
    let mut s = Session::isolated();
    s.add_dictionaries_for_the_visit(true);
    s.register_dictionary(English::UnitedStates, b"SET UTF-8\n", b"1\nhello\n").unwrap();
    assert_eq!(run(&mut s, "language.remove_dictionary", json!({ "language": "en-US" }))["removed"], 0);
    assert_eq!(suggest(&mut s, "helo", "en-US")["ready"], true, "it is still there");
    assert_eq!(listed(&mut s, "en-US").1.as_deref(), Some("built-in"));
}
