use std::sync::Arc;

use diacraft_doc::{Document, Master};
use serde_json::json;

use super::*;
use crate::session::{SideKind, SideSpec, State};
use crate::stencil::{ModelCost, OpenedStencil};

/// A session with a drawing and a stencil `file-1` that is open for editing and listed, holding one master called Box.
fn session_with_a_stencil() -> Session {
    let mut s = Session::isolated();
    s.execute("file.new", &json!({})).unwrap();
    let mut doc = Document::new_blank();
    doc.add_master(Master { id: 1, name: Some(Arc::from("Box")), name_u: Some(Arc::from("Box")), ..Master::default() }).unwrap();
    let doc = Arc::new(doc);
    let stencil = OpenedStencil::over("file-1".to_owned(), "Stencil1".to_owned(), None, 0, ModelCost::default(), Arc::clone(&doc));
    s.stencils_mut().try_add(stencil, None).unwrap();
    s.add_side("test", SideSpec { kind: SideKind::Stencil { id: "file-1".to_owned() }, title: "Stencil1".to_owned(), state: State::fresh(doc) })
        .unwrap();
    s
}

fn names(s: &Session) -> Vec<String> {
    s.stencils().get("file-1").unwrap().entries().iter().map(|e| e.name.clone()).collect()
}

#[test]
fn the_listing_follows_the_document_after_a_command_that_ran_in_it() {
    let mut s = session_with_a_stencil();
    assert_eq!(names(&s), ["Box"]);
    s.execute("master.rename", &json!({"stencil": "file-1", "master": "Box", "name": "Crate"})).unwrap();
    assert_eq!(names(&s), ["Crate"], "in_document makes the listing again");
    let id = DocId::Stencil("file-1".to_owned());
    s.in_document("test", &id, |s| s.execute("edit.undo", &json!({}))).unwrap();
    assert_eq!(names(&s), ["Box"], "an undo in the stencil does too");
}

#[test]
fn a_listing_that_is_of_the_document_already_is_not_made_again() {
    let mut s = session_with_a_stencil();
    s.relist_stencil("file-1");
    let first = Arc::clone(s.stencils().get("file-1").unwrap());
    s.relist_stencil("file-1");
    assert!(Arc::ptr_eq(&first, s.stencils().get("file-1").unwrap()), "no second listing for the same document");
}

#[test]
fn an_id_that_is_no_open_stencil_makes_nothing_and_does_not_panic() {
    let mut s = session_with_a_stencil();
    for id in ["", "nowhere", "drawing", "file-2", "../x"] {
        s.relist_stencil(id);
        s.refile_stencil(id);
    }
    assert_eq!(names(&s), ["Box"]);
}

#[test]
fn a_stencil_is_called_by_the_title_its_document_holds_after_it_is_filed() {
    let mut s = session_with_a_stencil();
    let id = DocId::Stencil("file-1".to_owned());
    s.in_document("test", &id, |s| {
        s.edit_view("test", |doc| {
            doc.title = Arc::from("Parts");
            Ok(((), true))
        })
    })
    .unwrap();
    s.refile_stencil("file-1");
    assert_eq!(s.stencils().get("file-1").unwrap().name(), "Parts");
    let titles: Vec<Option<String>> = s.document_entries().into_iter().filter(|e| e.id == id).map(|e| e.title).collect();
    assert_eq!(titles, [Some("Parts".to_owned())]);
}

#[test]
fn a_window_is_told_the_stencils_open_for_editing_and_which_have_unsaved_changes() {
    assert_eq!(Session::isolated().editable_stencils().count(), 0);
    let mut s = session_with_a_stencil();
    let told = |s: &Session| -> Vec<(String, String, bool, bool, bool)> {
        s.editable_stencils().map(|e| (e.id.to_owned(), e.title.to_owned(), e.unsaved, e.file.is_some(), e.in_my_shapes)).collect()
    };
    assert_eq!(told(&s), [("file-1".to_owned(), "Stencil1".to_owned(), false, false, false)], "a new stencil with no change");
    s.execute("master.rename", &json!({"stencil": "file-1", "master": "Box", "name": "Crate"})).unwrap();
    assert_eq!(told(&s), [("file-1".to_owned(), "Stencil1".to_owned(), true, false, false)], "a change is unsaved");
}
