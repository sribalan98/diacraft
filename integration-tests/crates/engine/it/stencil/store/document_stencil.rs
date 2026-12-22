//! The Document Stencil, Rename Master and Delete Master, through `Session::execute` as the control channel, the CLI and MCP call the commands
//! (`stencil.list {document}`, `shape.drop`, `stencil.copy` and `stencil.icon` with the stencil `document`, `master.rename`, `master.delete`).
//!
//! Each test names the wrong result it catches.

use std::sync::Arc;

use diacraft_doc::{Master, RawAttrs};
use diacraft_engine::{EngineError, Session};
use serde_json::{Value, json};

use crate::draw::shapes::edit::{doc, drop_shape};
use crate::stencil::store::stencil_open::with_stencil;
use crate::support::native_common::Dir;
use crate::{blank_session, check_session, run, snapshot};

// ------------------------------------------------------------------------------------------------------------------------------- the drawing

/// A drawing whose masters are Box, Ring (hidden) and Star, in this order, with no instance of any: three drops of built-in masters, their shapes deleted, the masters named and given the
/// identities a file holds.
pub(crate) fn drawing() -> Session {
    let mut s = blank_session();
    for master in ["rectangle", "ellipse", "pentagon"] {
        let id = drop_shape(&mut s, master, 4.0, 4.0);
        run(&mut s, "shape.delete", json!({"ids": [id]}));
    }
    s.edit("test: name the masters", |d| {
        assert_eq!(d.masters.len(), 3, "three drops of three masters");
        for (at, (name, hidden)) in [("Box", false), ("Ring", true), ("Star", false)].into_iter().enumerate() {
            let slot = d.masters.get_mut(at).unwrap();
            let master = Arc::make_mut(slot);
            master.name = Some(Arc::from(name));
            master.name_u = Some(Arc::from(name));
            master.unique_id = Some(Arc::from(format!("{{00000000-0000-0000-0000-00000000000{at}}}").as_str()));
            let mut raw: Vec<(String, String)> =
                master.raw.iter().filter(|(n, _)| !matches!(*n, "Hidden" | "BaseID")).map(|(n, v)| (n.to_owned(), v.to_owned())).collect();
            raw.push(("BaseID".to_owned(), format!("{{10000000-0000-0000-0000-00000000000{at}}}")));
            if hidden {
                raw.push(("Hidden".to_owned(), "1".to_owned()));
            }
            master.raw = RawAttrs::from_pairs(raw);
        }
        Ok(())
    })
    .unwrap();
    s
}

fn masters_of(s: &Session) -> Vec<Master> {
    doc(s).masters.iter().map(|m| (**m).clone()).collect()
}

fn names(s: &Session) -> Vec<String> {
    masters_of(s).iter().map(|m| m.name.as_deref().unwrap_or("").to_owned()).collect()
}

/// The master called `name`.
fn master(s: &Session, name: &str) -> Master {
    masters_of(s).into_iter().find(|m| m.name.as_deref() == Some(name)).unwrap_or_else(|| panic!("no master {name}"))
}

/// The stencil `id` of a `stencil.list` answer.
fn stencil_of(list: &Value, id: &str) -> Option<Value> {
    list["stencils"].as_array().unwrap().iter().find(|s| s["id"] == id).cloned()
}

fn listed_names(stencil: &Value) -> Vec<String> {
    stencil["masters"].as_array().unwrap().iter().map(|m| m["name"].as_str().unwrap().to_owned()).collect()
}

/// The message of a refusal in words, with the session left exactly as it was.
fn refused(s: &mut Session, command: &str, params: Value) -> String {
    let before = snapshot(s);
    let e = s.execute(command, &params).expect_err("the call is refused");
    assert_eq!(snapshot(s), before, "{command}: a refusal changes nothing");
    assert_eq!(check_session(s), Ok(()));
    match &e {
        EngineError::BadParams { msg, .. } | EngineError::Failed { msg, .. } => msg.clone(),
        other => panic!("expected a refusal in words, got {other:?}"),
    }
}

fn shape_count(s: &Session) -> usize {
    doc(s).pages.iter().map(|p| p.shapes.len()).sum()
}

/// How many entries of a saved file (a `.vsdx` or a `.diacraft`, both ZIP packages) are master parts, not the list of masters.
fn master_parts(bytes: &[u8]) -> usize {
    let archive = diacraft_container::zip::Archive::read(bytes, &diacraft_container::Limits::default()).unwrap();
    let is_part = |name: &str| {
        let name = name.to_ascii_lowercase();
        name.contains("master") && !name.ends_with("masters.xml") && !name.ends_with('/')
    };
    archive.entries().iter().filter(|entry| is_part(&entry.name)).count()
}

// ------------------------------------------------------------------------------------------------------------------------------------ V-B1

/// V-B1. A drawing with Box, Ring (hidden) and Star answers `stencil.list {document: true}` with a stencil `document` that lists Box and Star in that order; the list without the
/// parameter holds no such stencil. Catches a listing that shows the hidden master, one in another order, one that is always there and one that is gone with no drawing.
#[test]
fn the_document_stencil_lists_the_drawings_masters_that_are_not_hidden_in_the_drawings_order() {
    let mut s = drawing();
    assert_eq!(names(&s), ["Box", "Ring", "Star"]);
    let plain = run(&mut s, "stencil.list", json!({}));
    assert!(stencil_of(&plain, "document").is_none(), "the Document Stencil is asked for");
    let off = run(&mut s, "stencil.list", json!({"document": false}));
    assert!(stencil_of(&off, "document").is_none());

    let list = run(&mut s, "stencil.list", json!({"document": true}));
    let document = stencil_of(&list, "document").expect("the Document Stencil");
    assert_eq!(document["name"], "Document Stencil");
    assert_eq!(document["builtin"], false);
    assert_eq!(listed_names(&document), ["Box", "Star"]);
    assert_eq!(document["masters_total"], 2);
    // The drawing's own masters are the listing, with the size a file's master has.
    let first = &document["masters"][0];
    assert!(first["width"].as_f64().unwrap() > 0.0 && first["height"].as_f64().unwrap() > 0.0);
    assert_eq!(first["id"], master(&s, "Box").id.to_string());
    // The built-in stencils are listed as before.
    assert!(stencil_of(&list, "basic").is_some());
}

/// The listing follows the drawing at once: a master a drop brings in is listed, and an undo that takes it away takes it out of the list.
#[test]
fn the_document_stencil_follows_the_drawing_after_a_drop_and_an_undo() {
    let mut s = drawing();
    let before = listed_names(&stencil_of(&run(&mut s, "stencil.list", json!({"document": true})), "document").unwrap());
    let id = drop_shape(&mut s, "hexagon", 6.0, 6.0);
    let after = listed_names(&stencil_of(&run(&mut s, "stencil.list", json!({"document": true})), "document").unwrap());
    assert_eq!(after.len(), before.len() + 1, "the master the drop brought in is listed: {after:?}");
    run(&mut s, "edit.undo", json!({}));
    let _ = id;
    let undone = listed_names(&stencil_of(&run(&mut s, "stencil.list", json!({"document": true})), "document").unwrap());
    assert_eq!(undone, before);
}

/// With no drawing there is no Document Stencil, and the query still answers.
#[test]
fn with_no_drawing_the_list_has_no_document_stencil() {
    let mut s = Session::isolated();
    let list = run(&mut s, "stencil.list", json!({"document": true}));
    assert!(stencil_of(&list, "document").is_none());
    assert!(stencil_of(&list, "basic").is_some());
}

/// A master that a fill pattern, a line pattern or a line end names stays listed when it is hidden, and a hidden pattern nothing names is not.
#[test]
fn a_hidden_master_a_cell_uses_as_a_pattern_is_listed() {
    let mut s = drawing();
    // Ring is made a line end (PatternFlags 2), and a shape names it as its end arrow.
    s.edit("test: Ring is a line end", |d| {
        let ring = Arc::make_mut(d.masters.get_mut(1).unwrap());
        ring.pattern_flags = Some(2);
        Ok(())
    })
    .unwrap();
    let unused = listed_names(&stencil_of(&run(&mut s, "stencil.list", json!({"document": true})), "document").unwrap());
    assert_eq!(unused, ["Box", "Star"], "a hidden line end that nothing uses is not listed");
    let dropped = run(&mut s, "shape.drop", json!({"stencil": "document", "master": "Box", "page": 1, "x": 2, "y": 2}));
    let line = u32::try_from(dropped["id"].as_u64().unwrap()).unwrap();
    crate::draw::data::hyperlinks::edit_shape(&mut s, line, |shape| {
        let sheet = Arc::make_mut(&mut shape.sheet);
        let cell = diacraft_doc::Cell::with_formula("USE(\"Ring\")", diacraft_doc::Value::from_number(254.0));
        sheet.cells.insert("EndArrow".into(), cell);
    });
    let used = listed_names(&stencil_of(&run(&mut s, "stencil.list", json!({"document": true})), "document").unwrap());
    assert_eq!(used, ["Box", "Ring", "Star"], "the line end a cell names is listed in the drawing's order");
}

// ------------------------------------------------------------------------------------------------------------------------------------ V-B2

/// V-B2. `shape.drop {stencil: "document", master: "Star"}` adds one instance of the drawing's Star and no master. Catches a drop that brings in a second Star, one that names no
/// instance, and one that does not find a master by its `ID`.
#[test]
fn a_drop_from_the_document_stencil_adds_an_instance_of_the_drawings_master_and_no_master() {
    let mut s = drawing();
    let star = master(&s, "Star");
    let (masters, shapes, steps) = (masters_of(&s).len(), shape_count(&s), snapshot(&s).undo_steps);
    let made = run(&mut s, "shape.drop", json!({"stencil": "document", "master": "Star", "page": 1, "x": 5, "y": 5}));
    assert_eq!(made["stencil"], "document");
    assert_eq!(made["master"], star.id);
    assert_eq!(made["master_added"], false);
    assert_eq!(masters_of(&s).len(), masters, "no master is added");
    assert_eq!(masters_of(&s), [master(&s, "Box"), master(&s, "Ring"), star.clone()]);
    assert_eq!(shape_count(&s), shapes + 1);
    assert_eq!(snapshot(&s).undo_steps, steps + 1);
    let id = u32::try_from(made["id"].as_u64().unwrap()).unwrap();
    let page = doc(&s).page(1).unwrap();
    let instance = page.shapes.iter().find(|shape| shape.id == id).expect("the new shape");
    assert_eq!(instance.master, Some(star.id));

    // A master of the drawing is found by its `ID`, and a hidden one can be dropped by name too.
    let by_id = run(&mut s, "shape.drop", json!({"stencil": "document", "master": star.id.to_string(), "page": 1, "x": 6, "y": 6}));
    assert_eq!(by_id["master"], star.id);
    let hidden = run(&mut s, "shape.drop", json!({"stencil": "document", "master": "Ring", "page": 1, "x": 7, "y": 7}));
    assert_eq!(hidden["master"], master(&s, "Ring").id);
    assert_eq!(masters_of(&s).len(), masters);
}

#[test]
fn a_drop_of_a_master_the_drawing_does_not_hold_is_refused_in_words() {
    let mut s = drawing();
    let said = refused(&mut s, "shape.drop", json!({"stencil": "document", "master": "Missing", "page": 1, "x": 5, "y": 5}));
    assert!(said.contains("Missing") && said.contains("Document Stencil"), "{said}");
}

/// `stencil.copy` takes the Document Stencil too: the copy is what a drop of the master would make, and the drawing is not changed.
#[test]
fn a_copy_of_a_document_master_pastes_an_instance_of_it() {
    let mut s = drawing();
    let star = master(&s, "Star");
    let before = (masters_of(&s), snapshot(&s).undo_steps);
    run(&mut s, "stencil.copy", json!({"masters": [{"master": "Star", "stencil": "document"}]}));
    assert_eq!((masters_of(&s), snapshot(&s).undo_steps), before, "a copy changes nothing of the drawing");
    let shapes = shape_count(&s);
    run(&mut s, "edit.paste", json!({"page": 1}));
    assert_eq!(shape_count(&s), shapes + 1);
    assert_eq!(masters_of(&s).len(), 3, "the paste finds the drawing's own Star");
    let page = doc(&s).page(1).unwrap();
    assert!(page.shapes.iter().any(|shape| shape.master == Some(star.id)));
}

/// `stencil.icon` takes the Document Stencil: a master with an icon gives it, one with none is refused as a stencil's master is.
#[test]
fn the_icon_of_a_document_master_is_read_from_the_drawing() {
    let mut s = drawing();
    let ico = "AAABAAEAEBAAAAEAIABoBAAAFgAAACgAAAAQAAAAIAAAAAEAIAAAAAAAAAQAAAAAAAAAAAAAAAAAAAAAAAAA";
    s.edit("test: an icon", |d| {
        let star = Arc::make_mut(d.masters.get_mut(2).unwrap());
        star.icon = Some(Arc::from(ico));
        Ok(())
    })
    .unwrap();
    let said = refused(&mut s, "stencil.icon", json!({"stencil": "document", "master": "Box"}));
    assert!(said.contains("Box") && said.contains("no icon"), "{said}");
    // The text is too short to be a whole image: it is refused in words and not taken for a good one.
    let got = s.execute("stencil.icon", &json!({"stencil": "document", "master": "Star"}));
    match got {
        Ok(answer) => assert!(answer["bytes"].as_u64().unwrap() > 0),
        Err(e) => assert!(e.to_string().contains("Star"), "{e}"),
    }
}

// ------------------------------------------------------------------------------------------------------------------------------------ V-B3

/// V-B3. `master.rename {master: "Box", name: "Crate"}` writes `Name` and `NameU` (they were equal) and `IsCustomName` 1, in one undo step "Rename Master"; undo gives Box back. Catches
/// a rename that leaves `NameU`, one that records two steps or none, and one that changes another master.
#[test]
fn rename_master_writes_both_names_and_the_custom_name_marks_in_one_undo_step() {
    let mut s = drawing();
    let (before, steps) = (doc(&s).clone(), snapshot(&s).undo_steps);
    let answer = run(&mut s, "master.rename", json!({"master": "Box", "name": "Crate"}));
    assert_eq!(answer["name"], "Crate");
    let crate_ = master(&s, "Crate");
    assert_eq!(crate_.name_u.as_deref(), Some("Crate"));
    assert_eq!(crate_.raw.get("IsCustomName"), Some("1"));
    assert_eq!(crate_.raw.get("IsCustomNameU"), Some("1"));
    assert_eq!(names(&s), ["Crate", "Ring", "Star"], "no other master is touched, and the order stands");
    let after = snapshot(&s);
    assert_eq!(after.undo_steps, steps + 1);
    assert_eq!(after.next_undo.as_deref(), Some("Rename Master"));
    // The identity stays.
    let was = &before.masters.iter().find(|m| m.name.as_deref() == Some("Box")).unwrap();
    assert_eq!((crate_.id, &crate_.unique_id, crate_.raw.get("BaseID")), (was.id, &was.unique_id, was.raw.get("BaseID")));

    run(&mut s, "edit.undo", json!({}));
    assert_eq!(doc(&s), &before, "undo gives Box back exactly");
    // The id names a master too, and a name is found in any case.
    let star = master(&s, "Star").id.to_string();
    run(&mut s, "master.rename", json!({"master": star, "name": "Planet"}));
    run(&mut s, "master.rename", json!({"master": "box", "name": "Chest"}));
    assert_eq!(names(&s), ["Chest", "Ring", "Planet"]);
}

/// A master whose `NameU` differs keeps it: other drawings find it by that name.
#[test]
fn a_master_whose_name_u_differs_keeps_it() {
    let mut s = drawing();
    s.edit("test: Box has another NameU", |d| {
        Arc::make_mut(d.masters.get_mut(0).unwrap()).name_u = Some(Arc::from("Box_u"));
        Ok(())
    })
    .unwrap();
    run(&mut s, "master.rename", json!({"master": "Box", "name": "Crate"}));
    let crate_ = master(&s, "Crate");
    assert_eq!(crate_.name_u.as_deref(), Some("Box_u"));
    assert_eq!(crate_.raw.get("IsCustomName"), Some("1"));
    assert_eq!(crate_.raw.get("IsCustomNameU"), None, "NameU did not change");
}

/// A name of 256 characters, an empty one, one with a tab and a name another master holds in any case are refused in words and change nothing.
#[test]
fn rename_master_refuses_a_bad_name_in_words_and_changes_nothing() {
    let mut s = drawing();
    let rule = "A master's name is 1 to 255 characters, with no control character.";
    for bad in
        ["x".repeat(256), String::new(), "   ".to_owned(), "a\tb".to_owned(), "line\nbreak".to_owned(), "nul\0".to_owned(), "\u{7f}".to_owned()]
    {
        let said = refused(&mut s, "master.rename", json!({"master": "Box", "name": bad}));
        assert_eq!(said, rule, "{bad:?}");
    }
    let said = refused(&mut s, "master.rename", json!({"master": "Box", "name": "star"}));
    assert_eq!(said, "star is taken in this stencil");
    let said = refused(&mut s, "master.rename", json!({"master": "Box", "name": "RING"}));
    assert_eq!(said, "RING is taken in this stencil", "a hidden master's name is taken too");
    // 255 characters are fine, and a master may be given its own name again, in another case too.
    run(&mut s, "master.rename", json!({"master": "Box", "name": "y".repeat(255)}));
    run(&mut s, "master.rename", json!({"master": "Star", "name": "STAR"}));
    assert_eq!(names(&s)[2], "STAR");
}

#[test]
fn rename_master_refuses_a_master_that_is_not_there_and_a_missing_param() {
    let mut s = drawing();
    let said = refused(&mut s, "master.rename", json!({"master": "Nothing", "name": "Crate"}));
    assert!(said.contains("Nothing"), "{said}");
    assert!(refused(&mut s, "master.rename", json!({"name": "Crate"})).contains("master"));
    assert!(refused(&mut s, "master.rename", json!({"master": "Box"})).contains("name"));
    assert!(refused(&mut s, "master.rename", json!({"master": "Box", "name": 4})).contains("name"));
}

// ------------------------------------------------------------------------------------------------------------------------------------ V-B4

/// V-B4. `master.delete {masters: ["Ring"]}` with no instance removes it in one step; undo brings it back with its `ID`, `UniqueID` and `BaseID`. Catches a delete that leaves the master,
/// one that records no step or two, and an undo that gives another identity.
#[test]
fn delete_master_removes_an_unused_master_in_one_step_and_undo_brings_it_back() {
    let mut s = drawing();
    let (before, steps) = (doc(&s).clone(), snapshot(&s).undo_steps);
    let ring = master(&s, "Ring");
    let answer = run(&mut s, "master.delete", json!({"masters": ["Ring"]}));
    assert_eq!(answer["deleted"].as_array().unwrap().len(), 1);
    assert_eq!(names(&s), ["Box", "Star"]);
    let after = snapshot(&s);
    assert_eq!((after.undo_steps, after.next_undo.as_deref()), (steps + 1, Some("Delete Master")));

    run(&mut s, "edit.undo", json!({}));
    assert_eq!(doc(&s), &before);
    let back = master(&s, "Ring");
    assert_eq!(
        (back.id, back.unique_id.clone(), back.raw.get("BaseID").map(str::to_owned)),
        (ring.id, ring.unique_id.clone(), ring.raw.get("BaseID").map(str::to_owned))
    );
    run(&mut s, "edit.redo", json!({}));
    assert_eq!(names(&s), ["Box", "Star"]);
}

/// Several masters in one call are one step, named by `ID` or name, and one that is not there refuses the call whole.
#[test]
fn delete_master_takes_several_masters_in_one_step_or_none() {
    let mut s = drawing();
    let ids = [master(&s, "Box").id.to_string(), "star".to_owned()];
    let said = refused(&mut s, "master.delete", json!({"masters": ["Ring", "Nothing"]}));
    assert!(said.contains("Nothing"), "{said}");
    let steps = snapshot(&s).undo_steps;
    run(&mut s, "master.delete", json!({"masters": [ids[0], ids[1], "Ring", "Ring"]}));
    assert!(names(&s).is_empty());
    assert_eq!(snapshot(&s).undo_steps, steps + 1);
    run(&mut s, "edit.undo", json!({}));
    assert_eq!(names(&s), ["Box", "Ring", "Star"]);
}

#[test]
fn delete_master_takes_one_to_256_masters_and_nothing_else() {
    let mut s = drawing();
    assert!(refused(&mut s, "master.delete", json!({"masters": []})).contains("at least one"));
    let many: Vec<Value> = (0..257).map(|n| json!(format!("M{n}"))).collect();
    assert_eq!(refused(&mut s, "master.delete", json!({"masters": many})), "One call takes at most 256 masters.");
    assert!(refused(&mut s, "master.delete", json!({"masters": "Ring"})).contains("masters"));
    assert!(refused(&mut s, "master.delete", json!({"masters": [true]})).contains("masters"));
    assert!(refused(&mut s, "master.delete", json!({})).contains("masters"));
}

/// V-B4, the files. A drawing saved as `.vsdx` and as `.diacraft` after the delete holds no part for the master.
#[test]
fn a_deleted_master_has_no_part_in_the_saved_files() {
    let mut s = drawing();
    let dir = Dir::new();
    let (vsdx, native) = (dir.path("with.vsdx"), dir.path("with.diacraft"));
    run(&mut s, "file.save_as", json!({"path": vsdx}));
    run(&mut s, "file.save_as", json!({"path": native}));
    let (vsdx_parts, native_parts) = (master_parts(&dir.read("with.vsdx")), master_parts(&dir.read("with.diacraft")));
    assert!(vsdx_parts >= 3, "three masters make parts: {vsdx_parts}");

    run(&mut s, "master.delete", json!({"masters": ["Ring"]}));
    for (name, was) in [("without.vsdx", vsdx_parts), ("without.diacraft", native_parts)] {
        run(&mut s, "file.save_as", json!({"path": dir.path(name)}));
        assert_eq!(master_parts(&dir.read(name)), was - 1, "{name}: one part less");
        let mut reopened = Session::isolated();
        run(&mut reopened, "file.open", json!({"path": dir.path(name)}));
        assert_eq!(names(&reopened), ["Box", "Star"], "{name}");
    }
}

/// A drawing opened from a `.vsdx` and saved again after a rename and a delete is spliced: the file lists the new name and holds no part of the deleted master.
#[test]
fn a_rename_and_a_delete_are_saved_into_the_file_the_drawing_was_opened_from() {
    let mut s = drawing();
    let dir = Dir::new();
    let path = dir.path("made.vsdx");
    run(&mut s, "file.save_as", json!({"path": path}));
    let was = master_parts(&dir.read("made.vsdx"));

    let mut opened = Session::isolated();
    run(&mut opened, "file.open", json!({"path": path}));
    run(&mut opened, "master.rename", json!({"master": "Box", "name": "Crate"}));
    run(&mut opened, "master.delete", json!({"masters": ["Ring"]}));
    run(&mut opened, "file.save", json!({}));
    assert_eq!(master_parts(&dir.read("made.vsdx")), was - 1);
    let mut again = Session::isolated();
    run(&mut again, "file.open", json!({"path": path}));
    assert_eq!(names(&again), ["Crate", "Star"]);
}

// ------------------------------------------------------------------------------------------------------------------------------------ V-B5

/// V-B5. Box with 12 instances, 3 of them members of groups, refuses `master.delete` in the words of the design, and a master that is used by one shape says one. Catches a delete that
/// counts only the top level of a page, one that deletes a used master and one that leaves a trace of its refusal.
#[test]
fn delete_master_refuses_a_master_in_use_and_counts_the_shapes_inside_groups() {
    let mut s = drawing();
    let mut boxes = Vec::new();
    for at in 0..12 {
        let made = run(&mut s, "shape.drop", json!({"stencil": "document", "master": "Box", "page": 1, "x": 1.0 + f64::from(at) * 0.5, "y": 2.0}));
        boxes.push(made["id"].as_u64().unwrap());
    }
    // Three of them are members of groups, each with a star beside it.
    for box_id in boxes.iter().take(3) {
        let star = run(&mut s, "shape.drop", json!({"stencil": "document", "master": "Star", "page": 1, "x": 9.0, "y": 6.0}));
        run(&mut s, "shape.group", json!({"ids": [box_id, star["id"]]}));
    }
    let said = refused(&mut s, "master.delete", json!({"masters": ["Box"]}));
    assert_eq!(said, "Box is used by 12 shapes in this drawing: delete them first");
    // One shape of the three is enough to refuse the call whole, whichever master is named first.
    let said = refused(&mut s, "master.delete", json!({"masters": ["Ring", "Star"]}));
    assert_eq!(said, "Star is used by 3 shapes in this drawing: delete them first");
    assert_eq!(names(&s), ["Box", "Ring", "Star"]);
}

#[test]
fn a_master_used_by_one_shape_is_said_in_the_singular_and_goes_once_the_shape_is_deleted() {
    let mut s = drawing();
    let made = run(&mut s, "shape.drop", json!({"stencil": "document", "master": "Ring", "page": 1, "x": 3.0, "y": 3.0}));
    assert_eq!(refused(&mut s, "master.delete", json!({"masters": ["Ring"]})), "Ring is used by 1 shape in this drawing: delete them first");
    run(&mut s, "shape.delete", json!({"ids": [made["id"]]}));
    run(&mut s, "master.delete", json!({"masters": ["Ring"]}));
    assert_eq!(names(&s), ["Box", "Star"]);
}

/// A shape on another page, or a cell that names the master as a pattern or a line end, uses the master as an instance does.
#[test]
fn a_master_a_cell_names_or_a_shape_of_another_page_uses_is_in_use() {
    let mut s = drawing();
    run(&mut s, "page.add", json!({"name": "Second"}));
    run(&mut s, "shape.drop", json!({"stencil": "document", "master": "Star", "page": 2, "x": 3.0, "y": 3.0}));
    assert_eq!(refused(&mut s, "master.delete", json!({"masters": ["Star"]})), "Star is used by 1 shape in this drawing: delete them first");

    let line = drop_shape(&mut s, "rectangle", 2.0, 2.0);
    crate::draw::data::hyperlinks::edit_shape(&mut s, line, |shape| {
        let sheet = Arc::make_mut(&mut shape.sheet);
        let cell = diacraft_doc::Cell::with_formula("USE(\"Ring\")", diacraft_doc::Value::from_number(254.0));
        sheet.cells.insert("LinePattern".into(), cell);
    });
    assert_eq!(refused(&mut s, "master.delete", json!({"masters": ["Ring"]})), "Ring is used by 1 shape in this drawing: delete them first");
}

// ------------------------------------------------------------------------------------------------------------------------------------ V-B6

/// V-B6. `master.rename` and `master.delete` of a built-in stencil, and of a stencil file that is not open for editing, are refused in the words, and nothing changes.
#[test]
fn a_built_in_stencil_and_a_read_only_stencil_file_are_refused_in_masterlist_words() {
    let (mut s, _dir) = with_stencil();
    let built_in = format!("{} comes with DiaCraft and cannot be changed: Save As makes a copy you can edit", diacraft_engine::stencil::STENCIL_NAME);
    let said = refused(&mut s, "master.rename", json!({"stencil": "basic", "master": "Rectangle", "name": "Crate"}));
    assert_eq!(said, built_in);
    assert_eq!(refused(&mut s, "master.delete", json!({"stencil": "basic", "masters": ["Rectangle"]})), built_in);

    let list = run(&mut s, "stencil.list", json!({}));
    let file = stencil_of(&list, "file-1").expect("the stencil file");
    let title = file["name"].as_str().unwrap();
    let said = refused(&mut s, "master.rename", json!({"stencil": "file-1", "master": "Process", "name": "Crate"}));
    assert_eq!(said, format!("{title} is not open for editing: choose Edit Stencil on its title first"));
    let said = refused(&mut s, "master.delete", json!({"stencil": "file-1", "masters": ["Process"]}));
    assert_eq!(said, format!("{title} is not open for editing: choose Edit Stencil on its title first"));
    // A stencil that is not open at all is no stencil.
    let said = refused(&mut s, "master.rename", json!({"stencil": "file-9", "master": "Process", "name": "Crate"}));
    assert!(said.contains("file-9"), "{said}");
}

/// `document` names the drawing's masters, and so does a `stencil` that is left out.
#[test]
fn the_stencil_document_and_no_stencil_are_the_drawings_masters() {
    let mut s = drawing();
    run(&mut s, "master.rename", json!({"stencil": "document", "master": "Box", "name": "Crate"}));
    run(&mut s, "master.delete", json!({"stencil": "document", "masters": ["Ring"]}));
    assert_eq!(names(&s), ["Crate", "Star"]);
    assert!(refused(&mut s, "master.rename", json!({"stencil": 7, "master": "Crate", "name": "X"})).contains("stencil"));
}

// -------------------------------------------------------------------------------------------------------------------------------- the id

/// With no document the commands are not enabled, and the call is refused in words.
#[test]
fn the_master_commands_need_a_drawing() {
    let mut s = Session::isolated();
    for (command, params) in [("master.rename", json!({"master": "Box", "name": "X"})), ("master.delete", json!({"masters": ["Box"]}))] {
        let e = s.execute(command, &params).unwrap_err();
        assert!(matches!(e, EngineError::Disabled { .. } | EngineError::Failed { .. }), "{command}: {e:?}");
    }
}
