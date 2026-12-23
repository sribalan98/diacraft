//! My Shapes: where the folder is, what a name may be, and what a store lists, reads and writes. The environment is always given by a probe and never read from the
//! process, and every folder a test writes in is a scratch folder of its own.

use std::ffi::OsString;
use std::path::{Path, PathBuf};

use diacraft_prefs::my_shapes::{MAX_NAME_BYTES, NAME_WORDS};
use diacraft_prefs::{
    DesktopStore, KeptIn, Location, MemoryStore, MyShapesError, MyShapesName, MyShapesOptions, MyShapesRule, MyShapesStore, Probe, my_shapes_dir,
    open_desktop,
};

/// A scratch folder, removed with the value.
struct Scratch(PathBuf);

impl Scratch {
    fn new(what: &str) -> Scratch {
        static NEXT: std::sync::atomic::AtomicU32 = std::sync::atomic::AtomicU32::new(0);
        let n = NEXT.fetch_add(1, std::sync::atomic::Ordering::SeqCst);
        let dir = std::env::temp_dir().join(format!("diacraft-myshapes-{what}-{}-{n}", std::process::id()));
        std::fs::create_dir_all(&dir).unwrap();
        Scratch(dir)
    }

    fn path(&self) -> &Path {
        &self.0
    }
}

impl Drop for Scratch {
    fn drop(&mut self) {
        std::fs::remove_dir_all(&self.0).ok();
    }
}

fn probe(pairs: Vec<(&'static str, OsString)>, exe_dir: Option<PathBuf>) -> Probe {
    Probe { env: Box::new(move |key: &str| pairs.iter().find(|(k, _)| *k == key).map(|(_, v)| v.clone())), exe_dir, platform_config_dir: None }
}

fn name(text: &str) -> MyShapesName {
    MyShapesName::parse(text).unwrap_or_else(|e| panic!("{text}: {e}"))
}

// ---- where the folder is -----------------------------------------------------------------------------------------------------------------------------

#[test]
fn v_h1_no_prefs_gives_no_folder() {
    let env = vec![("DIACRAFT_NO_PREFS", OsString::from("1")), ("HOME", OsString::from("/home/p"))];
    let place = my_shapes_dir(&Location::Auto, &probe(env, None), Some(Path::new("/home/p/Documents")));
    assert_eq!((place.dir, place.rule), (None, MyShapesRule::NoPrefs));
}

#[test]
fn v_h1_an_empty_config_dir_gives_no_folder() {
    let env = vec![("DIACRAFT_CONFIG_DIR", OsString::new())];
    let place = my_shapes_dir(&Location::Auto, &probe(env, None), Some(Path::new("/home/p/Documents")));
    assert_eq!((place.dir, place.rule), (None, MyShapesRule::Isolated));
}

#[test]
fn v_h1_a_profile_in_memory_gives_no_folder() {
    let place = my_shapes_dir(&Location::Memory, &probe(Vec::new(), None), Some(Path::new("/home/p/Documents")));
    assert_eq!((place.dir, place.rule), (None, MyShapesRule::Isolated));
}

#[test]
fn v_h1_a_config_dir_gives_my_shapes_inside_it() {
    let env = vec![("DIACRAFT_CONFIG_DIR", OsString::from("/x"))];
    let place = my_shapes_dir(&Location::Auto, &probe(env, None), Some(Path::new("/home/p/Documents")));
    assert_eq!((place.dir, place.rule), (Some(PathBuf::from("/x/My Shapes")), MyShapesRule::BesideConfig));
}

#[test]
fn v_h1_portable_mode_gives_my_shapes_beside_the_portable_settings() {
    let program = Scratch::new("portable");
    std::fs::write(program.path().join("portable"), b"").unwrap();
    let place = my_shapes_dir(&Location::Auto, &probe(Vec::new(), Some(program.path().to_owned())), Some(Path::new("/home/p/Documents")));
    assert_eq!(place.rule, MyShapesRule::BesideConfig);
    let dir = place.dir.unwrap();
    assert!(dir.starts_with(program.path()) && dir.ends_with("My Shapes"), "{dir:?}");
}

#[test]
fn v_h1_a_documents_folder_gives_diacraft_my_shapes_in_it() {
    let env = vec![("HOME", OsString::from("/home/p"))];
    let place = my_shapes_dir(&Location::Auto, &probe(env, None), Some(Path::new("/home/p/Documents")));
    assert_eq!((place.dir, place.rule), (Some(PathBuf::from("/home/p/Documents/DiaCraft/My Shapes")), MyShapesRule::Documents));
}

#[test]
fn v_h1_no_documents_folder_gives_none_with_words_and_a_relative_one_is_none_too() {
    for documents in [None, Some(Path::new("Documents")), Some(Path::new(""))] {
        let place = my_shapes_dir(&Location::Auto, &probe(vec![("HOME", OsString::from("/home/p"))], None), documents);
        assert_eq!((place.dir, &place.rule), (None, &MyShapesRule::NoDocumentsFolder), "{documents:?}");
        assert!(place.rule.to_string().contains("Documents folder could not be found"), "{}", place.rule);
    }
}

#[test]
fn v_h1_opening_gives_the_folder_or_a_store_in_memory_and_says_it_once() {
    let scratch = Scratch::new("open");
    let documents = scratch.path().to_owned();
    let options = |env: Vec<(&'static str, OsString)>, documents: Option<PathBuf>| {
        MyShapesOptions::new(Location::Auto).probe(probe(env, None)).documents(documents)
    };
    let (store, report) = open_desktop(&options(Vec::new(), Some(documents.clone())));
    assert_eq!(store.kept_in(), KeptIn::Folder);
    assert_eq!(report.dir.as_deref(), Some(documents.join("DiaCraft").join("My Shapes").as_path()));
    assert!(report.notice.is_none(), "{report:?}");
    // Nothing is made until a stencil is saved.
    assert!(!documents.join("DiaCraft").exists(), "the folder is made when a stencil is first saved");
    let (store, report) = open_desktop(&options(Vec::new(), None));
    assert_eq!(store.kept_in(), KeptIn::Memory);
    assert!(report.notice.as_deref().is_some_and(|words| words.contains("Documents folder could not be found")), "{report:?}");
    let (store, report) = open_desktop(&options(vec![("DIACRAFT_NO_PREFS", OsString::from("1"))], Some(documents)));
    assert_eq!(store.kept_in(), KeptIn::Memory);
    assert!(report.notice.is_none(), "no profile is not a fault: {report:?}");
}

// ---- names -------------------------------------------------------------------------------------------------------------------------------------

#[test]
fn v_h2_a_plain_name_with_a_stencil_type_is_taken() {
    for text in ["Favorites.diacraft-stencil", "Pipes.vssx", "Pipes.VSSM", "My pipes (2).vssx", "a.b.diacraft-stencil", "é.vssx"] {
        let n = name(text);
        assert_eq!(n.as_str(), text);
    }
    assert_eq!((name("Pipes.vssx").stem(), name("Pipes.vssx").kind()), ("Pipes", ".vssx"));
    assert_eq!(name("a.b.diacraft-stencil").stem(), "a.b");
    let longest = format!("{}.vssx", "a".repeat(MAX_NAME_BYTES - 5));
    assert_eq!(longest.len(), MAX_NAME_BYTES);
    assert!(MyShapesName::parse(&longest).is_ok());
}

#[test]
fn v_h2_a_name_that_could_leave_its_folder_or_is_no_stencil_is_refused_in_words() {
    let too_long = format!("{}.vssx", "a".repeat(MAX_NAME_BYTES - 4));
    assert_eq!(too_long.len(), MAX_NAME_BYTES + 1);
    let refused = [
        "../a.vssx",
        "a/b.vssx",
        "a\\b.vssx",
        "a.txt",
        "a.vsdx",
        "a",
        "",
        ".vssx",
        " .vssx",
        ".hidden.vssx",
        "a..b.vssx",
        "a:b.vssx",
        "a*.vssx",
        "a\nb.vssx",
        "a\tb.vssx",
        "a\0b.vssx",
        "a\u{7f}b.vssx",
        "a.vssx ",
        "a .vssx",
        "a.vssx.",
        "CON.vssx",
        "nul.diacraft-stencil",
        "LPT1.vssm",
        too_long.as_str(),
    ];
    for text in refused {
        let e = MyShapesName::parse(text).expect_err(text);
        assert_eq!(e.to_string(), NAME_WORDS, "{text:?}");
    }
    assert_eq!(NAME_WORDS, "A My Shapes name is a plain file name of at most 128 bytes ending in .diacraft-stencil, .vssx or .vssm.");
}

#[test]
fn v_h2_a_name_without_a_type_is_given_diacrafts_own() {
    assert_eq!(MyShapesName::with_default_type("Mine").unwrap().as_str(), "Mine.diacraft-stencil");
    assert_eq!(MyShapesName::with_default_type("Mine.vssx").unwrap().as_str(), "Mine.vssx");
    assert_eq!(MyShapesName::with_default_type("v2.1").unwrap().as_str(), "v2.1.diacraft-stencil");
    assert!(MyShapesName::with_default_type("a/b").is_err());
    assert!(MyShapesName::with_default_type("").is_err());
}

// ---- the stores --------------------------------------------------------------------------------------------------------------------------------

fn put(store: &dyn MyShapesStore, text: &str, bytes: &[u8]) {
    store.write(&name(text), bytes).unwrap();
}

#[test]
fn v_h3_a_memory_store_lists_favorites_first_then_by_name_and_reads_what_was_written() {
    let store = MemoryStore::new();
    put(&store, "Pipes.vssx", b"pipes");
    put(&store, "Favorites.diacraft-stencil", b"fav");
    put(&store, "arrows.vssm", b"arrows");
    put(&store, "Zeta.vssx", b"z");
    let listed: Vec<String> = store.list().unwrap().into_iter().map(|f| f.name.as_str().to_owned()).collect();
    assert_eq!(listed, ["Favorites.diacraft-stencil", "arrows.vssm", "Pipes.vssx", "Zeta.vssx"]);
    let sizes: Vec<u64> = store.list().unwrap().into_iter().map(|f| f.bytes).collect();
    assert_eq!(sizes, [3, 6, 5, 1]);
    assert_eq!(store.read(&name("Pipes.vssx"), 100).unwrap().as_deref(), Some(&b"pipes"[..]));
    assert_eq!(store.read(&name("Nothing.vssx"), 100).unwrap(), None);
    assert_eq!(store.read(&name("Pipes.vssx"), 4), Err(MyShapesError::TooLarge { limit: 4 }));
    // A write replaces the file, and Favorites of another type goes first too.
    put(&store, "Pipes.vssx", b"new pipes");
    assert_eq!(store.read(&name("Pipes.vssx"), 100).unwrap().as_deref(), Some(&b"new pipes"[..]));
    put(&store, "favorites.vssx", b"f2");
    let first = store.list().unwrap().into_iter().take(2).map(|f| f.name.as_str().to_owned()).collect::<Vec<_>>();
    assert_eq!(first, ["Favorites.diacraft-stencil", "favorites.vssx"]);
    assert_eq!(store.kept_in(), KeptIn::Memory);
}

#[test]
fn v_h3_the_memory_store_holds_at_most_its_files_and_bytes() {
    let store = MemoryStore::new();
    for n in 0..diacraft_prefs::my_shapes::MEMORY_FILES {
        put(&store, &format!("f{n}.vssx"), b"x");
    }
    let refused = store.write(&name("one-more.vssx"), b"x").unwrap_err();
    assert!(matches!(refused, MyShapesError::Refused(_)), "{refused:?}");
    assert!(store.read(&name("one-more.vssx"), 10).unwrap().is_none(), "nothing was written");
    // A file that is there may be replaced when the store is full of files.
    put(&store, "f0.vssx", b"yy");
    let big = MemoryStore::new();
    let too_big = vec![0_u8; usize::try_from(diacraft_prefs::my_shapes::MEMORY_FILE_BYTES).unwrap() + 1];
    assert!(matches!(big.write(&name("big.vssx"), &too_big), Err(MyShapesError::Refused(_))));
    assert!(big.list().unwrap().is_empty());
}

#[test]
fn v_h3_the_desktop_store_makes_its_folder_on_the_first_write_and_lists_only_stencil_files() {
    let scratch = Scratch::new("desktop");
    let dir = scratch.path().join("DiaCraft").join("My Shapes");
    let store = DesktopStore::new(dir.clone());
    assert!(store.list().unwrap().is_empty(), "no folder is no file");
    assert_eq!(store.read(&name("Pipes.vssx"), 10).unwrap(), None);
    put(&store, "Pipes.vssx", b"pipes");
    put(&store, "Favorites.diacraft-stencil", b"fav");
    assert!(dir.is_dir());
    // What is no stencil file of My Shapes is not listed: another type, a bad name, a folder.
    std::fs::write(dir.join("notes.txt"), b"x").unwrap();
    std::fs::write(dir.join(".hidden.vssx"), b"x").unwrap();
    std::fs::create_dir(dir.join("Folder.vssx")).unwrap();
    let listed: Vec<String> = store.list().unwrap().into_iter().map(|f| f.name.as_str().to_owned()).collect();
    assert_eq!(listed, ["Favorites.diacraft-stencil", "Pipes.vssx"]);
    assert_eq!(store.read(&name("Pipes.vssx"), 100).unwrap().as_deref(), Some(&b"pipes"[..]));
    assert_eq!(store.read(&name("Pipes.vssx"), 4), Err(MyShapesError::TooLarge { limit: 4 }));
    assert!(matches!(store.read(&name("Folder.vssx"), 100), Err(MyShapesError::Failed(_))), "a folder is no file");
    put(&store, "Pipes.vssx", b"changed");
    assert_eq!(std::fs::read(dir.join("Pipes.vssx")).unwrap(), b"changed");
    assert_eq!(store.kept_in(), KeptIn::Folder);
    // Nothing but the stencil files and the folder's own were written: no temporary file is left.
    let left: Vec<String> = std::fs::read_dir(&dir).unwrap().map(|e| e.unwrap().file_name().to_string_lossy().into_owned()).collect();
    assert!(left.iter().all(|n| !n.contains("tmp") && !n.starts_with(".tmp")), "{left:?}");
}

#[cfg(unix)]
#[test]
fn v_h3_a_link_in_the_folder_is_no_file_of_my_shapes() {
    let scratch = Scratch::new("link");
    let dir = scratch.path().join("My Shapes");
    std::fs::create_dir_all(&dir).unwrap();
    let outside = scratch.path().join("secret.vssx");
    std::fs::write(&outside, b"secret").unwrap();
    std::os::unix::fs::symlink(&outside, dir.join("Linked.vssx")).unwrap();
    let store = DesktopStore::new(dir);
    assert!(store.list().unwrap().is_empty(), "a link is not listed");
    assert!(matches!(store.read(&name("Linked.vssx"), 100), Err(MyShapesError::Failed(_))), "a link is not read");
}
