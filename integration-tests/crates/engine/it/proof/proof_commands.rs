//! The dictionaries, the options, the program's text, the languages with no dictionary and the person's settings.

use std::sync::{Arc, Mutex};

use diacraft_engine::Session;
use diacraft_engine::file_access::{AutomationRoots, confine_automation};
use diacraft_engine::prefs::{DictionaryEntry, FileKind, FileName, ProfileChange, ProofingPrefs};
use diacraft_engine::proof::ProofingSetup;
use diacraft_testkit::package::VsdxBuilder;
use serde_json::{Value, json};

use crate::proof::proof_common::*;
use crate::run;
use crate::support::native_common::Dir;

fn word_list(words: &str) -> Vec<u8> {
    words.as_bytes().to_vec()
}

fn custom(words: &str, language: &str) -> ProofingSetup {
    let entry = DictionaryEntry { name: "Custom".into(), file: "Custom.dic".into(), language: language.into(), default: true };
    ProofingSetup {
        options: ProofingPrefs { dictionaries: vec![entry], ..ProofingPrefs::default() },
        files: vec![("Custom.dic".into(), word_list(words))],
        ..ProofingSetup::default()
    }
}

/// The changes a session records, taken with a sink.
fn recording(s: &mut Session) -> Arc<Mutex<Vec<ProfileChange>>> {
    let seen: Arc<Mutex<Vec<ProfileChange>>> = Arc::default();
    let kept = Arc::clone(&seen);
    s.set_profile_sink(Arc::new(move |change| {
        kept.lock().unwrap().push(change.clone());
        Ok(())
    }));
    seen
}

fn custom_file() -> FileName {
    FileName::new(FileKind::Dictionary, "Custom.dic").unwrap()
}

#[test]
fn a_run_of_a_language_with_no_dictionary_is_not_checked_and_is_named_at_the_end() {
    english();
    let rows = |language: &str| format!(r#"<Section N="Character"><Row IX="0"><Cell N="LangID" V="{language}"/></Row></Section>"#);
    let shapes = shape(1, &rows("x-none"), "teh") + &shape(2, &rows("qq-ZZ"), "teh");
    let (mut s, _dir) = drawing(&shapes);
    let answer = run(&mut s, "spelling.next", json!({}));
    assert_eq!((answer["found"].clone(), answer["done"].clone()), (Value::Null, json!(true)), "{answer}");
    assert_eq!(answer["unchecked"][0]["language"], "qq-ZZ", "{answer}");
    assert_eq!(answer["unchecked"].as_array().unwrap().len(), 1, "no language is named for x-none: {answer}");
    assert!(answer["unchecked"][0]["why"].as_str().unwrap().contains("no dictionary"), "{answer}");
}

#[test]
fn adding_a_word_writes_the_persons_dictionary_and_nothing_in_the_drawing() {
    english();
    let (mut s, dir) = drawing(&texts(&["DiaCraft cat"]));
    let seen = recording(&mut s);
    assert_eq!(walk(&mut s, Value::Null).len(), 1);
    let done = run(&mut s, "dictionary.add_word", json!({ "word": "DiaCraft" }));
    assert_eq!((done["dictionary"].as_str(), done["changed"].as_bool(), done["saved"].as_bool()), (Some("Custom"), Some(true), Some(true)));
    assert!(walk(&mut s, Value::Null).is_empty(), "V10");
    assert_eq!(run(&mut s, "dictionary.add_word", json!({ "word": "diacraft" }))["changed"], false);
    assert!(!s.is_dirty(), "a word of the person's is no edit of the drawing");
    assert!(s.history().unwrap().undo_len() == 0);
    {
        let changes = seen.lock().unwrap();
        assert!(matches!(changes[0], ProfileChange::Proofing(ref p) if p.dictionaries.len() == 1 && p.dictionaries[0].file == "Custom.dic"));
        assert!(matches!(changes[1], ProfileChange::AddWord { ref file, ref word } if *file == custom_file() && word == "DiaCraft"));
        assert_eq!(changes.len(), 2, "the second add changes nothing");
    }
    let saved = dir.path("b.vsdx");
    run(&mut s, "file.save_as", json!({ "path": saved }));
    let bytes = std::fs::read(saved).unwrap();
    assert!(!String::from_utf8_lossy(&bytes).to_lowercase().contains("custom.dic"), "No setting in the file");
}

#[test]
fn without_a_sink_the_changes_wait_for_the_host() {
    english();
    let mut s = Session::isolated();
    run(&mut s, "dictionary.add_word", json!({ "word": "zork" }));
    assert_eq!(s.take_profile_changes().len(), 2);
    assert!(s.take_profile_changes().is_empty());
}

#[test]
fn a_save_that_fails_is_said_and_the_change_stays_for_the_run() {
    english();
    let mut s = Session::isolated();
    s.set_profile_sink(Arc::new(|_| Err("the settings file is read-only".to_owned())));
    let done = run(&mut s, "dictionary.add_word", json!({ "word": "zork" }));
    assert_eq!((done["saved"].as_bool(), done["save_error"].as_str()), (Some(false), Some("the settings file is read-only")));
    assert_eq!(run(&mut s, "dictionary.words", json!({}))["words"], json!(["zork"]));
}

#[test]
fn the_hosts_dictionaries_serve_their_language_and_main_only_leaves_them_out() {
    english();
    let (mut s, _dir) = drawing(&texts(&["zork wug"]));
    s.set_proofing(custom("zork\n", "en"));
    assert_eq!(words(&walk(&mut s, Value::Null)), ["wug"]);
    let options = run(&mut s, "proofing.options", json!({ "main_dictionary_only": true }));
    assert_eq!(options["changed"], json!(["main_dictionary_only"]));
    assert_eq!(words(&walk(&mut s, Value::Null)), ["zork", "wug"], "R70");
    s.set_proofing(custom("zork\n", "de-DE"));
    run(&mut s, "proofing.options", json!({ "main_dictionary_only": false }));
    assert_eq!(words(&walk(&mut s, Value::Null)), ["zork", "wug"], "a German list does not serve English");
}

#[test]
fn the_lists_are_made_named_and_cleared_and_each_is_saved() {
    english();
    let mut s = Session::isolated();
    let seen = recording(&mut s);
    let made = run(&mut s, "dictionary.new", json!({ "name": "Medical", "language": "en-gb" }));
    assert_eq!(made["dictionaries"][0], json!({ "name": "Medical", "file": "Medical.dic", "language": "en-GB", "default": true, "words": 0 }));
    run(&mut s, "dictionary.new", json!({ "name": "Legal" }));
    assert!(refused(&mut s, "dictionary.new", json!({ "name": "medical" })).contains("already"));
    assert!(refused(&mut s, "dictionary.new", json!({ "name": " " })).contains("1 to"));
    assert!(refused(&mut s, "dictionary.new", json!({ "name": "x", "language": "no language" })).contains("language"));
    let done = run(&mut s, "dictionary.set_default", json!({ "dictionary": "Legal" }));
    assert_eq!(done["dictionaries"][1]["default"], true);
    run(&mut s, "dictionary.add_word", json!({ "word": "tort" }));
    assert_eq!(run(&mut s, "dictionary.words", json!({ "dictionary": "Legal.dic" }))["words"], json!(["tort"]));
    assert_eq!(run(&mut s, "dictionary.remove_word", json!({ "word": "TORT" }))["changed"], true);
    run(&mut s, "dictionary.add_word", json!({ "word": "lien" }));
    assert_eq!(run(&mut s, "dictionary.clear", json!({ "dictionary": "Legal" }))["dictionaries"][1]["words"], 0);
    let done = run(&mut s, "dictionary.set_language", json!({ "dictionary": "Legal", "language": "fr-FR" }));
    assert_eq!(done["dictionaries"][1]["language"], "fr-FR");
    let done = run(&mut s, "dictionary.detach", json!({ "dictionary": "Legal" }));
    assert_eq!(done["dictionaries"].as_array().unwrap().len(), 1);
    assert_eq!(done["dictionaries"][0]["default"], true, "the first becomes the default");
    assert!(refused(&mut s, "dictionary.detach", json!({ "dictionary": "Legal" })).contains("no custom dictionary"));
    let changes = seen.lock().unwrap();
    assert!(changes.iter().any(|c| matches!(c, ProfileChange::RemoveWord { .. })));
    assert!(changes.iter().any(|c| matches!(c, ProfileChange::WriteFile { bytes, .. } if bytes.is_empty())));
}

/// A new dictionary is called by no other dictionary's file, and the file made for it is no other dictionary's name, in any case: each name a command takes reaches one
/// dictionary. Catches a dictionary called `work.DIC` beside `Work` (file `Work.dic`), whose clear then emptied `Work`.
#[test]
fn a_dictionary_is_not_called_by_another_dictionarys_file() {
    english();
    let mut s = Session::isolated();
    recording(&mut s);
    run(&mut s, "dictionary.new", json!({ "name": "Work" }));
    run(&mut s, "dictionary.add_word", json!({ "dictionary": "Work", "word": "zork" }));
    assert!(refused(&mut s, "dictionary.new", json!({ "name": "work.DIC" })).contains("already"));
    assert_eq!(run(&mut s, "dictionary.words", json!({ "dictionary": "Work" }))["words"], json!(["zork"]));
    run(&mut s, "dictionary.new", json!({ "name": "Notes.dic" }));
    let made = run(&mut s, "dictionary.new", json!({ "name": "Notes" }));
    let file = made["dictionaries"][2]["file"].as_str().unwrap().to_owned();
    assert!(!file.eq_ignore_ascii_case("Notes.dic"), "the file of Notes is no other dictionary's name: {made}");
    run(&mut s, "dictionary.add_word", json!({ "dictionary": "Notes", "word": "wug" }));
    assert_eq!(run(&mut s, "dictionary.words", json!({ "dictionary": file }))["words"], json!(["wug"]));
    assert_eq!(run(&mut s, "dictionary.words", json!({ "dictionary": "Notes.dic" }))["words"], json!([]));
}

#[test]
fn a_word_list_is_attached_from_a_file_and_copied() {
    english();
    let dir = Dir::new();
    let path = dir.write("Words.txt", b"# mine\nzork\nnot a word\n");
    let mut s = Session::isolated();
    let seen = recording(&mut s);
    let done = run(&mut s, "dictionary.attach", json!({ "file": path }));
    assert_eq!(done["dictionaries"][0], json!({ "name": "Words", "file": "Words.dic", "language": "all", "default": true, "words": 1 }));
    assert_eq!(run(&mut s, "dictionary.words", json!({}))["skipped"], 1);
    assert!(matches!(&seen.lock().unwrap()[0], ProfileChange::WriteFile { file, .. } if file.file() == "Words.dic"));
    assert!(refused(&mut s, "dictionary.attach", json!({ "file": dir.path("missing.dic") })).contains("could not be read"));
}

#[test]
fn an_option_changes_what_is_flagged_and_grammar_is_not_offered() {
    english();
    let (mut s, _dir) = drawing(&texts(&["ACME", "a1b2", "https://example.org/teh", r"\\server\teh"]));
    assert!(walk(&mut s, Value::Null).is_empty(), "V9");
    run(&mut s, "proofing.options", json!({ "ignore_uppercase": false, "ignore_numbers": false, "ignore_internet": false }));
    let mut stopped: Vec<u32> = walk(&mut s, Value::Null).iter().map(|f| f.1).collect();
    stopped.dedup();
    assert_eq!(stopped, [1, 2, 3, 4], "each of the four texts is a stop with the options off");
    assert!(refused(&mut s, "proofing.options", json!({ "grammar": true })).contains("grammar"));
    let options = run(&mut s, "proofing.options", json!({}));
    assert_eq!((options["changed"].clone(), options.get("grammar")), (json!([]), None));
    let (mut s, _dir) = drawing(&texts(&["a apple", "Them is here."]));
    dictionary("en-US", &["a", "apple", "them", "is", "here"]);
    assert!(walk(&mut s, Value::Null).is_empty(), "Grammar is off");
}

#[test]
fn a_programs_text_is_proofed_before_it_is_written() {
    english();
    let mut s = Session::isolated();
    let answer = run(&mut s, "spelling.check_text", json!({ "text": "teh cat\nwrod dog" }));
    let found: Vec<(u64, u64, &str)> = answer["findings"]
        .as_array()
        .unwrap()
        .iter()
        .map(|f| (f["start"].as_u64().unwrap(), f["end"].as_u64().unwrap(), f["word"].as_str().unwrap()))
        .collect();
    assert_eq!(found, [(0, 3, "teh"), (8, 12, "wrod")]);
    assert!(answer["findings"][0]["suggestions"].as_array().unwrap().iter().any(|w| w == "the"));
    let spans = json!([{ "start": 0, "end": 3, "language": "en-US" }, { "start": 4, "end": 7, "language": "qq-ZZ" }]);
    let answer = run(&mut s, "spelling.check_text", json!({ "text": "cat teh", "spans": spans }));
    assert_eq!(answer["findings"], json!([]));
    assert_eq!(answer["unchecked"][0]["language"], "qq-ZZ");
    for bad in [
        json!({ "text": "x", "spans": [{ "start": 0, "end": 2, "language": "en" }] }),
        json!({ "text": "x", "spans": 3 }),
        json!({ "text": "x", "language": "en", "spans": [] }),
        json!({ "text": "x", "language": "english please" }),
    ] {
        assert!(!refused(&mut s, "spelling.check_text", bad.clone()).is_empty(), "{bad}");
    }
    assert!(refused(&mut s, "spelling.check_text", json!({ "text": "x".repeat(1_000_001) })).contains("1000000"));
}

#[test]
fn suggestions_are_asked_for_one_word() {
    english();
    let mut s = Session::isolated();
    let answer = run(&mut s, "spelling.suggest", json!({ "word": "teh" }));
    assert_eq!((answer["language"].as_str(), answer["ready"].as_bool()), (Some("en-US"), Some(true)));
    assert!(answer["suggestions"].as_array().unwrap().iter().any(|w| w == "the"));
    let answer = run(&mut s, "spelling.suggest", json!({ "word": "teh", "language": "qq-ZZ" }));
    assert_eq!((answer["ready"].as_bool(), answer["suggestions"].clone()), (Some(false), json!([])));
    assert!(refused(&mut s, "spelling.suggest", json!({ "word": "two words" })).contains("one word"));
}

#[test]
fn a_whole_drawing_is_listed_and_continued_past_its_most() {
    english();
    let (mut s, _dir) = open(VsdxBuilder::new().page(page(1, &texts(&["teh", "wrod"]))).page(page(2, &texts(&["speling"]))));
    let all = run(&mut s, "spelling.check", json!({}));
    let words = |answer: &Value| answer["findings"].as_array().unwrap().iter().map(|f| f["word"].as_str().unwrap().to_owned()).collect::<Vec<_>>();
    assert_eq!(words(&all), ["teh", "wrod", "speling"]);
    assert_eq!(all["more"], false);
    let part = run(&mut s, "spelling.check", json!({ "max": 1 }));
    assert_eq!((words(&part), part["more"].clone()), (vec!["teh".to_owned()], json!(true)));
    let next = run(&mut s, "spelling.check", json!({ "from": part["resume"] }));
    assert_eq!(words(&next), ["wrod", "speling"]);
    assert_eq!(words(&run(&mut s, "spelling.check", json!({ "page": 2 }))), ["speling"]);
    assert_eq!(words(&run(&mut s, "spelling.check", json!({ "ids": [2], "page": 1 }))), ["wrod"]);
    assert!(refused(&mut s, "spelling.check", json!({ "page": 9 })).contains("no page"));
}

#[test]
fn the_language_list_says_whether_the_persons_languages_can_be_checked() {
    english();
    let (mut s, _dir) = drawing("");
    s.set_editing_languages(&["en-US".to_owned(), "qq-ZZ".to_owned()]);
    let list = run(&mut s, "language.list", json!({}));
    let of = |tag: &str| list["languages"].as_array().unwrap().iter().find(|l| l["tag"] == tag).unwrap().clone();
    assert_eq!((of("en-US")["proofing"].as_str(), of("en-US")["source"].as_str()), (Some("ready"), Some("built-in")));
    assert_eq!(of("qq-ZZ")["proofing"], "missing");
    // A language nobody has asked for is told without reading a dictionary.
    assert_eq!(of("hu-HU")["proofing"], "missing");
    let dictionaries = run(&mut s, "language.dictionaries", json!({}));
    assert!(dictionaries["dictionaries"].as_array().unwrap().iter().any(|d| d["source"] == "built-in"), "{dictionaries}");
}

#[test]
fn a_hunspell_pair_is_added_to_the_persons_folder_and_taken_out_again() {
    let dir = Dir::new();
    let aff = dir.write("src.aff", b"SET UTF-8\n");
    let dic = dir.write("words.dic", b"2\nzorp\nflim\n");
    let folder = dir.path("person");
    let mut s = Session::isolated();
    assert!(refused(&mut s, "language.add_dictionary", json!({ "aff": aff, "dic": dic })).contains("keeps no settings"));
    s.set_proofing(ProofingSetup { person_dictionaries: Some(folder.clone().into()), ..ProofingSetup::default() });
    let added = run(&mut s, "language.add_dictionary", json!({ "aff": aff, "dic": dic, "language": "fy-NL" }));
    assert_eq!(added["added"][0], json!({ "name": "fy_NL", "language": "fy-NL" }));
    assert_eq!(run(&mut s, "spelling.suggest", json!({ "word": "zorq", "language": "fy-NL" }))["ready"], true);
    assert_eq!(run(&mut s, "language.remove_dictionary", json!({ "language": "fy-NL" }))["removed"], 1);
    assert_eq!(run(&mut s, "spelling.suggest", json!({ "word": "zorq", "language": "fy-NL" }))["ready"], false);
    assert!(refused(&mut s, "language.add_dictionary", json!({ "aff": aff })).contains("`aff` and `dic`"));
    assert!(refused(&mut s, "language.add_dictionary", json!({ "aff": aff, "dic": dic })).contains("does not say its language"));
}

#[test]
fn adding_a_dictionary_needs_a_write_grant_where_the_folders_are_kept() {
    let dir = Dir::new();
    let aff = dir.write("src.aff", b"SET UTF-8\n");
    let dic = dir.write("fy_NL.dic", b"1\nzorp\n");
    let folder = dir.path("person");
    let mut s = Session::isolated();
    s.set_proofing(ProofingSetup { person_dictionaries: Some(folder.clone().into()), ..ProofingSetup::default() });
    let here = std::path::PathBuf::from(dir.path("."));
    let read_only = AutomationRoots::new(&[here.as_path()], &[]).unwrap();
    confine_automation(read_only.as_ref(), || {
        let why = refused(&mut s, "language.add_dictionary", json!({ "aff": aff, "dic": dic }));
        assert!(why.contains("write"), "{why}");
    });
    assert!(!std::path::Path::new(&folder).exists(), "nothing was made");
    let both = AutomationRoots::new(&[here.as_path()], &[here.as_path()]).unwrap();
    confine_automation(both.as_ref(), || {
        run(&mut s, "language.add_dictionary", json!({ "aff": aff, "dic": dic }));
        assert_eq!(run(&mut s, "language.remove_dictionary", json!({ "language": "fy-NL" }))["removed"], 1);
    });
}

/// What a command saves to the person's files a failed batch could not take back, so a batch refuses it in words, as it refuses a save.
#[test]
fn a_command_that_saves_to_the_persons_files_is_refused_inside_a_batch_and_writes_nothing() {
    let dir = Dir::new();
    let aff = dir.write("src.aff", b"SET UTF-8\n");
    let dic = dir.write("words.dic", b"2\nzorp\nflim\n");
    let list = dir.write("list.txt", b"flim\n");
    let folder = dir.path("person");
    let (mut s, _drawing) = drawing(&texts(&["zorp"]));
    let mut setup = custom("zork\n", "all");
    setup.person_dictionaries = Some(folder.clone().into());
    s.set_proofing(setup);
    let changes = recording(&mut s);
    let dictionaries = run(&mut s, "dictionary.list", json!({}));
    let options = run(&mut s, "proofing.options", json!({}));
    let mut allowed = Vec::new();
    for (id, params) in [
        ("dictionary.add_word", json!({ "word": "flim" })),
        ("dictionary.remove_word", json!({ "word": "zork" })),
        ("dictionary.new", json!({ "name": "Mine" })),
        ("dictionary.attach", json!({ "file": list })),
        ("dictionary.set_default", json!({ "dictionary": "Custom" })),
        ("dictionary.set_language", json!({ "dictionary": "Custom", "language": "en-US" })),
        ("dictionary.clear", json!({ "dictionary": "Custom" })),
        ("dictionary.detach", json!({ "dictionary": "Custom" })),
        ("proofing.options", json!({ "hide_errors": true })),
        ("language.add_dictionary", json!({ "aff": aff, "dic": dic, "language": "fy-NL" })),
        ("language.remove_dictionary", json!({ "language": "fy-NL" })),
    ] {
        match s.execute("command.batch", &json!({ "commands": [{ "command": id, "params": params }] })) {
            Ok(_) => allowed.push(id),
            Err(e) => assert!(e.to_string().contains(&format!("`{id}` cannot run inside a batch or other undo group")), "{e}"),
        }
    }
    assert_eq!(allowed, Vec::<&str>::new(), "each is refused");
    assert!(changes.lock().unwrap().is_empty(), "nothing is saved");
    assert_eq!(run(&mut s, "dictionary.list", json!({})), dictionaries);
    assert_eq!(run(&mut s, "proofing.options", json!({})), options);
    assert!(!std::path::Path::new(&folder).exists(), "no dictionary was added");
}
