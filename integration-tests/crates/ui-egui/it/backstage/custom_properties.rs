//! The Custom Properties dialog of the File view's Info page while another drawing takes the place of the one it was opened on.

use std::path::PathBuf;

use diacraft_doc::is_program_property;
use diacraft_engine::Session;
use egui_kittest::kittest::Queryable;
use serde_json::json;

use crate::edit::text::editing::edit_window;
use crate::support::{Rest, TempDir, Window, click, press, run_command};

/// A drawing in a file, with the one custom property `Client`.
fn drawing_of(dir: &TempDir, name: &str, client: &str) -> PathBuf {
    let path = dir.file(name);
    let mut session = Session::new();
    session.execute("file.new", &json!({})).unwrap();
    session.execute("document.set_properties", &json!({"custom": [{"name": "Client", "type": "text", "value": client}]})).unwrap();
    session.execute("file.save_as", &json!({"path": path.to_str().unwrap()})).unwrap();
    path
}

/// Opens the file at `path` as a person does: it is read on a thread, in a session of its own that takes the place of the window's.
fn open(w: &mut Window, path: PathBuf) {
    let ctx = w.ctx.clone();
    w.state_mut().open_path(&ctx, path);
    w.rest();
}

/// The dialog knows by the drawing's revision that the drawing changed under it. The revisions of an opened drawing start again, so another drawing just opened has the same one: what was
/// changed in the dialog is not written to it, by the place the property had in the drawing that is gone.
#[test]
fn a_change_of_a_custom_property_is_not_written_to_a_drawing_opened_under_the_dialog() {
    let dir = TempDir::new("custom-properties-swap");
    let (first, second) = (drawing_of(&dir, "first.vsdx", "Northwind"), drawing_of(&dir, "second.vsdx", "Contoso"));
    let mut w = edit_window([1280.0, 900.0]);
    open(&mut w, first);
    let revision = w.state().session().revision();
    run_command(&mut w, "window.customProperties", json!({}));
    let remove = w.get_by_label("Remove").rect().center();
    click(&mut w, remove);
    w.rest();
    open(&mut w, second);
    assert_eq!(w.state().session().revision(), revision, "two drawings just opened have one revision");
    if w.state().element("doc-properties.ok").is_some() {
        press(&mut w, "doc-properties.ok");
        w.rest();
    }
    // A save writes properties of its own beside a person's (the build of the program, its units), which the dialog does not list.
    let custom = &w.state().session().document().unwrap().props.custom;
    let clients: Vec<String> = custom.iter().map(|p| p.name.to_string()).filter(|name| !is_program_property(name)).collect();
    assert_eq!(clients, ["Client"], "the second drawing lost the property that was removed from the first");
}
