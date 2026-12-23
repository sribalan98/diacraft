//! Save As, Save and Export of `.drawio` files, by every route (its; W-R1 and W-R12).
//!
//! What the file holds is the mapping's and the writer's own tests. Here the routes are held: what the answer says, what the session is after, what is on the disk, and what is refused with
//! nothing written. Every drawing is made by code.

use diacraft_doc::PartRole;
use diacraft_engine::file::seams::with_drawio_caps;
use diacraft_engine::{EngineError, Session};
use diacraft_mxfile::write_file::FileLimits;
use diacraft_testkit::package::{MasterSpec, PageSpec, Pkg, VsdxBuilder, shape};
use serde_json::{Value, json};

use crate::support::native_common::{Dir, pinned};
use crate::{Snapshot, check_session, run, snapshot};

/// The relationship type that names a VBA project.
const VBA_REL: &str = "http://schemas.microsoft.com/office/2006/relationships/vbaProject";

/// The parts of the package that hold the project and say it has one.
const PROJECT: &str = "/visio/vbaProject.bin"; // brand-ok: a part name the format defines
const DOCUMENT: &str = "/visio/document.xml"; // brand-ok: a part name the format defines

// ------------------------------------------------------------------------------------------------------------------------------------------------ the drawings

/// A rectangle dropped on page `page` at (`x`, 3).
fn drop_box(s: &mut Session, page: u32, x: f64) {
    run(s, "shape.drop", json!({ "master": "rectangle", "page": page, "x": x, "y": 3.0 }));
}

/// A new drawing of one rectangle, with the clock pinned.
fn drawing() -> Session {
    let mut s = pinned();
    drop_box(&mut s, 1, 2.0);
    s
}

/// A new drawing of two pages, a rectangle on each.
fn two_pages() -> Session {
    let mut s = drawing();
    let added = run(&mut s, "page.add", json!({ "name": "Detail" }));
    let page = u32::try_from(added["id"].as_u64().expect("the page's id")).expect("a page id");
    drop_box(&mut s, page, 4.0);
    s
}

/// A `.vsdm` of one rectangle with a VBA project beside it.
fn vsdm_with_vba() -> Vec<u8> {
    let cells = r#"<Cell N="PinX" V="2"/><Cell N="PinY" V="2"/><Cell N="Width" V="2"/><Cell N="Height" V="1"/><Cell N="LocPinX" V="1"/><Cell N="LocPinY" V="0.5"/>"#;
    VsdxBuilder::new()
        .document_type(diacraft_vsdx::Variant::from_extension("vsdm").expect("a type").content_type())
        .page(PageSpec::new(1, "Page-1").sheet(r#"<Cell N="PageWidth" V="8.5"/><Cell N="PageHeight" V="11"/>"#).shapes(&shape(1, cells)))
        .with(Pkg::new().default_type("bin", "application/vnd.ms-office.vbaProject").part_without_override(PROJECT, b"not code, never run").rel(
            DOCUMENT,
            "rId50",
            VBA_REL,
            "vbaProject.bin",
        ))
        .build()
}

/// Whether the drawing in `s` holds a macro project.
fn holds_macros(s: &Session) -> bool {
    s.document().is_some_and(|doc| doc.parts.iter().any(|part| part.role == PartRole::MacroProject))
}

/// A VSDX drawing with the master "Process" and a shape on one page, written as `name` and opened, so that its file is the drawing's own.
fn opened_with_master(dir: &Dir, name: &str) -> (Session, String, Vec<u8>) {
    let cells = r#"<Cell N="PinX" V="2"/><Cell N="PinY" V="2"/><Cell N="Width" V="2"/><Cell N="Height" V="1"/><Cell N="LocPinX" V="1"/><Cell N="LocPinY" V="0.5"/>"#;
    let mut master = MasterSpec::new(1, "Process");
    master.sheet = Some(r#"<Cell N="PageWidth" V="8.5"/><Cell N="PageHeight" V="11"/>"#.to_owned());
    let bytes = VsdxBuilder::new().master(master.shapes(&shape(1, cells))).page(PageSpec::new(1, "Page-1").shapes(&shape(10, cells))).build();
    let path = dir.write(name, &bytes);
    let mut s = Session::isolated();
    run(&mut s, "file.open", json!({ "path": path }));
    (s, path, bytes)
}

/// Two flowchart shapes on the first page and a second page, saved as `mine.drawio`: its bytes as saved.
fn flowchart_saved_as_drawio(dir: &Dir) -> (Session, String, Vec<u8>) {
    let mut s = pinned();
    run(&mut s, "shape.drop", json!({"page": 1, "stencil": "flowchart", "master": "Process", "x": 2, "y": 8}));
    run(&mut s, "shape.drop", json!({"page": 1, "stencil": "flowchart", "master": "Decision", "x": 5, "y": 8}));
    run(&mut s, "page.add", json!({"name": "Second"}));
    let path = dir.path("mine.drawio");
    run(&mut s, "file.save_as", json!({"path": path}));
    let bytes = std::fs::read(&path).expect("the file");
    (s, path, bytes)
}

// ------------------------------------------------------------------------------------------------------------------------------------------------ what is read back

/// The shapes of each page of the draw.io file at `path`, as `file.open` reads it, and how the open says the file stored it.
fn read_back(path: &str) -> (Vec<usize>, String) {
    let mut s = Session::isolated();
    let result = run(&mut s, "file.open", json!({ "path": path }));
    assert_eq!(result["file"]["variant"], "drawio", "{path}: {result}");
    let shapes = s.document().expect("a drawing").pages.iter().map(|page| page.shapes.len()).collect();
    (shapes, result["file"]["form"].as_str().unwrap_or_default().to_owned())
}

/// The session as it stands but for its journal, which records an export as it records every command that is run.
fn unjournaled(s: &Session) -> Snapshot {
    Snapshot { journal: Vec::new(), ..snapshot(s) }
}

fn status(s: &mut Session) -> Value {
    run(s, "file.status", json!({}))
}

fn text_of(path: &str) -> String {
    String::from_utf8(std::fs::read(path).expect("the file")).expect("a draw.io file is text")
}

fn classes(written: &Value) -> Vec<String> {
    written["notes"].as_array().expect("notes").iter().map(|note| note["class"].as_str().unwrap_or_default().to_owned()).collect()
}

fn exists(path: &str) -> bool {
    std::path::Path::new(path).exists()
}

/// The words of a refusal of a command, whatever kind of error it is.
fn refusal(result: Result<Value, EngineError>) -> String {
    match result {
        Err(error) => error.to_string(),
        Ok(answer) => panic!("expected a refusal, got {answer}"),
    }
}

// ------------------------------------------------------------------------------------------------------------------------------------------------ Save As and Save

/// A Save As of a new drawing to `.drawio` makes the file the drawing's own, the answer says what the write could not keep, no byte of the file is kept, and `file.save`
/// writes it again with the edit. A `.dio` name, in any case, is the same type and says so.
#[test]
fn save_as_writes_a_drawio_file_that_becomes_the_drawings_own_and_save_writes_it_again() {
    let dir = Dir::new();
    let mut s = drawing();
    let path = dir.path("a.drawio");
    let saved = run(&mut s, "file.save_as", json!({ "path": path }));
    assert_eq!((saved["format"].clone(), saved["variant"].clone(), saved["pages"].clone()), (json!("drawio"), json!("drawio"), json!(1)), "{saved}");
    assert_eq!(saved["dirty"], false);
    assert_eq!((saved["written"]["name"].clone(), saved["written"]["pages"].clone()), (json!("a.drawio"), json!(1)), "{saved}");
    assert!(classes(&saved["written"]).is_empty(), "a rectangle is kept whole: {saved}");
    assert_eq!(saved["bytes"], json!(std::fs::metadata(&path).expect("the file").len()), "the file that was written: {saved}");
    assert_eq!(status(&mut s), json!({ "dirty": false, "has_file": true, "format": "drawio", "variant": "drawio", "kind": "drawing" }));
    assert_eq!(s.path(), Some(std::path::Path::new(&path)));
    assert!(s.source().is_some_and(|file| file.bytes().is_empty()), "the session keeps no byte of a draw.io file (NP10)");
    assert!(s.save_as_allows("drawio") && s.save_as_allows("DIO"));

    drop_box(&mut s, 1, 5.0);
    assert_eq!(status(&mut s)["dirty"], true);
    let again = run(&mut s, "file.save", json!({}));
    assert_eq!(
        (again["format"].clone(), again["variant"].clone(), again["dirty"].clone()),
        (json!("drawio"), json!("drawio"), json!(false)),
        "{again}"
    );
    assert_eq!(again["written"]["name"], "a.drawio");
    assert_eq!(status(&mut s)["dirty"], false);
    assert_eq!(read_back(&path).0, [2], "the edit is in the file");

    let upper = dir.path("b.DIO");
    let saved = run(&mut s, "file.save_as", json!({ "path": upper }));
    assert_eq!((saved["format"].clone(), saved["variant"].clone()), (json!("drawio"), json!("dio")), "{saved}");
    assert_eq!(status(&mut s)["variant"], "dio");
    assert_eq!(s.path(), Some(std::path::Path::new(&upper)));
    assert_eq!(check_session(&s), Ok(()));
}

/// `compressed` is the form of the Save As, and `file.save` writes the file again in that form until a Save As says otherwise. The default is plain.
#[test]
fn save_keeps_the_form_of_the_save_as_that_made_the_file() {
    let dir = Dir::new();
    let mut s = two_pages();
    let (packed, plain) = (dir.path("packed.drawio"), dir.path("plain.drawio"));
    run(&mut s, "file.save_as", json!({ "path": packed, "compressed": true }));
    assert!(text_of(&packed).contains("compressed=\"true\""));
    assert_eq!(read_back(&packed), (vec![1, 1], "compressed".to_owned()));
    drop_box(&mut s, 1, 6.0);
    run(&mut s, "file.save", json!({}));
    assert_eq!(read_back(&packed), (vec![2, 1], "compressed".to_owned()), "compressed again");

    run(&mut s, "file.save_as", json!({ "path": plain }));
    assert!(text_of(&plain).contains("compressed=\"false\""), "plain unless asked");
    drop_box(&mut s, 1, 7.0);
    run(&mut s, "file.save", json!({}));
    assert_eq!(read_back(&plain), (vec![3, 1], "plain".to_owned()));
    assert_eq!(read_back(&packed).0, [2, 1], "the first file was not written again");
}

/// A `compressed` that is no true or false is refused, and nothing is written.
#[test]
fn compressed_must_be_true_or_false() {
    let dir = Dir::new();
    let mut s = drawing();
    let path = dir.path("a.drawio");
    for command in ["file.save_as", "file.export"] {
        match s.execute(command, &json!({ "path": path, "compressed": "yes" })) {
            Err(EngineError::BadParams { msg, .. }) => assert_eq!(msg, "`compressed` must be true or false", "{command}"),
            other => panic!("{command}: {other:?}"),
        }
    }
    assert!(!exists(&path));
}

/// The words of a name that is no type list `.drawio`, and a drawing that stands on a `.drawio` is written as any new drawing is in the other formats, from the model.
#[test]
fn a_drawing_that_stands_on_a_drawio_file_is_saved_as_the_other_types_from_the_model() {
    let dir = Dir::new();
    let mut s = drawing();
    let words = refusal(s.execute("file.save_as", &json!({ "path": dir.path("a.txt") })));
    assert!(words.contains("the file name must end in") && words.contains(".otg, .drawio, .drawio.svg, .drawio.png or .excalidraw"), "{words}");
    run(&mut s, "file.save_as", json!({ "path": dir.path("a.drawio") }));
    for (name, writer, format, variant) in [
        ("b.vsdx", "vsdx_model", "vsdx", "vsdx"),
        ("b.odg", "odg_model", "odg", "odg"),
        ("b.diacraft", "diacraft", "diacraft", "diacraft"),
        ("b.drawio", "drawio_model", "drawio", "drawio"),
    ] {
        let before = (status(&mut s), snapshot(&s));
        let checked = run(&mut s, "file.check_compatibility", json!({ "path": dir.path(name) }));
        assert_eq!(
            (checked["writer"].clone(), checked["format"].clone(), checked["variant"].clone()),
            (json!(writer), json!(format), json!(variant)),
            "{name}: {checked}"
        );
        assert!(!exists(&dir.path(name)), "{name}: nothing is written");
        assert_eq!((status(&mut s), snapshot(&s)), before, "{name}: nothing in the session changed");
    }
    let saved = run(&mut s, "file.save_as", json!({ "path": dir.path("b.vsdx") }));
    assert_eq!(saved["variant"], "vsdx");
    assert_eq!(status(&mut s)["format"], "vsdx");
}

/// A VSDX drawing's file that is called `.drawio` is no draw.io file to save: `file.save` refuses it with the way out, and leaves it as it was.
#[test]
fn save_of_another_formats_file_called_drawio_is_refused_with_the_way_out() {
    let dir = Dir::new();
    let path = dir.write("plan.drawio", &crate::support::native_common::vsdx_drawing());
    let mut s = Session::isolated();
    run(&mut s, "file.open", json!({ "path": path, "edit_template": true }));
    let before = std::fs::read(&path).expect("the file");
    let words = refusal(s.execute("file.save", &json!({})));
    assert!(words.contains("use file.save_as"), "{words}");
    assert_eq!(std::fs::read(&path).expect("the file"), before);
}

/// An opened draw.io file is a new drawing (`file.save` refused), and a Save As to the file it came from replaces it, which is then the drawing's own.
#[test]
fn an_opened_drawio_file_is_a_new_drawing_until_a_save_as_makes_it_the_drawings_own() {
    let dir = Dir::new();
    let mut s = drawing();
    let path = dir.path("flow.drawio");
    run(&mut s, "file.save_as", json!({ "path": path, "compressed": true }));
    let mut again = Session::isolated();
    let opened = run(&mut again, "file.open", json!({ "path": path }));
    assert_eq!(opened["file"]["form"], "compressed");
    assert_eq!(status(&mut again)["has_file"], false);
    assert!(refusal(again.execute("file.save", &json!({}))).contains("has no file yet"));
    drop_box(&mut again, 1, 6.0);
    run(&mut again, "file.save_as", json!({ "path": path, "compressed": true }));
    assert_eq!(status(&mut again)["format"], "drawio");
    assert_eq!(read_back(&path), (vec![2], "compressed".to_owned()));
}

/// A `.drawio` that something else changed on the disk after it was written is saved over only with `force`.
#[test]
fn a_drawio_file_changed_on_the_disk_is_saved_over_only_with_force() {
    let dir = Dir::new();
    let mut s = drawing();
    let path = dir.path("a.drawio");
    run(&mut s, "file.save_as", json!({ "path": path }));
    std::fs::write(&path, b"another program's words, and a different length").expect("a write");
    drop_box(&mut s, 1, 6.0);
    assert!(matches!(s.execute("file.save", &json!({})), Err(EngineError::ChangedOnDisk { .. })));
    assert_eq!(std::fs::read(&path).expect("the file"), b"another program's words, and a different length");
    run(&mut s, "file.save", json!({ "force": true }));
    assert_eq!(read_back(&path).0, [2]);
}

// ------------------------------------------------------------------------------------------------------------------------------------------------ Export

/// An export writes every page and changes nothing: no undo step, the drawing is no more saved and no less than before, and its own file is its own. `page` is ignored, and
/// the pictures' own options are refused.
#[test]
fn export_writes_a_copy_with_every_page_and_changes_nothing_in_the_drawing() {
    let dir = Dir::new();
    let mut s = two_pages();
    run(&mut s, "file.save_as", json!({ "path": dir.path("a.diacraft") }));
    let (out, other) = (dir.path("b.drawio"), dir.path("c.drawio"));
    let before = (status(&mut s), unjournaled(&s));
    let exported = run(&mut s, "file.export", json!({ "path": out, "page": 2 }));
    assert_eq!(
        (exported["format"].clone(), exported["variant"].clone(), exported["pages"].clone()),
        (json!("drawio"), json!("drawio"), json!(2)),
        "{exported}"
    );
    assert_eq!((exported["written"]["name"].clone(), exported["written"]["pages"].clone()), (json!("b.drawio"), json!(2)), "{exported}");
    assert_eq!((status(&mut s), unjournaled(&s)), before, "an export changes nothing: no undo step, no revision, the same drawing and file");
    assert_eq!(status(&mut s)["format"], "diacraft");
    assert_eq!(read_back(&out), (vec![1, 1], "plain".to_owned()), "every page, whatever page was named");

    for (key, value) in [("dpi", json!(96)), ("text", json!("outlines")), ("transparent", json!(true)), ("transparent", json!(false))] {
        let mut params = json!({ "path": other });
        params[key] = value.clone();
        match s.execute("file.export", &params) {
            Err(EngineError::BadParams { msg, .. }) => assert!(msg.contains(&format!("`{key}`")), "{key}: {msg}"),
            other => panic!("{key} {value}: {other:?}"),
        }
        assert!(!exists(&other), "{key}: nothing is written");
    }

    run(&mut s, "file.export", json!({ "path": other, "compressed": true }));
    assert_eq!(read_back(&other), (vec![1, 1], "compressed".to_owned()));
    // An unsaved drawing is as unsaved after an export as before.
    drop_box(&mut s, 1, 6.0);
    run(&mut s, "file.export", json!({ "path": out }));
    assert_eq!(status(&mut s)["dirty"], true);
    assert_eq!(check_session(&s), Ok(()));
}

/// The drawing's own file is never written by an export, under any spelling of its path.
#[test]
fn an_export_never_writes_the_drawings_own_file() {
    let dir = Dir::new();
    let mut s = drawing();
    let path = dir.path("a.drawio");
    run(&mut s, "file.save_as", json!({ "path": path }));
    drop_box(&mut s, 1, 6.0);
    let before = std::fs::read(&path).expect("the file");
    for spelling in [path.clone(), dir.path("./a.drawio")] {
        let words = refusal(s.execute("file.export", &json!({ "path": spelling })));
        assert!(words.contains("the drawing's own file"), "{words}");
    }
    assert_eq!(std::fs::read(&path).expect("the file"), before);
}

/// An export from a master window, and through `document.run` in one, never writes the drawing's own `.drawio` file.
#[test]
fn an_export_from_a_master_window_never_writes_the_drawings_own_file() {
    let dir = Dir::new();
    let (mut s, path, before) = flowchart_saved_as_drawio(&dir);
    let opened = run(&mut s, "master.edit", json!({ "master": "Process" }));
    assert_eq!(opened["document"], "master:1");
    let words = refusal(s.execute("file.export", &json!({ "path": path })));
    assert!(words.contains("the drawing's own file"), "{words}");
    assert_eq!(std::fs::read(&path).expect("the file"), before);

    run(&mut s, "document.activate", json!({ "document": "drawing" }));
    let words = refusal(s.execute("document.run", &json!({ "document": "master:1", "command": "file.export", "params": { "path": path } })));
    assert!(words.contains("the drawing's own file"), "{words}");
    assert_eq!(std::fs::read(&path).expect("the file"), before);
}

/// A report export from a master window never writes the drawing's own file, named like a CSV.
#[test]
fn a_report_export_from_a_master_window_never_writes_the_drawings_own_file() {
    let dir = Dir::new();
    let (mut s, path, before) = opened_with_master(&dir, "mine.csv");
    let opened = run(&mut s, "master.edit", json!({ "master": "Process" }));
    assert_eq!(opened["document"], "master:1");
    let words = refusal(s.execute("report.export", &json!({ "report": "inventory", "path": path })));
    assert!(words.contains("the drawing's own file"), "{words}");
    assert_eq!(std::fs::read(&path).expect("the file"), before);
}

/// A print from a master window never writes the drawing's own file, named like a PDF.
#[test]
fn a_print_from_a_master_window_never_writes_the_drawings_own_file() {
    let dir = Dir::new();
    let (mut s, path, before) = opened_with_master(&dir, "mine.pdf");
    let opened = run(&mut s, "master.edit", json!({ "master": "Process" }));
    assert_eq!(opened["document"], "master:1");
    let words = refusal(s.execute("file.print", &json!({ "path": path })));
    assert!(words.contains("the drawing's own file"), "{words}");
    assert_eq!(std::fs::read(&path).expect("the file"), before);
}

// ------------------------------------------------------------------------------------------------------------------------------------------------ what is refused

/// W-R12: a refusal of the writer's caps writes nothing: a file that was there is as it was, byte for byte, and the drawing stands where it did. The caps are held small here.
#[test]
fn a_refusal_of_the_writers_caps_leaves_the_file_there_as_it_was() {
    let dir = Dir::new();
    let mut s = two_pages();
    let path = dir.path("a.drawio");
    std::fs::write(&path, b"another file, kept").expect("a write");
    let caps = FileLimits { max_pages: 1, ..FileLimits::default() };
    for command in ["file.save_as", "file.export"] {
        let before = (status(&mut s), snapshot(&s));
        let words = refusal(with_drawio_caps(caps, || s.execute(command, &json!({ "path": path }))));
        assert!(words.contains("pages"), "{command}: {words}");
        assert_eq!(std::fs::read(&path).expect("the file"), b"another file, kept", "{command}");
        assert_eq!((status(&mut s), snapshot(&s)), before, "{command}: nothing in the session changed");
    }
    // The caps were the test's alone: the same save is written once they are given back.
    run(&mut s, "file.save_as", json!({ "path": path }));
    assert_eq!(read_back(&path).0, [1, 1]);
}

/// A stencil is not saved as a draw.io diagram, by Save As or by an export, and `save_as_allows` says so for both names. Nothing is written.
#[test]
fn a_stencil_is_not_saved_as_a_drawio_diagram() {
    let dir = Dir::new();
    for stencil in ["s.diacraft-stencil", "s.vssx", "s.vssm"] {
        let mut s = drawing();
        run(&mut s, "file.save_as", json!({ "path": dir.path(stencil) }));
        let out = dir.path(&format!("{stencil}.drawio"));
        assert!(!s.save_as_allows("drawio") && !s.save_as_allows("dio"), "{stencil}");
        match s.execute("file.save_as", &json!({ "path": out })) {
            Err(EngineError::BadParams { msg, .. }) => assert_eq!(msg, "a stencil is not saved as a draw.io diagram", "{stencil}"),
            other => panic!("{stencil}: {other:?}"),
        }
        let words = refusal(s.execute("file.export", &json!({ "path": out })));
        assert!(words.contains("a stencil is not saved as a draw.io diagram"), "{stencil}: {words}");
        assert!(!exists(&out), "{stencil}: nothing is written");
    }
}

/// A drawing that holds a macro project is saved as `.drawio` only with `drop_macros`, which every later save into that file keeps to, and the drawing keeps the project. An
/// export leaves it out and says so in the summary, and a save says nothing of it.
#[test]
fn a_macro_project_is_left_out_by_choice_and_the_drawing_keeps_it() {
    let dir = Dir::new();
    let path = dir.write("m.vsdm", &vsdm_with_vba());
    let mut s = pinned();
    run(&mut s, "file.open", json!({ "path": path }));
    assert!(holds_macros(&s), "the drawing holds the project");
    let out = dir.path("m.drawio");
    match s.execute("file.save_as", &json!({ "path": out })) {
        Err(EngineError::MacrosNotAllowed { msg, .. }) => {
            assert!(msg.contains("macro project") && msg.contains("a .drawio file cannot hold"), "{msg}");
        }
        other => panic!("{other:?}"),
    }
    assert!(!exists(&out), "nothing is written");
    assert_eq!(status(&mut s)["format"], "vsdx", "the drawing stands where it did");

    let exported = run(&mut s, "file.export", json!({ "path": dir.path("x.drawio") }));
    assert_eq!(classes(&exported["written"]), ["drawio_write_macros_left_out"], "{exported}");
    assert!(holds_macros(&s));

    let saved = run(&mut s, "file.save_as", json!({ "path": out, "drop_macros": true }));
    assert_eq!(saved["macros_dropped"], 1, "{saved}");
    assert!(!classes(&saved["written"]).contains(&"drawio_write_macros_left_out".to_owned()), "chosen, not a loss to tell: {saved}");
    assert!(holds_macros(&s), "the drawing keeps the project");
    drop_box(&mut s, 1, 6.0);
    let again = run(&mut s, "file.save", json!({}));
    assert!(!classes(&again["written"]).contains(&"drawio_write_macros_left_out".to_owned()), "{again}");
    assert!(holds_macros(&s));
    assert_eq!(read_back(&out).0, [2]);
    // The project is the drawing's still, and a file of a type that holds one is written with it.
    run(&mut s, "file.save_as", json!({ "path": dir.path("kept.vsdm") }));
    let mut again = Session::isolated();
    run(&mut again, "file.open", json!({ "path": dir.path("kept.vsdm") }));
    assert!(holds_macros(&again));
}

/// An embedded object is written as its picture, so `drop_objects` is accepted and changes nothing.
#[test]
fn drop_objects_is_accepted_and_changes_nothing() {
    let dir = Dir::new();
    let mut s = drawing();
    let (with, without) = (dir.path("with.drawio"), dir.path("without.drawio"));
    run(&mut s, "file.save_as", json!({ "path": without }));
    run(&mut s, "file.save_as", json!({ "path": with, "drop_objects": true }));
    assert_eq!(text_of(&with), text_of(&without));
}

/// W-R1: `file.check_compatibility` of a `.drawio` makes the file the save would make, and writes nothing.
#[test]
fn check_compatibility_of_a_drawio_answers_with_the_writer_and_writes_nothing() {
    let dir = Dir::new();
    let mut s = drawing();
    let path = dir.path("a.drawio");
    let checked = run(&mut s, "file.check_compatibility", json!({ "path": path }));
    assert_eq!(
        (checked["writer"].clone(), checked["format"].clone(), checked["checked"].clone()),
        (json!("drawio_model"), json!("drawio"), Value::Null)
    );
    assert!(checked["bytes"].as_u64().is_some_and(|n| n > 0), "{checked}");
    assert!(!exists(&path));
    assert_eq!(status(&mut s)["has_file"], false);
    let saved = run(&mut s, "file.save_as", json!({ "path": path }));
    assert_eq!(saved["bytes"], checked["bytes"], "what the check answers is what the save writes");
    drop_box(&mut s, 1, 5.0);
    let own = run(&mut s, "file.check_compatibility", json!({}));
    assert_eq!(own["writer"], "drawio_model", "as file.save writes it: {own}");
}
