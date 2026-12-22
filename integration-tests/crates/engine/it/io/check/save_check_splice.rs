//! **A save that splices into the drawing's own VSDX file is checked after writing**, as a save written from the model is.
//!
//! The file written is read back and compared with the drawing the writer was given, class by class, and the save result's `checked` field says what differs; the window says it on the same
//! card. What the splice carries byte for byte from the file is the file's own: it is read back into the drawing as it was read, so it is never a difference. Every file is built in code, and
//! every read-back goes through the real reader; a loss the writer does not make is planted in the file read back (`check::seams::with_tamper`).

use std::cell::Cell;
use std::rc::Rc;
use std::sync::Arc;

use diacraft_doc::{Document, PartRole, SharedVec};
use diacraft_engine::Session;
use diacraft_engine::check::{self, Checked, Class, Outcome, words};
use diacraft_testkit::package::{PageSpec, Pkg, VsdxBuilder};
use serde_json::{Value as Json, json};

use crate::io::check::save_check::{drop_parts, named, outcome, save_as, vsdx_drawing, vsdx_plants};
use crate::run;
use crate::support::native_common::{Dir, pinned};
use crate::support::odg_build::Drawing;

/// A session on the drawing of [`vsdx_drawing`], opened from its own file `a.vsdx`.
fn own(dir: &Dir) -> Session {
    let mut s = pinned();
    run(&mut s, "file.open", json!({ "path": dir.write("a.vsdx", &vsdx_drawing()) }));
    s
}

/// For the sweeps of other modules: a save into a VSDX file said its check was done and found nothing, or the words of why not.
pub(crate) fn names_nothing(saved: &Json) -> Result<(), String> {
    let checked = &saved["checked"];
    match checked["classes"].as_array() {
        Some(classes) if classes.is_empty() && checked["done"] == json!(true) => Ok(()),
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

/// **Every save into the file is checked**: as it was read with no edit, after edits (a move, new words, a new shape with a master the file had none of, a new page), and a Save As, which
/// splices into the file the drawing stands on. Each is compared once and names nothing.
#[test]
fn every_save_that_splices_into_the_vsdx_file_is_checked_once_and_names_nothing() {
    let dir = Dir::new();
    let mut s = own(&dir);
    clean("a save with no edit", counted(|| run(&mut s, "file.save", json!({}))));
    run(&mut s, "shape.move", json!({ "ids": [1], "dx": 1.0, "dy": 0.5 }));
    clean("a save after a move", counted(|| run(&mut s, "file.save", json!({}))));
    run(&mut s, "shape.set_text", json!({ "id": 3, "text": "edited" }));
    run(&mut s, "shape.drop", json!({ "master": "rectangle", "page": 1, "x": 6.0, "y": 6.0 }));
    run(&mut s, "page.add", json!({ "name": "Added" }));
    clean("a save after new words, a new shape and a new page", counted(|| run(&mut s, "file.save", json!({}))));
    clean("a save of that again", counted(|| run(&mut s, "file.save", json!({}))));
    clean("a Save As to another file", counted(|| save_as(&mut s, &dir, "b.vsdx")));
    clean("a Save As to a macro-enabled type", counted(|| save_as(&mut s, &dir, "c.vsdm")));
    clean("a save into the file the Save As made", counted(|| run(&mut s, "file.save", json!({}))));
}

/// **Each class a VSDX drawing holds is named when a save into the file loses it**: the loss is planted in the file read back, the save names that class with its count and no other, and the
/// card says it. The file is written all the same, and the drawing in the session is as it was: the next save, with nothing planted, finds nothing.
#[test]
fn a_save_into_the_file_names_each_class_planted_in_what_it_read_back() {
    for (what, plant, expected) in vsdx_plants() {
        let dir = Dir::new();
        let mut s = own(&dir);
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

/// A Save As that splices names what the file it wrote lacks, as a save into the file does.
#[test]
fn a_save_as_that_splices_names_a_loss_too() {
    let dir = Dir::new();
    let mut s = own(&dir);
    run(&mut s, "shape.move", json!({ "ids": [1], "dx": 1.0, "dy": 0.0 }));
    let saved = check::seams::with_tamper(|doc| doc.title = "Another".into(), || save_as(&mut s, &dir, "b.vsdx"));
    assert_eq!(named(&saved).0, vec![(Class::Properties, 1)], "{saved}");
}

/// **What `file.check_compatibility` answers for a splice is what the save then answers**: the file is made in memory, read back and compared, as the save does it.
#[test]
fn the_dry_run_of_a_splice_says_what_the_save_then_says() {
    let dir = Dir::new();
    let mut s = own(&dir);
    run(&mut s, "shape.move", json!({ "ids": [1], "dx": 1.0, "dy": 0.0 }));
    let plant: fn(&mut Document) = |doc| drop(doc.pages.remove(1));
    for params in [json!({}), json!({ "path": dir.path("b.vsdx") })] {
        let answer = check::seams::with_tamper(plant, || run(&mut s, "file.check_compatibility", params.clone()));
        assert_eq!(answer["writer"], "vsdx_splice", "{answer}");
        assert_eq!(named(&answer).0, vec![(Class::Pages, 1)], "{answer}");
        let clean = run(&mut s, "file.check_compatibility", params.clone());
        assert_eq!(outcome(&clean), Outcome::Checked(Checked::default()), "{clean}");
    }
    let answer = run(&mut s, "file.check_compatibility", json!({}));
    assert_eq!(run(&mut s, "file.save", json!({}))["checked"], answer["checked"]);
}

/// A `.vsdm` with a VBA project beside one shape.
fn vsdm_drawing() -> Vec<u8> {
    VsdxBuilder::new()
        .document_type(diacraft_vsdx::Variant::from_extension("vsdm").unwrap().content_type())
        .page(
            PageSpec::new(1, "Page-1")
                .sheet(r#"<Cell N="PageWidth" V="8.5"/><Cell N="PageHeight" V="11"/>"#)
                .shapes(r#"<Shape ID="1" Type="Shape"><Cell N="PinX" V="2"/></Shape>"#),
        )
        .with(
            Pkg::new()
                .default_type("bin", "application/vnd.ms-office.vbaProject")
                .part_without_override(concat!("/vis", "io/vbaProject.bin"), b"not code, never run")
                .rel(
                    concat!("/vis", "io/document.xml"),
                    "rId50",
                    "http://schemas.microsoft.com/office/2006/relationships/vbaProject",
                    "vbaProject.bin",
                ),
        )
        .build()
}

/// A macro project a save into the file keeps comes back, one that it loses is named, and one a Save As leaves out because the person chose to is no loss, then or in the saves that follow.
#[test]
fn a_macro_project_is_named_when_lost_and_not_when_left_out_by_choice() {
    let session = |dir: &Dir| {
        let mut s = pinned();
        run(&mut s, "file.open", json!({ "path": dir.write("a.vsdm", &vsdm_drawing()) }));
        s
    };
    let dir = Dir::new();
    clean("the project comes back", counted(|| run(&mut session(&dir), "file.save", json!({}))));
    let lost = check::seams::with_tamper(|doc| drop_parts(doc, PartRole::MacroProject), || run(&mut session(&dir), "file.save", json!({})));
    assert_eq!(named(&lost).0, vec![(Class::Macros, 1)], "{lost}");
    let mut s = session(&dir);
    clean("left out by choice", counted(|| run(&mut s, "file.save_as", json!({ "path": dir.path("b.vsdx"), "drop_macros": true }))));
    run(&mut s, "shape.move", json!({ "ids": [1], "dx": 1.0, "dy": 0.0 }));
    clean("and out of the next save into that file", counted(|| run(&mut s, "file.save", json!({}))));
}

/// An `.odg` whose one shape is an embedded sub-document (a chart's own folder), which a VSDX file has no embedding for, so that it rides in the file as its frame and bytes.
fn odg_with_a_subdocument() -> Vec<u8> {
    let frame = concat!(
        r#"<draw:frame draw:style-name="gr1" draw:layer="layout" draw:name="A" svg:width="4cm" svg:height="2cm" svg:x="8cm" svg:y="2cm">"#,
        r#"<draw:object xlink:href="./Object 1" xlink:type="simple" xlink:show="embed" xlink:actuate="onLoad"/>"#,
        r#"<draw:image xlink:href="./ObjectReplacements/Object 1" xlink:type="simple" xlink:show="embed" xlink:actuate="onLoad"/></draw:frame>"#
    );
    Drawing::new()
        .page(frame)
        .file("Object 1/content.xml", b"<chart/>")
        .file("Object 1/styles.xml", b"<styles/>")
        .file("ObjectReplacements/Object 1", &crate::io::across::across::png(10))
        .bytes()
}

/// **A splice that leaves objects out and loses something besides keeps the drawing in the session as it was** (the card says so): the file's reading, with the objects put back, replaces the drawing
/// only when the check found nothing that differs. The next save writes the drawing again.
#[test]
fn a_splice_that_leaves_objects_out_and_loses_something_keeps_the_drawing_as_it_was() {
    let dir = Dir::new();
    let mut s = pinned();
    run(&mut s, "file.open", json!({ "path": dir.write("a.odg", &odg_with_a_subdocument()) }));
    run(&mut s, "file.save_as", json!({ "path": dir.path("a.vsdx") }));
    let held = Arc::clone(s.document().unwrap().pages.get(0).unwrap());
    let saved = check::seams::with_tamper(
        |doc| {
            if let Some(page) = doc.pages.get_mut(0) {
                Arc::make_mut(page).shapes = SharedVec::new();
            }
        },
        || run(&mut s, "file.save_as", json!({ "path": dir.path("b.vsdx"), "drop_objects": true })),
    );
    assert!(named(&saved).0.contains(&(Class::Shapes, 1)), "{saved}");
    assert!(Arc::ptr_eq(&held, s.document().unwrap().pages.get(0).unwrap()), "the drawing in the session is the one it was: {saved}");
    let next = run(&mut s, "file.save", json!({}));
    assert_eq!(outcome(&next), Outcome::Checked(Checked::default()), "and the next save writes it: {next}");
}
