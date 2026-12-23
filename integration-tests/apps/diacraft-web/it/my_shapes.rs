//! My Shapes in the browser: `localStorage` keys `diacraft.myshapes/<name>` with base64 values, held to a budget of 2 MiB of their own beside the settings' 1 MiB, with a stand-in
//! for the storage so that nothing here needs a browser. Each test names the wrong result it catches.

use std::sync::Arc;

use diacraft_browser::my_shapes::{BrowserStore, KEY_PREFIX, MY_SHAPES_BYTES, decoded_len, encoded_len, key_of};
use diacraft_browser::page::{new_app, with_my_shapes_in_browser, with_prefs_in_browser};
use diacraft_browser::prefs::{CONFIG_KEY, Storage, StorageHost};
use diacraft_engine::prefs::{KeptIn, MyShapesError, MyShapesName, MyShapesStore};
use serde_json::json;

use crate::prefs::Map;

fn name(text: &str) -> MyShapesName {
    MyShapesName::parse(text).unwrap()
}

#[test]
fn the_keys_and_the_budget_are_the_documented_ones() {
    assert_eq!(MY_SHAPES_BYTES, 2 << 20, "2 MiB for My Shapes, beside the settings' 1 MiB");
    assert_eq!(KEY_PREFIX, "diacraft.myshapes/");
    assert_eq!(key_of(&name("Pipes.vssx")), "diacraft.myshapes/Pipes.vssx");
    assert_eq!(BrowserStore::new(Map::default()).kept_in(), KeptIn::Browser);
}

/// A file is a key of its own, its bytes in base64, and reads back as the bytes. Catches a value that is not text a browser keeps, and bytes that come back changed.
#[test]
fn v_h7_a_file_is_a_key_in_base64_and_reads_back() {
    let map = Map::default();
    let store = BrowserStore::new(map.clone());
    store.write(&name("Pipes.vssx"), b"hello").unwrap();
    assert_eq!(map.names(), ["diacraft.myshapes/Pipes.vssx"]);
    assert_eq!(map.value("diacraft.myshapes/Pipes.vssx").as_deref(), Some("aGVsbG8="));
    assert_eq!(store.read(&name("Pipes.vssx"), 100).unwrap().as_deref(), Some(&b"hello"[..]));
    assert_eq!(store.read(&name("Other.vssx"), 100).unwrap(), None);
    assert_eq!(store.read(&name("Pipes.vssx"), 4), Err(MyShapesError::TooLarge { limit: 4 }), "a file past the limit is not read whole");
    let every_byte: Vec<u8> = (0..=255).collect();
    store.write(&name("All.vssm"), &every_byte).unwrap();
    assert_eq!(store.read(&name("All.vssm"), 1000).unwrap(), Some(every_byte));
}

/// The store over a test storage with a budget of 4 KiB refuses a write past it in the store's words, and writes nothing. Catches a write that is made and then reported, and a refusal
/// that leaves a half-written key or the old file changed.
#[test]
fn v_h7_a_write_past_the_budget_is_refused_in_words_and_writes_nothing() {
    let map = Map::default();
    let store = BrowserStore::with_budget(map.clone(), 4 << 10);
    // 3,000 bytes are 4,000 characters, and with the key's 26 that is under 4,096; 3,040 bytes fit to the byte (4,056 and 26), and 3,060 do not.
    store.write(&name("Big.vssx"), &vec![7_u8; 3_000]).unwrap();
    assert_eq!(map.value(&key_of(&name("Big.vssx"))).map(|v| v.len()), Some(4_000));
    let refused = store.write(&name("More.vssx"), &[1_u8; 100]).unwrap_err();
    assert_eq!(
        refused,
        MyShapesError::Refused("My Shapes in this browser holds 4 KiB, and this stencil would take it past that: nothing was saved.".to_owned())
    );
    assert_eq!(map.names(), ["diacraft.myshapes/Big.vssx"], "the refused file was not made");
    // The file that is there may be written again with what fits: its own old size is not counted twice.
    store.write(&name("Big.vssx"), &vec![8_u8; 3_040]).unwrap();
    let too_much = store.write(&name("Big.vssx"), &vec![9_u8; 3_060]).unwrap_err();
    assert!(matches!(too_much, MyShapesError::Refused(_)));
    assert_eq!(store.read(&name("Big.vssx"), 10_000).unwrap(), Some(vec![8_u8; 3_040]), "the old file is as it was");
}

/// The budget is met to the byte: names and values together, and one byte more is refused. Catches an off-by-one that lets a store fill past the budget.
#[test]
fn v_h7_the_budget_is_counted_over_names_and_values_to_the_byte() {
    let key = key_of(&name("A.vssx"));
    for (budget, fits) in [(key.len() + 4, true), (key.len() + 3, false)] {
        let map = Map::default();
        let store = BrowserStore::with_budget(map.clone(), budget);
        assert_eq!(store.write(&name("A.vssx"), b"abc").is_ok(), fits, "{budget}");
        assert_eq!(map.names().len(), usize::from(fits));
    }
}

/// A write that cannot be made as text is refused and not carried out. Catches a size sum that overflows for a huge file.
#[test]
fn v_h7_the_lengths_are_counted_without_overflow() {
    assert_eq!(encoded_len(0), Some(0));
    assert_eq!(encoded_len(1), Some(4));
    assert_eq!(encoded_len(3), Some(4));
    assert_eq!(encoded_len(4), Some(8));
    assert_eq!(encoded_len(usize::MAX), None, "four for every three of a count that has no room for it");
    assert_eq!(encoded_len(usize::MAX / 4 * 3), Some(usize::MAX / 4 * 4));
    for text in ["", "aGVsbG8=", "aGVsbA==", "YQ==", "YWJj", "not base 64!"] {
        assert!(decoded_len(text) <= text.len(), "{text}");
    }
    assert_eq!((decoded_len("aGVsbG8="), decoded_len("aGVsbA=="), decoded_len("YWJj")), (5, 4, 3));
}

/// A listing names the files that are there, Favorites first, with their sizes as bytes, and leaves out every key that is not one. Catches a list that reads other apps' keys, one that
/// names a file with a name no folder would take, and a size read from the text's length.
#[test]
fn v_h7_the_list_has_the_files_of_my_shapes_and_no_other_key() {
    let map = Map::default();
    for (key, value) in [
        ("diacraft.myshapes/Pipes.vssx", "aGVsbG8="),
        ("diacraft.myshapes/Favorites.diacraft-stencil", "YQ=="),
        ("diacraft.myshapes/a/b.vssx", "x"),
        ("diacraft.myshapes/../x.vssx", "x"),
        ("diacraft.myshapes/notes.txt", "x"),
        ("diacraft.config", "schema_version = 1"),
        ("other-app/Pipes.vssx", "x"),
    ] {
        map.set(key, value).unwrap();
    }
    let listed: Vec<(String, u64)> =
        BrowserStore::new(map.clone()).list().unwrap().into_iter().map(|f| (f.name.as_str().to_owned(), f.bytes)).collect();
    assert_eq!(listed, [("Favorites.diacraft-stencil".to_owned(), 1), ("Pipes.vssx".to_owned(), 5)]);
    assert!(BrowserStore::new(map).read(&name("Pipes.vssx"), 10).is_ok());
}

/// A value that is not base64 is a damaged file, said in words and no panic. Catches a read that unwraps.
#[test]
fn v_h7_a_damaged_value_is_said_in_words() {
    let map = Map::default();
    map.set("diacraft.myshapes/Pipes.vssx", "this is !!! not base 64").unwrap();
    let words = BrowserStore::new(map).read(&name("Pipes.vssx"), 1_000_000).unwrap_err().to_string();
    assert!(words.contains("damaged"), "{words}");
}

/// My Shapes and the settings have budgets of their own: a My Shapes of more than the settings' 1 MiB leaves the settings their whole 1 MiB, and settings that fill their 1 MiB leave My
/// Shapes its whole 2 MiB. Catches the two being counted as one.
#[test]
fn v_h7_the_two_budgets_are_apart() {
    let map = Map::default();
    let store = BrowserStore::new(map.clone());
    // 1.2 MiB of bytes are 1.6 MiB of text: past the settings' budget, within My Shapes'.
    store.write(&name("Large.vssx"), &vec![1_u8; 1_200_000]).unwrap();
    let host = StorageHost::new(map.clone());
    let (mut profile, _) = diacraft_ui_egui::prefs_host::Profile::<diacraft_ui_egui::prefs_host::WindowPrefs>::open_host(
        Arc::new(host),
        diacraft_ui_egui::prefs_host::LocaleSource::Fixed(Some("en".to_owned())),
    );
    profile.update(|w| w.engine.proofing.grammar = true);
    profile.flush().unwrap();
    assert!(map.value(CONFIG_KEY).is_some(), "the settings were written beside a My Shapes larger than their budget");
    // The settings fill their budget: a word list of 1,000,000 bytes.
    let words = format!("{}\n", "w".repeat(60)).repeat(16_000);
    let list = diacraft_ui_egui::prefs_host::FileName::new(diacraft_ui_egui::prefs_host::FileKind::Dictionary, "Big.dic").unwrap();
    profile.write_file(&list, words.as_bytes()).unwrap();
    store.write(&name("Another.vssx"), &vec![2_u8; 300_000]).unwrap();
    assert_eq!(store.list().unwrap().len(), 2);
}

/// The window the page makes, with its session given the browser store: Add to My Shapes writes a key of My Shapes' and no key of the settings; a refusal is the browser store's words.
/// Catches a session that keeps My Shapes in memory in the browser, and a command that writes the settings.
#[test]
fn v_h7_the_page_keeps_my_shapes_in_the_storage_and_nothing_else() {
    let map = Map::default();
    let mut app = with_my_shapes_in_browser(new_app(), Arc::new(BrowserStore::new(map.clone())));
    let made = app.execute("master.add_to_my_shapes", &json!({"stencil": "basic", "masters": ["rectangle"], "to": "favorites"})).unwrap();
    assert_eq!(made["to"], "Favorites.diacraft-stencil");
    assert_eq!(map.names(), ["diacraft.myshapes/Favorites.diacraft-stencil"]);
    let listed = app.execute("stencil.my_shapes", &json!({})).unwrap();
    assert_eq!((listed["kept_in"].as_str(), listed["count"].as_u64()), (Some("browser"), Some(1)));
    // The browser's settings are the page's own key and none of these.
    let app = with_prefs_in_browser(app, Arc::new(StorageHost::new(map.clone())));
    assert_eq!(map.names(), ["diacraft.myshapes/Favorites.diacraft-stencil"], "opening the settings stores nothing");
    drop(app);
    // A store with no room refuses in its words, and nothing is written.
    let small = Map::default();
    let mut app = with_my_shapes_in_browser(new_app(), Arc::new(BrowserStore::with_budget(small.clone(), 200)));
    let e = app.execute("master.add_to_my_shapes", &json!({"stencil": "basic", "masters": ["rectangle"], "to": "favorites"})).unwrap_err();
    assert!(e.to_string().contains("holds 200 bytes") && e.to_string().contains("nothing was saved"), "{e}");
    assert!(small.names().is_empty());
}
