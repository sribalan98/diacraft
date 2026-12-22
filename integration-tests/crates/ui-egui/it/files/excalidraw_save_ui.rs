//! The window saves, exports and copies Excalidraw scenes. The engine writes the files; the window offers the type, gives the page on
//! view, shows the engine's summary, and asks about a drawing whose file holds one page of several. Dialogs are stood in for by pickers, and the clipboard by egui's own output: no file outside a
//! scratch folder and no clipboard of the machine is touched.

use std::path::Path;
use std::sync::{Arc, Mutex};

use diacraft_testkit::scenejson::{encoded, rect};
use serde_json::{Value, json};

use crate::edit::clipboard::clipboard::{enabled, right_click, system_copies, three};
use crate::edit::text::editing::{at, edit_window, edit_window_with};
use crate::files::drawio_save_ui::{
    Asked, export, export_picker, extensions, last, note, open_with_the_dialog, save, save_as, two_pages, window_with,
};
use crate::files::fixture;
use crate::support::{Rest, TempDir, press, run_command};

fn scene_of(path: &Path) -> Value {
    serde_json::from_slice(&std::fs::read(path).unwrap()).unwrap()
}

fn count(scene: &Value) -> usize {
    scene["elements"].as_array().unwrap().len()
}

/// A new drawing is offered the type after the draw.io ones, under its label, and a drawing opened from a scene is offered it first, named for the file.
#[test]
fn the_type_is_offered_in_its_place_and_first_for_an_opened_scene() {
    let dir = TempDir::new("scene-own");
    let source = fixture::write(dir.path(), "plan.v2.excalidraw", &encoded(&[rect("a", 0., 0., 96., 48.)]));
    let asked = Asked::default();
    let mut w = window_with(vec![source.clone()], vec![None, Some(source.clone())], &asked);
    save(&mut w);
    let request = last(&asked);
    let at = extensions(&request).iter().position(|e| *e == "excalidraw").unwrap();
    assert_eq!(extensions(&request)[at - 1..=at + 1], ["drawio.png", "excalidraw", "vsdx"]);
    assert_eq!(request.kinds[at].label, "Excalidraw scene (.excalidraw)"); // brand-ok: a test names the label to hold it

    open_with_the_dialog(&mut w);
    save(&mut w);
    let request = last(&asked);
    assert_eq!((request.name.as_str(), extensions(&request)[0]), ("plan.v2.excalidraw", "excalidraw"));
    assert_eq!(w.state().session().path(), Some(source.as_path()));
    assert!(!w.state().is_dirty());
    assert_eq!(scene_of(&source)["elements"][0]["id"], "a", "the element keeps its id");
    let said = note(&w);
    assert!(said[0].contains("plan.v2.excalidraw") && said[0].contains("keeps how its page looks"), "{said:?}");
}

/// Save As writes the page on view. The drawing keeps its unsaved mark for its other page; closing it asks, names the reason and offers another type, and goes on once that holds every page.
#[test]
fn a_drawing_of_two_pages_is_not_saved_by_a_scene_of_one_and_closing_it_asks() {
    let dir = TempDir::new("scene-pages");
    let (scene, whole) = (dir.file("second.excalidraw"), dir.file("whole.diacraft"));
    let asked = Asked::default();
    let mut w = window_with(Vec::new(), vec![Some(scene.clone()), Some(whole.clone())], &asked);
    two_pages(&mut w);
    let second = w.state().session().document().unwrap().page_numbered(2).unwrap().id;
    run_command(&mut w, "shape.drop", json!({"master": "rectangle", "page": second, "x": 6.0, "y": 3.0}));
    run_command(&mut w, "page.select", json!({"id": second}));
    save_as(&mut w);
    assert_eq!(count(&scene_of(&scene)), 2, "the second page, which is on view");
    assert!(w.state().is_dirty());
    assert!(note(&w).iter().any(|s| s.starts_with("1 other page was not saved")), "{:?}", note(&w));

    w.input_mut().viewports.entry(egui::ViewportId::ROOT).or_default().events.push(egui::ViewportEvent::Close);
    w.step();
    w.rest();
    assert!(w.state().prompt_open(), "closing asks");
    assert_eq!(egui_kittest::kittest::Queryable::query_all_by_label_contains(&w, "holds one page of this drawing").count(), 1);
    press(&mut w, "prompt.save");
    w.rest();
    assert!(whole.exists(), "Save As, to a type that holds every page");
    assert!(!w.state().is_dirty() && !w.state().prompt_open());
}

/// Export offers the three forms and writes the page on view, and the card is the engine's summary.
#[test]
fn export_writes_the_page_on_view_alone_and_inside_a_picture() {
    let dir = TempDir::new("scene-export");
    for name in ["copy.excalidraw", "copy.excalidraw.png", "copy.excalidraw.svg"] {
        let target = dir.file(name);
        let asked = Arc::new(Mutex::new(Vec::new()));
        let picker = export_picker(target.clone(), &asked);
        let mut w = edit_window_with([1280.0, 900.0], |app| app.with_export_picker(picker));
        two_pages(&mut w);
        export(&mut w);
        assert!(w.state().open_error().is_none(), "{:?}", w.state().open_error());
        assert!(target.exists(), "{name}");
        assert!(w.state().session().path().is_none(), "a copy");
        let said = note(&w);
        assert!(said[0].contains(name), "{said:?}");
        assert!(said.iter().any(|s| s.starts_with("1 other page was not saved")), "{said:?}");
    }
}

/// The shape's menu copies the selection, and with nothing selected the command is greyed with its reason; the menu of empty paper copies the page whatever is selected.
#[test]
fn the_two_copies_take_the_selection_and_the_page() {
    let (mut w, ids) = three();
    let before = w.state().session().document().cloned();
    run_command(&mut w, "edit.select", json!({"ids": [ids[0]]}));
    w.state_mut().execute("clipboard.copyExcalidraw", &json!({})).unwrap();
    w.step();
    let copies = system_copies(&w);
    w.rest();
    let copy: Value = serde_json::from_str(&copies[0]).unwrap();
    assert_eq!(copy["type"], "excalidraw/clipboard");
    // The three shapes are a rectangle, a diamond and an ellipse.
    let shapes = |scene: &Value| {
        scene["elements"]
            .as_array()
            .unwrap()
            .iter()
            .filter(|e| ["rectangle", "diamond", "ellipse"].contains(&e["type"].as_str().unwrap_or("")))
            .count()
    };
    assert_eq!(shapes(&copy), 1);
    assert!(w.state().notice().is_some_and(|n| n.contains("The copy keeps how the shapes look")), "{:?}", w.state().notice());

    w.state_mut().execute("clipboard.copyPageExcalidraw", &json!({})).unwrap();
    w.step();
    let copies = system_copies(&w);
    w.rest();
    assert_eq!(shapes(&serde_json::from_str(&copies[0]).unwrap()), 3, "the page, though one shape is selected");

    run_command(&mut w, "edit.select", json!({"ids": []}));
    assert_eq!(w.state().command_enabled("clipboard.copyExcalidraw"), Err("nothing is selected".to_owned()));
    let refused = w.state_mut().execute("clipboard.copyExcalidraw", &json!({})).unwrap_err().to_string();
    assert!(refused.contains("nothing is selected"), "{refused}");
    assert!(w.state().command_enabled("clipboard.copyPageExcalidraw").is_ok());
    assert_eq!(w.state().session().document().cloned(), before);
    assert!(w.state().session().clipboard().is_none(), "the session's copy is not changed");
}

#[test]
fn the_menu_of_empty_paper_has_the_copy_of_the_page_greyed_while_it_shows_nothing() {
    let mut w = edit_window([1280.0, 900.0]);
    let paper = at(&w, 6.0, 6.0);
    right_click(&mut w, paper);
    assert!(w.state().element("menu.CanvasCopyPageExcalidraw").is_some(), "the row is in the menu");
    assert!(!enabled(&w, "menu.CanvasCopyPageExcalidraw"), "there is nothing on the page");
    assert_eq!(w.state().command_enabled("clipboard.copyPageExcalidraw"), Err("the page has no shapes to copy".to_owned()));
}
