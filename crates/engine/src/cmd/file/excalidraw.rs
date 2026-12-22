//! **Save As, Save and Export of Excalidraw scenes**: one page of the drawing, written from the model by `draw::make_scene`, with
//! the summary of what the file cannot hold in the answer's `written`.
//!
//! The routing is `cmd/file.rs`'s, as a draw.io file's is. A scene has no pages, so a save and an export write one: the page asked for, or the first that is not a background. The file a Save
//! As wrote is the drawing's own from then on, and a later Save writes the same page into it, the first when that page is gone. While the drawing has a page that its file does not hold, it
//! stays unsaved, so that closing it asks ([`SceneState::lacks_pages`]).
//!
//! **What is written is read back** before any file is, within the budgets that the reader opens a file with: a page that DiaCraft could not open again is refused in words.

use std::path::{Path, PathBuf};
use std::sync::Arc;

use diacraft_doc::{Document, Page};
use diacraft_scenejson::write::{WriteError, carrier};
use serde_json::{Value, json};

use super::{Drawing, Made, Picture, Settle, Why, Writer, draw_page, export_renderer, skipped_json};
use crate::across::{Carried, Options};
use crate::draw::{SceneMade, SceneRequest, make_scene, scene_refused};
use crate::error::{bad, failed, macros_not_allowed};
use crate::file::{EXCALIDRAW_SAVE_TYPE, ExcalidrawExport, FileFormat, OpenFile, SceneState, scene_limits, write_target};
use crate::session::Restamp;
use crate::{Result, Session};

/// The class of the summary that names the pages the file does not hold.
const PAGES_LEFT_OUT: &str = "excalidraw_write_pages_left_out";

/// Why a drawing with a macro project is not saved as a scene, as it is not saved as a draw.io file.
const NO_MACROS: &str = "this file holds a macro project, which an .excalidraw file cannot hold; save it as a type that allows macros (.vsdm, .vssm or .vstm) to keep it, \
                         or choose to leave the macros out of the new file";

/// What a save asks for: whether it is a Save As (the name says the type), the page it names, what it was asked to leave out, and the modified time it records.
pub(super) struct Asked {
    pub by_extension: bool,
    pub page: Option<u32>,
    pub options: Options,
    pub time: Option<Arc<str>>,
}

/// A scene's text, and what it could not keep.
struct SceneText {
    bytes: Vec<u8>,
    elements: usize,
    written: crate::drawiofile::Written,
}

/// A copy of shapes as an Excalidraw clipboard holds them.
pub(in crate::cmd) struct SceneCopy {
    pub text: String,
    pub elements: usize,
    pub written: crate::drawiofile::Written,
}

/// **The first half of a save as a scene**, as the other makers of `make_save` are: the file made in memory, which writes no file and changes no session.
pub(super) fn make(s: &Session, cmd: &str, path: &Path, target: PathBuf, asked: Asked) -> Result<Made> {
    let crate::session::SaveInputs { doc, source, .. } = s.save_inputs().ok_or_else(|| failed(cmd, "no document open"))?;
    let own = source.as_ref().filter(|file| !asked.by_extension && file.format() == Some(FileFormat::Excalidraw));
    let left_out = own.map(OpenFile::asked).unwrap_or_default().union(asked.options);
    let macros = super::drawio::macro_parts(&doc);
    if macros > 0 && !left_out.drop_macros {
        return Err(macros_not_allowed(cmd, format!("the drawing could not be saved: {NO_MACROS}")));
    }
    let wanted = own.and_then(OpenFile::scene).map(|state| state.page).filter(|page| doc.page(*page).is_some()).or(asked.page);
    let page = page_of(cmd, &doc, wanted)?;
    let mut made = scene_of(s, cmd, &doc, page)?;
    made.written.name = super::drawio::name_of(path);
    let state = SceneState { page: page.id, lacks_pages: made.written.notes.iter().any(|note| note.class == PAGES_LEFT_OUT) };
    let result = json!({
        "bytes": made.bytes.len(),
        "format": FileFormat::Excalidraw.word(),
        "variant": EXCALIDRAW_SAVE_TYPE,
        "kind": "drawing",
        "pages": 1,
        "page": { "id": page.id, "name": page.name },
        "elements": made.elements,
        "written": made.written.to_json(),
        "macros_dropped": macros,
        "dirty": state.lacks_pages,
        "carried": Carried::none().to_json(),
        "checked": Value::Null,
        "warnings": [],
        "warning_count": 0,
    });
    let settle: Settle = Box::new(move |s, file| {
        let file = file.with_scene(state).with_extension(Some(EXCALIDRAW_SAVE_TYPE)).with_asked(left_out);
        let baseline = Document::clone(&doc);
        s.mark_saved(&doc, file, baseline);
    });
    let restamp = (asked.time.is_some() && s.is_as_stamped()).then_some(Restamp::Pending);
    Ok(Made::new(Writer::ExcalidrawModel, FileFormat::Excalidraw, result, made.bytes, path, target, settle).records(asked.time, restamp))
}

/// **An export of one page as a scene**, alone or inside the picture that `drawing` says: a copy, so no undo step, nothing marked saved and no file given to the drawing. The caller
/// has judged `target` and that it is not the drawing's own file.
pub(super) fn export(
    s: &Session,
    cmd: &str,
    p: &Value,
    (path, target): (&Path, &Path),
    form: ExcalidrawExport,
    page: Option<u32>,
    drawing: &Drawing,
) -> Result<Value> {
    check_choices(cmd, p, form)?;
    super::drawio::refuse_a_stencil(s, cmd, Why::StencilToExcalidraw)?;
    let doc = s.document_or(cmd)?;
    let page = page_of(cmd, doc, page)?;
    let mut made = scene_of(s, cmd, doc, page)?;
    made.written.name = super::drawio::name_of(path);
    let mut answer = json!({
        "format": FileFormat::Excalidraw.word(),
        "variant": variant_of(form),
        "page": { "id": page.id, "name": page.name },
        "elements": made.elements,
        "written": made.written.to_json(),
        "skipped": [],
    });
    let bytes = match form {
        ExcalidrawExport::Scene => made.bytes,
        ExcalidrawExport::Png | ExcalidrawExport::Svg => {
            let picture = draw_page(cmd, doc, Some(page.id), drawing)?.exported;
            answer["width"] = json!(picture.width);
            answer["height"] = json!(picture.height);
            answer["skipped"] = Value::Array(skipped_json(&picture.skipped));
            let carried =
                if form == ExcalidrawExport::Png { carrier::png(&picture.bytes, &made.bytes) } else { carrier::svg(&picture.bytes, &made.bytes) };
            carried.map_err(|e| scene_refused(e).into_engine(cmd))?
        }
    };
    answer["bytes"] = json!(bytes.len());
    write_target(target, &bytes).map_err(|e| failed(cmd, format!("the scene could not be saved: {e}")))?;
    Ok(answer)
}

/// The picture that holds a scene of the form `form`.
pub(super) fn picture_of(form: ExcalidrawExport) -> Picture {
    if form == ExcalidrawExport::Png { Picture::Png } else { Picture::Svg }
}

/// Refuses the choices of an export that the form has no use for.
fn check_choices(cmd: &str, p: &Value, form: ExcalidrawExport) -> Result<()> {
    let given = |key: &str| p.get(key).is_some_and(|value| !value.is_null() && *value != Value::Bool(false));
    if given("compressed") {
        return Err(bad(cmd, "`compressed` is for a .drawio file"));
    }
    let (none, words): (&[&str], &str) = match form {
        ExcalidrawExport::Scene => {
            (&["dpi", "text", "transparent"], "is for a picture: an .excalidraw file holds the shapes of the page and not a picture of it")
        }
        ExcalidrawExport::Svg => (&["dpi"], "is for a PNG: an SVG is in CSS pixels"),
        ExcalidrawExport::Png => (&["text"], "is for an SVG or a PDF: a PNG has only pixels"),
    };
    match none.iter().find(|key| given(key)) {
        Some(key) => Err(bad(cmd, format!("`{key}` {words}"))),
        None => Ok(()),
    }
}

/// The page `page` of the drawing, the first that is not a background when `None`.
fn page_of<'d>(cmd: &str, doc: &'d Document, page: Option<u32>) -> Result<&'d Page> {
    match page {
        Some(id) => doc.page(id).ok_or_else(|| bad(cmd, format!("no page has id {id}"))),
        None => doc.first_foreground_page().map(|p| &**p).ok_or_else(|| bad(cmd, "the drawing has no pages")),
    }
}

/// The file of one page, in memory, or the refusal in words: nothing is written either way.
fn scene_of(s: &Session, cmd: &str, doc: &Document, page: &Page) -> Result<SceneText> {
    let (made, limits) = scene(s, cmd, doc, page.id, None)?;
    let bytes = made.scene.file(made.paper).map_err(|e| scene_refused(e).into_engine(cmd))?;
    reads_back(cmd, &bytes, &limits)?;
    Ok(SceneText { bytes, elements: made.scene.len(), written: made.written })
}

/// The clipboard text of the shapes `only` of a page, or of the whole page.
pub(in crate::cmd) fn scene_copy(s: &Session, cmd: &str, page: u32, only: Option<&[u32]>) -> Result<SceneCopy> {
    let doc = s.document_or(cmd)?;
    let (mut made, limits) = scene(s, cmd, doc, page, only)?;
    let bytes = made.scene.clipboard().map_err(|e| scene_refused(e).into_engine(cmd))?;
    reads_back(cmd, &bytes, &limits)?;
    let text = String::from_utf8(bytes).map_err(|_| crate::error::internal(cmd, "the scene is not UTF-8"))?;
    // A copy is of one page by its name.
    made.written.notes.retain(|note| note.class != PAGES_LEFT_OUT);
    Ok(SceneCopy { text, elements: made.scene.len(), written: made.written })
}

fn scene(s: &Session, cmd: &str, doc: &Document, page: u32, only: Option<&[u32]>) -> Result<(SceneMade, diacraft_scenejson::Limits)> {
    let limits = scene_limits();
    let now = s.now().unwrap_or(0).saturating_mul(1000);
    let request = SceneRequest { page, only, limits: &limits, now };
    let made = make_scene(doc, &mut export_renderer(), &request).map_err(|problem| problem.into_engine(cmd))?;
    Ok((made, limits))
}

/// Refuses a scene that DiaCraft's own reader would not open.
fn reads_back(cmd: &str, bytes: &[u8], limits: &diacraft_scenejson::Limits) -> Result<()> {
    match diacraft_scenejson::read(bytes, limits) {
        Ok(_) => Ok(()),
        Err(e) => Err(scene_refused(WriteError { class: e.class, words: e.words }).into_engine(cmd)),
    }
}

/// The word an answer says for the form: the extension, with no dot in it.
const fn variant_of(form: ExcalidrawExport) -> &'static str {
    match form {
        ExcalidrawExport::Scene => EXCALIDRAW_SAVE_TYPE,
        ExcalidrawExport::Svg => "excalidraw_svg",
        ExcalidrawExport::Png => "excalidraw_png",
    }
}
