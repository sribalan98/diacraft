//! `diacraft-cli export`: one page of a drawing as a PNG, an SVG or a PDF, or every page as one web page (`.html`) or one presentation (`.pptx`).
//!
//! The drawing is read as `file.open` reads it (`diacraft_engine::file::read_drawing_stamped`, then the format's reader), so a file that
//! cannot be opened gives the same words, with the kind of trouble and never the path. The page is drawn through `diacraft_render`'s walk,
//! as the window draws it, so what the export leaves out or draws by a stand-in is the window's own list.
//!
//! The file goes exactly where `--out` says, whole or not at all (`craft_atomic`), and never over the drawing. The command line has no granted
//! folders: the automation roots guard `mcp` and the control channel, whose clients did not type the path. An Excalidraw scene is one page,
//! written by the engine's `file.export`. A `convert` to a picture, a scene or a presentation comes through [`make`].

use std::path::Path;

use craft_atomic::atomic_write;
use diacraft_color::Rgba;
use diacraft_doc::{Document, Page};
use diacraft_engine::drawiofile::written::{self, Written};
use diacraft_engine::file::{package_file_cap, read_drawing_stamped};
use diacraft_engine::presentation;
use diacraft_engine::shown;
use diacraft_engine::webpage::{self, Failure as Failure_, Pick, Request};
use diacraft_pdf::PdfOptions;
use diacraft_render::export::{ExportError, Exported, TextMode, export_png};
use diacraft_render::{Parallel, Renderer, default_threads};
use diacraft_svg::SvgOptions;
use diacraft_vsdx::Limits;
use serde_json::{Value, json};

use crate::args::{ExportArgs, Format};
use crate::convert::engine_words;
use crate::open_notes::OpenNotes;
use crate::{Failure, say, write_answer};

/// The most characters of a message from the drawing that is repeated.
const MOST_SHOWN: usize = 300;

/// The pixels to the inch of a PNG when `--dpi` is not given.
const DEFAULT_DPI: f64 = 96.0;

pub fn run(args: ExportArgs) -> Result<(), Failure> {
    let (line, _input, _notes) = make(&args)?;
    write_answer(&line)?;
    for sentence in summary(&line) {
        say(std::io::stderr(), &format!("{sentence}\n"));
    }
    Ok(())
}

/// Reads the drawing, draws the page and writes the picture (`export` and `convert` to a picture type): the line `export` prints, the type of the drawing that was read, as `file.open` names it
/// (`vsdx`, `diacraft-stencil`, `odg`...; `None` for a package that is none of the six VSDX types), and what its open left out or drew plainly.
pub fn make(args: &ExportArgs) -> Result<(Value, Option<String>, OpenNotes), Failure> {
    if matches!(args.format, Format::Excalidraw(_)) {
        return scene(args);
    }
    let limits = Limits::default();
    let (bytes, _) = read_drawing_stamped(Path::new(&args.file), package_file_cap(&limits))
        .map_err(|e| Failure::Message(format!("cannot read the drawing: {e}")))?;
    let (mut doc, input, notes) = read_drawing(&bytes, &args.file, &limits)?;
    drop(bytes);
    // An SVG or WebP picture is drawn through the PNG that stands for it, which a session makes at its open.
    diacraft_engine::draw_stand_ins(&mut doc);
    // A web page is every page, not one: its own path.
    if args.format == Format::Html {
        return make_answer(args, &doc, input, notes, make_web_page);
    }
    if args.format == Format::Pptx {
        return make_answer(args, &doc, input, notes, make_presentation);
    }
    let (page, exported) = render_picture(args, &doc)?;
    let line = write_picture_line(args, page, &exported, &notes)?;
    Ok((line, input, notes))
}

/// The file's own bytes decide, as for `file.open`, and in its order: a `.diacraft` file is read by its own reader (within what the process leaves of the memory budget), then an
/// OpenDocument drawing, then a draw.io file (finished as `file.open` finishes it), then a scene JSON file and a legacy XML drawing (finished the same way), then an SVG or SVGZ (the new drawing `file.open` makes of it), then a DOT graph, then a GraphML graph, then a BPMN process model, then a Mermaid flowchart, then a VSDX package.
fn read_drawing(bytes: &[u8], file: &str, limits: &Limits) -> Result<(Document, Option<String>, OpenNotes), Failure> {
    let cannot = |e: &dyn std::fmt::Display| Failure::Message(format!("cannot open the drawing: {}", shown(&e.to_string(), MOST_SHOWN)));
    let name = Path::new(file).file_name().and_then(|n| n.to_str()).unwrap_or_default();
    let mut notes = OpenNotes::default();
    let (doc, input) = if diacraft_engine::nativefile::sniff(bytes).is_some() {
        let limits = diacraft_engine::nativefile::Limits::beside(diacraft_engine::memory::held());
        let read = diacraft_engine::nativefile::read_native(bytes, &limits).map_err(|e| cannot(&e))?;
        (read.doc, Some(diacraft_engine::nativefile::variant_word(read.opened.kind)))
    } else if diacraft_odg::sniff(bytes).is_some() {
        let (doc, _report) = diacraft_engine::odgfile::read_odg(bytes, &diacraft_odg::Limits::default()).map_err(|e| cannot(&e))?;
        (doc, Some("odg"))
    } else if let Some((doc, imported)) = diacraft_engine::drawiofile::read_unattended(bytes, name).map_err(|e| cannot(&e))? {
        notes = OpenNotes::of_report(imported);
        (doc, Some("drawio"))
    } else if let Some((doc, imported)) = diacraft_engine::scenejsonfile::read_unattended(bytes, name).map_err(|e| cannot(&e))? {
        notes = OpenNotes::of_report(imported);
        (doc, Some("excalidraw"))
    } else if let Some((doc, imported)) = diacraft_engine::legacyxmlfile::read_unattended(bytes, name).map_err(|e| cannot(&e))? {
        notes = OpenNotes::of_report(imported);
        (doc, Some(diacraft_engine::legacyxmlfile::variant_of(name)))
    } else if let Some((doc, why)) = diacraft_engine::svgfile::read_unattended(bytes, name).map_err(|e| cannot(&e))? {
        notes = OpenNotes::of_svg(name, why.as_deref());
        (doc, Some("svg"))
    } else if let Some((doc, imported)) = diacraft_engine::dotfile::read_unattended(bytes, name).map_err(|e| cannot(&e))? {
        notes = OpenNotes::of_report(imported);
        (doc, Some("dot"))
    } else if let Some((doc, imported)) = diacraft_engine::graphmlfile::read_unattended(bytes, name).map_err(|e| cannot(&e))? {
        notes = OpenNotes::of_report(imported);
        (doc, Some("graphml"))
    } else if let Some((doc, imported)) = diacraft_engine::bpmnfile::read_unattended(bytes, name).map_err(|e| cannot(&e))? {
        notes = OpenNotes::of_report(imported);
        (doc, Some("bpmn"))
    } else if let Some((doc, imported)) = diacraft_engine::mermaidfile::read_unattended(bytes, name).map_err(|e| cannot(&e))? {
        notes = OpenNotes::of_report(imported);
        (doc, Some("mermaid"))
    } else {
        let (doc, report) = diacraft_vsdx::read(bytes, limits).map_err(|e| {
            let extension = Path::new(name).extension().and_then(|extension| extension.to_str());
            match diacraft_engine::legacyxmlfile::no_xml_words(e.class(), extension) {
                Some(words) => cannot(&words),
                None => cannot(&e),
            }
        })?;
        (doc, report.variant.map(|variant| variant.extension()))
    };
    Ok((doc, input.map(str::to_owned), notes))
}

/// The line of one writer of the whole drawing (`make_web_page` or `make_presentation`), with what the open left out when it was imported.
fn make_answer(
    args: &ExportArgs,
    doc: &Document,
    input: Option<String>,
    notes: OpenNotes,
    write: fn(&ExportArgs, &Document) -> Result<Value, Failure>,
) -> Result<(Value, Option<String>, OpenNotes), Failure> {
    refuse_the_same_file(&args.file, &args.out, "--out is the drawing itself: it would be written over")?;
    let mut line = write(args, doc)?;
    notes.put_into(&mut line);
    Ok((line, input, notes))
}

/// The page `--page` picks, and its picture drawn in the format asked for.
fn render_picture<'a>(args: &ExportArgs, doc: &'a Document) -> Result<(&'a Page, Exported), Failure> {
    let count = doc.pages.len();
    // `--page N` is the page's number (public issue #19): the foreground pages first, in the order the file lists them, then the background pages, as the tabs show them and
    // `document.inspect` lists them. A file lists its background pages first, so the place in the file's list would draw the frame for `--page 1`. A page not asked for is page 1, the first
    // that is not a background: the picture of a drawing is not the picture of its frame.
    let number = args.page.unwrap_or(1);
    let page = doc.page_numbered(number).ok_or_else(|| no_such_page(count, number))?;
    refuse_the_same_file(&args.file, &args.out, "--out is the drawing itself: it would be written over")?;

    let paper = (!args.transparent).then_some(Rgba::WHITE);
    let text = if args.outlines { TextMode::AsOutlines } else { TextMode::AsText };
    let title = Some(page.name.to_string());
    // The faces `main` read once for the run (the machine's first, as the window does, or the bundled ones with `--bundled-fonts`): the same
    // database the engine's commits measure in, so that text is laid out in the faces a block was sized in.
    let mut renderer = Renderer::with_shared_fonts(diacraft_engine::measure::renderer_fonts());
    renderer.set_paper(paper);
    // A PNG is drawn on the machine's cores less one (`DIACRAFT_THREADS` says otherwise); the picture is the same bytes at any count.
    renderer.set_parallel(Parallel::with_threads(default_threads()));
    let made: Result<Exported, ExportError> = match args.format {
        Format::Png => export_png(&mut renderer, doc, page.id, args.dpi.unwrap_or(DEFAULT_DPI)),
        Format::Svg => diacraft_svg::export_page(&mut renderer, doc, page.id, &SvgOptions { paper, text, title, ..SvgOptions::default() }),
        Format::Pdf => diacraft_pdf::export_page(&mut renderer, doc, page.id, &PdfOptions { paper, text, title, ..PdfOptions::default() }),
        // A web page, a presentation and a scene are made by their own paths: every page, not one.
        Format::Html | Format::Pptx | Format::Excalidraw(_) => Err(ExportError::Encode("this type is not the picture of one page".to_owned())),
    };
    let exported = made.map_err(|e| Failure::Message(e.to_string()))?;
    Ok((page, exported))
}

/// Writes the picture `exported` of `page` and returns its line.
fn write_picture_line(args: &ExportArgs, page: &Page, exported: &Exported, notes: &OpenNotes) -> Result<Value, Failure> {
    diacraft_engine::prefs::written(atomic_write(Path::new(&args.out), &exported.bytes))
        .map_err(|e| Failure::Message(format!("cannot write the file: {}", describe(&e))))?;
    let skipped: Vec<Value> =
        exported.skipped.iter().map(|s| json!({"kind": format!("{:?}", s.kind), "count": s.count, "first": shown(&s.first, MOST_SHOWN)})).collect();
    let mut line = json!({
        "out": args.out,
        "format": args.format.name(),
        "page": {"id": page.id, "name": shown(&page.name, MOST_SHOWN)},
        "width": exported.width,
        "height": exported.height,
        "bytes": exported.bytes.len(),
        "skipped": skipped,
    });
    notes.put_into(&mut line);
    Ok(line)
}

/// One page as an Excalidraw scene, alone or inside its picture (`--out x.excalidraw`, `.excalidraw.png`, `.excalidraw.svg`): the engine's own `file.open` and `file.export`, whose answer the line
/// is, with `out` and, for a file that was imported, `imported`.
fn scene(args: &ExportArgs) -> Result<(Value, Option<String>, OpenNotes), Failure> {
    refuse_the_same_file(&args.file, &args.out, "--out is the drawing itself: it would be written over")?;
    let mut session = crate::new_session();
    let opened = session
        .execute("file.open", &json!({ "path": args.file, "edit_template": true }))
        .map_err(|e| Failure::Message(format!("cannot open the drawing: {}", engine_words(&e))))?;
    let number = args.page.unwrap_or(1);
    let doc = session.document().ok_or_else(|| no_such_page(0, number))?;
    let page = doc.page_numbered(number).ok_or_else(|| no_such_page(doc.pages.len(), number))?.id;
    let mut params = json!({ "path": args.out, "page": page });
    if let Some(dpi) = args.dpi {
        params["dpi"] = json!(dpi);
    }
    if args.outlines {
        params["text"] = json!("outlines");
    }
    if args.transparent {
        params["transparent"] = json!(true);
    }
    let mut line = session.execute("file.export", &params).map_err(|e| Failure::Message(format!("cannot write the scene: {}", engine_words(&e))))?;
    line["out"] = json!(args.out);
    let name = Path::new(&args.file).file_name().and_then(|n| n.to_str()).unwrap_or_default();
    let notes = OpenNotes::of_answer(name, &opened);
    notes.put_into(&mut line);
    Ok((line, opened["file"]["variant"].as_str().map(str::to_owned), notes))
}

/// What a person is told of a page number that the drawing, of `count` pages, has not.
pub(crate) fn no_such_page(count: usize, number: usize) -> Failure {
    let pages = if count == 1 { "1 page".to_owned() } else { format!("{count} pages") };
    Failure::Message(format!("the drawing has {pages}: there is no page {number}"))
}

/// The sentences of what the file of `line` could not keep, in the engine's words: none for a picture, which has no such summary.
pub fn summary(line: &Value) -> Vec<String> {
    line.get("written").and_then(Written::from_json).map(|what| written::words(&what)).unwrap_or_default()
}

/// The web page of the drawing (`--out x.html`): every page that is not a background, or the one `--page N` counts, as `file.export` writes it (`diacraft_engine::webpage`, which both
/// call), written whole or not at all. The line is `file.export`'s answer for a web page: `{out, format, bytes, pages, links, data_rows, data_rows_left_out, skipped}`.
fn make_web_page(args: &ExportArgs, doc: &diacraft_doc::Document) -> Result<Value, Failure> {
    let text = if args.outlines { TextMode::AsOutlines } else { TextMode::AsText };
    let one = the_one_page(args, doc)?;
    let pick = one.as_ref().map_or(Pick::All, |id| Pick::Only(id));
    let chosen = webpage::pick_pages(doc, pick).map_err(said)?;
    let first = chosen.first().map(|(_, name)| name.as_str()).unwrap_or_default();
    let title = webpage::default_title(Some(Path::new(&args.file)), doc, first);
    // The faces `main` read once for the run, as the pictures draw in them.
    let mut renderer = Renderer::with_shared_fonts(diacraft_engine::measure::renderer_fonts());
    renderer.set_parallel(Parallel::with_threads(default_threads()));
    let made =
        webpage::make(doc, &mut renderer, &Request { pick, title: &title, details: true, text, max_time: webpage::MAX_EXPORT_TIME }).map_err(said)?;
    diacraft_engine::prefs::written(atomic_write(Path::new(&args.out), &made.bytes))
        .map_err(|e| Failure::Message(format!("cannot write the file: {}", describe(&e))))?;
    let pages: Vec<Value> = made.pages.iter().map(|(id, name)| json!({"id": id, "name": shown(name, MOST_SHOWN)})).collect();
    let skipped: Vec<Value> =
        made.skipped.iter().map(|s| json!({"kind": format!("{:?}", s.kind), "count": s.count, "first": shown(&s.first, MOST_SHOWN)})).collect();
    Ok(json!({
        "out": args.out,
        "format": "html",
        "bytes": made.bytes.len(),
        "pages": pages,
        "links": {"written": made.links_written, "refused": made.links_refused},
        "data_rows": made.data_rows,
        "data_rows_left_out": made.data_rows_left_out,
        "skipped": skipped,
    }))
}

/// The presentation of the drawing (`--out x.pptx`): a slide for each page that is not a background, or for the one `--page N` counts, as `file.export` writes it
/// (`diacraft_engine::presentation`, which both call), written whole or not at all. The line is `file.export`'s answer.
fn make_presentation(args: &ExportArgs, doc: &diacraft_doc::Document) -> Result<Value, Failure> {
    let one = the_one_page(args, doc)?;
    let mut renderer = Renderer::with_shared_fonts(diacraft_engine::measure::renderer_fonts());
    renderer.set_parallel(Parallel::with_threads(default_threads()));
    // The clock of a session, which `SOURCE_DATE_EPOCH` sets as it does for a save.
    let request = presentation::Request {
        pick: one.as_ref().map_or(Pick::All, |id| Pick::Only(id)),
        at: crate::new_session().now(),
        max_time: webpage::MAX_EXPORT_TIME,
    };
    let made = presentation::make(doc, &mut renderer, &request).map_err(said)?;
    diacraft_engine::prefs::written(atomic_write(Path::new(&args.out), &made.bytes))
        .map_err(|e| Failure::Message(format!("cannot write the file: {}", describe(&e))))?;
    Ok(made.answer(&args.out))
}

/// The `ID` of the page `--page N` counts, when it was given.
fn the_one_page(args: &ExportArgs, doc: &diacraft_doc::Document) -> Result<Option<[u32; 1]>, Failure> {
    let Some(number) = args.page else { return Ok(None) };
    let page = doc.page_numbered(number).ok_or_else(|| no_such_page(doc.pages.len(), number))?;
    Ok(Some([page.id]))
}

/// What the engine says of an export it did not make.
fn said(failure: Failure_) -> Failure {
    match failure {
        Failure_::Bad(msg) | Failure_::Failed(msg) => Failure::Message(shown(&msg, MOST_SHOWN)),
        Failure_::Bug(msg) => Failure::Message(format!("{} (please report this bug)", shown(&msg, MOST_SHOWN))),
    }
}

/// `out` must not be the file `file`, with `words` saying why: writing over it would replace the file that was read with a picture of itself, or with a copy of itself that nothing
/// asked for. The two are the same when they are one file by their real paths, so a link to the file, and another spelling of its path, are caught. (A second name for the one file
/// that is no link, a hard link, is not the same path: a write goes to a new file beside the target and is renamed over it, which replaces that name and not the file.)
pub(crate) fn refuse_the_same_file(file: &str, out: &str, words: &str) -> Result<(), Failure> {
    let same = file == out || matches!((std::fs::canonicalize(file), std::fs::canonicalize(out)), (Ok(a), Ok(b)) if a == b);
    if same { Err(Failure::Message(words.to_owned())) } else { Ok(()) }
}

/// What the system said, as words: its kind, and not its text, which carries the path.
pub(crate) fn describe(error: &std::io::Error) -> &'static str {
    match error.kind() {
        std::io::ErrorKind::NotFound => "a folder in the path is not there",
        std::io::ErrorKind::PermissionDenied => "permission was refused",
        std::io::ErrorKind::IsADirectory => "the path is a folder",
        std::io::ErrorKind::StorageFull => "the disk is full",
        _ => "the system refused",
    }
}

#[cfg(test)]
#[path = "../../../unit-tests/apps/diacraft-cli/src/export/tests.rs"]
mod tests;
