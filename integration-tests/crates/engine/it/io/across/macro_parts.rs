//! A part that only its name says is a macro project: a save to a type that holds no macros leaves it out and says so, and a save to the drawing's own format keeps it.

use std::sync::Arc;

use diacraft_doc::{Document, Format, Page, Part, PartRole, RawAttrs};
use diacraft_engine::EngineError;
use diacraft_testkit::package::{PageSpec, Pkg, VsdxBuilder, cell, shape};
use serde_json::{Value, json};

use crate::io::across::across::{open_file, read_odg, read_vsdx, save_as};
use crate::run;
use crate::support::native_common::Dir;
use crate::support::odg_build::{Drawing, rect};

/// An `.odg` with a VBA project's file at its root, which no folder of an `.odg` names.
fn odg_with_a_vba_file() -> Vec<u8> {
    Drawing::new().page(&rect("R", (2.0, 2.0, 4.0, 2.0), "")).file("vbaProject.bin", b"not code, never run").bytes()
}

/// A `.diacraft` drawing that holds a part of a newer build called `name`, with no role.
fn diacraft_with_a_part(name: &str) -> Vec<u8> {
    let mut doc = Document::empty();
    doc.pages.push(Arc::new(Page::new(1, "Page-1")));
    doc.parts.push(Arc::new(Part {
        format: Format::Native,
        name: Arc::from(name),
        media_type: Arc::from("application/octet-stream"),
        role: PartRole::Other,
        manifest: RawAttrs::new(),
        rels: Arc::new(Vec::new()),
        bytes: Arc::from(&b"not code, never run"[..]),
    }));
    diacraft_native::write(&doc, &diacraft_native::State::default(), None, &diacraft_native::WriteOptions::default()).unwrap().bytes
}

/// A `.vsdm` with a file named as a VBA project that no relationship and no content type says is one.
fn vsdm_with_a_file_named_like_vba() -> Vec<u8> {
    VsdxBuilder::new()
        .document_type(diacraft_vsdx::Variant::from_extension("vsdm").unwrap().content_type())
        .page(PageSpec::new(1, "Page-1").sheet(r#"<Cell N="PageWidth" V="8.5"/><Cell N="PageHeight" V="11"/>"#).shapes(&shape(1, &cell("PinX", "2"))))
        .with(Pkg::new().default_type("bin", "application/octet-stream").part_without_override("/visio/vbaProject.bin", b"not code, never run"))
        .build()
}

/// The refusal of a save of a drawing with a macro project into the type of `name`, and that nothing was written.
fn refused(s: &mut diacraft_engine::Session, dir: &Dir, name: &str) {
    match s.execute("file.save_as", &json!({ "path": dir.path(name) })) {
        Err(EngineError::MacrosNotAllowed { msg, .. }) => assert!(msg.contains("macro project"), "{name}: {msg}"),
        other => panic!("{name}: {other:?}"),
    }
    assert!(!dir.files().contains(&name.to_owned()), "{name}: nothing was written");
}

/// Whether a save said it left a macro project out.
fn said_left_out(out: &Value) -> bool {
    out["warnings"].as_array().is_some_and(|w| w.iter().any(|w| w.as_str().is_some_and(|w| w.contains("macro project"))))
}

#[test]
fn a_vba_file_an_odg_holds_goes_into_no_vsdx_type_without_macros() {
    let dir = Dir::new();
    let mut s = open_file(&dir, "a.odg", &odg_with_a_vba_file());
    refused(&mut s, &dir, "b.vsdx");
    let out = run(&mut s, "file.save_as", json!({ "path": dir.path("c.vsdx"), "drop_macros": true }));
    assert_eq!(out["macros_dropped"], 1, "{out}");
    assert!(said_left_out(&out), "{out}");
    let (back, _) = read_vsdx(&dir.read("c.vsdx"));
    assert!(back.parts.iter().all(|p| &*p.name != "vbaProject.bin"), "the file is not in the VSDX file");
    // Its own format keeps it.
    let mut again = open_file(&dir, "d.odg", &odg_with_a_vba_file());
    save_as(&mut again, &dir, "e.odg");
    assert!(read_odg(&dir.read("e.odg")).parts.iter().any(|p| &*p.name == "vbaProject.bin"), "an .odg keeps what it holds");
}

#[test]
fn a_vba_file_a_diacraft_drawing_holds_goes_into_no_vsdx_type_without_macros() {
    let dir = Dir::new();
    let mut s = open_file(&dir, "a.diacraft", &diacraft_with_a_part("extras/VBAProject.bin"));
    refused(&mut s, &dir, "b.vsdx");
    let out = run(&mut s, "file.save_as", json!({ "path": dir.path("c.vsdx"), "drop_macros": true }));
    assert_eq!(out["macros_dropped"], 1, "{out}");
    assert!(said_left_out(&out), "{out}");
    let (back, _) = read_vsdx(&dir.read("c.vsdx"));
    assert!(back.parts.iter().all(|p| &*p.name != "extras/VBAProject.bin"), "the part is not in the VSDX file");
    // Its own format keeps it.
    let mut again = open_file(&dir, "d.diacraft", &diacraft_with_a_part("extras/VBAProject.bin"));
    save_as(&mut again, &dir, "e.diacraft");
    let kept = open_file(&dir, "f.diacraft", &dir.read("e.diacraft"));
    let names: Vec<String> = kept.document().unwrap().parts.iter().map(|p| p.name.to_string()).collect();
    assert_eq!(names, ["extras/VBAProject.bin"]);
}

#[test]
fn a_file_named_like_vba_in_a_vsdm_drawing_is_left_out_where_a_project_is() {
    let dir = Dir::new();
    let mut s = open_file(&dir, "a.vsdm", &vsdm_with_a_file_named_like_vba());
    // A `.drawio` file holds no macros.
    refused(&mut s, &dir, "b.drawio");
    // Its own format keeps it.
    save_as(&mut s, &dir, "c.vsdm");
    let (back, _) = read_vsdx(&dir.read("c.vsdm"));
    assert!(back.parts.iter().any(|p| &*p.name == "/visio/vbaProject.bin"), "a type that holds macros keeps it");
    // An `.odg` carries it, and a later Save As that is asked to leave the macros out takes it out of the file.
    let mut first = open_file(&dir, "d.vsdm", &vsdm_with_a_file_named_like_vba());
    save_as(&mut first, &dir, "e.odg");
    let mut carried_in = open_file(&dir, "f.odg", &dir.read("e.odg"));
    let out = run(&mut carried_in, "file.save_as", json!({ "path": dir.path("g.odg"), "drop_macros": true }));
    assert_eq!(out["macros_dropped"], 1, "{out}");
    assert!(said_left_out(&out), "{out}");
    assert!(read_odg(&dir.read("g.odg")).parts.iter().all(|p| &*p.name != "/visio/vbaProject.bin"), "the file does not hold it");
}

/// A save of what `s` holds into a `.vsdx` file: refused, and with the macros left out, the file has no VBA file and the save says so.
fn goes_into_no_vsdx_type_without_macros(s: &mut diacraft_engine::Session, dir: &Dir, refused_as: &str, dropped_as: &str) {
    refused(s, dir, refused_as);
    let out = run(s, "file.save_as", json!({ "path": dir.path(dropped_as), "drop_macros": true }));
    assert_eq!(out["macros_dropped"], 1, "{out}");
    assert!(said_left_out(&out), "{out}");
    let (back, _) = read_vsdx(&dir.read(dropped_as));
    assert!(back.parts.iter().all(|p| &*p.name != "/visio/vbaProject.bin"), "the file is not in {dropped_as}");
}

#[test]
fn a_file_named_like_vba_in_a_vsdm_drawing_goes_into_no_vsdx_type_without_macros() {
    let dir = Dir::new();
    let mut s = open_file(&dir, "a.vsdm", &vsdm_with_a_file_named_like_vba());
    goes_into_no_vsdx_type_without_macros(&mut s, &dir, "b.vsdx", "c.vsdx");
}

#[test]
fn a_file_named_like_vba_goes_from_a_diacraft_copy_of_a_vsdm_drawing_into_no_vsdx_type_without_macros() {
    let dir = Dir::new();
    let mut first = open_file(&dir, "a.vsdm", &vsdm_with_a_file_named_like_vba());
    save_as(&mut first, &dir, "b.diacraft");
    let mut s = open_file(&dir, "c.diacraft", &dir.read("b.diacraft"));
    goes_into_no_vsdx_type_without_macros(&mut s, &dir, "d.vsdx", "e.vsdx");
}
