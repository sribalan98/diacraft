//! Where a language's dictionary comes from and when it is ready.

use std::fs;
use std::path::{Path, PathBuf};
use std::sync::mpsc;
use std::time::Duration;

use diacraft_proof::{Load, MAX_DOC_LANGUAGES, Source, Sources, State, Why, packs_beside};

use crate::support::{AFF, ENGLISH, GERMAN, dic, held, sources, tag};

/// A folder under the target's temporary folder, empty, one per test.
fn folder(name: &str) -> PathBuf {
    let path = Path::new(env!("CARGO_TARGET_TMPDIR")).join("proof-sources").join(name);
    let _ = fs::remove_dir_all(&path);
    fs::create_dir_all(&path).expect("a folder");
    path
}

fn write_pair(folder: &Path, name: &str, words: &[&str]) {
    fs::write(folder.join(format!("{name}.aff")), AFF).expect("aff");
    fs::write(folder.join(format!("{name}.dic")), dic(words)).expect("dic");
}

fn write_pack(packs: &Path, locale: &str, words: &[&str]) {
    let pack = packs.join(locale);
    fs::create_dir_all(&pack).expect("a pack folder");
    fs::write(pack.join("pack.toml"), format!("locale = \"{locale}\"\nname = \"Test\"\nlicence = \"MIT\"\n")).expect("toml");
    write_pair(&pack, "spelling", words);
}

#[test]
fn a_language_never_asked_for_has_no_state() {
    let _held = held();
    let sources = sources();
    assert_eq!(sources.state(&tag("en-US")), None);
}

/// A build with the data of craft-i18n (`CRAFT_I18N_DIR`, as a release is made) reads the SCOWL dictionary it built in, before any of the system's. A build without it
/// reads the system's or the built-in list, which no test may depend on.
#[test]
fn a_build_with_the_language_data_checks_english_with_the_built_in_dictionary() {
    if option_env!("CRAFT_I18N_DIR").is_none_or(str::is_empty) {
        return;
    }
    let _held = held();
    let sources = Sources::new(Load::Now);
    for english in ["en-US", "en-GB", "en-CA", "en-AU"] {
        assert_eq!(sources.load_now(&tag(english)), State::Ready(Source::Embedded), "{english}");
    }
}

#[test]
fn a_registered_pair_is_ready_and_a_language_without_one_is_missing() {
    let _held = held();
    let sources = sources();
    assert_eq!(sources.load_now(&tag("de-DE")), State::Ready(Source::Registered));
    assert_eq!(sources.state(&tag("de-DE")), Some(State::Ready(Source::Registered)));
    let State::Missing(name) = sources.load_now(&tag("qaa")) else { panic!("qaa has no dictionary") };
    assert!(name.contains("qaa"), "{name}");
}

#[test]
fn a_change_of_the_registered_pairs_makes_a_state_stale() {
    let _held = held();
    let sources = sources();
    assert!(matches!(sources.load_now(&tag("qaa")), State::Missing(_)));
    sources.register(&tag("qaa"), AFF.as_bytes(), dic(&["cat"]).as_bytes()).expect("registers");
    assert_eq!(sources.state(&tag("qaa")), None, "stale");
    assert_eq!(sources.load_now(&tag("qaa")), State::Ready(Source::Registered));
}

#[test]
fn the_persons_folder_comes_before_the_shipped_packs() {
    let _held = held();
    let sources = Sources::new(Load::Now);
    let (person, shipped) = (folder("person"), folder("shipped"));
    write_pair(&person, "de_DE", GERMAN);
    write_pack(&shipped, "de-de", GERMAN);
    write_pack(&shipped, "nl-nl", &["kat"]);
    sources.set_folders(Some(person.clone()), Some(shipped.clone()));
    assert_eq!(sources.load_now(&tag("de-DE")), State::Ready(Source::Person(person.join("de_DE.dic"))));
    assert_eq!(sources.load_now(&tag("nl-NL")), State::Ready(Source::Shipped(shipped.join("nl-nl").join("spelling.dic"))));
    assert!(sources.memory_estimate() > 0, "the loaded dictionaries count");
    sources.set_folders(None, None);
}

#[test]
fn a_dictionary_that_cannot_be_read_is_unreadable() {
    let _held = held();
    let sources = Sources::new(Load::Now);
    let person = folder("broken");
    fs::write(person.join("de_DE.aff"), "SET NONSENSE-8859-99\n").expect("aff");
    fs::write(person.join("de_DE.dic"), dic(ENGLISH)).expect("dic");
    sources.set_folders(Some(person), None);
    let state = sources.load_now(&tag("de-DE"));
    assert!(matches!(state, State::Unreadable(_)), "{state:?}");
    assert!(matches!(sources.ready(&tag("de-DE")), Err(Why::Unreadable(_))));
    sources.set_folders(None, None);
}

#[test]
fn a_request_loads_on_a_thread_and_wakes_the_host() {
    let _held = held();
    let sources = Sources::new(Load::InBackground);
    sources.register(&tag("de-DE"), AFF.as_bytes(), dic(GERMAN).as_bytes()).expect("registers");
    let (sent, woken) = mpsc::channel();
    sources.set_wake(move || {
        let _ = sent.send(());
    });
    sources.request(&tag("de-DE"));
    assert!(matches!(sources.state(&tag("de-DE")), Some(State::Loading | State::Ready(_))));
    woken.recv_timeout(Duration::from_secs(60)).expect("the loader wakes the host");
    assert_eq!(sources.state(&tag("de-DE")), Some(State::Ready(Source::Registered)));
    assert_eq!(sources.ready(&tag("de-DE")), Ok(()));
    sources.request(&tag("de-DE"));
    assert!(woken.try_recv().is_err(), "a known language is not read again");
}

#[test]
fn a_drawing_has_at_most_64_languages() {
    let _held = held();
    let sources = sources();
    for i in 0..MAX_DOC_LANGUAGES {
        let text = format!("en-x-{i}");
        assert_ne!(sources.ready(&tag(&text)), Err(Why::TooManyLanguages), "{text}");
    }
    assert_eq!(sources.ready(&tag("de-DE")), Err(Why::TooManyLanguages));
    assert_ne!(sources.ready(&tag("en-x-1")), Err(Why::TooManyLanguages), "one counted already is not refused");
    sources.new_drawing();
    assert_eq!(sources.ready(&tag("de-DE")), Ok(()));
}

#[test]
fn the_states_known_are_listed_by_tag() {
    let _held = held();
    let sources = sources();
    sources.load_now(&tag("en-US"));
    sources.load_now(&tag("de-DE"));
    let listed: Vec<String> = sources.loaded().into_iter().map(|(tag, _)| tag).collect();
    assert_eq!(listed, ["de-DE", "en-US"]);
}

#[test]
fn the_packs_of_a_program_are_found_where_each_download_puts_them() {
    // (the program's folder, the packs' folder, both under one root)
    let layouts = [
        ("portable", "portable/language-packs"),
        ("prefix/bin", "prefix/share/diacraft/language-packs"),
        ("App.app/Contents/MacOS", "App.app/Contents/Resources/language-packs"),
        ("download", "download/DiaCraft.app/Contents/Resources/language-packs"),
    ];
    for (program, packs) in layouts {
        let root = folder(&format!("layout-{}", program.replace('/', "-")));
        fs::create_dir_all(root.join(program)).expect("the program's folder");
        assert_eq!(packs_beside(&root.join(program)), None, "{program}: none yet");
        fs::create_dir_all(root.join(packs)).expect("the packs");
        let found = packs_beside(&root.join(program)).expect("found");
        assert_eq!(fs::canonicalize(&found).expect("there"), fs::canonicalize(root.join(packs)).expect("there"), "{program}");
    }
}

#[test]
fn a_file_named_as_the_folder_of_packs_is_none() {
    let root = folder("layout-file");
    fs::write(root.join("language-packs"), b"not a folder").expect("a file");
    assert_eq!(packs_beside(&root), None);
}
