//! A stencil that is edited: New Stencil, Edit Stencil, Save, Save As and Close, through `Session::execute` as the control channel, the CLI and MCP call them (`stencil.new`, `stencil.edit`,
//! `stencil.save`, `stencil.save_as`, `stencil.close`), with the master commands of the stencil they name.
//!
//! Each test names the wrong result it catches.

use diacraft_engine::Session;
use diacraft_engine::file_access::{self, AutomationRoots};
use diacraft_testkit::package::Pkg;
use serde_json::{Value, json};

use crate::stencil::store::stencil_open::{Dir, open, refusal, stencil_builder};
use crate::{blank_session, run};

// ------------------------------------------------------------------------------------------------------------------------------------ a Save As that fails

/// A folder of `dir` that cannot be written, made writable again when it is dropped so that `dir` can be removed.
#[cfg(unix)]
struct Locked(String);

#[cfg(unix)]
impl Locked {
    /// `None` for a user who writes anywhere (the superuser).
    fn new(dir: &Dir) -> Option<Locked> {
        use std::os::unix::fs::PermissionsExt;
        let path = dir.path("locked");
        std::fs::create_dir(&path).unwrap();
        std::fs::set_permissions(&path, std::fs::Permissions::from_mode(0o555)).unwrap();
        let locked = Locked(path);
        std::fs::write(format!("{}/probe", locked.0), b"x").is_err().then_some(locked)
    }

    fn path(&self, name: &str) -> String {
        format!("{}/{name}", self.0)
    }
}

#[cfg(unix)]
impl Drop for Locked {
    fn drop(&mut self) {
        use std::os::unix::fs::PermissionsExt;
        let _ = std::fs::set_permissions(&self.0, std::fs::Permissions::from_mode(0o755));
    }
}

// ------------------------------------------------------------------------------------------------------------------------------- the files

/// A stencil of Process, Decision and Link with a part nothing models, which a save must keep.
fn stencil_with_a_vendor_part() -> Vec<u8> {
    stencil_builder().with(Pkg::new().part_without_override("/foo/bar.dat", b"0123456789").default_type("dat", "application/x-foo")).build()
}

/// How many entries of a saved stencil are master parts: the parts of the masters themselves, not the list of them or the relationships.
fn master_parts(bytes: &[u8]) -> usize {
    let archive = diacraft_container::zip::Archive::read(bytes, &diacraft_container::Limits::default()).unwrap();
    let is_part = |name: &str| {
        let name = name.to_ascii_lowercase();
        name.contains("master") && name.ends_with(".xml") && !name.ends_with("masters.xml")
    };
    archive.entries().iter().filter(|entry| is_part(&entry.name)).count()
}

/// The bytes of the entry `name` of a saved package.
fn entry(bytes: &[u8], name: &str) -> Option<Vec<u8>> {
    let mut archive = diacraft_container::zip::Archive::read(bytes, &diacraft_container::Limits::default()).unwrap();
    let at = archive.position(name)?;
    Some(archive.inflate(at, &mut diacraft_container::Work::default()).unwrap())
}

/// The stencil `id` of a `stencil.list` answer.
fn listed(s: &mut Session, id: &str) -> Value {
    let list = run(s, "stencil.list", json!({}));
    list["stencils"].as_array().unwrap().iter().find(|stencil| stencil["id"] == id).cloned().unwrap_or_else(|| panic!("no stencil {id} in {list}"))
}

fn master_names(stencil: &Value) -> Vec<String> {
    stencil["masters"].as_array().unwrap().iter().map(|m| m["name"].as_str().unwrap().to_owned()).collect()
}

/// The masters of the stencil file at `path`, as a session that opens it lists them.
fn names_in_file(path: &str) -> Vec<String> {
    let mut s = blank_session();
    let opened = open(&mut s, path);
    master_names(&listed(&mut s, opened["id"].as_str().unwrap()))
}

/// The documents of a session: `(id, title, unsaved)`.
fn documents(s: &mut Session) -> Vec<(String, String, bool)> {
    let list = run(s, "document.list", json!({}));
    list["documents"]
        .as_array()
        .unwrap()
        .iter()
        .map(|d| (d["id"].as_str().unwrap().to_owned(), d["title"].as_str().unwrap_or("").to_owned(), d["unsaved"].as_bool().unwrap()))
        .collect()
}

/// The units a document's pages show in, as `page.setup` says them.
fn units_in(s: &mut Session, document: &str) -> Value {
    let answer = run(s, "document.run", json!({"document": document, "command": "page.setup"}));
    answer["result"]["units"]["code"].clone()
}

/// A stencil file opened and opened for editing: the session, the id and the folder that holds the file.
fn editing(bytes: &[u8], name: &str) -> (Session, String, Dir, String) {
    let dir = Dir::new();
    let path = dir.write(name, bytes);
    let mut s = blank_session();
    let id = open(&mut s, &path)["id"].as_str().unwrap().to_owned();
    run(&mut s, "stencil.edit", json!({"stencil": id}));
    (s, id, dir, path)
}

/// The `.diacraft-stencil` of the three masters, made by a copy of the stencil file.
fn native_stencil(dir: &Dir) -> String {
    let source = dir.write("source.vssx", &stencil_with_a_vendor_part());
    let mut s = blank_session();
    let id = open(&mut s, &source)["id"].as_str().unwrap().to_owned();
    let path = dir.path("shapes.diacraft-stencil");
    run(&mut s, "stencil.save_as", json!({"stencil": id, "path": path}));
    path
}

/// `stencil.new` makes `Stencil1` with no master, editable and in no way unsaved, whose page sheet is in the units asked for; the second is `Stencil2`. Catches a title that does not
/// count, a stencil that is not listed, a page sheet in the system's units whatever was asked, and a stencil that starts out with an unsaved mark.
#[test]
fn a_new_stencil_is_empty_editable_titled_in_order_and_has_the_page_sheet_of_its_units() {
    let mut s = blank_session();
    let first = run(&mut s, "stencil.new", json!({"units": "metric"}));
    let second = run(&mut s, "stencil.new", json!({"units": "us"}));
    assert_eq!((first["name"].as_str(), second["name"].as_str()), (Some("Stencil1"), Some("Stencil2")));
    assert_eq!((first["editable"].as_bool(), first["unsaved"].as_bool(), first["masters_total"].as_u64()), (Some(true), Some(false), Some(0)));
    assert_ne!(first["id"], second["id"]);
    assert_eq!(first["save_type"], "diacraft-stencil", "the type a new stencil is saved as");
    let (one, two) = (first["id"].as_str().unwrap(), second["id"].as_str().unwrap());
    let shown = listed(&mut s, one);
    assert_eq!((shown["name"].as_str(), shown["editable"].as_bool(), shown["unsaved"].as_bool()), (Some("Stencil1"), Some(true), Some(false)));
    assert_eq!(master_names(&shown), Vec::<String>::new());
    assert_eq!(listed(&mut s, two)["name"], "Stencil2");
    let ids: Vec<String> = documents(&mut s).into_iter().map(|(id, _, _)| id).collect();
    assert_eq!(ids, ["drawing".to_owned(), format!("stencil:{one}"), format!("stencil:{two}")]);
    // The page sheet is the one a new drawing of those units has.
    let (metric, us) = (units_in(&mut s, &format!("stencil:{one}")), units_in(&mut s, &format!("stencil:{two}")));
    for (units, found) in [("metric", metric), ("us", us)] {
        let mut drawing = blank_session();
        run(&mut drawing, "file.new", json!({"units": units}));
        let wanted = run(&mut drawing, "page.setup", json!({}))["units"]["code"].clone();
        assert_eq!(found, wanted, "{units}");
    }
    let words = refusal(&mut s, "stencil.new", json!({"units": "furlongs"}));
    assert!(words.contains("units must be metric or us"), "{words}");
}

/// A `.vssx` of Process, Decision and Link: `stencil.edit`, one master renamed and another deleted, `stencil.save`. Reopened it holds two masters, the new name and Link, none of the part
/// of the deleted one, and the part DiaCraft does not read is in the file as it was. Catches a save that writes the old masters, one that keeps the deleted master's part, and one that
/// writes the package whole and drops what nothing models.
#[test]
fn an_edited_vsdx_stencil_is_saved_with_the_new_name_without_the_deleted_master_and_keeps_what_nothing_reads() {
    let (mut s, id, _dir, path) = editing(&stencil_with_a_vendor_part(), "shapes.vssx");
    assert_eq!(master_parts(&std::fs::read(&path).unwrap()), 3);
    let renamed = run(&mut s, "master.rename", json!({"stencil": id, "master": "Process", "name": "Task"}));
    assert_eq!((renamed["stencil"].as_str(), renamed["name"].as_str()), (Some(id.as_str()), Some("Task")));
    let deleted = run(&mut s, "master.delete", json!({"stencil": id, "masters": ["Decision"]}));
    assert_eq!(deleted["stencil"], id.as_str());
    assert_eq!(
        documents(&mut s).iter().find(|(doc, _, _)| *doc == format!("stencil:{id}")).map(|d| d.2),
        Some(true),
        "the stencil holds unsaved changes"
    );
    let saved = run(&mut s, "stencil.save", json!({"stencil": id}));
    assert_eq!(saved["stencil"], id.as_str());
    assert_eq!(
        documents(&mut s).iter().find(|(doc, _, _)| *doc == format!("stencil:{id}")).map(|d| d.2),
        Some(false),
        "a save leaves nothing unsaved"
    );
    let after = std::fs::read(&path).unwrap();
    assert_eq!(master_parts(&after), 2, "the part of the deleted master is not in the file");
    assert_eq!(entry(&after, "foo/bar.dat").as_deref(), Some(&b"0123456789"[..]), "a part nothing reads stays as it was");
    assert_eq!(names_in_file(&path), ["Task", "Link"]);
    // Saved, the stencil goes on being edited: a second change is saved the same way.
    run(&mut s, "master.rename", json!({"stencil": id, "master": "Link", "name": "Arrow"}));
    run(&mut s, "stencil.save", json!({"stencil": id}));
    assert_eq!(names_in_file(&path), ["Task", "Arrow"]);
}

/// The same with a `.diacraft-stencil`. Catches a native stencil that is not written back, or one that keeps the deleted master.
#[test]
fn an_edited_native_stencil_is_saved_with_the_new_name_and_without_the_deleted_master() {
    let dir = Dir::new();
    let path = native_stencil(&dir);
    assert_eq!(names_in_file(&path), ["Process", "Decision", "Link"]);
    let before = master_parts(&std::fs::read(&path).unwrap());
    let mut s = blank_session();
    let id = open(&mut s, &path)["id"].as_str().unwrap().to_owned();
    run(&mut s, "stencil.edit", json!({"stencil": id}));
    run(&mut s, "master.rename", json!({"stencil": id, "master": "Process", "name": "Task"}));
    run(&mut s, "master.delete", json!({"stencil": id, "masters": ["Decision"]}));
    run(&mut s, "stencil.save", json!({"stencil": id}));
    assert_eq!(names_in_file(&path), ["Task", "Link"]);
    assert_eq!(master_parts(&std::fs::read(&path).unwrap()) + 1, before, "one master part fewer");
}

/// A new stencil has no file: `stencil.save` says to use `stencil.save_as`, an `.odg` is refused in the words a save of a stencil to one has, and a `.diacraft-stencil`, a `.vssx` and a
/// `.vssm` are written, the title becoming the file's name each time. Catches a save with nowhere to write, a stencil that is written as a drawing, and a title that stays `Stencil1`.
#[test]
fn a_new_stencil_has_no_file_and_save_as_gives_it_one_of_the_stencil_types_and_its_name() {
    let dir = Dir::new();
    let mut s = blank_session();
    let id = run(&mut s, "stencil.new", json!({"units": "us"}))["id"].as_str().unwrap().to_owned();
    let words = refusal(&mut s, "stencil.save", json!({"stencil": id}));
    assert!(words.contains("stencil.save_as"), "{words}");
    let odg = dir.path("Parts.odg");
    let words = refusal(&mut s, "stencil.save_as", json!({"stencil": id, "path": odg}));
    assert!(words.contains("a stencil is not saved as an .odg: OpenDocument has no stencil format"), "{words}");
    assert!(!std::path::Path::new(&odg).exists(), "nothing is written for a refused name");
    let words = refusal(&mut s, "stencil.save_as", json!({"stencil": id, "path": dir.path("Parts.txt")}));
    assert!(words.contains(".diacraft-stencil, .vssx or .vssm"), "{words}");
    for name in ["Alpha.diacraft-stencil", "Beta.vssx", "Gamma.vssm"] {
        let path = dir.path(name);
        let saved = run(&mut s, "stencil.save_as", json!({"stencil": id, "path": path}));
        assert_eq!(saved["stencil"], id.as_str(), "{name}");
        assert!(std::path::Path::new(&path).is_file(), "{name} is written");
        let stem = name.split('.').next().unwrap();
        assert_eq!(listed(&mut s, &id)["name"], stem, "{name}: the stencil is called by the file's name");
        let title = documents(&mut s).into_iter().find(|(doc, _, _)| *doc == format!("stencil:{id}")).map(|d| d.1);
        assert_eq!(title.as_deref(), Some(stem), "{name}: so is its document");
        assert_eq!(names_in_file(&path), Vec::<String>::new(), "{name} opens as a stencil of no master");
    }
    // The stencil now has a file, and a save goes to it.
    run(&mut s, "stencil.save", json!({"stencil": id}));
}

/// A stencil with unsaved changes is not closed or put away without a word: `stencil.close` and `stencil.edit {on: false}` are refused in words, and with `discard: true` they go, the file
/// as it was. Catches a close that drops work and a discard that keeps the changes in the list.
#[test]
fn a_stencil_with_unsaved_changes_is_closed_or_put_away_only_with_discard() {
    let (mut s, id, _dir, path) = editing(&stencil_with_a_vendor_part(), "shapes.vssx");
    run(&mut s, "master.rename", json!({"stencil": id, "master": "Process", "name": "Task"}));
    let words = refusal(&mut s, "stencil.close", json!({"id": id}));
    assert!(words.contains("unsaved changes") && words.contains("discard"), "{words}");
    let words = refusal(&mut s, "stencil.edit", json!({"stencil": id, "on": false}));
    assert!(words.contains("unsaved changes") && words.contains("discard"), "{words}");
    assert_eq!(master_names(&listed(&mut s, &id)), ["Task", "Decision", "Link"], "a refusal changes nothing");
    // Put away with its changes dropped: the stencil is the file again, and no longer a document.
    let away = run(&mut s, "stencil.edit", json!({"stencil": id, "on": false, "discard": true}));
    assert_eq!(away["editable"], false);
    assert_eq!(master_names(&listed(&mut s, &id)), ["Process", "Decision", "Link"]);
    assert_eq!(documents(&mut s).len(), 1, "only the drawing is left");
    assert_eq!(names_in_file(&path), ["Process", "Decision", "Link"], "the file was never written");
    // Edited again and closed.
    run(&mut s, "stencil.edit", json!({"stencil": id}));
    run(&mut s, "master.rename", json!({"stencil": id, "master": "Process", "name": "Task"}));
    let closed = run(&mut s, "stencil.close", json!({"id": id, "discard": true}));
    assert_eq!(closed["closed"], true);
    assert_eq!(documents(&mut s).len(), 1);
    let list = run(&mut s, "stencil.list", json!({}));
    assert!(list["stencils"].as_array().unwrap().iter().all(|stencil| stencil["id"] != id.as_str()), "{list}");
}

/// An edited stencil that is saved closes without `discard`, and a new stencil that has no file is closed by `stencil.close` and refused by `stencil.edit {on: false}`, which has no file to
/// go back to. Catches a stencil that cannot be closed once it is saved and an end of editing that loses a stencil that no file holds.
#[test]
fn a_saved_stencil_closes_and_a_stencil_with_no_file_is_not_put_away() {
    let (mut s, id, _dir, _path) = editing(&stencil_with_a_vendor_part(), "shapes.vssx");
    run(&mut s, "master.rename", json!({"stencil": id, "master": "Process", "name": "Task"}));
    run(&mut s, "stencil.save", json!({"stencil": id}));
    assert_eq!(run(&mut s, "stencil.close", json!({"id": id}))["closed"], true);
    let made = run(&mut s, "stencil.new", json!({}));
    let new = made["id"].as_str().unwrap();
    let words = refusal(&mut s, "stencil.edit", json!({"stencil": new, "on": false}));
    assert!(words.contains("stencil.close"), "{words}");
    assert_eq!(run(&mut s, "stencil.close", json!({"id": new}))["closed"], true);
}

/// The refusal of a new stencil with unsaved changes names `stencil.save_as`, which gives it a file, and not `stencil.save`, which refuses it. Catches words that send a
/// person to a command that fails, and an end of editing that offers a `discard` it then refuses.
#[test]
fn the_refusal_of_a_new_stencil_with_unsaved_changes_names_save_as() {
    let mut s = blank_session();
    let made = run(&mut s, "stencil.new", json!({}));
    let id = made["id"].as_str().unwrap();
    run(&mut s, "master.new", json!({"stencil": id}));
    let words = refusal(&mut s, "stencil.close", json!({"id": id}));
    assert!(words.contains("stencil.save_as") && words.contains("discard"), "{words}");
    let words = refusal(&mut s, "stencil.edit", json!({"stencil": id, "on": false}));
    assert!(words.contains("stencil.save_as") && words.contains("stencil.close"), "{words}");
    assert!(!words.contains("discard"), "a new stencil has no file to go back to: {words}");
    assert_eq!(run(&mut s, "stencil.close", json!({"id": id, "discard": true}))["closed"], true);
}

/// A Save As that cannot write leaves the stencil as it was: its title, its file and its unsaved mark, and a following Save writes the old file under the old title. Catches a
/// failed Save As that keeps the new name, which the next Save then writes into the old file.
#[cfg(unix)]
#[test]
fn a_save_as_that_fails_leaves_the_title_the_file_and_the_unsaved_mark() {
    let (mut s, id, dir, path) = editing(&stencil_with_a_vendor_part(), "shapes.vssx");
    let Some(locked) = Locked::new(&dir) else { return };
    let target = locked.path("New name.vssx");
    let original = std::fs::read(&path).unwrap();
    for renamed in [false, true] {
        if renamed {
            run(&mut s, "master.rename", json!({"stencil": id, "master": "Process", "name": "Task"}));
        }
        let (shown, held) = (listed(&mut s, &id), documents(&mut s));
        assert_eq!(shown["unsaved"], renamed, "{shown}");
        refusal(&mut s, "stencil.save_as", json!({"stencil": id, "path": target}));
        assert_eq!(listed(&mut s, &id), shown, "the listing is as it was");
        assert_eq!(documents(&mut s), held, "the title and the unsaved mark are as they were");
        assert_eq!(std::fs::read(&path).unwrap(), original, "the old file is as it was");
        assert!(!std::path::Path::new(&target).exists());
    }
    run(&mut s, "stencil.save", json!({"stencil": id}));
    assert_eq!(names_in_file(&path), ["Task", "Decision", "Link"]);
    let mut again = blank_session();
    assert_eq!(open(&mut again, &path)["name"], "shapes", "the file says the old title");
}

/// A Save As that the automation roots refuse changes nothing, with and without an unsaved change: the title that the save gives the stencil before it writes is put back, with
/// the listing and the unsaved mark. Catches a refused Save As that keeps the new name.
#[test]
fn a_save_as_that_the_roots_refuse_changes_nothing() {
    let (mut s, id, dir, path) = editing(&stencil_with_a_vendor_part(), "shapes.vssx");
    let (granted, elsewhere) = (dir.path(""), Dir::new());
    let granted = std::path::Path::new(&granted);
    let roots = AutomationRoots::new(&[granted], &[granted]).unwrap().unwrap();
    let target = elsewhere.path("New name.vssx");
    let original = std::fs::read(&path).unwrap();
    for renamed in [false, true] {
        if renamed {
            run(&mut s, "master.rename", json!({"stencil": id, "master": "Process", "name": "Task"}));
        }
        let (shown, held) = (listed(&mut s, &id), documents(&mut s));
        let answer = file_access::confine_automation(Some(&roots), || s.execute("stencil.save_as", &json!({"stencil": id, "path": target})));
        let error = answer.map_or_else(|e| e.to_string(), |done| format!("not refused: {done}"));
        assert!(error.contains("outside the folders granted for writing"), "{error}");
        assert_eq!(listed(&mut s, &id), shown, "the listing is as it was");
        assert_eq!(documents(&mut s), held, "the titles and the unsaved marks are as they were");
        assert_eq!(std::fs::read(&path).unwrap(), original, "the old file is as it was");
        assert!(!std::path::Path::new(&target).exists());
    }
}

/// A copy that cannot be written leaves no stencil open and no document, however often it fails, with no editable stencil and beside one. Catches a temporary editable stencil
/// left open, which would fill the limit of open stencils.
#[cfg(unix)]
#[test]
fn copies_that_fail_leave_no_stencil_open() {
    use diacraft_engine::stencil::MAX_OPEN_STENCILS;

    let dir = Dir::new();
    let Some(locked) = Locked::new(&dir) else { return };
    let target = locked.path("copy.vssx");
    let mut s = blank_session();
    for beside_an_editable_stencil in [false, true] {
        if beside_an_editable_stencil {
            run(&mut s, "stencil.new", json!({}));
        }
        let (stencils, held) = (run(&mut s, "stencil.list", json!({})), documents(&mut s));
        for _ in 0..=MAX_OPEN_STENCILS {
            refusal(&mut s, "stencil.save_as", json!({"stencil": "basic", "path": target}));
        }
        assert_eq!(run(&mut s, "stencil.list", json!({})), stencils, "no stencil is left open");
        assert_eq!(documents(&mut s), held, "no document is left open");
    }
    run(&mut s, "stencil.new", json!({}));
}

/// `stencil.edit {stencil: "basic"}` is refused in the words a master command gives for a stencil that comes with DiaCraft; `stencil.save_as {stencil: "basic", path}` writes a stencil of
/// Basic Shapes' masters, which opens as a stencil file that is read only, and Basic Shapes stays open. Catches a built-in stencil that can be edited, a copy that leaves masters out and a copy
/// that closes the original.
#[test]
fn a_stencil_that_comes_with_diacraft_is_copied_and_never_edited() {
    let dir = Dir::new();
    let mut s = blank_session();
    let words = refusal(&mut s, "stencil.edit", json!({"stencil": "basic"}));
    assert!(words.contains("comes with DiaCraft and cannot be changed: Save As makes a copy you can edit"), "{words}");
    let basic = listed(&mut s, "basic");
    let wanted = master_names(&basic);
    assert!(!wanted.is_empty());
    let path = dir.path("Copy of Basic.vssx");
    let copied = run(&mut s, "stencil.save_as", json!({"stencil": "basic", "path": path}));
    assert_eq!(copied["copy_of"], "basic");
    assert_eq!(copied["masters"].as_u64(), Some(wanted.len() as u64));
    assert_eq!(copied["left_out"].as_u64(), Some(0));
    let opened = copied["stencil"]["id"].as_str().unwrap();
    let mut found = master_names(&listed(&mut s, opened));
    let mut wanted_sorted = wanted.clone();
    found.sort();
    wanted_sorted.sort();
    assert_eq!(found, wanted_sorted, "the copy holds the masters of Basic Shapes");
    assert_eq!(listed(&mut s, opened).get("editable"), None, "a stencil file that is opened is read only until it is edited");
    assert_eq!(listed(&mut s, "basic")["name"], basic["name"], "Basic Shapes stays open");
    let ids: Vec<String> = documents(&mut s).into_iter().map(|(id, _, _)| id).collect();
    assert_eq!(ids, ["drawing"], "the copy leaves no document behind");
    let mut in_file = names_in_file(&path);
    in_file.sort();
    assert_eq!(in_file, wanted_sorted, "so does the file");
    // The copy took none of the titles that a new stencil is given.
    assert_eq!(run(&mut s, "stencil.new", json!({}))["name"], "Stencil1");
    // A stencil that is open to read only is not edited by the master commands, and says how to.
    let words = refusal(&mut s, "master.rename", json!({"stencil": opened, "master": wanted[0], "name": "Other"}));
    assert!(words.contains("is not open for editing"), "{words}");
}

/// After `master.rename` in an editable stencil, `stencil.list` and `shape.drop {stencil, master: newname}` see it at once, and `document.run {document: "stencil:<id>", command:
/// "edit.undo"}` gives the old name back to both. Catches a listing that is made again only by a save, a drop that finds the old name and an undo that leaves the listing as it was.
#[test]
fn a_rename_is_listed_and_dropped_by_its_new_name_at_once_and_undo_gives_the_old_one_back() {
    let (mut s, id, _dir, _path) = editing(&stencil_with_a_vendor_part(), "shapes.vssx");
    run(&mut s, "master.rename", json!({"stencil": id, "master": "Process", "name": "Task"}));
    assert_eq!(master_names(&listed(&mut s, &id)), ["Task", "Decision", "Link"]);
    let dropped = run(&mut s, "shape.drop", json!({"stencil": id, "master": "Task", "page": 1, "x": 4.0, "y": 4.0}));
    assert!(crate::draw::shapes::edit::id_of(&dropped) > 0, "{dropped}");
    let words = refusal(&mut s, "shape.drop", json!({"stencil": id, "master": "Process", "page": 1, "x": 4.0, "y": 4.0}));
    assert!(words.contains("no master `Process`"), "{words}");
    let undone = run(&mut s, "document.run", json!({"document": format!("stencil:{id}"), "command": "edit.undo"}));
    assert_eq!(undone["document"], format!("stencil:{id}"));
    assert_eq!(master_names(&listed(&mut s, &id)), ["Process", "Decision", "Link"]);
    run(&mut s, "shape.drop", json!({"stencil": id, "master": "Process", "page": 1, "x": 5.0, "y": 5.0}));
    let words = refusal(&mut s, "shape.drop", json!({"stencil": id, "master": "Task", "page": 1, "x": 4.0, "y": 4.0}));
    assert!(words.contains("no master `Task`"), "{words}");
    // Redone, the new name is back.
    run(&mut s, "document.run", json!({"document": format!("stencil:{id}"), "command": "edit.redo"}));
    assert_eq!(master_names(&listed(&mut s, &id)), ["Task", "Decision", "Link"]);
}

/// A rename in a stencil changes nothing of the drawing and is no step of its history. Catches a master command that runs in the drawing whatever stencil it names.
#[test]
fn a_master_command_in_a_stencil_leaves_the_drawing_and_its_history_alone() {
    let (mut s, id, _dir, _path) = editing(&stencil_with_a_vendor_part(), "shapes.vssx");
    let before = crate::snapshot(&s);
    run(&mut s, "master.rename", json!({"stencil": id, "master": "Process", "name": "Task"}));
    run(&mut s, "master.delete", json!({"stencil": id, "masters": ["Link"]}));
    let after = crate::snapshot(&s);
    assert_eq!((after.document, after.undo_steps, after.next_undo), (before.document, before.undo_steps, before.next_undo));
}

/// An editable stencil and its unsaved changes survive `file.new` of the drawing. Catches a new drawing that closes the stencils a person is editing and loses their work.
#[test]
fn an_editable_stencil_and_its_unsaved_changes_survive_a_new_drawing() {
    let (mut s, id, _dir, _path) = editing(&stencil_with_a_vendor_part(), "shapes.vssx");
    run(&mut s, "master.rename", json!({"stencil": id, "master": "Process", "name": "Task"}));
    run(&mut s, "file.new", json!({}));
    let docs = documents(&mut s);
    assert_eq!(docs.iter().find(|(doc, _, _)| *doc == format!("stencil:{id}")).map(|d| d.2), Some(true), "{docs:?}");
    let shown = listed(&mut s, &id);
    assert_eq!(master_names(&shown), ["Task", "Decision", "Link"]);
    assert_eq!((shown["editable"].as_bool(), shown["unsaved"].as_bool()), (Some(true), Some(true)));
    run(&mut s, "stencil.save", json!({"stencil": id}));
}

// ------------------------------------------------------------------------------------------------------------------------------------ the rest

/// `stencil.edit` of a stencil that is edited already answers it, and the Document Stencil, an unknown id and a file that went are refused in words. Catches an edit that reads the file twice
/// and a refusal that changes something.
#[test]
fn edit_stencil_answers_an_edited_stencil_and_refuses_what_it_cannot_edit() {
    let (mut s, id, dir, path) = editing(&stencil_with_a_vendor_part(), "shapes.vssx");
    run(&mut s, "master.rename", json!({"stencil": id, "master": "Process", "name": "Task"}));
    let again = run(&mut s, "stencil.edit", json!({"stencil": id}));
    assert_eq!(again["already_editable"], true);
    assert_eq!(master_names(&listed(&mut s, &id)), ["Task", "Decision", "Link"], "the changes are kept");
    let words = refusal(&mut s, "stencil.edit", json!({"stencil": "nowhere"}));
    assert!(words.contains("no stencil `nowhere` is open"), "{words}");
    let words = refusal(&mut s, "stencil.save", json!({"stencil": "document"}));
    assert!(words.contains("file.save"), "{words}");
    let words = refusal(&mut s, "stencil.save", json!({"stencil": "basic"}));
    assert!(words.contains("comes with DiaCraft"), "{words}");
    // A file that is another's: a stencil is not saved over the file another open stencil stands on.
    let other = dir.write("other.vssx", &stencil_with_a_vendor_part());
    let other_id = open(&mut s, &other)["id"].as_str().unwrap().to_owned();
    let words = refusal(&mut s, "stencil.save_as", json!({"stencil": id, "path": other}));
    assert!(words.contains("is open from that file"), "{words}");
    assert_ne!(other_id, id);
    assert!(std::path::Path::new(&path).is_file());
}

/// A stencil file that was opened to be edited and changed on the disk meanwhile is saved only with `force`, as a drawing is. Catches a stencil that writes over a file something else changed.
#[test]
fn a_stencil_is_not_saved_over_a_file_that_changed_on_the_disk_unless_forced() {
    let (mut s, id, _dir, path) = editing(&stencil_with_a_vendor_part(), "shapes.vssx");
    run(&mut s, "master.rename", json!({"stencil": id, "master": "Process", "name": "Task"}));
    let mut changed = stencil_with_a_vendor_part();
    changed.extend_from_slice(b"      ");
    std::fs::write(&path, &changed).unwrap();
    let words = refusal(&mut s, "stencil.save", json!({"stencil": id}));
    assert!(words.contains("changed") || words.contains("force"), "{words}");
    run(&mut s, "stencil.save", json!({"stencil": id, "force": true}));
    assert_eq!(names_in_file(&path), ["Task", "Decision", "Link"]);
}

/// `stencil.save_as` of a stencil that is not edited writes a copy that opens read only after the original's title (the command's words), whichever type a stencil is saved as. Catches a
/// `.diacraft-stencil` copy listed by its file's name where a `.vssx` copy is listed by the title.
#[test]
fn a_copy_saved_as_a_native_stencil_opens_after_the_originals_title_as_a_vsdx_copy_does() {
    let dir = Dir::new();
    let mut s = blank_session();
    let title = listed(&mut s, "basic")["name"].as_str().unwrap().to_owned();
    for name in ["Copy.vssx", "Copy.diacraft-stencil"] {
        let copied = run(&mut s, "stencil.save_as", json!({"stencil": "basic", "path": dir.path(name)}));
        assert_eq!(copied["stencil"]["name"], title.as_str(), "{name}: {copied}");
    }
}

/// Quick Shapes of a stencil file are kept by the file's name and place. After `stencil.save_as` the stencil stands on the new file, so the Quick Shapes set then are the new
/// file's, and the stencil opened again from that file shows them. Catches a Save As that keeps the old file's name in what the Quick Shapes are kept by.
#[test]
fn quick_shapes_set_after_save_as_are_the_new_files_when_it_is_opened_again() {
    let (mut s, id, dir, _) = editing(&stencil_with_a_vendor_part(), "Old.vssx");
    let new = dir.path("New.vssx");
    run(&mut s, "stencil.save_as", json!({"stencil": id, "path": new}));
    let first = master_names(&listed(&mut s, &id))[0].clone();
    run(&mut s, "stencil.add_quick", json!({"stencil": id, "master": first}));
    run(&mut s, "stencil.close", json!({"id": id}));
    let again = open(&mut s, &new)["id"].as_str().unwrap().to_owned();
    let quick = run(&mut s, "stencil.quick", json!({"stencil": again}));
    assert_eq!(quick["stencils"][0]["customized"], true, "{quick}");
}

/// Save As names the stencil after its file and is no undo step, so an undo of an edit made before it takes the edit back and leaves the name. Catches an undo that brings back
/// the title the stencil had before Save As: the next save then lists the stencil by it, and writes it into a `.diacraft-stencil`.
#[test]
fn an_undo_after_save_as_leaves_the_stencil_the_name_of_its_file() {
    let dir = Dir::new();
    for file in ["Renamed.vssx", "Renamed.diacraft-stencil"] {
        let mut s = blank_session();
        let id = run(&mut s, "stencil.new", json!({"units": "us"}))["id"].as_str().unwrap().to_owned();
        let document = format!("stencil:{id}");
        run(&mut s, "master.new", json!({"stencil": id, "name": "Kept"}));
        run(&mut s, "master.new", json!({"stencil": id, "name": "Taken back"}));
        run(&mut s, "stencil.save_as", json!({"stencil": id, "path": dir.path(file)}));
        let title = |s: &mut Session| documents(s).into_iter().find(|(doc, _, _)| *doc == document).map(|d| d.1);
        assert_eq!(title(&mut s).as_deref(), Some("Renamed"), "{file}");
        run(&mut s, "document.run", json!({"document": document, "command": "edit.undo"}));
        assert_eq!(master_names(&listed(&mut s, &id)), ["Kept"], "{file}: the undo takes the second master back");
        run(&mut s, "stencil.save", json!({"stencil": id}));
        assert_eq!(title(&mut s).as_deref(), Some("Renamed"), "{file}: the stencil saved after the undo has the name of its file");
    }
}

/// The name Save As gives is carried across undo for that write only: a title set as an edit, after it, is a step like any other, and its undo gives the name of the file back and its redo
/// the title set. Catches a title that no undo can take back.
#[test]
fn a_title_set_after_save_as_is_an_edit_that_undo_takes_back() {
    let dir = Dir::new();
    let mut s = blank_session();
    let id = run(&mut s, "stencil.new", json!({"units": "us"}))["id"].as_str().unwrap().to_owned();
    let document = format!("stencil:{id}");
    run(&mut s, "master.new", json!({"stencil": id, "name": "Kept"}));
    run(&mut s, "stencil.save_as", json!({"stencil": id, "path": dir.path("Renamed.diacraft-stencil")}));
    run(&mut s, "document.run", json!({"document": document, "command": "document.set_properties", "params": {"title": "Mine"}}));
    for (command, title) in [("edit.undo", "Renamed"), ("edit.redo", "Mine")] {
        run(&mut s, "document.run", json!({"document": document, "command": command}));
        run(&mut s, "stencil.save", json!({"stencil": id}));
        let shown = documents(&mut s).into_iter().find(|(doc, _, _)| *doc == document).map(|d| d.1);
        assert_eq!(shown.as_deref(), Some(title), "after {command}");
    }
}
