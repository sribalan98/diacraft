//! The window saves and exports draw.io diagrams (its).
//!
//! The engine writes the files; the window offers the type, asks before it replaces a file, keeps the compressed form of a diagram that came compressed, and shows the engine's summary of
//! what a write could not keep (`diacraft_engine::drawiofile::written::words`: a second session that makes the same write is the oracle, the window keeps no sentence of its own). Dialogs are
//! stood in for by pickers of the test's own; the browser's way (no dialog of the desktop's, files in the engine's memory) by a host of the test's own. No file outside a scratch folder is
//! touched, and no clipboard.

use std::collections::VecDeque;
use std::path::{Path, PathBuf};
use std::sync::mpsc::{Receiver, channel};
use std::sync::{Arc, Mutex};

use diacraft_engine::Session;
use diacraft_engine::drawiofile::written::{Written, words};
use diacraft_engine::memfs::{self, Keep};
use diacraft_testkit::mxfile::{compressed_page, mxfile, plain_page};
use diacraft_testkit::package::{PageSpec, Pkg, VsdxBuilder, shape};
use diacraft_ui_egui::{Delivered, ExportPicker, FileHost, FilePicker, SavePicker, SaveRequest, Want, place};
use egui::{Context, Key, vec2};
use egui_kittest::kittest::Queryable;
use serde_json::json;

use crate::edit::text::editing::{drag_tile_to, edit_window_with, key, key_without_waiting};
use crate::files::fixture;
use crate::files::saving::{ctrl, ctrl_shift};
use crate::stencils::stencil_files::write_stencil;
use crate::support::{Rest, TempDir, Window, call, controlled_with, press, run_command};

/// The label of the type, the owner's words.
const LABEL: &str = "draw.io diagram (.drawio)"; // brand-ok: a test names the label to hold it

// ------------------------------------------------------------------------------------------------------------------------------------------------ the macro project

const VBA_REL: &str = "http://schemas.microsoft.com/office/2006/relationships/vbaProject";

// ------------------------------------------------------------------------------------------------------------------------------------------------ diagrams inside pictures

/// The labels of the two image types.
const SVG_LABEL: &str = "draw.io diagram in an SVG image (.drawio.svg)"; // brand-ok: a test names the label to hold it
const PNG_LABEL: &str = "draw.io diagram in a PNG image (.drawio.png)"; // brand-ok: a test names the label to hold it

// ------------------------------------------------------------------------------------------------------------------------------------------------ the browser's way

/// Memory files for this thread while a test runs, and nothing left in the store after it.
struct Memory;

/// The page, as a test stands in for it: a choice of a file to open, and what is delivered. It has no dialog of its own to name a save, so the window asks with its name card.
#[derive(Default)]
struct Page {
    picks: Mutex<VecDeque<(String, Vec<u8>)>>,
    delivered: Mutex<Vec<(String, Vec<u8>)>>,
}

// ------------------------------------------------------------------------------------------------------------------------------------------------ the dialogs

pub(crate) type Asked = Arc<Mutex<Vec<SaveRequest>>>;

impl Memory {
    fn on() -> Memory {
        memfs::use_on_this_thread(true);
        memfs::clear();
        Memory
    }
}

impl Drop for Memory {
    fn drop(&mut self) {
        memfs::use_on_this_thread(false);
    }
}

impl FileHost for Page {
    fn choose(&self, ctx: &Context, _want: Want) -> Receiver<Option<PathBuf>> {
        let (tx, rx) = channel();
        let answer = self.picks.lock().unwrap().pop_front().map(|(name, bytes)| {
            let path = place(&name);
            memfs::put(&path, bytes, Keep::Once).unwrap();
            path
        });
        tx.send(answer).unwrap();
        ctx.request_repaint();
        rx
    }

    fn deliver(&self, ctx: &Context, path: &Path) -> Receiver<Result<Delivered, String>> {
        let (tx, rx) = channel();
        let name = path.file_name().unwrap().to_string_lossy().into_owned();
        let answer = match memfs::take(path) {
            Some(bytes) => {
                self.delivered.lock().unwrap().push((name, bytes));
                Ok(Delivered::Downloaded)
            }
            None => Err("there was nothing to hand over.".to_owned()),
        };
        tx.send(answer).unwrap();
        ctx.request_repaint();
        rx
    }

    fn dropped(&self) -> Vec<diacraft_ui_egui::DroppedFile> {
        Vec::new()
    }

    fn refusals(&self) -> Vec<String> {
        Vec::new()
    }

    fn release(&self, path: &Path) {
        memfs::remove(path);
    }
}

// ------------------------------------------------------------------------------------------------------------------------------------------------ the diagrams

/// A shape `id` at (`x`, `y`) in px.
fn vtx(id: &str, x: f64, y: f64) -> String {
    format!(
        "<mxCell id=\"{id}\" value=\"\" style=\"\" vertex=\"1\" parent=\"1\"><mxGeometry x=\"{x}\" y=\"{y}\" width=\"120\" height=\"60\" as=\"geometry\"/></mxCell>"
    )
}

/// A diagram of two boxes, plain.
fn plain_diagram() -> Vec<u8> {
    mxfile(&[plain_page("Page-1", &[vtx("a", 80.0, 80.0), vtx("b", 360.0, 80.0)].concat())]).into_bytes()
}

/// The same drawing, with its pages compressed.
fn compressed_diagram() -> Vec<u8> {
    mxfile(&[compressed_page("Page-1", &[vtx("a", 80.0, 80.0), vtx("b", 360.0, 80.0)].concat())]).into_bytes()
}

/// How a diagram file stores its drawing, as the engine reads it back: `plain` or `compressed`.
fn form_of(bytes_at: &Path) -> String {
    let mut s = Session::new();
    let result = s.execute("file.open", &json!({"path": bytes_at.to_str().unwrap()})).unwrap();
    result["file"]["form"].as_str().unwrap_or_default().to_owned()
}

/// The session that opens a delivered file: this thread's files are in memory while a page is stood in for, so the bytes are put there, and not on the disk.
fn open_delivered(bytes: &[u8]) -> (Session, serde_json::Value) {
    let path = place("delivered.drawio");
    memfs::put(&path, bytes.to_vec(), Keep::Once).unwrap();
    let mut s = Session::new();
    let result = s.execute("file.open", &json!({"path": path.to_str().unwrap()})).unwrap();
    (s, result)
}

/// How many pages and shapes a diagram file has when the engine opens it.
fn read_back(path: &Path) -> Vec<usize> {
    let mut s = Session::new();
    s.execute("file.open", &json!({"path": path.to_str().unwrap()})).unwrap();
    s.document().unwrap().pages.iter().map(|p| p.shapes.len()).collect()
}

/// A Save dialog that answers each of `answers` in turn, remembering what it was asked; nothing once they are used up.
fn save_picker(answers: Vec<Option<PathBuf>>, asked: &Asked) -> SavePicker {
    let asked = Arc::clone(asked);
    let queue = Arc::new(Mutex::new(answers.into_iter().collect::<VecDeque<_>>()));
    Arc::new(move |request| {
        asked.lock().unwrap().push(request);
        queue.lock().unwrap().pop_front().flatten()
    })
}

fn open_picker(paths: Vec<PathBuf>) -> FilePicker {
    let queue = Arc::new(Mutex::new(paths.into_iter().collect::<VecDeque<_>>()));
    Arc::new(move || queue.lock().unwrap().pop_front())
}

pub(crate) fn export_picker(answer: PathBuf, asked: &Arc<Mutex<Vec<String>>>) -> ExportPicker {
    let asked = Arc::clone(asked);
    Arc::new(move |suggestion| {
        asked.lock().unwrap().push(suggestion);
        Some(answer.clone())
    })
}

/// A window whose Open dialog answers `files` in turn and whose Save dialog answers `answers` in turn.
pub(crate) fn window_with(files: Vec<PathBuf>, answers: Vec<Option<PathBuf>>, asked: &Asked) -> Window {
    let (open, save) = (open_picker(files), save_picker(answers, asked));
    edit_window_with([1280.0, 900.0], |app| app.with_file_picker(open).with_save_picker(save))
}

/// Ctrl+F12: the dialog answers, and the file it names is read and shown.
pub(crate) fn open_with_the_dialog(w: &mut Window) {
    key_without_waiting(w, Key::F12, ctrl());
    w.rest();
    assert!(w.state().open_error().is_none(), "{:?}", w.state().open_error());
}

pub(crate) fn extensions(request: &SaveRequest) -> Vec<&'static str> {
    request.kinds.iter().map(|k| k.extension).collect()
}

pub(crate) fn last(asked: &Asked) -> SaveRequest {
    asked.lock().unwrap().last().expect("the Save dialog was asked").clone()
}

/// Ctrl+S, and the dialog and the save that follow.
pub(crate) fn save(w: &mut Window) {
    key_without_waiting(w, Key::S, ctrl());
    w.rest();
}

pub(crate) fn save_as(w: &mut Window) {
    key_without_waiting(w, Key::S, ctrl_shift());
    w.rest();
}

/// The save note on the screen, as the window keeps it.
pub(crate) fn note(w: &Window) -> Vec<String> {
    w.state().save_note().map(<[String]>::to_vec).unwrap_or_default()
}

// ------------------------------------------------------------------------------------------------------------------------------------------------ the kinds

/// A new drawing is offered the type after the OpenDocument kinds and before the VSDX ones, under the owner's label.
#[test]
fn a_new_drawing_is_offered_the_diagram_type_after_the_opendocument_kinds() {
    let asked = Asked::default();
    let mut w = window_with(Vec::new(), vec![None], &asked);
    save(&mut w);
    let request = last(&asked);
    assert_eq!(
        extensions(&request),
        [
            "diacraft",
            "diacraft-template",
            "odg",
            "otg",
            "drawio",
            "drawio.svg",
            "drawio.png",
            "excalidraw",
            "vsdx",
            "vsdm",
            "vssx",
            "vssm",
            "vstx",
            "vstm"
        ],
        "{request:?}"
    );
    assert_eq!(request.kinds.iter().find(|k| k.extension == "drawio").map(|k| k.label), Some(LABEL));
    assert_eq!(request.name, "Drawing1.diacraft", "a new drawing keeps today's rules");
}

/// A stencil is never offered the type.
#[test]
fn a_stencil_is_not_offered_the_diagram_type() {
    let dir = TempDir::new("drawio-stencil");
    let asked = Asked::default();
    let mut w = window_with(vec![write_stencil(&dir, "Mine.vssx")], vec![None], &asked);
    open_with_the_dialog(&mut w);
    save_as(&mut w);
    assert!(!extensions(&last(&asked)).contains(&"drawio"), "{:?}", extensions(&last(&asked)));
}

/// The Save of a drawing opened from a diagram offers the type first, named `<stem>.drawio` in the file's folder; the person may pick another type, and the next drawing
/// is a `.diacraft` one again.
#[test]
fn an_opened_diagram_is_offered_its_own_type_first_in_its_folder_and_a_new_drawing_is_not() {
    let dir = TempDir::new("drawio-own");
    let path = fixture::write(dir.path(), "flow.drawio", &plain_diagram());
    let asked = Asked::default();
    let mut w = window_with(vec![path], vec![None, None, None], &asked);
    open_with_the_dialog(&mut w);
    save(&mut w);
    let request = last(&asked);
    assert_eq!(request.name, "flow.drawio");
    assert_eq!(
        extensions(&request),
        [
            "drawio",
            "diacraft",
            "diacraft-template",
            "odg",
            "otg",
            "drawio.svg",
            "drawio.png",
            "excalidraw",
            "vsdx",
            "vsdm",
            "vssx",
            "vssm",
            "vstx",
            "vstm"
        ]
    );
    assert_eq!(request.directory.as_deref(), Some(dir.path()), "in the folder the diagram came from");
    // A cancelled dialog changes nothing: the next Save asks the same.
    save_as(&mut w);
    assert_eq!(last(&asked).name, "flow.drawio");
    // The next drawing is not one made of a diagram.
    run_command(&mut w, "file.new", json!({}));
    save(&mut w);
    let request = last(&asked);
    assert!(request.name.ends_with(".diacraft"), "{}", request.name);
    assert_eq!(extensions(&request)[0], "diacraft");
}

/// A diagram called `.dio` is saved under `.drawio`, and a stem that holds a dot keeps it.
#[test]
fn the_suggested_name_keeps_a_dotted_stem_and_ends_in_drawio() {
    let dir = TempDir::new("drawio-dotted");
    let path = fixture::write(dir.path(), "plan.v2.dio", &plain_diagram());
    let asked = Asked::default();
    let mut w = window_with(vec![path], vec![None], &asked);
    open_with_the_dialog(&mut w);
    save(&mut w);
    assert_eq!(last(&asked).name, "plan.v2.drawio");
    assert_eq!(extensions(&last(&asked))[0], "drawio");
}

// ------------------------------------------------------------------------------------------------------------------------------------------------ the form

/// A diagram that came compressed is saved compressed, by Save As and by every Save after it.
#[test]
fn a_compressed_diagram_is_saved_compressed() {
    let dir = TempDir::new("drawio-compressed");
    let source = fixture::write(dir.path(), "flow.drawio", &compressed_diagram());
    let (first, second) = (dir.file("out.drawio"), dir.file("again.drawio"));
    let asked = Asked::default();
    let mut w = window_with(vec![source], vec![Some(first.clone()), Some(second.clone())], &asked);
    open_with_the_dialog(&mut w);
    save(&mut w);
    assert_eq!(form_of(&first), "compressed", "the Save of the opened diagram");
    assert!(w.state().session().path().is_some_and(|p| p == first), "the file is the drawing's own now");
    drag_tile_to(&mut w, "Rectangle", 4.0, 4.0);
    save(&mut w);
    assert_eq!(form_of(&first), "compressed", "a Save keeps the form");
    assert_eq!(read_back(&first), [3], "and writes the edit");
    save_as(&mut w);
    assert_eq!(form_of(&second), "compressed", "a Save As of the same drawing keeps it too");
}

/// A diagram that came plain is saved plain, and a drawing that never came from a diagram is plain.
#[test]
fn a_plain_diagram_and_a_new_drawing_are_saved_plain() {
    let dir = TempDir::new("drawio-plain");
    let source = fixture::write(dir.path(), "flow.drawio", &plain_diagram());
    let (out, new_out) = (dir.file("out.drawio"), dir.file("new.drawio"));
    let asked = Asked::default();
    let mut w = window_with(vec![source], vec![Some(out.clone()), Some(new_out.clone())], &asked);
    open_with_the_dialog(&mut w);
    save(&mut w);
    assert_eq!(form_of(&out), "plain");
    run_command(&mut w, "file.new", json!({}));
    drag_tile_to(&mut w, "Rectangle", 4.0, 4.0);
    save_as(&mut w);
    assert_eq!(form_of(&new_out), "plain");
}

/// Save As onto the diagram the drawing came from is the dialog's question to ask; once answered, the file is written and is the drawing's own.
#[test]
fn saving_onto_the_diagram_it_came_from_makes_it_the_drawings_own_file() {
    let dir = TempDir::new("drawio-onto");
    let source = fixture::write(dir.path(), "flow.drawio", &plain_diagram());
    let asked = Asked::default();
    let mut w = window_with(vec![source.clone()], vec![Some(source.clone())], &asked);
    open_with_the_dialog(&mut w);
    drag_tile_to(&mut w, "Rectangle", 4.0, 4.0);
    save(&mut w);
    assert_eq!(read_back(&source), [3]);
    assert!(!w.state().is_dirty());
    assert_eq!(w.state().window_title(), "flow.drawio - DiaCraft");
}

/// A name the dialog returned with no type gets `.drawio` for a drawing made of a diagram, and the window asks before it replaces the file that is there (M2).
#[test]
fn a_name_without_a_type_gets_drawio_and_a_file_there_is_asked_about() {
    let dir = TempDir::new("drawio-notype");
    let source = fixture::write(dir.path(), "flow.drawio", &plain_diagram());
    let bare = dir.file("flow");
    let asked = Asked::default();
    let mut w = window_with(vec![source.clone()], vec![Some(bare)], &asked);
    open_with_the_dialog(&mut w);
    let before = std::fs::read(&source).unwrap();
    save(&mut w);
    assert!(w.state().replace_prompt_open(), "the file the window named is there");
    assert_eq!(std::fs::read(&source).unwrap(), before, "nothing is written without the answer");
    press(&mut w, "replace.replace");
    w.rest();
    assert_ne!(std::fs::read(&source).unwrap(), before);
}

// ------------------------------------------------------------------------------------------------------------------------------------------------ the summary

/// A drawing of one rectangle with a fill pattern, saved as a diagram: what a second session says of the same write.
fn pattern_words(path: &Path) -> Vec<String> {
    let mut s = Session::new();
    s.execute("file.new", &json!({})).unwrap();
    let dropped = s.execute("shape.drop", &json!({"master": "rectangle", "page": 1, "x": 3.0, "y": 3.0})).unwrap();
    s.execute("shape.format", &json!({"ids": [dropped["id"]], "fill_pattern": 2})).unwrap();
    let saved = s.execute("file.save_as", &json!({"path": path.to_str().unwrap()})).unwrap();
    words(&Written::from_json(&saved["written"]).unwrap())
}

/// A rectangle at (`x`, 3) on the first page.
fn drop_box(w: &mut Window, x: f64) -> u64 {
    let dropped = w.state_mut().execute("shape.drop", &json!({"master": "rectangle", "page": 1, "x": x, "y": 3.0})).unwrap();
    w.rest();
    dropped["id"].as_u64().unwrap()
}

fn drop_patterned(w: &mut Window) {
    let id = drop_box(w, 3.0);
    run_command(w, "shape.format", json!({"ids": [id], "fill_pattern": 2}));
}

/// After a Save As `.drawio` the card shows the engine's sentences, the first and the pattern's, and again after a Save; `ui.inspect` has them.
#[test]
fn the_card_after_a_save_says_what_the_file_could_not_keep_and_again_after_the_next_save() {
    let dir = TempDir::new("drawio-card");
    let target = dir.file("plan.drawio");
    let asked = Asked::default();
    let picker = save_picker(vec![Some(target.clone())], &asked);
    let (mut w, tx) = controlled_with(move |app| app.with_save_picker(picker));
    run_command(&mut w, "file.new", json!({}));
    drop_patterned(&mut w);
    save_as(&mut w);
    // The oracle writes under the same name, in a folder of its own, so the words name the same file.
    std::fs::create_dir_all(dir.file("oracle")).unwrap();
    let expected = pattern_words(&dir.file("oracle").join("plan.drawio"));
    assert_eq!(expected.len(), 2, "{expected:?}");
    assert_eq!(expected[1], "1 shape with a fill pattern was saved with a solid fill.");
    assert!(expected[0].contains("plan.drawio"), "{expected:?}");
    assert_eq!(note(&w), expected);
    for sentence in &expected {
        assert_eq!(w.query_all_by_label_contains(sentence).count(), 1, "on the screen once: {sentence}");
    }
    assert!(w.state().element("save-note").is_some() && w.state().element("save-note.dismiss").is_some());
    assert!(!w.state().is_modal_open(), "the card is no modal");
    let told = call(&mut w, &tx, "ui.inspect", json!({})).unwrap();
    assert_eq!(told["saveNote"], json!(expected), "{told}");
    // Closed, then shown again by the next Save.
    press(&mut w, "save-note.dismiss");
    assert!(w.state().save_note().is_none());
    drop_box(&mut w, 6.0);
    save(&mut w);
    assert_eq!(note(&w), expected, "a Save shows it again");
    assert_eq!(asked.lock().unwrap().len(), 1, "and asked for no name");
    assert_eq!(w.state().ui_panics(), 0);
}

/// The card of an import says Save asks before it replaces the file it came from, which is past once the drawing has been saved as a diagram: it goes then, and stays for a save of
/// another type.
#[test]
fn the_import_card_goes_after_a_diagram_save_and_stays_after_another() {
    let dir = TempDir::new("drawio-importcard");
    let source = fixture::write(dir.path(), "flow.drawio", &plain_diagram());
    let asked = Asked::default();
    let mut w = window_with(vec![source.clone()], vec![Some(dir.file("flow.diacraft"))], &asked);
    open_with_the_dialog(&mut w);
    assert!(w.state().import_note().is_some());
    save(&mut w);
    assert!(w.state().import_note().is_some(), "after a `.diacraft` save the card still says what it said of the diagram");
    let mut w = window_with(vec![source], vec![Some(dir.file("out.drawio"))], &asked);
    open_with_the_dialog(&mut w);
    save(&mut w);
    assert!(w.state().import_note().is_none(), "{:?}", w.state().import_note());
    assert!(w.state().save_note().is_some());
}

/// A `.vsdm` of one shape with a macro project (one part, never run).
pub(crate) fn with_macros() -> Vec<u8> {
    let one = shape(1, &[fixture::placed(2.0, 5.5, 2.0, 1.0), fixture::rectangle(2.0, 1.0)].concat());
    VsdxBuilder::new()
        .document_type("application/vnd.ms-visio.drawing.macroEnabled.main+xml") // brand-ok: a content type the format defines
        .page(PageSpec::new(1, "Plan").shapes(&one))
        .with(Pkg::new().default_type("bin", "application/vnd.ms-office.vbaProject").part_without_override("/visio/vbaProject.bin", b"not code").rel(
            "/visio/document.xml",
            "rId50",
            VBA_REL,
            "vbaProject.bin",
        ))
        .build()
}

/// A drawing with a macro project is not saved as a diagram until the person says to leave it out, in the engine's words, which name the type; the card keeps the way out of a
/// `.vsdx`, the macro-enabled type too. Leaving the macros out writes the diagram and keeps the project in the drawing.
#[test]
fn a_macro_project_is_asked_about_and_leaving_it_out_writes_the_diagram() {
    let dir = TempDir::new("drawio-macros");
    let source = fixture::write(dir.path(), "in.vsdm", &with_macros());
    let target = dir.file("out.drawio");
    let asked = Asked::default();
    let mut w = window_with(vec![source], vec![Some(target.clone())], &asked);
    open_with_the_dialog(&mut w);
    save_as(&mut w);
    assert!(w.state().macros_prompt_open(), "{:?}", w.state().open_error());
    assert!(w.query_all_by_label_contains(".drawio").next().is_some(), "the words name the type");
    assert!(w.state().element("macros.save_as_enabled").is_some(), "keeping them as .vsdm is offered");
    assert!(!target.exists());
    press(&mut w, "macros.save_without");
    w.rest();
    assert!(target.exists(), "{:?}", w.state().open_error());
    assert!(!note(&w).is_empty());
    let project = w.state().session().document().unwrap().parts.iter().filter(|p| p.role == diacraft_doc::PartRole::MacroProject).count();
    assert_eq!(project, 1, "the drawing keeps its project");
}

// ------------------------------------------------------------------------------------------------------------------------------------------------ Export

/// A drawing of two pages with a rectangle on the first, and the second on view.
pub(crate) fn two_pages(w: &mut Window) {
    drag_tile_to(w, "Rectangle", 4.0, 4.0);
    let added = w.state_mut().execute("page.add", &json!({"name": "Detail"})).unwrap();
    let page = u32::try_from(added["id"].as_u64().unwrap()).unwrap();
    run_command(w, "shape.drop", json!({"master": "rectangle", "page": page, "x": 3.0, "y": 3.0}));
}

/// Export, through the dialog the window has, and what follows.
pub(crate) fn export(w: &mut Window) {
    let ctx = w.ctx.clone();
    w.state_mut().export_dialog(&ctx);
    w.rest();
}

/// Export of a diagram writes every page whatever is on view, changes nothing in the drawing, and shows what the file could not keep.
#[test]
fn export_writes_every_page_and_shows_the_summary_and_changes_nothing() {
    let dir = TempDir::new("drawio-export");
    let target = dir.file("copy.drawio");
    let asked = Arc::new(Mutex::new(Vec::new()));
    let picker = export_picker(target.clone(), &asked);
    let mut w = edit_window_with([1280.0, 900.0], |app| app.with_export_picker(picker));
    two_pages(&mut w);
    let (dirty, title) = (w.state().is_dirty(), w.state().window_title());
    export(&mut w);
    assert!(w.state().open_error().is_none(), "{:?}", w.state().open_error());
    assert_eq!(read_back(&target), [1, 1], "every page");
    assert_eq!((w.state().is_dirty(), w.state().window_title()), (dirty, title), "a copy");
    assert!(w.state().session().path().is_none(), "and no file given to the drawing");
    let said = note(&w);
    assert!(said.first().is_some_and(|s| s.contains("copy.drawio")), "{said:?}");
    assert_eq!(w.query_all_by_label_contains("A note about copy.drawio").count(), 1, "the card names the file it wrote");
    assert!(w.state().notice().is_some_and(|n| n.starts_with("Exported copy.drawio")), "{:?}", w.state().notice());
}

/// A `.dio` name is the same type, and a picture export leaves the card of a save as it is.
#[test]
fn a_dio_export_is_taken_and_a_picture_export_shows_no_card() {
    let dir = TempDir::new("drawio-export-dio");
    let asked = Arc::new(Mutex::new(Vec::new()));
    let picker = export_picker(dir.file("copy.dio"), &asked);
    let mut w = edit_window_with([1280.0, 900.0], |app| app.with_export_picker(picker));
    drag_tile_to(&mut w, "Rectangle", 4.0, 4.0);
    export(&mut w);
    assert!(dir.file("copy.dio").exists(), "{:?}", w.state().open_error());
    let picker = export_picker(dir.file("page.png"), &asked);
    let mut w = edit_window_with([1280.0, 900.0], |app| app.with_export_picker(picker));
    drag_tile_to(&mut w, "Rectangle", 4.0, 4.0);
    export(&mut w);
    assert!(dir.file("page.png").exists());
    assert!(w.state().save_note().is_none(), "{:?}", w.state().save_note());
}

/// The drawing's own file is never written by an export.
#[test]
fn export_onto_the_drawings_own_diagram_is_refused() {
    let dir = TempDir::new("drawio-export-own");
    let own = dir.file("mine.drawio");
    let asked = Asked::default();
    let export_asked = Arc::new(Mutex::new(Vec::new()));
    let (open, saving, exporting) =
        (open_picker(Vec::new()), save_picker(vec![Some(own.clone())], &asked), export_picker(own.clone(), &export_asked));
    let mut w = edit_window_with([1280.0, 900.0], |app| app.with_file_picker(open).with_save_picker(saving).with_export_picker(exporting));
    drag_tile_to(&mut w, "Rectangle", 4.0, 4.0);
    save_as(&mut w);
    let before = std::fs::read(&own).unwrap();
    drag_tile_to(&mut w, "Diamond", 6.0, 4.0);
    export(&mut w);
    assert_eq!(std::fs::read(&own).unwrap(), before);
    assert!(w.state().open_error().is_some_and(|e| e.contains("own file")), "{:?}", w.state().open_error());
}

fn page_window(page: &Arc<Page>) -> Window {
    let host: Arc<dyn FileHost> = Arc::clone(page) as Arc<dyn FileHost>;
    edit_window_with([1280.0, 900.0], |app| app.with_file_host(host))
}

/// Opens `name` through the page's chooser.
fn open_in_page(w: &mut Window, page: &Arc<Page>, name: &str, bytes: Vec<u8>) {
    page.picks.lock().unwrap().push_back((name.to_owned(), bytes));
    key_without_waiting(w, Key::O, ctrl());
    w.rest();
    assert!(w.state().open_error().is_none(), "{:?}", w.state().open_error());
}

fn delivered(page: &Arc<Page>) -> Vec<String> {
    page.delivered.lock().unwrap().iter().map(|(n, _)| n.clone()).collect()
}

/// Replaces the name in the name card.
fn type_name(w: &mut Window, name: &str) {
    press(w, "name_card.name");
    key(w, Key::A, ctrl());
    w.input_mut().events.push(egui::Event::Text(name.to_owned()));
    w.rest();
}

/// The browser's Save As card lists the type under the owner's label, and an Export card lists it after PNG, SVG and PDF, under the title "Export".
#[test]
fn the_name_cards_offer_the_type_in_its_place() {
    let _memory = Memory::on();
    let page = Arc::new(Page::default());
    let mut w = page_window(&page);
    drag_tile_to(&mut w, "Rectangle", 4.0, 4.0);
    key(&mut w, Key::S, ctrl_shift());
    assert!(w.state().name_card_open());
    assert!(w.state().element("name_card.kind.drawio").is_some());
    assert_eq!(w.query_all_by_label_contains(LABEL).count(), 1);
    press(&mut w, "name_card.cancel");
    export(&mut w);
    assert!(w.state().name_card_open());
    assert_eq!(w.query_all_by_label_contains("Export the page").count(), 0);
    assert!(w.query_all_by_label("Export").next().is_some(), "the card's title");
    let order: Vec<f32> = ["png", "svg", "pdf", "drawio"]
        .iter()
        .map(|e| w.state().element(&format!("name_card.kind.{e}")).unwrap_or_else(|| panic!("{e}")).rect.top())
        .collect();
    assert!(order.windows(2).all(|p| p[0] < p[1]), "PNG, SVG, PDF, then the diagram: {order:?}");
    for scene in ["excalidraw", "excalidraw.png", "excalidraw.svg"] {
        assert!(w.state().element(&format!("name_card.kind.{scene}")).is_some(), "{scene}");
    }
}

/// An export in the browser delivers a diagram of every page, with the summary in the card.
#[test]
fn an_export_in_the_page_delivers_every_page_and_shows_the_card() {
    let _memory = Memory::on();
    let page = Arc::new(Page::default());
    let mut w = page_window(&page);
    two_pages(&mut w);
    export(&mut w);
    press(&mut w, "name_card.kind.drawio");
    press(&mut w, "name_card.save");
    w.rest();
    assert_eq!(delivered(&page), ["Drawing1.drawio"]);
    let bytes = page.delivered.lock().unwrap()[0].1.clone();
    let (opened, _) = open_delivered(&bytes);
    assert_eq!(opened.document().unwrap().pages.iter().map(|p| p.shapes.len()).collect::<Vec<_>>(), [1, 1], "every page");
    assert!(note(&w).first().is_some_and(|s| s.contains("Drawing1.drawio")), "{:?}", note(&w));
}

/// A diagram opened in the browser is offered as itself, and the card asks before it saves under that name; Cancel hands nothing over. Another name asks nothing.
#[test]
fn the_card_asks_before_it_saves_under_the_name_of_the_diagram_it_came_from() {
    let _memory = Memory::on();
    let page = Arc::new(Page::default());
    let mut w = page_window(&page);
    open_in_page(&mut w, &page, "flow.drawio", compressed_diagram());
    key(&mut w, Key::S, ctrl());
    assert!(w.state().name_card_open());
    press(&mut w, "name_card.save");
    w.rest();
    assert!(w.state().replace_prompt_open(), "the name is the file's that was opened");
    assert!(delivered(&page).is_empty(), "nothing handed over without the answer");
    assert!(w.query_all_by_label_contains("opened from flow.drawio").next().is_some(), "it names the file");
    assert_eq!(w.query_all_by_label_contains("cannot be undone").count(), 0, "no claim that a download overwrites");
    press(&mut w, "replace.cancel");
    w.rest();
    assert!(!w.state().replace_prompt_open() && delivered(&page).is_empty());
    assert!(w.state().session().path().is_none(), "and the drawing has no file");
    // Asked again, and this time yes.
    key(&mut w, Key::S, ctrl());
    press(&mut w, "name_card.save");
    w.rest();
    press(&mut w, "replace.replace");
    w.rest();
    assert_eq!(delivered(&page), ["flow.drawio"]);
    let (_, result) = open_delivered(&page.delivered.lock().unwrap()[0].1.clone());
    assert_eq!(result["file"]["form"], "compressed", "and the form is kept");
}

/// Another name is saved with no question, and the name's case does not matter to the one that asks.
#[test]
fn another_name_asks_nothing_and_the_case_of_the_name_does_not_matter() {
    let _memory = Memory::on();
    let page = Arc::new(Page::default());
    let mut w = page_window(&page);
    open_in_page(&mut w, &page, "flow.drawio", plain_diagram());
    key(&mut w, Key::S, ctrl());
    type_name(&mut w, "other.drawio");
    press(&mut w, "name_card.save");
    w.rest();
    assert_eq!(delivered(&page), ["other.drawio"]);
    assert!(!w.state().replace_prompt_open());
    open_in_page(&mut w, &page, "flow.drawio", plain_diagram());
    key(&mut w, Key::S, ctrl());
    type_name(&mut w, "FLOW.drawio");
    press(&mut w, "name_card.save");
    w.rest();
    assert!(w.state().replace_prompt_open(), "a file system may not tell the cases apart");
}

/// The export card asks the same of that name.
#[test]
fn an_export_under_the_opened_name_asks_too() {
    let _memory = Memory::on();
    let page = Arc::new(Page::default());
    let mut w = page_window(&page);
    open_in_page(&mut w, &page, "flow.drawio", plain_diagram());
    export(&mut w);
    type_name(&mut w, "flow.drawio");
    press(&mut w, "name_card.save");
    w.rest();
    assert!(w.state().replace_prompt_open() && delivered(&page).is_empty());
    press(&mut w, "replace.replace");
    w.rest();
    assert_eq!(delivered(&page), ["flow.drawio"]);
}

// ------------------------------------------------------------------------------------------------------------------------------------------------ layout

/// The name card holds its kinds and the two buttons at the narrow and the wide sizes.
#[test]
fn the_name_card_fits_small_and_wide_windows() {
    let _memory = Memory::on();
    for size in [vec2(480.0, 420.0), vec2(1600.0, 1000.0)] {
        let page = Arc::new(Page::default());
        let mut w = page_window(&page);
        w.set_size(size);
        w.rest();
        key(&mut w, Key::S, ctrl_shift());
        assert!(w.state().name_card_open());
        let screen = egui::Rect::from_min_size(egui::pos2(0.0, 0.0), size);
        for name in ["name_card.save", "name_card.cancel", "name_card.name"] {
            let rect = w.state().element(name).unwrap_or_else(|| panic!("{name} at {size:?}")).rect;
            assert!(screen.contains_rect(rect), "{name} {rect:?} at {size:?}");
        }
    }
}

#[test]
fn the_card_of_a_long_summary_stays_in_the_window() {
    let dir = TempDir::new("drawio-card-narrow");
    let target = dir.file("plan.drawio");
    let asked = Asked::default();
    let mut w = window_with(Vec::new(), vec![Some(target)], &asked);
    drop_patterned(&mut w);
    w.set_size(vec2(520.0, 400.0));
    w.rest();
    save_as(&mut w);
    let card = w.state().element("save-note").expect("the card").rect;
    assert!(egui::Rect::from_min_size(egui::pos2(0.0, 0.0), vec2(520.0, 400.0)).contains_rect(card), "{card:?}");
}

/// A diagram of two boxes inside the image its name says, written by the engine.
fn image_of_a_diagram(dir: &TempDir, name: &str) -> PathBuf {
    let plain = fixture::write(dir.path(), "source.drawio", &plain_diagram());
    let mut s = Session::new();
    s.execute("file.open", &json!({"path": plain.to_str().unwrap()})).unwrap();
    let image = dir.file(name);
    s.execute("file.save_as", &json!({"path": image.to_str().unwrap()})).unwrap();
    std::fs::remove_file(plain).unwrap();
    image
}

/// The variant `file.status` says of the window's drawing.
fn variant(w: &mut Window) -> String {
    w.state_mut().execute("file.status", &json!({})).unwrap()["variant"].as_str().unwrap_or_default().to_owned()
}

/// The two image types are offered right after `.drawio`, under their labels.
#[test]
fn a_new_drawing_is_offered_the_image_types_after_the_diagram_type() {
    let asked = Asked::default();
    let mut w = window_with(Vec::new(), vec![None], &asked);
    save(&mut w);
    let request = last(&asked);
    let label = |extension: &str| request.kinds.iter().find(|k| k.extension == extension).map(|k| k.label);
    assert_eq!(label("drawio.svg"), Some(SVG_LABEL));
    assert_eq!(label("drawio.png"), Some(PNG_LABEL));
}

/// The Save of a drawing opened from an image offers that image first, named for it in the file's folder, then `.drawio`; saved, the file is the drawing's own and a
/// Save writes it again with the edit.
#[test]
fn a_drawing_opened_from_an_image_is_offered_that_image_first() {
    for (name, first, other, kind) in
        [("flow.drawio.svg", "drawio.svg", "drawio.png", "drawio_svg"), ("flow.drawio.png", "drawio.png", "drawio.svg", "drawio_png")]
    {
        let dir = TempDir::new("drawio-image");
        let source = image_of_a_diagram(&dir, name);
        let asked = Asked::default();
        let mut w = window_with(vec![source.clone()], vec![None, Some(source.clone())], &asked);
        open_with_the_dialog(&mut w);
        assert!(w.state().session().path().is_none(), "{name}: a new drawing");
        save(&mut w);
        let request = last(&asked);
        assert_eq!(request.name, name);
        assert_eq!(
            extensions(&request),
            [first, "drawio", "diacraft", "diacraft-template", "odg", "otg", other, "excalidraw", "vsdx", "vsdm", "vssx", "vssm", "vstx", "vstm"],
            "{name}"
        );
        assert_eq!(request.directory.as_deref(), Some(dir.path()), "in the folder it came from");
        save(&mut w);
        assert!(w.state().open_error().is_none(), "{:?}", w.state().open_error());
        assert_eq!(variant(&mut w), kind);
        assert!(!w.state().is_dirty() && w.state().session().path() == Some(source.as_path()));
        assert!(w.state().save_note().is_some(), "the summary of what the file could not keep");
        assert!(w.state().import_note().is_none(), "and the import's card is gone");
        drag_tile_to(&mut w, "Rectangle", 4.0, 4.0);
        save(&mut w);
        assert_eq!(read_back(&source), [3], "{name}: a Save writes it again with the edit");
        assert_eq!(form_of(&source), if first == "drawio.svg" { "svg" } else { "png" });
    }
}

/// A name that the image does not say (`flow.svg` holding a diagram) is offered as the image too, under its own stem.
#[test]
fn a_diagram_in_a_plain_svg_name_is_offered_under_the_diagrams_name() {
    let dir = TempDir::new("drawio-image-plain");
    let source = image_of_a_diagram(&dir, "other.drawio.svg");
    let renamed = dir.file("flow.svg");
    std::fs::rename(source, &renamed).unwrap();
    let asked = Asked::default();
    let mut w = window_with(vec![renamed], vec![None], &asked);
    open_with_the_dialog(&mut w);
    save(&mut w);
    assert_eq!(last(&asked).name, "flow.drawio.svg");
    assert_eq!(extensions(&last(&asked))[0], "drawio.svg");
}

/// A drawing saved as an image keeps its name, with no part of it doubled, in the next Save As; a picture of it is suggested by the drawing's own stem.
#[test]
fn the_suggested_names_of_a_drawing_that_is_an_image_never_double_its_parts() {
    let dir = TempDir::new("drawio-image-names");
    let target = dir.file("mine.drawio.png");
    let asked = Asked::default();
    let exports = Arc::new(Mutex::new(Vec::new()));
    let (saving, exporting) = (save_picker(vec![Some(target.clone()), None], &asked), export_picker(dir.file("page.png"), &exports));
    let mut w = edit_window_with([1280.0, 900.0], |app| app.with_save_picker(saving).with_export_picker(exporting));
    drag_tile_to(&mut w, "Rectangle", 4.0, 4.0);
    save_as(&mut w);
    assert_eq!(variant(&mut w), "drawio_png");
    save_as(&mut w);
    assert_eq!(last(&asked).name, "mine.drawio.png");
    assert_eq!(extensions(&last(&asked))[..2], ["drawio.png", "drawio"]);
    export(&mut w);
    assert_eq!(exports.lock().unwrap().last().cloned(), Some("mine.png".to_owned()));
}

/// A dialog that changes only the last part of the name when the person picks another type leaves a doubled `.drawio`: the window takes it out, unless a file of the mended name is there.
#[test]
fn a_dialog_that_changes_only_the_last_part_of_an_images_name_is_mended() {
    for (answer, written) in [("flow.drawio.drawio", "flow.drawio"), ("flow.drawio.drawio.svg", "flow.drawio.svg"), ("flow.drawio.vsdx", "flow.vsdx")]
    {
        let dir = TempDir::new("drawio-image-mend");
        let source = image_of_a_diagram(&dir, "flow.drawio.png");
        let asked = Asked::default();
        let mut w = window_with(vec![source], vec![Some(dir.file(answer))], &asked);
        open_with_the_dialog(&mut w);
        save(&mut w);
        assert!(w.state().open_error().is_none(), "{answer}: {:?}", w.state().open_error());
        assert!(dir.file(written).exists(), "{answer} is written as {written}");
        assert!(!dir.file(answer).exists(), "{answer}");
        assert_eq!(w.state().session().path(), Some(dir.file(written).as_path()));
    }
    // A file of the mended name that is there is not written over without a question: the name the dialog gave stands.
    let dir = TempDir::new("drawio-image-mend-there");
    let source = image_of_a_diagram(&dir, "flow.drawio.png");
    std::fs::write(dir.file("flow.drawio"), b"keep").unwrap();
    let asked = Asked::default();
    let mut w = window_with(vec![source], vec![Some(dir.file("flow.drawio.drawio"))], &asked);
    open_with_the_dialog(&mut w);
    save(&mut w);
    assert_eq!(std::fs::read(dir.file("flow.drawio")).unwrap(), b"keep");
    assert!(dir.file("flow.drawio.drawio").exists());
}

/// Save As offers no plain picture: a name the dialog returned that ends in `.svg` or `.png` alone (a Mac's panel knows only the last part of such a type) is saved as the diagram inside
/// that picture, and the words name the file written.
#[test]
fn a_name_that_ends_as_a_picture_is_saved_as_the_diagram_inside_it() {
    for (answer, written, form) in [
        ("two-shapes.svg", "two-shapes.drawio.svg", "svg"),
        ("two-shapes.png", "two-shapes.drawio.png", "png"),
        ("Two.Shapes.SVG", "Two.Shapes.drawio.svg", "svg"),
    ] {
        let dir = TempDir::new("drawio-picture-name");
        let asked = Asked::default();
        let mut w = window_with(Vec::new(), vec![Some(dir.file(answer))], &asked);
        drag_tile_to(&mut w, "Rectangle", 4.0, 4.0);
        save_as(&mut w);
        assert!(w.state().open_error().is_none(), "{answer}: {:?}", w.state().open_error());
        assert!(!dir.file(answer).exists(), "{answer}: no file of the name the dialog gave");
        assert_eq!(form_of(&dir.file(written)), form, "{answer}");
        assert_eq!(w.state().session().path(), Some(dir.file(written).as_path()), "{answer}");
        assert!(w.state().notice().is_some_and(|words| words.contains(written)), "{answer}: {:?}", w.state().notice());
    }
}

/// The dialog asked about the name it gave, not about the diagram's: a file of that name that is there is asked about, in words that are right for a name that had a type.
#[test]
fn a_picture_name_whose_diagram_file_is_there_is_asked_about() {
    let dir = TempDir::new("drawio-picture-there");
    std::fs::write(dir.file("flow.drawio.png"), b"keep").unwrap();
    let asked = Asked::default();
    let mut w = window_with(Vec::new(), vec![Some(dir.file("flow.png")), Some(dir.file("flow.png"))], &asked);
    drag_tile_to(&mut w, "Rectangle", 4.0, 4.0);
    save_as(&mut w);
    assert!(w.state().replace_prompt_open(), "{:?}", w.state().open_error());
    assert_eq!(w.query_all_by_label_contains("had no file type").count(), 0, "the name had a type");
    assert!(w.query_all_by_label_contains("ended in .png").next().is_some(), "the words say what was changed");
    press(&mut w, "replace.cancel");
    w.rest();
    assert_eq!(std::fs::read(dir.file("flow.drawio.png")).unwrap(), b"keep");
    assert!(!dir.file("flow.png").exists(), "and nothing is written under the dialog's name");
    save_as(&mut w);
    press(&mut w, "replace.replace");
    w.rest();
    assert_eq!(form_of(&dir.file("flow.drawio.png")), "png");
    assert!(!dir.file("flow.png").exists());
}

/// Export offers the plain pictures as well as the diagrams inside them, so there a name that ends in `.svg` is a plain SVG: only Save As changes it.
#[test]
fn an_export_to_a_picture_name_is_the_plain_picture() {
    let dir = TempDir::new("drawio-picture-export");
    let exports = Arc::new(Mutex::new(Vec::new()));
    let picker = export_picker(dir.file("two-shapes.svg"), &exports);
    let mut w = edit_window_with([1280.0, 900.0], |app| app.with_export_picker(picker));
    drag_tile_to(&mut w, "Rectangle", 4.0, 4.0);
    export(&mut w);
    let svg = std::fs::read_to_string(dir.file("two-shapes.svg")).unwrap();
    assert!(svg.starts_with("<?xml") && !svg.contains("mxfile"), "a plain picture, with no diagram inside");
    assert!(!dir.file("two-shapes.drawio.svg").exists());
}

/// A stencil is offered no diagram: a picture's name for it is left to the engine, which says it does not write it, and no diagram is made of it.
#[test]
fn a_picture_name_for_a_stencil_is_not_made_a_diagram() {
    let dir = TempDir::new("drawio-picture-stencil");
    let asked = Asked::default();
    let mut w = window_with(vec![write_stencil(&dir, "Mine.vssx")], vec![Some(dir.file("shapes.svg"))], &asked);
    open_with_the_dialog(&mut w);
    save_as(&mut w);
    assert!(w.state().open_error().is_some(), "the engine's words");
    assert!(!dir.file("shapes.drawio.svg").exists() && !dir.file("shapes.svg").exists());
}

/// A drawing with a macro project asked into an image: keeping the project is the macro-enabled drawing under the name without the image's parts.
#[test]
fn a_macro_project_asked_into_an_image_offers_the_macro_enabled_drawing() {
    let dir = TempDir::new("drawio-image-macros");
    let source = fixture::write(dir.path(), "in.vsdm", &with_macros());
    let asked = Asked::default();
    let mut w = window_with(vec![source], vec![Some(dir.file("out.drawio.png"))], &asked);
    open_with_the_dialog(&mut w);
    save_as(&mut w);
    assert!(w.state().macros_prompt_open(), "{:?}", w.state().open_error());
    press(&mut w, "macros.save_as_enabled");
    w.rest();
    assert!(dir.file("out.vsdm").exists(), "{:?}", w.state().open_error());
}

/// The browser's cards list the image types after `.drawio`, and an export of one is delivered with every page inside.
#[test]
fn the_name_cards_offer_the_image_types_and_an_export_delivers_one() {
    let _memory = Memory::on();
    let page = Arc::new(Page::default());
    let mut w = page_window(&page);
    two_pages(&mut w);
    export(&mut w);
    let order: Vec<f32> = ["png", "svg", "pdf", "drawio", "drawio.svg", "drawio.png"]
        .iter()
        .map(|e| w.state().element(&format!("name_card.kind.{e}")).unwrap_or_else(|| panic!("{e}")).rect.top())
        .collect();
    assert!(order.windows(2).all(|p| p[0] < p[1]), "{order:?}");
    assert_eq!(w.query_all_by_label_contains(SVG_LABEL).count(), 1);
    assert_eq!(w.query_all_by_label_contains(PNG_LABEL).count(), 1);
    press(&mut w, "name_card.kind.drawio.svg");
    press(&mut w, "name_card.save");
    w.rest();
    assert_eq!(delivered(&page), ["Drawing1.drawio.svg"]);
    let bytes = page.delivered.lock().unwrap()[0].1.clone();
    let (opened, result) = open_delivered(&bytes);
    assert_eq!(result["file"]["form"], "svg");
    assert_eq!(opened.document().unwrap().pages.iter().map(|p| p.shapes.len()).collect::<Vec<_>>(), [1, 1], "every page");
    assert!(note(&w).first().is_some_and(|s| s.contains("Drawing1.drawio.svg")), "{:?}", note(&w));
}

/// In the browser: an image opened is offered under its own name, and the card asks before it saves under it; picking another type keeps the stem.
#[test]
fn the_name_card_of_an_opened_image_keeps_its_stem_and_asks_about_its_name() {
    let _memory = Memory::on();
    let page = Arc::new(Page::default());
    let mut w = page_window(&page);
    let dir = TempDir::new("drawio-image-page");
    memfs::use_on_this_thread(false);
    let source = image_of_a_diagram(&dir, "flow.drawio.png");
    let bytes = std::fs::read(source).unwrap();
    memfs::use_on_this_thread(true);
    open_in_page(&mut w, &page, "flow.drawio.png", bytes);
    key(&mut w, Key::S, ctrl());
    assert!(w.state().name_card_open());
    press(&mut w, "name_card.kind.drawio");
    press(&mut w, "name_card.kind.drawio.svg");
    press(&mut w, "name_card.kind.diacraft");
    press(&mut w, "name_card.kind.drawio.png");
    press(&mut w, "name_card.save");
    w.rest();
    assert!(w.state().replace_prompt_open(), "the name is the file's that was opened: no part of it was lost or doubled");
    press(&mut w, "replace.replace");
    w.rest();
    assert_eq!(delivered(&page), ["flow.drawio.png"]);
    let (_, result) = open_delivered(&page.delivered.lock().unwrap()[0].1.clone());
    assert_eq!(result["file"]["form"], "png");
}
