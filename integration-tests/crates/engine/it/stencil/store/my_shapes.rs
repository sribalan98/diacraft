//! My Shapes through `Session::execute`, as the control channel, the CLI and MCP call it (`stencil.my_shapes`, `master.add_to_my_shapes`, `stencil.open {my_shapes}`,
//! `stencil.save_as {my_shapes}` and `stencil.save` of a stencil that stands on a file of My Shapes), over a store in memory and over stores that fail.
//!
//! Each test names the wrong result it catches. No test touches the real Documents folder: the store is the memory store, or a folder of the test's own.

use std::path::PathBuf;
use std::sync::Arc;

use diacraft_engine::Session;
use diacraft_engine::file_access::{self, AutomationRoots};
use diacraft_engine::prefs::my_shapes::NAME_WORDS;
use diacraft_engine::prefs::{DesktopStore, MemoryStore, MyShapesError, MyShapesFile, MyShapesName, MyShapesStore};
use diacraft_testkit::package::Pkg;
use serde_json::{Value, json};

use crate::stencil::store::stencil_open::{Dir, open, refusal, stencil_builder, stencil_bytes};
use crate::{blank_session, run};

/// A store that cannot do anything.
struct Failing;

/// A store that reads and refuses every write.
struct ReadOnly(Arc<MemoryStore>);

impl MyShapesStore for Failing {
    fn list(&self) -> Result<Vec<MyShapesFile>, MyShapesError> {
        Err(MyShapesError::Failed("the storage is not there".to_owned()))
    }

    fn read(&self, _: &MyShapesName, _: u64) -> Result<Option<Vec<u8>>, MyShapesError> {
        Err(MyShapesError::Failed("the storage is not there".to_owned()))
    }

    fn write(&self, _: &MyShapesName, _: &[u8]) -> Result<(), MyShapesError> {
        Err(MyShapesError::Refused("My Shapes would hold more than it may: nothing was saved.".to_owned()))
    }

    fn kept_in(&self) -> diacraft_engine::prefs::KeptIn {
        diacraft_engine::prefs::KeptIn::Memory
    }
}

impl MyShapesStore for ReadOnly {
    fn list(&self) -> Result<Vec<MyShapesFile>, MyShapesError> {
        self.0.list()
    }

    fn read(&self, name: &MyShapesName, limit: u64) -> Result<Option<Vec<u8>>, MyShapesError> {
        self.0.read(name, limit)
    }

    fn write(&self, _: &MyShapesName, _: &[u8]) -> Result<(), MyShapesError> {
        Err(MyShapesError::Refused("My Shapes here holds no more: nothing was saved.".to_owned()))
    }

    fn kept_in(&self) -> diacraft_engine::prefs::KeptIn {
        diacraft_engine::prefs::KeptIn::Memory
    }
}

// ------------------------------------------------------------------------------------------------------------------------------- the files

fn name(text: &str) -> MyShapesName {
    MyShapesName::parse(text).unwrap_or_else(|e| panic!("{text}: {e}"))
}

/// A session over a store that holds `files`.
fn session_with(files: &[(&str, Vec<u8>)]) -> (Session, Arc<MemoryStore>) {
    let store = Arc::new(MemoryStore::new());
    for (file, bytes) in files {
        store.write(&name(file), bytes).unwrap();
    }
    let mut s = blank_session();
    s.set_my_shapes_store(store.clone());
    (s, store)
}

/// A stencil of Process, Decision and Link with a part nothing models, which a save must keep.
fn stencil_with_a_vendor_part() -> Vec<u8> {
    stencil_builder().with(Pkg::new().part_without_override("/foo/bar.dat", b"0123456789").default_type("dat", "application/x-foo")).build()
}

/// The masters the file `file` of the store lists, read as any session would read the bytes of a file.
fn masters_in(store: &MemoryStore, file: &str) -> Vec<String> {
    let bytes = store.read(&name(file), u64::MAX).unwrap().unwrap_or_else(|| panic!("no file {file} in My Shapes"));
    let dir = Dir::new();
    let path = dir.write(file, &bytes);
    let mut other = blank_session();
    let id = open(&mut other, &path)["id"].as_str().unwrap().to_owned();
    names_of(&listed(&mut other, &id))
}

fn listed(s: &mut Session, id: &str) -> Value {
    let list = run(s, "stencil.list", json!({}));
    list["stencils"].as_array().unwrap().iter().find(|stencil| stencil["id"] == id).cloned().unwrap_or_else(|| panic!("no stencil {id} in {list}"))
}

fn names_of(stencil: &Value) -> Vec<String> {
    stencil["masters"].as_array().unwrap().iter().map(|m| m["name"].as_str().unwrap().to_owned()).collect()
}

/// The names of the files `stencil.my_shapes` lists.
fn files_listed(s: &mut Session) -> Vec<String> {
    run(s, "stencil.my_shapes", json!({}))["files"].as_array().unwrap().iter().map(|f| f["name"].as_str().unwrap().to_owned()).collect()
}

/// The ids of the documents of a session.
fn documents(s: &mut Session) -> Vec<String> {
    run(s, "document.list", json!({}))["documents"].as_array().unwrap().iter().map(|d| d["id"].as_str().unwrap().to_owned()).collect()
}

fn unsaved(s: &mut Session, id: &str) -> bool {
    let list = run(s, "document.list", json!({}));
    list["documents"]
        .as_array()
        .unwrap()
        .iter()
        .find(|d| d["id"] == format!("stencil:{id}"))
        .map(|d| d["unsaved"].as_bool().unwrap())
        .expect("the stencil is a document")
}

fn bytes_of(store: &MemoryStore, file: &str) -> Vec<u8> {
    store.read(&name(file), u64::MAX).unwrap().unwrap_or_else(|| panic!("no file {file}"))
}

/// Two masters of Basic Shapes, each as `(what a call names it by, what a copy of it is called)`. Their names are read from the stencil, not written here, so that a rename in the catalogue
/// does not break a test about My Shapes.
fn basic_two() -> [(String, String); 2] {
    let mut s = blank_session();
    let basic = listed(&mut s, "basic");
    let masters = basic["masters"].as_array().unwrap();
    let pick = |at: usize| (masters[at]["id"].as_str().unwrap().to_owned(), masters[at]["name"].as_str().unwrap().to_owned());
    let (first, second) = (pick(0), pick(1));
    assert_ne!(first.1, second.1, "two masters with different names");
    [first, second]
}

// ------------------------------------------------------------------------------------------------------------------------------------ V-H3

/// V-H3. A store that holds `Pipes.vssx`, `Favorites.diacraft-stencil` and `Arrows.vssm` is listed Favorites first, then by name, with each file's title, type and size, and where the files
/// are. Catches a list in the store's own order, a Favorites that sorts with the others, and an answer with no size.
#[test]
fn v_h3_stencil_my_shapes_lists_favorites_first_and_then_by_name() {
    let pipes = stencil_bytes();
    let (mut s, _) =
        session_with(&[("Pipes.vssx", pipes.clone()), ("Favorites.diacraft-stencil", b"fav".to_vec()), ("Arrows.vssm", b"arrows".to_vec())]);
    let answer = run(&mut s, "stencil.my_shapes", json!({}));
    assert_eq!(answer["kept_in"], "memory");
    let files = answer["files"].as_array().unwrap();
    let names: Vec<&str> = files.iter().map(|f| f["name"].as_str().unwrap()).collect();
    assert_eq!(names, ["Favorites.diacraft-stencil", "Arrows.vssm", "Pipes.vssx"]);
    assert_eq!(
        (files[0]["title"].as_str(), files[0]["type"].as_str(), files[0]["bytes"].as_u64()),
        (Some("Favorites"), Some("diacraft-stencil"), Some(3))
    );
    assert_eq!(files[2]["bytes"].as_u64(), Some(pipes.len() as u64));
    assert!(files.iter().all(|f| f["open"].is_null() && f["editable"] == false), "no file is open yet: {answer}");
    assert_eq!((answer["count"].as_u64(), answer["more"].as_u64()), (Some(3), Some(0)));
}

/// V-H3. The listing says which file is open as a stencil and whether it is open for editing. Catches a list that cannot tell the window to close a stencil rather than open it again.
#[test]
fn v_h3_the_listing_says_which_file_is_open_and_whether_it_is_edited() {
    let (mut s, _) = session_with(&[("Pipes.vssx", stencil_bytes())]);
    let opened = run(&mut s, "stencil.open", json!({"my_shapes": "Pipes.vssx"}));
    let id = opened["id"].as_str().unwrap().to_owned();
    let file = run(&mut s, "stencil.my_shapes", json!({}))["files"][0].clone();
    assert_eq!((file["open"].as_str(), file["editable"].as_bool()), (Some(id.as_str()), Some(false)));
    run(&mut s, "stencil.edit", json!({"stencil": id}));
    let file = run(&mut s, "stencil.my_shapes", json!({}))["files"][0].clone();
    assert_eq!((file["open"].as_str(), file["editable"].as_bool()), (Some(id.as_str()), Some(true)));
}

/// V-H3. A store with more than 256 files lists 256 and counts the rest. Catches an answer that grows with the folder.
#[test]
fn v_h3_at_most_256_files_are_listed_and_the_rest_is_counted() {
    let store = Arc::new(MemoryStore::new());
    for n in 0..300 {
        store.write(&name(&format!("s{n:03}.vssx")), b"x").unwrap();
    }
    let mut s = blank_session();
    s.set_my_shapes_store(store);
    let answer = run(&mut s, "stencil.my_shapes", json!({}));
    assert_eq!((answer["files"].as_array().unwrap().len(), answer["count"].as_u64(), answer["more"].as_u64()), (256, Some(300), Some(44)));
}

/// V-H3. A store that cannot be looked at is refused in words, and the answer names no path. Catches a failure that panics or is passed for an empty folder.
#[test]
fn v_h3_a_store_that_cannot_be_listed_is_said_in_words() {
    let mut s = blank_session();
    s.set_my_shapes_store(Arc::new(Failing));
    let words = refusal(&mut s, "stencil.my_shapes", json!({}));
    assert!(words.contains("My Shapes could not be listed") && words.contains("the storage is not there"), "{words}");
}

// ------------------------------------------------------------------------------------------------------------------------------------ V-H4

/// V-H4. With an empty store, Star of Basic Shapes added to `favorites` makes `Favorites.diacraft-stencil` holding Star; again, it adds `Star.1`; `{new: "Mine"}` makes `Mine.diacraft-stencil`.
/// Catches a copy that is matched with the master that is there, a name that does not count, and a new stencil that is not written.
#[test]
fn v_h4_add_to_favorites_makes_the_stencil_and_a_second_copy_is_star_dot_one() {
    let [(star, star_name), _] = basic_two();
    let (mut s, store) = session_with(&[]);
    let first = run(&mut s, "master.add_to_my_shapes", json!({"stencil": "basic", "masters": [star], "to": "favorites"}));
    assert_eq!(first["to"], "Favorites.diacraft-stencil");
    assert_eq!((first["created"].as_bool(), first["unsaved"].as_bool()), (Some(true), Some(false)));
    assert_eq!(first["added"][0]["name"], star_name.as_str());
    assert_eq!(files_listed(&mut s), ["Favorites.diacraft-stencil"]);
    let again = run(&mut s, "master.add_to_my_shapes", json!({"stencil": "basic", "masters": [star], "to": "favorites"}));
    let second_name = format!("{star_name}.1");
    assert_eq!((again["created"].as_bool(), again["added"][0]["name"].as_str()), (Some(false), Some(second_name.as_str())));
    // The file holds both, read by a stencil reader that knows nothing of My Shapes.
    let opened = run(&mut s, "stencil.open", json!({"my_shapes": "Favorites.diacraft-stencil"}));
    assert_eq!(names_of(&opened), [star_name.clone(), second_name]);
    assert_eq!(opened["name"], "Favorites");
    let made = run(&mut s, "master.add_to_my_shapes", json!({"stencil": "basic", "masters": [star], "to": {"new": "Mine"}}));
    assert_eq!((made["to"].as_str(), made["created"].as_bool()), (Some("Mine.diacraft-stencil"), Some(true)));
    assert_eq!(files_listed(&mut s), ["Favorites.diacraft-stencil", "Mine.diacraft-stencil"]);
    assert!(store.read(&name("Mine.diacraft-stencil"), u64::MAX).unwrap().is_some());
}

/// V-H4. A Favorites that is there, of any type, is the one `favorites` means. Catches a second `Favorites.diacraft-stencil` made beside a `Favorites.vssx`.
#[test]
fn v_h4_favorites_is_the_favorites_stencil_there_is_of_any_type() {
    let [(star, star_name), _] = basic_two();
    let (mut s, store) = session_with(&[("Favorites.vssx", stencil_bytes())]);
    let answer = run(&mut s, "master.add_to_my_shapes", json!({"stencil": "basic", "masters": [star], "to": "favorites"}));
    assert_eq!(answer["to"], "Favorites.vssx");
    assert_eq!(files_listed(&mut s), ["Favorites.vssx"]);
    assert_eq!(masters_in(&store, "Favorites.vssx"), ["Process", "Decision", "Link", star_name.as_str()]);
}

/// V-H4. Masters of the Document Stencil are added when no `stencil` is named, and of an open stencil file when it is. Catches a source that is always a built-in stencil.
#[test]
fn v_h4_the_masters_come_from_the_drawing_or_from_an_open_stencil_file() {
    let dir = Dir::new();
    let path = dir.write("source.vssx", &stencil_bytes());
    let (mut s, store) = session_with(&[]);
    let opened = open(&mut s, &path);
    let id = opened["id"].as_str().unwrap().to_owned();
    let from_file = run(&mut s, "master.add_to_my_shapes", json!({"stencil": id, "masters": ["Process", "Link"], "to": {"new": "Taken.vssx"}}));
    assert_eq!(from_file["to"], "Taken.vssx");
    assert_eq!(masters_in(&store, "Taken.vssx"), ["Process", "Link"]);
    // The drawing's own masters: drop one, then copy it by name.
    run(&mut s, "shape.drop", json!({"stencil": id, "master": "Decision", "page": 1, "x": 2.0, "y": 2.0}));
    let from_drawing = run(&mut s, "master.add_to_my_shapes", json!({"masters": ["Decision"], "to": "Taken.vssx"}));
    assert_eq!(from_drawing["added"][0]["name"], "Decision");
    assert_eq!(masters_in(&store, "Taken.vssx"), ["Process", "Link", "Decision"]);
}

/// V-H4. Refusals change nothing: a name that is no name, a file that is not there, a new name that is taken, a master that is not in the stencil, and none of the three forms of `to`.
/// Catches a refusal that has already written a file or left a document behind.
#[test]
fn v_h4_what_is_refused_changes_nothing_and_says_why() {
    let [(star, _), _] = basic_two();
    let (mut s, store) = session_with(&[("Pipes.vssx", stencil_bytes())]);
    let before = bytes_of(&store, "Pipes.vssx");
    let call = |to: Value| json!({"stencil": "basic", "masters": [star], "to": to});
    let words = refusal(&mut s, "master.add_to_my_shapes", call(json!("../a.vssx")));
    assert!(words.contains(NAME_WORDS), "{words}");
    let words = refusal(&mut s, "master.add_to_my_shapes", call(json!("Missing.vssx")));
    assert!(words.contains("no stencil called Missing.vssx"), "{words}");
    let words = refusal(&mut s, "master.add_to_my_shapes", call(json!({"new": "Pipes.vssx"})));
    assert!(words.contains("Pipes.vssx already"), "{words}");
    let words = refusal(&mut s, "master.add_to_my_shapes", call(json!({"new": "a/b"})));
    assert!(words.contains(NAME_WORDS), "{words}");
    let words = refusal(&mut s, "master.add_to_my_shapes", call(json!(7)));
    assert!(words.contains("`to` must be"), "{words}");
    let words = refusal(&mut s, "master.add_to_my_shapes", json!({"stencil": "basic", "masters": ["No such master"], "to": "favorites"}));
    assert!(words.contains("no master `No such master`"), "{words}");
    let words = refusal(&mut s, "master.add_to_my_shapes", json!({"stencil": "basic", "masters": [], "to": "favorites"}));
    assert!(words.contains("at least one master"), "{words}");
    assert_eq!(bytes_of(&store, "Pipes.vssx"), before);
    assert_eq!(files_listed(&mut s), ["Pipes.vssx"]);
    assert_eq!(documents(&mut s), ["drawing"], "no document is left behind");
}

/// V-H4. A write the store refuses is refused in the store's words, nothing is written, and the document the file was held as is gone. Catches a temporary document that stays open.
#[test]
fn v_h4_a_write_that_the_store_refuses_leaves_nothing_behind() {
    let inner = Arc::new(MemoryStore::new());
    inner.write(&name("Pipes.vssx"), &stencil_bytes()).unwrap();
    let [(star, _), _] = basic_two();
    let store = Arc::new(ReadOnly(Arc::clone(&inner)));
    let mut s = blank_session();
    s.set_my_shapes_store(store);
    let words = refusal(&mut s, "master.add_to_my_shapes", json!({"stencil": "basic", "masters": [star], "to": "Pipes.vssx"}));
    assert!(words.contains("nothing was saved"), "{words}");
    assert_eq!(documents(&mut s), ["drawing"]);
    let words = refusal(&mut s, "master.add_to_my_shapes", json!({"stencil": "basic", "masters": [star], "to": {"new": "Fresh"}}));
    assert!(words.contains("nothing was saved"), "{words}");
    assert_eq!(documents(&mut s), ["drawing"]);
    assert_eq!(inner.list().unwrap().len(), 1);
}

/// V-H4. Masters added to a file that is not open are written at once, and a stencil that is open from it to read only is listed again with them. Catches a tile list that stays as it was.
#[test]
fn v_h4_a_file_that_is_open_to_read_only_is_written_at_once_and_listed_again() {
    let [(star, star_name), _] = basic_two();
    let (mut s, store) = session_with(&[("Pipes.vssx", stencil_with_a_vendor_part())]);
    let opened = run(&mut s, "stencil.open", json!({"my_shapes": "Pipes.vssx"}));
    let id = opened["id"].as_str().unwrap().to_owned();
    assert_eq!(names_of(&opened), ["Process", "Decision", "Link"]);
    let answer = run(&mut s, "master.add_to_my_shapes", json!({"stencil": "basic", "masters": [star], "to": "Pipes.vssx"}));
    assert_eq!((answer["open"].as_str(), answer["unsaved"].as_bool()), (Some(id.as_str()), Some(false)));
    assert_eq!(names_of(&listed(&mut s, &id)), ["Process", "Decision", "Link", star_name.as_str()], "the open stencil lists the new master");
    assert_eq!(masters_in(&store, "Pipes.vssx"), ["Process", "Decision", "Link", star_name.as_str()], "and the file holds it");
    assert_eq!(documents(&mut s), ["drawing"], "the document the file was held as is gone");
    // The part nothing models is still in the file: a splice, not a rewrite.
    let bytes = bytes_of(&store, "Pipes.vssx");
    let archive = diacraft_container::zip::Archive::read(&bytes, &diacraft_container::Limits::default()).unwrap();
    assert!(archive.position("foo/bar.dat").is_some(), "the vendor part was dropped");
}

// ------------------------------------------------------------------------------------------------------------------------------------ V-H5

/// V-H5. A stencil open for editing as `Pipes.vssx` takes the masters unsaved, in one step; the store's file is as it was until `stencil.save`, which writes the masters. Catches an add that
/// writes the file at once, one that adds a step for each master, and a save that does not write through the store.
#[test]
fn v_h5_a_stencil_open_for_editing_takes_the_masters_unsaved_in_one_step_and_the_file_waits_for_save() {
    let [(star, star_name), (circle, circle_name)] = basic_two();
    let all = ["Process", "Decision", "Link", star_name.as_str(), circle_name.as_str()];
    let (mut s, store) = session_with(&[("Pipes.vssx", stencil_bytes())]);
    let before = bytes_of(&store, "Pipes.vssx");
    let id = run(&mut s, "stencil.open", json!({"my_shapes": "Pipes.vssx"}))["id"].as_str().unwrap().to_owned();
    run(&mut s, "stencil.edit", json!({"stencil": id}));
    let answer = run(&mut s, "master.add_to_my_shapes", json!({"stencil": "basic", "masters": [star, circle], "to": "Pipes.vssx"}));
    assert_eq!((answer["open"].as_str(), answer["unsaved"].as_bool()), (Some(id.as_str()), Some(true)));
    assert_eq!(answer["added"].as_array().unwrap().len(), 2);
    assert_eq!(names_of(&listed(&mut s, &id)), all, "the listing follows at once");
    assert!(unsaved(&mut s, &id));
    assert_eq!(bytes_of(&store, "Pipes.vssx"), before, "the file is unchanged");
    // One undo takes both back.
    let document = format!("stencil:{id}");
    run(&mut s, "document.run", json!({"document": document, "command": "edit.undo"}));
    assert_eq!(names_of(&listed(&mut s, &id)), ["Process", "Decision", "Link"]);
    assert!(!unsaved(&mut s, &id), "the stencil is as the file has it");
    run(&mut s, "document.run", json!({"document": document, "command": "edit.redo"}));
    assert_eq!(names_of(&listed(&mut s, &id)), all);
    run(&mut s, "stencil.save", json!({"stencil": id}));
    assert!(!unsaved(&mut s, &id));
    assert_eq!(masters_in(&store, "Pipes.vssx"), all);
}

// ------------------------------------------------------------------------------------------------------------------------------------ V-H6

/// V-H6. `stencil.open {my_shapes}` opens the file through the store; the same file again is the stencil that is open; `stencil.edit`, a rename and `stencil.save` write back through the store and
/// keep the part nothing models. Catches an open that reads the disk, a second stencil for one file, and a save that writes nowhere.
#[test]
fn v_h6_open_edit_rename_and_save_go_through_the_store() {
    let (mut s, store) = session_with(&[("Pipes.vssx", stencil_with_a_vendor_part())]);
    let opened = run(&mut s, "stencil.open", json!({"my_shapes": "Pipes.vssx"}));
    assert_eq!((opened["already_open"].as_bool(), opened["name"].as_str()), (Some(false), Some("Pipes")));
    assert_eq!(names_of(&opened), ["Process", "Decision", "Link"]);
    let id = opened["id"].as_str().unwrap().to_owned();
    let again = run(&mut s, "stencil.open", json!({"my_shapes": "Pipes.vssx"}));
    assert_eq!((again["already_open"].as_bool(), again["id"].as_str()), (Some(true), Some(id.as_str())));
    run(&mut s, "stencil.edit", json!({"stencil": id}));
    run(&mut s, "master.rename", json!({"stencil": id, "master": "Process", "name": "Task"}));
    let saved = run(&mut s, "stencil.save", json!({"stencil": id}));
    assert!(saved["bytes"].as_u64().unwrap() > 0, "{saved}");
    assert_eq!(masters_in(&store, "Pipes.vssx"), ["Task", "Decision", "Link"]);
    let bytes = bytes_of(&store, "Pipes.vssx");
    let archive = diacraft_container::zip::Archive::read(&bytes, &diacraft_container::Limits::default()).unwrap();
    assert!(archive.position("foo/bar.dat").is_some(), "the part nothing models is kept");
    assert!(!unsaved(&mut s, &id));
}

/// V-H6. A save into a file of My Shapes that something else wrote since it was opened is refused, as a save over a changed file is, and `force` writes it. Catches a store file that is
/// replaced in silence.
#[test]
fn v_h6_a_file_changed_in_the_store_is_not_replaced_without_force() {
    let (mut s, store) = session_with(&[("Pipes.vssx", stencil_with_a_vendor_part())]);
    let id = run(&mut s, "stencil.open", json!({"my_shapes": "Pipes.vssx"}))["id"].as_str().unwrap().to_owned();
    run(&mut s, "stencil.edit", json!({"stencil": id}));
    run(&mut s, "master.rename", json!({"stencil": id, "master": "Process", "name": "Task"}));
    store.write(&name("Pipes.vssx"), &stencil_bytes()).unwrap();
    let words = refusal(&mut s, "stencil.save", json!({"stencil": id}));
    assert!(words.contains("changed by something else"), "{words}");
    run(&mut s, "stencil.save", json!({"stencil": id, "force": true}));
    assert_eq!(masters_in(&store, "Pipes.vssx"), ["Task", "Decision", "Link"]);
    // The file as that save left it is what the next one compares with.
    run(&mut s, "master.rename", json!({"stencil": id, "master": "Task", "name": "Step"}));
    run(&mut s, "stencil.save", json!({"stencil": id}));
}

/// V-H6. A new stencil saved to My Shapes by `stencil.save_as {my_shapes}` is a file of the store, titled by its name; a later `stencil.save` writes through the store again; the type is
/// DiaCraft's own when the name says none. Catches a Save As that needs a path, and a stencil that does not stay on the file it was given.
#[test]
fn v_h6_save_as_to_my_shapes_gives_the_stencil_its_file_and_its_title() {
    let [(star, star_name), _] = basic_two();
    let (mut s, store) = session_with(&[]);
    let made = run(&mut s, "stencil.new", json!({"units": "us"}));
    let id = made["id"].as_str().unwrap().to_owned();
    let saved = run(&mut s, "stencil.save_as", json!({"stencil": id, "my_shapes": "Mine"}));
    assert_eq!(saved["stencil"], id.as_str());
    assert_eq!(files_listed(&mut s), ["Mine.diacraft-stencil"]);
    assert_eq!(listed(&mut s, &id)["name"], "Mine");
    let files = run(&mut s, "stencil.my_shapes", json!({}));
    assert_eq!((files["files"][0]["open"].as_str(), files["files"][0]["editable"].as_bool()), (Some(id.as_str()), Some(true)));
    let before = bytes_of(&store, "Mine.diacraft-stencil");
    run(&mut s, "master.add_to_my_shapes", json!({"stencil": "basic", "masters": [star], "to": "Mine.diacraft-stencil"}));
    assert_eq!(bytes_of(&store, "Mine.diacraft-stencil"), before, "the stencil is open for editing, so the file waits for Save");
    run(&mut s, "stencil.save", json!({"stencil": id}));
    assert_ne!(bytes_of(&store, "Mine.diacraft-stencil"), before);
    assert_eq!(names_of(&listed(&mut s, &id)), [star_name.as_str()]);
    let reopened = run(&mut s, "stencil.open", json!({"my_shapes": "Mine.diacraft-stencil"}));
    assert_eq!((reopened["already_open"].as_bool(), reopened["id"].as_str()), (Some(true), Some(id.as_str())));
}

/// V-H6. A stencil that comes with DiaCraft is copied into My Shapes by Save As, and the copy opens as a stencil file; a name that is no name and a call that gives both a path and a name are
/// refused. Catches a copy that is written to the disk and not the store.
#[test]
fn v_h6_a_copy_of_a_built_in_stencil_is_written_to_my_shapes_and_bad_calls_are_refused() {
    let (mut s, store) = session_with(&[]);
    let copy = run(&mut s, "stencil.save_as", json!({"stencil": "basic", "my_shapes": "Basic copy.vssx"}));
    assert_eq!(files_listed(&mut s), ["Basic copy.vssx"]);
    assert!(copy["masters"].as_u64().unwrap() > 5, "{copy}");
    let [(_, basic_name), _] = basic_two();
    assert!(masters_in(&store, "Basic copy.vssx").contains(&basic_name));
    assert_eq!(copy["stencil"]["file"]["bytes"].as_u64(), Some(bytes_of(&store, "Basic copy.vssx").len() as u64));
    let words = refusal(&mut s, "stencil.save_as", json!({"stencil": "basic", "my_shapes": "a/b"}));
    assert!(words.contains(NAME_WORDS), "{words}");
    let words = refusal(&mut s, "stencil.save_as", json!({"stencil": "basic", "my_shapes": "NUL"}));
    assert!(words.contains(NAME_WORDS), "a device name is refused with its type added: {words}");
    let words = refusal(&mut s, "stencil.save_as", json!({"stencil": "basic", "my_shapes": "A", "path": "/tmp/a.vssx"}));
    assert!(words.contains("not both"), "{words}");
    let words = refusal(&mut s, "stencil.open", json!({"my_shapes": "Basic copy.vssx", "path": "/tmp/a.vssx"}));
    assert!(words.contains("only one"), "{words}");
    let words = refusal(&mut s, "stencil.open", json!({"my_shapes": "../x.vssx"}));
    assert!(words.contains(NAME_WORDS), "{words}");
    let words = refusal(&mut s, "stencil.open", json!({"my_shapes": "Nothing.vssx"}));
    assert!(words.contains("no such file"), "{words}");
}

/// V-H6. A file that is not a stencil, or is more than the reader may take, is refused as `stencil.open {path}` refuses it; a store that fails is said in words. Catches a store file that is
/// trusted and read unchecked.
#[test]
fn v_h6_a_damaged_file_and_a_store_that_fails_are_refused_in_words() {
    let (mut s, _) = session_with(&[("Broken.vssx", b"this is not a package".to_vec()), ("Native.diacraft-stencil", b"{not a stencil".to_vec())]);
    for file in ["Broken.vssx", "Native.diacraft-stencil"] {
        let words = refusal(&mut s, "stencil.open", json!({"my_shapes": file}));
        assert!(!words.is_empty() && !words.contains("my-shapes:"), "{file}: {words}");
    }
    let mut failing = blank_session();
    failing.set_my_shapes_store(Arc::new(Failing));
    let words = refusal(&mut failing, "stencil.open", json!({"my_shapes": "Pipes.vssx"}));
    assert!(words.contains("the storage is not there"), "{words}");
}

/// V-H6. The same flow over the desktop store, in a folder of the test's own: the folder is made by the first save, and the file is a real file there. Catches a store that works only in memory.
#[test]
fn v_h6_the_flow_works_over_a_folder() {
    let scratch = Dir::new();
    let folder = std::path::PathBuf::from(scratch.path("My Shapes"));
    let mut s = blank_session();
    s.set_my_shapes_store(Arc::new(DesktopStore::new(folder.clone())));
    assert!(!folder.exists());
    let [(star, star_name), _] = basic_two();
    run(&mut s, "master.add_to_my_shapes", json!({"stencil": "basic", "masters": [star], "to": "favorites"}));
    assert!(folder.join("Favorites.diacraft-stencil").is_file());
    let opened = run(&mut s, "stencil.open", json!({"my_shapes": "Favorites.diacraft-stencil"}));
    assert_eq!(names_of(&opened), [star_name.as_str()]);
}

// ---------------------------------------------------------------------------------------------------------------------------------- the folders automation may reach

/// A folder store is a place of the disk: with roots in force it is judged as any path is. A store whose folder is outside the folders granted refuses the list, the open, the save as and Add to My
/// Shapes, in the words of the roots, and writes nothing; a store inside them works; a store in memory is no place of the disk and is never refused. Catches a store that lets an agent read or write
/// outside the folders it was granted.
#[test]
fn a_folder_store_is_kept_to_the_folders_automation_may_reach() {
    let [(star, _), _] = basic_two();
    let scratch = Dir::new();
    let granted = PathBuf::from(scratch.path("granted"));
    std::fs::create_dir_all(&granted).unwrap();
    let roots = AutomationRoots::new(&[granted.as_path()], &[granted.as_path()]).unwrap().unwrap();
    // A folder outside the grant, with a stencil in it that was put there with no roots in force.
    let outside = PathBuf::from(scratch.path("My Shapes"));
    std::fs::create_dir_all(&outside).unwrap();
    std::fs::write(outside.join("Pipes.vssx"), stencil_bytes()).unwrap();
    let mut s = blank_session();
    s.set_my_shapes_store(Arc::new(DesktopStore::new(outside.clone())));
    let calls = [
        ("stencil.my_shapes", json!({})),
        ("stencil.open", json!({"my_shapes": "Pipes.vssx"})),
        ("master.add_to_my_shapes", json!({"stencil": "basic", "masters": [star], "to": "Pipes.vssx"})),
        ("master.add_to_my_shapes", json!({"stencil": "basic", "masters": [star], "to": {"new": "Fresh"}})),
        ("master.add_to_my_shapes", json!({"stencil": "basic", "masters": [star], "to": "favorites"})),
        ("stencil.save_as", json!({"stencil": "basic", "my_shapes": "Copy"})),
    ];
    let before = std::fs::read(outside.join("Pipes.vssx")).unwrap();
    for (id, params) in &calls {
        let words = file_access::confine_automation(Some(&roots), || s.execute(id, params)).unwrap_err().to_string();
        assert!(words.contains("automation"), "{id} {params}: {words}");
    }
    assert_eq!(std::fs::read(outside.join("Pipes.vssx")).unwrap(), before, "the file is as it was");
    let names: Vec<String> = std::fs::read_dir(&outside).unwrap().map(|e| e.unwrap().file_name().to_string_lossy().into_owned()).collect();
    assert_eq!(names, ["Pipes.vssx"], "nothing was written outside the grant");
    assert_eq!(documents(&mut s), ["drawing"]);
    // With no roots in force the same calls work: the person at the keyboard is not confined.
    assert!(s.execute("stencil.my_shapes", &json!({})).is_ok());
    // A folder inside the grant works under the roots, and a store in memory is never refused.
    let inside = granted.join("My Shapes");
    let mut inner = blank_session();
    inner.set_my_shapes_store(Arc::new(DesktopStore::new(inside.clone())));
    let made = file_access::confine_automation(Some(&roots), || {
        inner.execute("master.add_to_my_shapes", &json!({"stencil": "basic", "masters": [star], "to": "favorites"}))
    })
    .unwrap();
    assert_eq!(made["to"], "Favorites.diacraft-stencil");
    assert!(inside.join("Favorites.diacraft-stencil").is_file());
    assert!(file_access::confine_automation(Some(&roots), || inner.execute("stencil.my_shapes", &json!({}))).is_ok());
    let (mut memory, _) = session_with(&[]);
    let kept = file_access::confine_automation(Some(&roots), || {
        memory.execute("master.add_to_my_shapes", &json!({"stencil": "basic", "masters": [star], "to": "favorites"}))
    });
    assert!(kept.is_ok(), "{kept:?}");
}
