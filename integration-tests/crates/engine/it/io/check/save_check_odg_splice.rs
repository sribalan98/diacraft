//! **A save that splices into the drawing's own `.odg` file is checked after writing**, as a save written from the model is and as a
//! save into a VSDX file is (`save_check_splice`).
//!
//! The file written is read back as an Open reads it and compared with the drawing the save was made from, class by class, and the save result's `checked` field says what differs; the window says
//! it on the same card. What the splice carries byte for byte from the file reads back as it was read, so it is never a difference. Every file is built in code and every read-back goes through
//! the real reader; a loss the writer does not make is planted in the file read back (`check::seams::with_tamper`).

use std::cell::Cell;
use std::rc::Rc;

use diacraft_doc::{Document, SharedVec};
use diacraft_engine::Session;
use diacraft_engine::check::{self, Checked, Class, Outcome, words};
use serde_json::{Value as Json, json};

use crate::io::check::save_check::{named, odg_plants, odg_with_every_class, outcome, save_as};
use crate::run;
use crate::support::native_common::{Dir, pinned};
use crate::support::odg_build::{Drawing, rect_on};

const ROUTES: [&str; 4] = ["package", "flat", "save as", "model"];

/// An `.odg` of two pages: three rectangles (one with words), a connector glued between two of them, and a picture.
fn drawing() -> Vec<u8> {
    // The two ends of the connector carry the ids it names.
    let tagged = |name: &str, frame: (f64, f64, f64, f64), text: &str| {
        rect_on("gr1", name, frame, text).replacen("<draw:custom-shape ", &format!("<draw:custom-shape xml:id=\"{name}\" draw:id=\"{name}\" "), 1)
    };
    let shapes = [
        tagged("A", (2.0, 3.0, 4.0, 2.0), "hello"),
        tagged("B", (12.0, 3.0, 4.0, 2.0), ""),
        rect_on("gr2", "C", (2.0, 8.0, 4.0, 2.0), ""),
        // (a rectangle's glue ids are 0 top, 1 right, 2 bottom and 3 left: the connector runs from the right of A to the left of B)
        crate::support::odg_build::glued("K", "A", "B", (6.0, 4.0, 12.0, 4.0)),
    ]
    .concat();
    Drawing::new().page(&shapes).page(&rect_on("gr1", "D", (4.0, 4.0, 4.0, 2.0), "second page")).bytes()
}

/// A session on [`drawing`], opened from its own file `a.odg`.
fn own(dir: &Dir) -> Session {
    let mut s = pinned();
    run(&mut s, "file.open", json!({ "path": dir.write("a.odg", &drawing()) }));
    s
}

/// Moves the shape `A` of the first page by (`dx`, `dy`) inches: an edit the save must write.
fn nudge(s: &mut Session, dx: f64, dy: f64) {
    let id = crate::support::odg_build::id_of(s.document().unwrap(), 0, "A");
    run(s, "shape.move", json!({ "ids": [id], "dx": dx, "dy": dy }));
}

/// For the sweeps of other modules: a save into an `.odg` said its check was done and found nothing, or the words of why not.
pub(crate) fn names_nothing(saved: &Json) -> Result<(), String> {
    let checked = &saved["checked"];
    match checked["classes"].as_array() {
        Some(classes) if classes.is_empty() && checked["done"] == json!(true) && checked["as_values"] == json!(false) => Ok(()),
        _ => Err(format!("the check after the save into the file does not come out clean: {checked}")),
    }
}

/// Runs `work` and counts the comparisons the check makes in it (one hook call for each).
fn counted<R>(work: impl FnOnce() -> R) -> (R, u32) {
    let count = Rc::new(Cell::new(0));
    let seen = Rc::clone(&count);
    let out = check::seams::with_tamper(move |_| seen.set(seen.get() + 1), work);
    (out, count.get())
}

/// A save that was checked and found nothing, made by one comparison.
fn clean(what: &str, (saved, compared): (Json, u32)) {
    assert_eq!(outcome(&saved), Outcome::Checked(Checked::default()), "{what}: {saved}");
    assert!(words(&outcome(&saved)).is_empty(), "{what}: nothing to say, so no card");
    assert_eq!(compared, 1, "{what}: one file read back and compared once");
}

/// **Every save into the file is checked**: as it was read with no edit, after edits (a move, new words, a new shape, a new page), a Save As, which splices into the file the drawing stands on,
/// and a Save As of a template. Each is compared once and names nothing.
#[test]
fn every_save_that_splices_into_the_odg_file_is_checked_once_and_names_nothing() {
    let dir = Dir::new();
    let mut s = own(&dir);
    clean("a save with no edit", counted(|| run(&mut s, "file.save", json!({}))));
    nudge(&mut s, 1.0, 0.5);
    clean("a save after a move", counted(|| run(&mut s, "file.save", json!({}))));
    let id = crate::support::odg_build::id_of(s.document().unwrap(), 0, "C");
    run(&mut s, "shape.set_text", json!({ "id": id, "text": "edited" }));
    run(&mut s, "shape.drop", json!({ "master": "rectangle", "page": 0, "x": 6.0, "y": 6.0 }));
    run(&mut s, "page.add", json!({ "name": "Added" }));
    clean("a save after new words, a new shape and a new page", counted(|| run(&mut s, "file.save", json!({}))));
    clean("a save of that again", counted(|| run(&mut s, "file.save", json!({}))));
    clean("a Save As to another file", counted(|| save_as(&mut s, &dir, "b.odg")));
    clean("a Save As to a template", counted(|| save_as(&mut s, &dir, "c.otg")));
    clean("a save into the file the Save As made", counted(|| run(&mut s, "file.save", json!({}))));
}

/// **Each class an `.odg` drawing holds is named when a save into the file loses it**: the loss is planted in the file read back, the save names that class with its count and no other, and the card
/// says it. The file is written all the same, and the drawing in the session is as it was: the next save, with nothing planted, finds nothing.
#[test]
fn a_save_into_the_file_names_each_class_planted_in_what_it_read_back() {
    let bytes = odg_with_every_class();
    let dir = Dir::new();
    let session = |dir: &Dir| {
        let mut s = pinned();
        run(&mut s, "file.open", json!({ "path": dir.write("a.odg", &bytes) }));
        nudge(&mut s, 0.5, 0.0);
        s
    };
    assert_eq!(outcome(&run(&mut session(&dir), "file.save", json!({}))), Outcome::Checked(Checked::default()), "nothing planted, nothing named");
    for (what, plant, expected) in odg_plants() {
        let mut s = session(&dir);
        let before = run(&mut s, "document.inspect", json!({}));
        let saved = check::seams::with_tamper(plant, || run(&mut s, "file.save", json!({})));
        assert_eq!(named(&saved).0, expected, "{what}: {saved}");
        let said = words(&outcome(&saved));
        let (class, count) = expected[expected.len() - 1];
        assert!(said.contains(&format!("{}: {}", class.label(), class.words(count))), "{what}: {said:?}");
        assert_eq!(saved["dirty"], false, "{what}: a save is never held back by the check");
        assert_eq!(run(&mut s, "document.inspect", json!({}))["pages"], before["pages"], "{what}: the drawing is as it was");
        assert_eq!(outcome(&run(&mut s, "file.save", json!({}))), Outcome::Checked(Checked::default()), "{what}: nothing planted, nothing named");
    }
}

/// **A shape the splice drops is named**, and so is a page it drops, with their counts: the file read back has one shape and one page fewer than the drawing.
#[test]
fn a_shape_or_a_page_the_splice_drops_is_named_on_the_card() {
    let dir = Dir::new();
    let mut s = own(&dir);
    nudge(&mut s, 1.0, 0.0);
    let saved = check::seams::with_tamper(
        |doc| {
            if let Some(page) = doc.pages.get_mut(0) {
                std::sync::Arc::make_mut(page).shapes = SharedVec::new();
            }
        },
        || run(&mut s, "file.save", json!({})),
    );
    assert!(named(&saved).0.iter().any(|(class, count)| *class == Class::Shapes && *count >= 1), "{saved}");
    let said = words(&outcome(&saved));
    assert!(said[0].starts_with("DiaCraft read the file back and compared it with the drawing, and the file differs in"), "{said:?}");
    let lost_page = check::seams::with_tamper(|doc| drop(doc.pages.remove(1)), || run(&mut s, "file.save", json!({})));
    assert!(named(&lost_page).0.contains(&(Class::Pages, 1)), "{lost_page}");
}

/// A Save As that splices names what the file it wrote lacks, as a save into the file does.
#[test]
fn a_save_as_that_splices_names_a_loss_too() {
    let dir = Dir::new();
    let mut s = own(&dir);
    nudge(&mut s, 1.0, 0.0);
    let saved = check::seams::with_tamper(|doc| drop(doc.pages.remove(1)), || save_as(&mut s, &dir, "b.odg"));
    assert!(named(&saved).0.contains(&(Class::Pages, 1)), "{saved}");
}

/// **What `file.check_compatibility` answers for a splice is what the save then answers**: the file is made in memory, read back and compared, as the save does it.
#[test]
fn the_dry_run_of_a_splice_says_what_the_save_then_says() {
    let dir = Dir::new();
    let mut s = own(&dir);
    nudge(&mut s, 1.0, 0.0);
    let plant: fn(&mut Document) = |doc| drop(doc.pages.remove(1));
    for params in [json!({}), json!({ "path": dir.path("b.odg") })] {
        let answer = check::seams::with_tamper(plant, || run(&mut s, "file.check_compatibility", params.clone()));
        assert_eq!(answer["writer"], "odg_splice", "{answer}");
        assert!(named(&answer).0.contains(&(Class::Pages, 1)), "{answer}");
        let clean = run(&mut s, "file.check_compatibility", params.clone());
        assert_eq!(outcome(&clean), Outcome::Checked(Checked::default()), "{clean}");
    }
    let answer = run(&mut s, "file.check_compatibility", json!({}));
    assert_eq!(run(&mut s, "file.save", json!({}))["checked"], answer["checked"]);
}

/// A macro project a save into the file keeps comes back, and one a Save As leaves out because the person chose to is no loss, then or in the saves that follow.
#[test]
fn a_macro_project_left_out_by_choice_is_no_loss() {
    let with_macros = Drawing::new()
        .page(&rect_on("gr1", "A", (2.0, 2.0, 4.0, 2.0), ""))
        .file("Basic/Standard/Module1.xml", b"<script/>")
        .file("Basic/script-lc.xml", b"<libraries/>")
        .bytes();
    let dir = Dir::new();
    let mut s = pinned();
    run(&mut s, "file.open", json!({ "path": dir.write("a.odg", &with_macros) }));
    clean("the project comes back", counted(|| run(&mut s, "file.save", json!({}))));
    clean("left out by choice", counted(|| run(&mut s, "file.save_as", json!({ "path": dir.path("b.odg"), "drop_macros": true }))));
    nudge(&mut s, 1.0, 0.0);
    clean("and out of the next save into that file", counted(|| run(&mut s, "file.save", json!({}))));
}

/// A flat `.fodg` is saved in place as a flat file: the file read back as a flat file is compared too, and names nothing.
#[test]
fn a_flat_file_saved_in_place_is_checked() {
    let dir = Dir::new();
    let flat = Drawing::new().page(&rect_on("gr1", "A", (2.0, 2.0, 4.0, 2.0), "flat")).flat_xml(crate::support::odg_build::DRAWING);
    let mut s = pinned();
    run(&mut s, "file.open", json!({ "path": dir.write("a.fodg", flat.as_bytes()) }));
    nudge(&mut s, 1.0, 0.0);
    clean("a flat file saved in place", counted(|| run(&mut s, "file.save", json!({}))));
}

/// The formula the cell `name` of the shape `A` holds in the file's bytes, as the reader reads it.
fn formula_in(bytes: &[u8], name: &str) -> Option<String> {
    let doc = diacraft_odg::read(bytes, &diacraft_odg::Limits::default()).expect("the file reads").0;
    let id = crate::support::odg_build::id_of(&doc, 0, "A");
    let shape = doc.pages.iter().flat_map(|p| p.shapes.iter()).find(|s| s.id == id).expect("the shape A");
    shape.sheet.cell(name).and_then(|c| c.formula.text()).map(str::to_owned)
}

/// A session on [`drawing`] that saves by the route `route`, and the file it saves into: the drawing's own package (`file.save`), a Save As that splices, the flat file saved in place, or a save written
/// from the model (the drawing taken through `.diacraft` first).
fn on_route(dir: &Dir, route: &str) -> (Session, &'static str, &'static str) {
    let mut s = pinned();
    let flat = || Drawing::new().page(&rect_on("gr1", "A", (2.0, 2.0, 4.0, 2.0), "flat")).flat_xml(crate::support::odg_build::DRAWING);
    match route {
        "flat" => drop(run(&mut s, "file.open", json!({ "path": dir.write("a.fodg", flat().as_bytes()) }))),
        _ => drop(run(&mut s, "file.open", json!({ "path": dir.write("a.odg", &drawing()) }))),
    }
    match route {
        "package" => (s, "file.save", "a.odg"),
        "flat" => (s, "file.save", "a.fodg"),
        "save as" => (s, "file.save_as", "b.odg"),
        _ => {
            run(&mut s, "file.save_as", json!({ "path": dir.path("through.diacraft") }));
            let mut again = pinned();
            run(&mut again, "file.open", json!({ "path": dir.path("through.diacraft") }));
            (again, "file.save_as", "c.odg")
        }
    }
}

/// Saves by the route of [`on_route`].
fn save_by(s: &mut Session, dir: &Dir, command: &str, file: &str) -> Json {
    let params = if command == "file.save_as" { json!({ "path": dir.path(file) }) } else { json!({}) };
    run(s, command, params)
}

/// A fill or line colour picked in DiaCraft is held as the formula `RGB(r,g,b)`, and a save into an `.odg` writes the colour alone. A formula of three fixed numbers whose colour the file holds is
/// no loss: the save names nothing, on a splice and on a save written from the model, and the card does not show.
#[test]
fn a_colour_of_fixed_numbers_that_the_file_holds_is_no_loss_on_any_odg_route() {
    let nothing = json!({ "done": true, "classes": [], "as_values": false, "reason": null });
    let picks = [
        ("a fill", "FillForegnd", "shape.format", json!({ "fill": "#86f656" })),
        ("a line colour", "LineColor", "shape.format", json!({ "line": "#1b5e20" })),
        ("a typed formula with spaces", "FillForegnd", "sheet.set_cell", json!({ "cell": "FillForegnd", "formula": "RGB( 134 , 246 , 86 )" })),
    ];
    for route in ROUTES {
        for (what, cell, command, params) in &picks {
            // A cell typed in the ShapeSheet makes a save from the model of this drawing, and the save after it, say other things of their own whatever the cell is (a line weight too): the typed
            // case is left to the routes that splice.
            if route == "model" && *command == "sheet.set_cell" {
                continue;
            }
            let dir = Dir::new();
            let (mut s, save, file) = on_route(&dir, route);
            let id = crate::support::odg_build::id_of(s.document().unwrap(), 0, "A");
            let mut params = params.clone();
            if *command == "shape.format" {
                params["ids"] = json!([id]);
            } else {
                params["id"] = json!(id);
            }
            run(&mut s, command, params);
            if save == "file.save" {
                let dry = run(&mut s, "file.check_compatibility", json!({}));
                assert_eq!(dry["checked"], nothing, "{route}, {what}, the dry run: {dry}");
            }
            let saved = save_by(&mut s, &dir, save, file);
            assert_eq!(formula_in(&dir.read(file), cell), None, "{route}, {what}: the file holds the colour alone");
            assert_eq!(saved["checked"], nothing, "{route}, {what}: {saved}");
            let later = run(&mut s, "file.save", json!({}));
            assert_eq!(later["checked"], nothing, "{route}, {what}, a later save: {later}");
        }
    }
}

/// The read-back drawing with the formula of the first shape's `FillForegnd` gone, and the cell holding `colour`, or its own value for `None`: the loss a test plants.
fn fill_without_its_formula(colour: Option<&'static str>) -> impl FnMut(&mut Document) {
    move |doc| {
        let page = std::sync::Arc::make_mut(doc.pages.get_mut(0).unwrap());
        let shape = std::sync::Arc::make_mut(page.shapes.get_mut(0).unwrap());
        let sheet = std::sync::Arc::make_mut(&mut shape.sheet);
        let held = sheet.cell("FillForegnd").and_then(|c| c.value.clone()).expect("the file holds a fill colour");
        let value = colour.map_or(held, diacraft_doc::Value::from_text);
        sheet.cells.insert(diacraft_doc::CellName::new("FillForegnd"), diacraft_doc::Cell::constant(value));
    }
}

/// **Only fixed numbers are no loss.** A colour formula that reads a cell of its shape or of another, or the theme, and one the file holds another colour for, is named lost when it does not come back.
/// (The writer keeps such formulas, so the loss is planted in the file read back.)
#[test]
fn a_colour_formula_that_reads_something_or_whose_colour_is_not_held_is_still_named_lost() {
    for route in ["package", "model"] {
        for (what, formula, colour) in [
            ("a cell of the shape", "RGB(Width*0+134,246,86)", None),
            ("a cell of another shape", "RGB(Sheet.B!Width*0+134,246,86)", None),
            ("the theme", "THEMEVAL()", None),
            ("arithmetic", "RGB(100+34,246,86)", None),
            ("another colour in the file", "RGB(134,246,86)", Some("#010203")),
        ] {
            let dir = Dir::new();
            let (mut s, save, file) = on_route(&dir, route);
            let (a, b) =
                (crate::support::odg_build::id_of(s.document().unwrap(), 0, "A"), crate::support::odg_build::id_of(s.document().unwrap(), 0, "B"));
            let formula = formula.replace("Sheet.B!", &format!("Sheet.{b}!"));
            run(&mut s, "sheet.set_cell", json!({ "id": a, "cell": "FillForegnd", "formula": formula }));
            let saved = check::seams::with_tamper(fill_without_its_formula(colour), || save_by(&mut s, &dir, save, file));
            let formulas = named(&saved).0.into_iter().find(|(class, _)| *class == Class::Formulas);
            assert_eq!(formulas, Some((Class::Formulas, 1)), "{route}, {what}: {saved}");
        }
    }
}
