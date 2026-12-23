//! The place of the label of a line that holds no text, in a new `.odg`: it is kept, so that a label typed once the file is opened again stands as it would have stood before the save.

use diacraft_engine::Session;
use serde_json::{Value, json};

use crate::io::formats::odgfile::odg_file::assert_new_file_clean;
use crate::run;
use crate::support::native_common::{opened, pinned};
use crate::support::odg_build::Dir;

/// The cells that place a label, its background among them.
const LABEL: [&str; 8] = ["TxtPinX", "TxtPinY", "TxtLocPinX", "TxtLocPinY", "TxtAngle", "TxtWidth", "TxtHeight", "TextBkgnd"];

/// The `ID` a command answered with.
fn id(answer: &Value) -> u64 {
    answer["id"].as_u64().unwrap_or_else(|| panic!("no ID in {answer}"))
}

/// What the shape itself holds of the cells of a label: each as its formula and its value.
fn label(s: &Session, id: u64) -> Vec<(&'static str, Option<String>, Option<String>)> {
    let page = s.document().unwrap().pages.get(0).unwrap();
    let shape = page.shapes.iter().find(|shape| u64::from(shape.id) == id).unwrap();
    let held = |name: &'static str| {
        let cell = shape.sheet.cell(name);
        let value = cell.and_then(|cell| cell.value.as_ref()).map(|value| value.text().to_owned());
        (name, cell.and_then(|cell| cell.formula.text()).map(str::to_owned), value)
    };
    LABEL.into_iter().map(held).collect()
}

/// `s` saved as a new `.odg`, and the file opened in a session of its own.
fn trip(s: &mut Session, dir: &Dir) -> Session {
    let saved = run(s, "file.save_as", json!({ "path": dir.path("a.odg") }));
    assert_new_file_clean(&saved, "the save");
    opened(&dir.path("a.odg"))
}

/// A connector routed between two shapes holds the place of a label it does not have yet. A label typed after the file is opened again stands where one typed before the save stands.
#[test]
fn a_label_typed_after_an_odg_is_opened_again_stands_as_it_would_have_before_the_save() {
    let mut s = pinned();
    let shape = |s: &mut Session, x: f64, y: f64| id(&run(s, "shape.drop", json!({ "master": "rectangle", "page": 1, "x": x, "y": y })));
    let (from, to) = (shape(&mut s, 2.0, 2.0), shape(&mut s, 6.0, 7.0));
    let line = id(&run(&mut s, "connector.add", json!({ "from": { "id": from }, "to": { "id": to } })));
    let held = label(&s, line);
    assert!(held.iter().any(|(_, _, value)| value.is_some()), "the engine placed the label when it routed the connector: {held:?}");
    let dir = Dir::new();
    let mut back = trip(&mut s, &dir);
    assert_eq!(label(&back, line), held, "the place of the label that is to come");
    for session in [&mut s, &mut back] {
        run(session, "shape.set_text", json!({ "id": line, "text": "carries" }));
    }
    assert_eq!(label(&back, line), label(&s, line), "the label typed");
}

/// The turn, the place and the background a person gave the label of a line, before any words, are kept.
#[test]
fn the_label_cells_a_person_gave_a_line_with_no_text_are_kept_in_an_odg() {
    let mut s = pinned();
    let line = id(&run(&mut s, "connector.add", json!({ "from": { "x": 1.0, "y": 1.0 }, "to": { "x": 5.0, "y": 4.0 } })));
    for (cell, formula) in [("TxtAngle", "30 deg"), ("TextBkgnd", "RGB(255,0,0)"), ("TxtWidth", "2 in")] {
        run(&mut s, "sheet.set_cell", json!({ "id": line, "cell": cell, "formula": formula }));
    }
    let held = label(&s, line);
    let back = trip(&mut s, &Dir::new());
    assert_eq!(label(&back, line), held);
}
