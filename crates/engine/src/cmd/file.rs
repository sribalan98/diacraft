//! The document as a whole: making one, opening one, saving one and looking at it.

mod check_before;
pub(super) mod documents;
mod drawing;
mod drawio;
mod excalidraw;
mod made;
mod odg_open;
mod openers;
mod picture;
mod plan;
mod presentation;
pub(super) mod print;
pub(super) mod report;
pub(super) mod sample;
mod save_plan;
mod save_types;
pub(super) mod stencil_file;
mod stencil_meta;
mod target;
mod told;
mod webpage;
mod writer;

pub use save_types::save_as_allows;

pub(crate) use made::Made;
pub(crate) use target::Target;
pub(crate) use writer::Writer;

use drawing::Drawing;
use picture::Picture;
use plan::Plan;
use told::Told;

use std::path::Path;
use std::sync::Arc;

use diacraft_color::Rgba;
use diacraft_doc::Document;
use diacraft_render::export::{ExportError, Exported, TextMode, export_png};
use diacraft_render::{Parallel, Renderer, default_threads};
use diacraft_vsdx::{DiacraftPart, ErrorKind, Kind, LimitKind, ReadReport, Variant, VsdxError, check_extension};
use serde_json::{Value, json};

use super::params::{optional_bool, optional_whole};
use super::{CommandSpec, has_document, optional_text, required_text};
use crate::across::{self, Carried, Options};
use crate::check;
use crate::error::{OpenProblem, bad, cannot_open, failed, internal, shown};
use crate::file::{
    DrawioImage, ExcalidrawExport, FileError, FileFormat, FileStamp, OpenFile, package_file_cap, read_file_stamped, resolved_link, save_target,
    write_target,
};
use crate::memory::Reservation;
use crate::nativefile::{self, NativeState};
use crate::session::Restamp;
use crate::{HeldMemory, Result, Session, template};
use diacraft_native::Kind as NativeKind;
pub(super) use excalidraw::scene_copy;
use odg_open::{odg_cannot_open, odg_extension_note, odg_limits, refuse_a_flat_template};

/// The most warnings an open reports one by one; the report counts the rest.
const WARNINGS_SHOWN: usize = 20;

/// The most pixels to the inch `file.export` takes for a PNG: the renderer's own limits (16,384 pixels a side, 64 million in all) stop a larger
/// picture of a larger page, and this stops a number that no page could use. The CLI's `--dpi` has the same bound.
const MAX_DPI: f64 = 2400.0;

/// The pixels to the inch of a PNG when `dpi` is left out.
const DEFAULT_DPI: f64 = 96.0;

/// The VSDX types a name may end in, for the words of a refusal.
const VSDX_TYPES: &str = ".vsdx, .vsdm, .vssx, .vssm, .vstx or .vstm";

/// Every type a name may end in, for the words of a refusal: DiaCraft's own, the VSDX types, the OpenDocument drawing and template, a draw.io file and an Excalidraw scene.
const ALL_TYPES: &str = ".diacraft, .diacraft-stencil, .diacraft-template, .vsdx, .vsdm, .vssx, .vssm, .vstx, .vstm, .odg, .otg, .drawio, .drawio.svg, .drawio.png or .excalidraw";

/// The longest path a command takes, in bytes: no system names a longer one.
const MAX_PATH_BYTES: usize = 4_096;

/// The share of the XML of the package that a refused read has taken in before its figures are taken for the whole: an eighth. A read that was refused before that has told too little to scale.
const SEEN_AT_LEAST: u64 = 8;

/// The estimate of what a file needs is held to be past the budget when it is more than this much past it: a thirty-second. The estimate is of a read that was cut short and is
/// no measure: on drawings of 50,000 and 60,000 shapes in pages that are alike, refused at a fifth to nine tenths of the way, it ran 4 to 24 percent under what a read of the same file
/// alone charged (the earlier the refusal, the further under; measured on beast, 2026-11-21), so it errs toward the file, and a file is told too big only when it is clearly past.
const CLEARLY_PAST: u128 = 32;

/// A page of a drawing and its picture.
struct Drawn<'d> {
    page: &'d diacraft_doc::Page,
    exported: Exported,
}

/// What a Save As says of one type of file that no other has.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
struct Form {
    /// The compressed form of a draw.io file.
    compressed: bool,
    /// The page that a scene holds.
    page: Option<u32>,
}

/// Whose list of open built-in stencils a save keeps in DiaCraft's data: a template's and a drawing's, and no stencil file's.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum StencilList {
    Template,
    Drawing,
    Stencil,
}

/// Why a save is refused before anything is made: what the drawing is, and what it was asked to be. (A `.diacraft` drawing and a new one are saved as
/// an `.odg` or an `.otg` by the model writer.)
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Why {
    /// A stencil is no OpenDocument file: OpenDocument has no stencil format.
    StencilToOdg,
    /// A stencil is not saved as a draw.io diagram.
    StencilToDrawio,
    /// A stencil is not saved as a scene, which has no masters.
    StencilToExcalidraw,
    /// A name that is no type, for a drawing of this working format.
    NoType(Option<FileFormat>),
}

/// The path a save takes: the two writers that splice into the file the drawing was opened from, as before, the model writers that write the file from the drawing
/// alone, and the refusals.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum SavePath {
    /// DiaCraft's own format, a package written from the model. It copies what did not change from the package the drawing was read from or last saved as.
    Native(NativeKind),
    /// A VSDX file, spliced into the bytes the drawing was opened from (a new drawing has none, and the writer makes the skeleton).
    VsdxSplice(Variant),
    /// A VSDX file written from the model of a `.diacraft` drawing, by the VSDX model writer: there is no file to splice into.
    VsdxModel,
    /// An `.odg` or `.otg`, spliced into the bytes the drawing was opened from, in the kind a Save As names (a Save keeps the file's own).
    OdgSplice(diacraft_odg::Variant),
    /// An `.odg` or `.otg` written from the model of a `.diacraft` drawing or a new one by the `.odg` model writer: there is no file to splice into.
    OdgModel(diacraft_odg::Variant),
    /// A draw.io file, written from the model, whatever the drawing's working file is: nothing is spliced into a draw.io file.
    DrawioModel,
    /// An Excalidraw scene of one page, written from the model, whatever the drawing's working file is: nothing is spliced into a scene.
    ExcalidrawModel,
    /// Refused in words, and nothing is made.
    Refused(Why),
}

/// What starting a drawing from a template told.
struct Started {
    template: Value,
    /// What the template's list of stencils told: how many names were not opened (not a built-in id), and whether more were named than are looked at.
    told: Told,
    warnings: Vec<String>,
    file: Option<Value>,
}

/// What a file that was refused for memory beside what is held would have been refused as **alone**, as far as the report of the refusal can say.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum Alone {
    /// Too big for the whole budget too: closing what is open would not let it in.
    TooBig,
    /// It may be read alone: what is held is in the way (or the report cannot say how far the file goes).
    MayFit,
}

/// A file loaded for a read, and the room it was loaded under ([`load_for_read`]). **Its fields are dropped in the order they are declared: the bytes first, the room last**, so that on every
/// way out the room is given back to the next read only once the file is out of memory: a read that waits for the room starts to load its own file the moment it is given back, and a thread
/// that a loaded machine takes off its core in between would otherwise hold two files at once. **Keep it whole until the bytes are gone** (moved into
/// the drawing, or dropped): a function that takes the bytes and the room as two parameters drops the later one first, so a reader that took the room
/// last would give it back before the bytes of a file it refuses are gone.
pub(super) struct Loaded {
    /// The file's bytes, held to the room.
    pub(super) bytes: Vec<u8>,
    /// How the file looked when it was read.
    pub(super) stamp: FileStamp,
    /// The reservation `take` made, to be given to the read: dropped after the bytes.
    pub(super) room: Reservation,
}

/// What the session is told when the file is on the disk: the file it now stands on, given the drawing's own file as the save made it (its path, stamp and link already set), and the model it reads as.
type Settle = Box<dyn FnOnce(&mut Session, OpenFile)>;

impl StencilList {
    /// The list a VSDX type keeps.
    fn of_vsdx(kind: Kind) -> StencilList {
        match kind {
            Kind::Template => StencilList::Template,
            Kind::Drawing => StencilList::Drawing,
            Kind::Stencil => StencilList::Stencil,
        }
    }

    /// The list a kind of `.diacraft` file keeps.
    fn of_native(kind: NativeKind) -> StencilList {
        match kind {
            NativeKind::Template => StencilList::Template,
            NativeKind::Drawing => StencilList::Drawing,
            NativeKind::Stencil => StencilList::Stencil,
        }
    }

    /// The word the warning about a list that could not be written calls the file by.
    fn word(self) -> &'static str {
        if self == StencilList::Template { "template" } else { "file" }
    }
}

/// The warnings an open lists: **at most [`WARNINGS_SHOWN`] in all**, the notes the command makes itself (`first`, put in front of the reader's, and
/// `last`, behind them) never cut, and the reader's own filling the room they leave (a note put in after the reader's 20 would make 21, where the
/// docs say "first 20"). The count that goes with the list is the whole, and the caller makes it.
fn listed_warnings(first: Option<String>, reader: &[String], last: impl IntoIterator<Item = String>) -> Vec<String> {
    let last: Vec<String> = last.into_iter().collect();
    let room = WARNINGS_SHOWN.saturating_sub(usize::from(first.is_some()) + last.len());
    first.into_iter().chain(reader.iter().take(room).cloned()).chain(last).collect()
}

/// The open's note of the picture shapes on the drawing's pages that show a picture with no visible pixels: one sentence with their count, a note the open
/// makes itself (never cut), `None` when no shape shows one.
fn no_visible_pixels_note(s: &Session) -> Option<String> {
    let n = s.document().map_or(0, crate::draw::pictures::no_visible_pixels_count);
    (n > 0).then(|| crate::draw::pictures::no_visible_pixels_words(n))
}

#[expect(clippy::too_many_lines, reason = "command table")]
pub(super) fn specs() -> Vec<CommandSpec> {
    let mut specs = vec![
        cmd!(query "document.inspect", "Inspect Document", [], None, "none", has_document, inspect),
        cmd!(
            "file.new",
            "New",
            ["File"],
            Some("Cmd+N"),
            "template: text, optional. A built-in id from template.list or a template file (.diacraft-template, .otg, .vstx or .vstm), blank when omitted; units: metric or us for a built-in or blank drawing. It defaults to the system measurement region; variant: text, optional, only with a built-in template that has variant_choices in template.list (cross_functional_flowchart). It is cross_functional (the template's own drawing), horizontal, shared_process or vertical, the last three making their lanes with a sample flowchart on them (not with wizard or sample); wizard: optional object for a built-in startup wizard. It is either {empty:true} to create its template page or {input:{...}} with the complete parameters of its diagram builder; sample: text, optional, an id from sample.list. That sample diagram is made by running its script into a drawing of its own, unsaved and with no file, in the units given (not with template or wizard)",
            super::documents::can_replace_drawing,
            new
        ),
        cmd!(
            "file.open",
            "Open",
            ["File"],
            Some("Cmd+F12"),
            "path: the drawing, stencil or template file to open (.diacraft, .diacraft-stencil or .diacraft-template, DiaCraft's own, or .vsdx, .vsdm, .vssx, .vssm, .vstx or .vstm), or an \
             OpenDocument drawing (.odg) or drawing template (.otg). The file's own type decides, not its extension. A flat drawing .fodg is read, saved back as a flat file by file.save, and \
             saved by file.save_as as a .diacraft file, an .odg or a VSDX type, as any drawing is, but never as a .fodg. It may be a draw.io diagram (.drawio or .dio, and any file whose bytes \
             are one, a .xml among them, and an SVG or a PNG image that holds a diagram). The bytes decide, and the window's Open dialog lists only .drawio and .dio. Such a diagram opens as a \
             drawing of its own that has no file, clean and with nothing to undo, and the result's imported field says what the open left out, drew plainly or routed again. An opened diagram has \
             no file of its own, and file.save_as writes it as a .drawio file too, or as a .diacraft file, an .odg or a VSDX type. Its own file is written only by a save or an export that names \
             it. It may be a legacy XML drawing, stencil or template (.vdx, .vsx or .vtx, told by its root). That opens as a drawing of its own that has no file, and a .vsx as a stencil of its \
             own, clean and with nothing to undo, with what the open left out in the result's imported field. No save writes these three types. It may be an SVG drawing (.svg or .svgz, told by \
             its bytes) that holds no diagram. That opens as a drawing of its own holding it as one picture in the middle of its page, with no file, clean and with nothing to undo, the result's \
             warnings saying why a picture shows as a placeholder. It may be a scene JSON drawing (.excalidraw or .json) or saved clipboard JSON payload, which opens as a drawing of its own with \
             counted import notes and no source file to save over. It may be a DOT graph (.dot or .gv), a GraphML graph (.graphml) or a Mermaid flowchart (.mmd or .mermaid), each opening as a \
             drawing of its own with editable shapes and glued connectors. It may also be a BPMN process model (.bpmn), opening as a drawing of its own with editable BPMN notation; \
             edit_template: true to open a template file itself, to change the template. It is false when left out. A template then opens as a drawing made from it, which has no file until it is \
             saved with file.save_as; as_copy: true to open the file as a copy (Open a copy on a recent drawing's row). The copy is a drawing of its own that holds what the file holds, has no \
             file, is clean and has nothing to undo, and that file.save_as gives a file to, while the file itself is only read. The answer's file.as_copy is true (false when left out)",
            super::documents::can_replace_drawing,
            open
        ),
        cmd!(
            "file.save",
            "Save",
            ["File"],
            Some("Cmd+S"),
            "force: true to save over the file even if something else has changed it on the disk after the drawing was opened or last saved (false when left out). A drawing opened from an .odg is saved as an .odg (an .otg as the template it is), and a change the .odg writer does not write is refused with the reason and nothing is written. A drawing opened from a flat .fodg is saved back as a flat file, whatever the file is called. A drawing opened from a .diacraft file, or saved as one with file.save_as, is saved as a .diacraft file of the same kind (a drawing, a stencil or a template), whatever the file is called. One opened from a VSDX file is saved as that. A drawing whose own file is a .drawio or .dio (one that file.save_as wrote) is written again as that, every page, from the drawing alone, in the form (plain or compressed) that Save As chose. The result's `written` field says what the file could not keep. A file is never turned into another format by its name: a file whose name is another format's (a VSDX package called a.odg, an .odg called a.diacraft) is refused with the way out, which is file.save_as",
            super::documents::can_save_drawing,
            save
        ),
        cmd!(
            "file.save_as",
            "Save As",
            ["File"],
            Some("Cmd+Shift+S"),
            "path: where to write the drawing, and its extension says which kind of file it is. It may be .diacraft, .diacraft-stencil or .diacraft-template (DiaCraft's own format, which any drawing can be saved as, and the default for a drawing with no file). It may be \
             .vsdx, .vsdm, .vssx, .vssm, .vstx or .vstm: a drawing opened from a VSDX file is written into that file's own parts as before. A drawing with no file and a .diacraft drawing have no VSDX file to write into, and are written from the drawing alone. It may be .odg \
             (a drawing) or .otg (a drawing template), the OpenDocument package: a drawing opened from an .odg is written into that file's own package. A drawing with no file and a .diacraft drawing are written from the drawing alone, and a stencil is never saved as one. It \
             may be .drawio (or .dio, its other name), every page of the drawing as one diagram file, written from the drawing alone, whose `written` field in the result says what the file could not keep. A stencil is never saved as one, and every page is written whatever is \
             shown. It may be .drawio.svg or .drawio.png (any case), the same file inside the SVG or the PNG picture of the first page. It may be .excalidraw, one page of the drawing as an Excalidraw scene, written from the drawing alone, whose `written` field says what the \
             file could not keep (a stencil is never saved as one). The file written becomes the drawing's own file. A drawing with a page that its .excalidraw file does not hold stays unsaved (`dirty` true), and a later file.save writes the same page again, the first when \
             that page is gone. A drawing is saved in its own format unless this names another. A save across the VSDX and OpenDocument formats writes the file from the drawing alone, and what the type cannot say rides inside the file: the result's `carried` field says what. \
             A flat .fodg is never offered (save the drawing as an .odg). A drawing opened from a flat .fodg is saved by this command as any drawing is, written from the drawing alone. The .fodg is left as it is, and file.save writes it back as a flat file; force: true to \
             save over the drawing's own file. It does so even if something else has changed it on the disk after the drawing was opened or last saved (false when left out); drop_macros: true to leave the macro project out of the file. It does so when the drawing holds one \
             and the type cannot hold it: a VSDX type that allows no macros (.vsdx, .vssx or .vstx, whatever language the project is in), or a file of the other format. It is false when left out: a save to a type that cannot hold the project is refused, and nothing is \
             written. A Save As that leaves it out leaves it out of every file.save into that file after it, and the drawing keeps it; drop_objects: true to leave the embedded objects of the other format out of the file. Each shape that showed one shows its picture, and the \
             drawing still holds them. It is false when left out, and the objects are then written where the type can hold them and ride in the file where it cannot. A Save As that leaves them out leaves them out of every file.save into that file after it. The result's \
             `carried` says what the file carries. A .drawio file holds each object as its picture whatever this says, and no macro project. So a drawing with one is saved as it only with drop_macros; compressed: true for the compressed form of a .drawio or .dio file. It is \
             the same for the file inside a .drawio.svg or .drawio.png (false when left out: plain). Another type takes no form from it; page: for an .excalidraw file only, the ID of the page it holds (the first page that is not a background when left out)",
            super::documents::can_save_drawing,
            save_as
        ),
        cmd!(query "file.status", "File Status", ["File"], None, "none", has_document, status),
        cmd!(
            "file.export",
            "Export",
            ["File"],
            None,
            "path: where to write the picture, and its extension (.png, .svg or .pdf, in any case) says which. It may be a .drawio or .dio file, a copy of every page of the drawing as one diagram file, whose `written` field says what the file could not keep. A stencil is \
             refused, and a macro project is left out and said there. It may be a .drawio.svg or .drawio.png, the picture of one page with that diagram file inside it. It may be an .html or .htm file, a web page: one file of inline SVG with a list of links to the pages, \
             no script and nothing fetched, whose `pages`, `title` and `details` are below. It may be a .pptx file, a presentation: a wide slide for each page with the page's name as its title and the page as a picture under it, which takes `page` and `pages` and no other \
             choice. An .excalidraw name writes one page as an Excalidraw scene, whose `written` field says what the file could not keep (a stencil is refused). An .excalidraw.png or .excalidraw.svg name writes the picture of that page with the scene inside it; page: the \
             ID of the page to export. It is the first page that is not a background when left out, and it is ignored for a .drawio file, which holds every page. It is the page drawn by a .drawio.svg or .drawio.png, and the one page of a web page or a presentation, which \
             is refused with pages; pages: for a web page or a presentation only. It is `all` (the default: every page that is not a background, in order) or a list of page ids. Each is a page of the drawing, refused with page; title: for a web page only, the title and \
             heading of the page (the drawing's file name without its type when left out). The title of a presentation is the drawing's own, which document.set_properties sets; details: for a web page only. It is true (the default) for a closed Shape data table under each \
             page that has shown shape data rows, false for none; dpi: pixels to the inch of a PNG. It is 96 when left out, above 0 and at most 2400, and refused for a .drawio file, a web page or a presentation; text: for an SVG, a PDF or a web page. It is `text` (the \
             default: letters are text where the font allows it) or `outlines` (every letter as paths), refused for a .drawio file or a presentation; transparent: true for no white paper under the drawing. It is refused for a .drawio file, a web page or a presentation; \
             compressed: true for the compressed form of a .drawio or .dio file. It is the same for the file inside a .drawio.svg or .drawio.png (false when left out: plain). Another type takes no form from it, and a web page or a presentation refuses it",
            has_document,
            export
        ),
    ];
    specs.extend(check_before::specs());
    specs
}

/// Whether writing to `target` would replace the drawing that is open: it is the file the drawing was opened from or last saved to, by its
/// path or by where the paths lead (a link, a `..`, another spelling).
pub(super) fn is_the_open_drawing(target: &Path, own: Option<&Path>) -> bool {
    let Some(own) = own else {
        return false;
    };
    if target == own {
        return true;
    }
    // A file in memory has one spelling: no link, `..` or other name leads to it.
    if crate::memfs::active() {
        return false;
    }
    matches!((std::fs::canonicalize(target), std::fs::canonicalize(own)), (Ok(a), Ok(b)) if a == b)
}

/// Writes one page of the drawing as a picture, a vector file or a PDF, by the extension of `path`. **It changes nothing in the drawing**:
/// it is not an undo step, does not mark the drawing saved, and does not give it a file. The page is drawn as the window draws it (the renderer's
/// own walk), so the grid, rulers and guides are not in it, and what the page left out or drew by a stand-in is returned, as the window counts it.
///
/// **What a path may be** is `file.save_as`'s rule, judged before anything is written: a link is refused unless it leads to the drawing's own file
/// (`save_target`), the extension is judged on the file that would be written, a folder, a device or a pipe is refused, and **the drawing's own file
/// is never written** (a link to it, or another spelling of its path, is refused as the drawing itself). The picture is made whole in memory, then
/// goes to a temporary file beside the target and is renamed over it, so a failure leaves a file that was there as it was.
///
/// → `{format, page: {id, name}, width, height, bytes, skipped: [{kind, count, first}]}`: the size in the format's own units (pixels, CSS pixels,
/// points), and `skipped` as `Exported::skipped` has it. **A `.drawio` or `.dio` name** writes a copy of every page as one draw.io file instead ([`drawio::export`]), and a
/// `.drawio.svg` or `.drawio.png` name the picture of one page with that file inside ([`drawio::export_image`]). **A `.pptx` name** writes a presentation ([`presentation::export`]).
fn export(s: &mut Session, p: &Value) -> Result<Value> {
    const ID: &str = "file.export";
    if s.in_group() {
        return Err(failed(ID, format!("`{ID}` cannot run inside a batch or other undo group")));
    }
    let path = Path::new(required_text(p, "path", ID)?);
    let page = optional_whole(p, "page", ID)?;
    let dpi = match p.get("dpi") {
        None | Some(Value::Null) => None,
        Some(v) => match v.as_f64() {
            Some(n) if n.is_finite() && n > 0.0 && n <= MAX_DPI => Some(n),
            _ => return Err(bad(ID, format!("`dpi` must be a number above 0 and at most {MAX_DPI}"))),
        },
    };
    let text = match optional_text(p, "text", ID)? {
        None | Some("text") => TextMode::AsText,
        Some("outlines") => TextMode::AsOutlines,
        Some(_) => return Err(bad(ID, "`text` must be `text` or `outlines`")),
    };
    let transparent = optional_bool(p, "transparent", ID)?.unwrap_or(false);
    let compressed = optional_bool(p, "compressed", ID)?.unwrap_or(false);
    // The file that would be written, and what it is: a link is refused unless it leads to the open drawing, and then the drawing itself is.
    let target = save_target(path, s.path()).map_err(|e| failed(ID, format!("the picture could not be saved: {e}")))?;
    if is_the_open_drawing(&target, s.path()) {
        return Err(failed(ID, "the picture could not be saved: that is the drawing's own file, which an export never writes"));
    }
    if let Some(scene) = ExcalidrawExport::of_path(&target) {
        let drawing = Drawing { format: excalidraw::picture_of(scene), dpi, text, transparent };
        return excalidraw::export(s, ID, p, (path, &target), scene, page, &drawing);
    }
    // A presentation is a slide for each page, made by `crate::presentation`.
    if presentation::is_presentation(&target) {
        return presentation::export(s, ID, p, path, &target);
    }
    // A draw.io file is no picture: it is a copy of every page of the drawing, written by [`drawio::export`]. A diagram inside a picture is that picture of a page, holding the file.
    // A web page is no picture of one page: every page of the drawing in one file of inline SVG, made by `crate::webpage`.
    if webpage::is_web_page(&target) {
        return webpage::export(s, ID, p, path, &target, text);
    }
    let (format, image) = match Target::of_path(&target) {
        Target::Drawio => (None, None),
        Target::DrawioImage(image) => (Some(Picture::holding(image)), Some(image)),
        _ => (Some(Picture::of(&target).ok_or_else(|| bad(ID, picture::EXPORT_WORDS))?), None),
    };
    let Some(format) = format else { return drawio::export(s, ID, p, path, &target, compressed) };
    if dpi.is_some() && format != Picture::Png {
        return Err(bad(ID, "`dpi` is for a PNG: an SVG is in CSS pixels and a PDF in points"));
    }
    if p.get("text").is_some_and(|t| !t.is_null()) && format == Picture::Png {
        return Err(bad(ID, "`text` is for an SVG or a PDF: a PNG has only pixels"));
    }
    if image.is_some() {
        drawio::refuse_a_stencil(s, ID, Why::StencilToDrawio)?;
    }
    let doc = s.document_or(ID)?;
    let drawn = draw_page(ID, doc, page, &Drawing { format, dpi, text, transparent })?;
    if let Some(image) = image {
        return drawio::export_image(s, ID, path, &target, compressed, image, &drawn);
    }
    let (page, exported) = (drawn.page, &drawn.exported);
    write_target(&target, &exported.bytes).map_err(|e| failed(ID, format!("the picture could not be saved: {e}")))?;
    Ok(json!({
        "format": format.name(),
        "page": { "id": page.id, "name": page.name },
        "width": exported.width,
        "height": exported.height,
        "bytes": exported.bytes.len(),
        "skipped": skipped_json(&exported.skipped),
    }))
}

/// The page `page` of `doc` (the first that is not a background when `None`) drawn as `drawing` says, by the renderer's own walk, as the window draws it: what `file.export` writes, and what a
/// drawing saved inside a picture holds (W-R14).
fn draw_page<'d>(cmd: &str, doc: &'d Document, page: Option<u32>, drawing: &Drawing) -> Result<Drawn<'d>> {
    let page = match page {
        Some(id) => doc.page(id).ok_or_else(|| bad(cmd, format!("no page has id {id}")))?,
        None => doc.first_foreground_page().ok_or_else(|| bad(cmd, "the drawing has no pages"))?,
    };
    let paper = (!drawing.transparent).then_some(Rgba::WHITE);
    let title = Some(page.name.to_string());
    let text = drawing.text;
    let mut renderer = export_renderer();
    renderer.set_paper(paper);
    let made: std::result::Result<Exported, ExportError> = match drawing.format {
        Picture::Png => export_png(&mut renderer, doc, page.id, drawing.dpi.unwrap_or(DEFAULT_DPI)),
        Picture::Svg => {
            diacraft_svg::export_page(&mut renderer, doc, page.id, &diacraft_svg::SvgOptions { paper, text, title, ..Default::default() })
        }
        Picture::Pdf => {
            diacraft_pdf::export_page(&mut renderer, doc, page.id, &diacraft_pdf::PdfOptions { paper, text, title, ..Default::default() })
        }
    };
    Ok(Drawn { page, exported: made.map_err(|e| failed(cmd, e.to_string()))? })
}

/// The renderer an export draws with: the machine's faces first, as the window lays text out, so that an export is set in the faces the person sees, and a PNG drawn on the machine's cores
/// less one (`DIACRAFT_THREADS` says otherwise), the same bytes at any count.
fn export_renderer() -> Renderer {
    let mut renderer = Renderer::with_shared_fonts(crate::measure::renderer_fonts());
    renderer.set_parallel(Parallel::with_threads(default_threads()));
    renderer
}

/// `skipped` of an answer: what the picture left out or drew by a stand-in.
fn skipped_json(skipped: &[diacraft_render::Skipped]) -> Vec<Value> {
    skipped.iter().map(|s| json!({ "kind": format!("{:?}", s.kind), "count": s.count, "first": shown(&s.first) })).collect()
}

/// Writes the drawing to the file it was opened from or last saved to, keeping everything in that file the edits did not touch. A drawing
/// that has no file yet is an error (the frontend asks for a path and runs `file.save_as`). The file's extension is judged as `file.save_as`
/// judges it, and **a drawing opened through a link is written to the file the link led to when it was opened**, though the link may lead
/// elsewhere by now. **A file that has changed on the disk since the drawing was opened or last saved is not replaced** unless `force` is
/// true: the command ends with [`crate::EngineError::ChangedOnDisk`] and writes nothing. → `{bytes, variant, dirty, parts, warnings,
/// warning_count}`, as `file.save_as` gives it.
fn save(s: &mut Session, p: &Value) -> Result<Value> {
    const ID: &str = "file.save";
    let force = optional_bool(p, "force", ID)?.unwrap_or(false);
    let path = s.path().map(Path::to_path_buf).ok_or_else(|| failed(ID, "this drawing has no file yet: use file.save_as to give it one"))?;
    save_to(s, ID, &path, false, force, Options::default())
}

/// Writes the drawing to `path`, which becomes the drawing's file; the kind of file follows its extension. A drawing that was opened from a
/// file keeps every part of that file the edits did not touch, byte for byte. A file that is already at `path` is replaced only when the new
/// one has been written whole beside it. **A link at `path` is refused** unless it leads to the drawing's own file (the one it was opened from or
/// last saved to): the file a link leads to is never written because a caller named the link, and the extension is judged on the file that
/// would be written. When `path` is the drawing's own file, a change made to it on the disk since the drawing was opened or last saved stops the
/// save, as for `file.save`, unless `force` is true. → `{bytes, variant, dirty: false, parts: {kept, rewritten, added, removed}, warnings: [..first
/// 20..], warning_count}`.
fn save_as(s: &mut Session, p: &Value) -> Result<Value> {
    const ID: &str = "file.save_as";
    let path = Path::new(required_text(p, "path", ID)?);
    let force = optional_bool(p, "force", ID)?.unwrap_or(false);
    let options = Options {
        drop_macros: optional_bool(p, "drop_macros", ID)?.unwrap_or(false),
        drop_objects: optional_bool(p, "drop_objects", ID)?.unwrap_or(false),
    };
    // The form of a draw.io file, which another type has no form to take, and the page of a scene.
    let form = Form { compressed: optional_bool(p, "compressed", ID)?.unwrap_or(false), page: optional_whole(p, "page", ID)? };
    make_save_in_form(s, ID, path, true, force, options, form)?.commit(s, ID)
}

/// The saved state of the session, and the type of document a save writes: whether the drawing has unsaved changes, whether it has a file, and its **format**
/// (`diacraft`, `vsdx`, `odg` or `drawio`: what a save writes unless the person picks another), its **variant** (the extension of the type the file was read as or last saved as, without the
/// dot: `diacraft`, `diacraft-stencil`, `diacraft-template`, `vsdx`, `vsdm`, `vssx`, `vssm`, `vstx`, `vstm`, `odg`, `otg`, `drawio` or `dio`, and `drawio_svg` or `drawio_png` for a diagram
/// inside a picture) and its **kind** (`drawing`, `stencil` or `template`).
/// → `{dirty, has_file, format, variant, kind}`; the last three are `null` for a drawing that has no file of a type (a new one, one made from a template), but `kind` is `stencil` for a new stencil. The path is the frontend's to
/// know (it gave it); [`Session::path`] has it for a frontend in this process.
fn status(s: &mut Session, _: &Value) -> Result<Value> {
    let source = s.source();
    let format = source.and_then(OpenFile::format);
    let variant = source.and_then(OpenFile::extension).filter(|_| format.is_some());
    let variant = variant.map(|extension| DrawioImage::of_extension(extension).map_or(extension, DrawioImage::variant));
    let kind = variant.and_then(|variant| match variant {
        "odg" | "drawio" | "dio" | "drawio_svg" | "drawio_png" | "excalidraw" => Some("drawing"),
        "otg" => Some("template"),
        other => nativefile::kind_of_extension(other).map(|kind| kind.word()).or_else(|| Variant::from_extension(other).map(Variant::kind_word)),
    });
    // A stencil that has no file yet is one all the same.
    let kind = kind.or_else(|| s.is_stencil().then_some("stencil"));
    Ok(json!({ "dirty": s.is_dirty(), "has_file": s.path().is_some(), "format": format.map(FileFormat::word), "variant": variant, "kind": kind }))
}

/// **A save, with the file made in memory and not yet written**: `file.save` and `file.save_as` are [`make_save`] and then [`Made::commit`], and `file.check_compatibility`
/// is [`make_save`] alone.
fn save_to(s: &mut Session, cmd: &str, path: &Path, by_extension: bool, force: bool, options: Options) -> Result<Value> {
    make_save(s, cmd, path, by_extension, force, options)?.commit(s, cmd)
}

/// How the file at `target` looks now, asked of the session's store for a file of My Shapes and of the disk for any other; `None` when it is not there.
fn stamp_of_target(s: &Session, target: &Path) -> Option<FileStamp> {
    match super::my_shapes::place::name_of(target) {
        Some(name) => super::my_shapes::place::stamp_now(s, &name),
        None => FileStamp::of_path(target),
    }
}

/// **The time recorded as the drawing's modified time**: every Save As, edited or not, and
/// every save of a changed drawing (changes that are not saved, or no file of its own yet) record it, in the file and in the drawing that is open, for every format; a Save with no edit into
/// the drawing's own file records none and writes what it wrote. `None` when no clock can be read.
fn save_time(s: &Session, save_as: bool) -> Option<Arc<str>> {
    let records = save_as || s.is_dirty() || !s.source().is_some_and(OpenFile::is_named);
    records.then(|| s.now().and_then(diacraft_calc::utc_iso)).flatten().map(Arc::from)
}

/// **The first half of the save both commands share: the file made in memory** ([`save_to`] commits it, and `file.check_compatibility` stops here). It is given `&Session` and changes nothing in
/// it, and writes no file. The file that would be written is settled first ([`save_target`]: a link is refused unless it leads to the
/// drawing's own file), and for `file.save_as` the extension of that file says the kind. The file is made in memory, and the writer reads it back
/// before it is returned, so a document the writer cannot write leaves the disk untouched; then it goes to a temporary file beside the target and
/// is renamed over it, so a disk that cannot be written leaves the old file as it was. Only then is the session told the drawing is saved.
///
/// **The drawing's own file**. A path that is the drawing's own, opened or saved through a link, is written at the file the link led to
/// then, resolved once when it was opened or saved: a link pointed elsewhere since does not move the save. Before anything is written, that
/// file is compared with how it looked when the drawing was opened or last saved (its size and modified time, `FileStamp`); if something else has
/// changed it, the save is [`crate::EngineError::ChangedOnDisk`] and nothing is written, unless `force` is true. Both commands judge the extension
/// of the file that would be written; `file.save_as` takes the kind of file from it, and `file.save` keeps the kind the file had.
fn make_save(s: &Session, cmd: &str, path: &Path, by_extension: bool, force: bool, options: Options) -> Result<Made> {
    make_save_in_form(s, cmd, path, by_extension, force, options, Form::default())
}

/// The file a save writes: the drawing's own path, opened through a link, is the file the link led to then (`own` is the drawing's own path and the file it led to), and any other path is judged as it is.
/// A file of My Shapes is written through the session's store, and no link, folder or device can stand where it is (`Made::commit`). The folders automation may reach are asked first.
fn settled_target(s: &Session, cmd: &str, path: &Path, own: Option<(&Path, &Path)>) -> Result<std::path::PathBuf> {
    if let Some(name) = super::my_shapes::place::name_of(path) {
        super::my_shapes::place::permit(s, Some(&name), crate::file_access::Access::Write)
            .map_err(|e| failed(cmd, format!("the stencil could not be saved: {e}")))?;
        return Ok(path.to_path_buf());
    }
    let unsaved = |e| failed(cmd, format!("the drawing could not be saved: {e}"));
    match own {
        Some((own_path, resolved)) if own_path == path && resolved != own_path => save_target(resolved, None).map_err(unsaved),
        _ => save_target(path, own.map(|(_, resolved)| resolved)).map_err(unsaved),
    }
}

/// [`make_save`] with the form a Save As asks for; a Save keeps the form of the file.
fn make_save_in_form(s: &Session, cmd: &str, path: &Path, by_extension: bool, force: bool, options: Options, form: Form) -> Result<Made> {
    save_plan::make_save_in_form(s, cmd, path, by_extension, force, options, form)
}

/// The warning of a save that could not put the list of open stencils in the file: its DiaCraft data is of a version this build does not read, which it keeps as it is and does not
/// interpret.
fn not_recorded_words(what: &str) -> String {
    format!(
        "the stencils open now were not recorded in the {what}: the file holds DiaCraft data of a version this build does not read, which it keeps as it is"
    )
}

/// Our rule: a template or a drawing that is saved keeps the built-in stencils open at that moment, as the list in DiaCraft's part that names them,
/// when they are not the ones its document already implies (a template: its own list, or the stencils a new session has; a drawing: its own list, or, with none, the stencils a new drawing
/// has and the ones its masters came from, `template::stencils_of_drawing`, which is what `file.open` opens for it). A file opened and saved again with its stencils as it opened them is
/// then written as it was, and one that has no list, whoever made it, is not given one for nothing. The list goes into the copy that is written; a drawing takes the copy's list when the save
/// commits (not dirty, no undo step), so the reopened drawing is the one that was saved, and a template's drawing keeps its own list. A list that is the stencils a new session has takes the
/// child out of the copy, and the part with it when nothing else is in it, and **a copy no different from the drawing is not a copy** (it is no edit). Stencils opened from files are not kept:
/// a file never names a path. → the document to write, the word the file is called by when the list could not be put in (the file's DiaCraft data is of a version this build does not read, which
/// it keeps as it is and does not change), and whether the written list is a drawing's to take. A copy shares every page and master with
/// the drawing, so a `.diacraft` package copies what the copy did not change.
///
/// **A save takes from the list only what the person closed**: a stencil the drawing names that could not be opened stays where the list had it, and so does an id this build does
/// not have ([`template::set_stencil_names_keeping`]). A drawing opened short of memory and saved again is then the drawing it was, and opens its stencils where there is room.
fn with_stencil_list<'d>(s: &Session, doc: &'d Arc<Document>, kind: StencilList) -> (std::borrow::Cow<'d, Document>, Option<&'static str>, bool) {
    let implied = match kind {
        StencilList::Stencil => return (std::borrow::Cow::Borrowed(&**doc), None, false),
        StencilList::Template => template::stencils_opened_by(doc),
        StencilList::Drawing => template::stencils_of_drawing(doc).ids,
    };
    let listed = with_unopened(s.stencils().open_builtins(), &implied, s.stencils().unopened());
    if listed == implied {
        return (std::borrow::Cow::Borrowed(&**doc), None, false);
    }
    let mut copy = Document::clone(doc);
    if !template::set_stencil_names_keeping(&mut copy, &listed) {
        return (std::borrow::Cow::Borrowed(&**doc), Some(kind.word()), false);
    }
    // The list of the stencils a new session has takes the child out, and a drawing that had none is as it was.
    if copy.diacraft == doc.diacraft {
        (std::borrow::Cow::Borrowed(&**doc), None, false)
    } else {
        let adopted = kind == StencilList::Drawing;
        (std::borrow::Cow::Owned(copy), None, adopted)
    }
}

/// `doc` with the `Data` element a drawing's save wrote: the drawing takes its stencil list once the file is on the disk, as the model the reopened file holds.
fn keeping_diacraft(mut doc: Document, diacraft: Option<&Arc<diacraft_doc::RawElement>>) -> Document {
    if let Some(diacraft) = diacraft {
        doc.diacraft = Some(Arc::clone(diacraft));
    }
    doc
}

/// `open` with the stencils of `unopened` that `implied` names put back where it has them, after the nearest stencil before each that is in the answer. With none, `open` as it is.
fn with_unopened(open: &[&'static str], implied: &[&'static str], unopened: &[&'static str]) -> Vec<&'static str> {
    let mut all = open.to_vec();
    for (at, id) in implied.iter().enumerate() {
        if !unopened.contains(id) || all.contains(id) {
            continue;
        }
        let before = implied.get(..at).unwrap_or_default().iter().rev().find_map(|earlier| all.iter().position(|kept| kept == earlier));
        let place = before.map_or(0, |found| found.saturating_add(1)).min(all.len());
        all.insert(place, id);
    }
    all
}

/// **The package data of the file a drawing stands on goes with the drawing**. A drawing opened from an `.odg` holds the package data of the file as it read it (the
/// generator, the thumbnail, the manifest's rows, `meta.xml`'s fields, `settings.xml`, the entries nothing reads), and a splice save writes some of it anew, so the model is not the
/// file's reading of itself, and neither is an earlier version of the drawing that undo brings back. A model writer is given the package data of the file **as it is now**: the one
/// the drawing was opened from, or the one the last save wrote (`diacraft_odg::read_package_data`, put on the drawing it writes), whatever version of the drawing that is. A drawing that
/// stands on no `.odg` (a VSDX file, a `.diacraft`, a new drawing, a flat drawing) is given as it is. A file that cannot be read again beside the drawing refuses the save, in words,
/// with nothing written.
fn with_file_package_data<'d>(
    cmd: &str,
    source: Option<&OpenFile>,
    to_write: std::borrow::Cow<'d, Document>,
) -> Result<std::borrow::Cow<'d, Document>> {
    let Some(data) = source.map(crate::odgfile::file_package_data).transpose().map_err(|words| failed(cmd, words))?.flatten() else {
        return Ok(to_write);
    };
    // **What the Save As that wrote the file left out is not the file's to take from the drawing**: the file lacks the parts of the macro project and of the objects it was asked to leave
    // out, and the package data replaces the drawing's parts with the file's. The drawing keeps them.
    let asked = source.and_then(OpenFile::odg).map(|state| state.left_out().asked).filter(|asked| !asked.is_empty());
    let before = asked.map(|_| to_write.parts.clone());
    let mut copy = to_write.into_owned();
    data.put(&mut copy);
    if let (Some(asked), Some(before)) = (asked, before) {
        across::dropped::keep_parts(&mut copy, &before, asked);
    }
    Ok(std::borrow::Cow::Owned(copy))
}

/// The OpenDocument type an extension (without its dot) names, in any case: `.odg` a drawing, `.otg` a template.
pub(crate) fn odg_variant_of_extension(extension: &str) -> Option<diacraft_odg::Variant> {
    if extension.eq_ignore_ascii_case("odg") {
        Some(diacraft_odg::Variant::Drawing)
    } else if extension.eq_ignore_ascii_case("otg") {
        Some(diacraft_odg::Variant::Template)
    } else {
        None
    }
}

/// **The path of a save** (Calls 15, 16 and 18). Pure: what the drawing's working file is (`None` for a new drawing and one made from a template), whether the drawing is
/// a stencil, and what the name says to write.
///
/// | Working file | Target | Path |
/// |---|---|---|
/// | `.diacraft` | `.diacraft` (any kind) | `Native` |
/// | `.diacraft` | a VSDX type | `VsdxModel` |
/// | `.diacraft` | `.odg` or `.otg` | `OdgModel` |
/// | VSDX | a VSDX type, or `.diacraft` | `VsdxSplice`, `Native` |
/// | `.odg` or `.otg` | `.odg`, `.otg`, `.diacraft` | `OdgSplice`, `Native` |
/// | VSDX | `.odg` or `.otg` | `OdgModel` (a save across) |
/// | `.odg` or `.otg` | a VSDX type | `VsdxModel` (a save across) |
/// | a new drawing (NP10: no file's bytes) | a VSDX type, `.diacraft`, `.odg` or `.otg` | `VsdxModel`, `Native`, `OdgModel` |
/// | any (a new one among them) | `.drawio`, `.dio`, `.drawio.svg` or `.drawio.png` | `DrawioModel` (a picture holds it, W-R14) |
/// | `.drawio` | a VSDX type, `.diacraft`, `.odg` or `.otg` | `VsdxModel`, `Native`, `OdgModel`: as a new drawing (no file's bytes) |
/// | a stencil | `.odg` or `.otg` | refused: OpenDocument has no stencil format |
/// | a stencil | a diagram's types | refused: a stencil is not saved as a diagram file |
/// | any but a stencil | `.excalidraw` | `ExcalidrawModel`: one page |
/// | `.excalidraw` | a VSDX type, `.diacraft`, `.odg` or `.otg` | `VsdxModel`, `Native`, `OdgModel`: as a new drawing (no file's bytes) |
pub(crate) fn save_path(working: Option<FileFormat>, stencil: bool, target: Target) -> SavePath {
    match (working, target) {
        (_, Target::Odg(_)) if stencil => SavePath::Refused(Why::StencilToOdg),
        (_, Target::Drawio | Target::DrawioImage(_)) if stencil => SavePath::Refused(Why::StencilToDrawio),
        (_, Target::Drawio | Target::DrawioImage(_)) => SavePath::DrawioModel,
        (_, Target::Excalidraw) if stencil => SavePath::Refused(Why::StencilToExcalidraw),
        (_, Target::Excalidraw) => SavePath::ExcalidrawModel,
        (_, Target::Other) => SavePath::Refused(Why::NoType(working)),
        (Some(FileFormat::Diacraft), Target::Diacraft(kind)) => SavePath::Native(kind),
        // A `.diacraft` drawing has no VSDX file to splice into, and neither has a new drawing (NP10: it keeps no template's bytes) or one that stands on a draw.io file or a scene (it keeps no
        // bytes): all are written from the model.
        (Some(FileFormat::Diacraft | FileFormat::Drawio | FileFormat::Excalidraw) | None, Target::Vsdx(_)) => SavePath::VsdxModel,
        (Some(FileFormat::Diacraft | FileFormat::Drawio | FileFormat::Excalidraw) | None, Target::Odg(variant)) => SavePath::OdgModel(variant),
        (Some(FileFormat::Vsdx), Target::Vsdx(variant)) => SavePath::VsdxSplice(variant),
        (Some(FileFormat::Vsdx | FileFormat::Drawio | FileFormat::Excalidraw) | None, Target::Diacraft(kind)) => SavePath::Native(kind),
        // **A save across the two formats**: the drawing's working file is the other format, so there is no file of this format to splice into, and
        // the model writer of the target writes the file from the model, with what the target cannot say riding in its carrier.
        (Some(FileFormat::Vsdx), Target::Odg(variant)) => SavePath::OdgModel(variant),
        (Some(FileFormat::Odg), Target::Odg(variant)) => SavePath::OdgSplice(variant),
        (Some(FileFormat::Odg), Target::Diacraft(kind)) => SavePath::Native(kind),
        (Some(FileFormat::Odg), Target::Vsdx(_)) => SavePath::VsdxModel,
    }
}

/// The words of a refusal of a save, in two forms: the words `file.save_as` gives (the name is wrong, a bad parameter) and the words `file.save` gives, which takes no parameter and has a
/// file of its own already (a failure that says to use `file.save_as`), or `None` where the words are the same.
fn save_words(why: Why) -> (String, Option<String>) {
    let odg_name = "this drawing's file name must end in .odg or .otg: use file.save_as to give it one";
    match why {
        Why::StencilToOdg => {
            ("a stencil is not saved as an .odg: OpenDocument has no stencil format. Save it as .diacraft-stencil, .vssx or .vssm".to_owned(), None)
        }
        Why::StencilToDrawio => ("a stencil is not saved as a draw.io diagram".to_owned(), None),
        Why::StencilToExcalidraw => ("a stencil is not saved as an Excalidraw scene".to_owned(), None),
        Why::NoType(Some(FileFormat::Excalidraw)) => (
            format!("the file name must end in {ALL_TYPES}"),
            Some("the drawing's file name must end in .excalidraw: use file.save_as to give it one".to_owned()),
        ),
        Why::NoType(Some(FileFormat::Drawio)) => (
            format!("the file name must end in {ALL_TYPES}"),
            Some("the drawing's file name must end in .drawio or .dio: use file.save_as to give it one".to_owned()),
        ),
        // A drawing opened from an `.odg` has a name that is no type: Save As takes every type (a save across the formats is written), and Save, which keeps the file's own format,
        // says what the file's name must end in.
        Why::NoType(Some(FileFormat::Odg)) => (format!("the file name must end in {ALL_TYPES}"), Some(odg_name.to_owned())),
        Why::NoType(Some(FileFormat::Vsdx)) => (
            format!("the file name must end in {ALL_TYPES}"),
            Some(format!("the drawing's file name must end in {VSDX_TYPES}: use file.save_as to give it one")),
        ),
        // A new drawing and a `.diacraft` drawing have no file name to be wrong for `file.save` (a `.diacraft` file is saved as the kind it is, and a new drawing has no file yet): the words are
        // `file.save_as`'s.
        Why::NoType(_) => (format!("the file name must end in {ALL_TYPES}"), None),
    }
}

/// The refusal of a save, in words that name what is missing and the way out ([`save_words`]): a bad parameter for `file.save_as`, whose name is wrong, and a failure for `file.save`.
fn refused_save(cmd: &str, why: Why, by_extension: bool) -> crate::EngineError {
    let (words, own_file) = save_words(why);
    if by_extension { bad(cmd, words) } else { failed(cmd, own_file.unwrap_or(words)) }
}

/// The content stamp a VSDX save takes again: when the file holds another modified time than the drawing did (`saved_at` against `held`), and the drawing was what its stamp said.
fn restamp_of_a_new_time(s: &Session, saved_at: Option<&Arc<str>>, held: Option<&Arc<str>>, content_unchanged: bool) -> Option<Restamp> {
    let new_time = saved_at.is_some() && saved_at != held;
    (new_time && (content_unchanged || s.is_as_stamped())).then_some(Restamp::Pending)
}

/// The drawing a save is given, with `at` as its modified time; as it is when the save records none.
fn with_time<'d>(doc: std::borrow::Cow<'d, Document>, at: Option<&Arc<str>>) -> std::borrow::Cow<'d, Document> {
    let Some(at) = at else { return doc };
    let mut timed = doc.into_owned();
    Arc::make_mut(&mut timed.props).modified = Some(Arc::clone(at));
    std::borrow::Cow::Owned(timed)
}

/// The save of a drawing as a `.diacraft` file (`nativefile::save`): the bytes are made whole in memory, and what the package cannot hold is refused in its words, leaving the disk and the
/// drawing as they were; then they go to a temporary file beside the target and are renamed over it. Only then is the session told the drawing is saved, and it keeps the package just written
/// with what the next save copies from it: **an unchanged drawing saved again is the same file**.
/// → `{bytes, variant, kind, format, macros_dropped: 0, dirty: false, copied, warnings, warning_count}`: `variant` is the extension of the type written (`diacraft`, `diacraft-stencil` or
/// `diacraft-template`), `format` the version of the format (`1.1`) and `copied` how many entries of the package were copied as they were from the file the drawing was read from or last saved as.
///
/// This is the making of it ([`make_save`]): the file in memory, the check after the save of a drawing that came from another format, and what the session is told when it is written. It writes no file and changes no session.
fn make_native(s: &Session, cmd: &str, path: &Path, target: std::path::PathBuf, kind: NativeKind, saved_at: Option<Arc<str>>) -> Result<Made> {
    let crate::session::SaveInputs { doc, source, .. } = s.save_inputs().ok_or_else(|| failed(cmd, "no document open"))?;
    // A template and a drawing keep the built-in stencils open at that moment, as a VSDX file does.
    let (to_write, not_recorded, listed_drawn) = with_stencil_list(s, &doc, StencilList::of_native(kind));
    let edited = s.is_dirty() || matches!(to_write, std::borrow::Cow::Owned(_));
    // A drawing that stands on an `.odg` takes the package data of that file as it is now: it is no edit of the drawing.
    let to_write = with_file_package_data(cmd, source.as_ref(), to_write)?;
    let took_file_data = took_the_files_package_data(source.as_ref(), matches!(to_write, std::borrow::Cow::Owned(_)));
    let to_write = with_time(to_write, saved_at.as_ref());
    // A drawing that is what its stamp says is stamped again with its new time, and the file holds that stamp.
    let restamp = saved_at.as_ref().filter(|_| s.is_as_stamped()).map(|at| s.stamp_at(at));
    let saved = nativefile::save::save(cmd, s, &to_write, source.as_ref(), kind, edited, restamp)?;
    // **The check after the save**: a `.diacraft` file written from a drawing that came from a file of another format is read back and compared with the drawing. One written from
    // a `.diacraft` drawing, or a new one, is not: it holds the whole model, and copies what did not change. **A drawing made from a template file** has no file of its own,
    // and came from the VSDX or the `.odg` reader all the same: it is checked as one opened from such a file is.
    let checked =
        native_save_checked(source.as_ref().and_then(OpenFile::format), &to_write).then(|| check::check_native(&to_write, &saved.bytes, false));
    let mut said: Vec<String> = Vec::new();
    if let Some(what) = not_recorded {
        said.push(not_recorded_words(what));
    }
    said.extend(saved.warnings.iter().cloned());
    let warnings: Vec<String> = said.iter().take(WARNINGS_SHOWN).cloned().collect();
    let result = json!({
        "bytes": saved.bytes.len(),
        "variant": nativefile::variant_word(kind),
        "kind": kind.word(),
        "format": format!("{}.{}", diacraft_native::FORMAT.0, diacraft_native::FORMAT.1),
        "macros_dropped": 0,
        "dirty": false,
        "carried": Carried::none().to_json(),
        "checked": checked_json(checked.as_ref()),
        "copied": saved.copied,
        "warnings": warnings,
        "warning_count": said.len(),
    });
    // The drawing's model is the one that was saved: no second model is kept (the baseline shares what the drawing holds), so the process counts it once.
    // **The drawing leaves the `.odg` it stood on as the model the file holds**: the file is written with the package data of the `.odg` as it is now, which the drawing did not hold
    // (a splice into the `.odg` writes some of it anew), and the next save, which stands on this file, would write the drawing's own: other bytes with no edit. The very model written becomes the
    // drawing, no undo step, so that the next save copies every entry of it.
    let written = if took_file_data || listed_drawn {
        Some(to_write.into_owned())
    } else {
        // (The copy given to the writer is let go of before the closure takes the drawing: the copy may borrow it.)
        drop(to_write);
        None
    };
    let state = saved.state;
    let settle: Settle = Box::new(move |s, file| {
        let file = file.with_native(state);
        match written {
            Some(written) => {
                let baseline = Document::clone(&written);
                s.adopt_saved_with(written, file, baseline);
            }
            None => {
                let baseline = Document::clone(&doc);
                s.mark_saved(&doc, file, baseline);
            }
        }
    });
    Ok(Made::new(Writer::Diacraft, FileFormat::Diacraft, result, saved.bytes, path, target, settle).records(saved_at, restamp.map(Restamp::Known)))
}

/// Whether a save was given the package data of the `.odg` the drawing stands on ([`with_file_package_data`]) rather than the drawing as it is: what it was given is a copy (`copied`), for a drawing
/// whose working file is an `.odg`.
fn took_the_files_package_data(source: Option<&OpenFile>, copied: bool) -> bool {
    copied && source.and_then(OpenFile::format) == Some(FileFormat::Odg)
}

/// The arithmetic of [`check_save_peak`] for a session that holds `held` bytes and a copy of `copy`: what the save holds beside the hold (the peak less it), or, for a peak past the address
/// space less its sixty-fourth, the figures of the refusal: what the drawing and the copy are, the peak and the most a save may hold.
pub(crate) fn save_peak(held: u64, copy: u64) -> std::result::Result<u64, (u64, u64, u64)> {
    let need = held.saturating_add(copy);
    let peak = need.saturating_add(350 << 20);
    let space = diacraft_sheetxml::model::ADDRESS_SPACE_BYTES;
    let most = space - space / 64;
    // What the save holds beside the session's hold, which the threads of the save are held beside (`crate::threads`).
    if peak <= most { Ok(peak.saturating_sub(held)) } else { Err((need, peak, most)) }
}

/// **The peak of a save of a `.vsdx`**: the writer makes the file and **reads it back to check it**, which holds a second copy of the drawing beside the first,
/// so the save holds what the session holds (the drawing, its steps and the model the last save kept) and the copy that the read-back makes. Measured on the reader's own diagram shapes
/// (14 cells, 2 formulas, a path of 5 rows, a text), a save peaks at **the sum of the two as the count makes it, and 350 MiB** (the count holds the tree of each formula;
/// 20,000 shapes over three pages: 371 MiB held, 981 MiB at the peak; 40,000: 743, 1,641; 50,000: 929, 2,005; 58,000: 1,078, 2,389: the sum and 350 MiB is the least
/// that is over each by 100 MiB or more, 5 to 11 percent). A drawing whose peak would pass the address space (less its sixty-fourth, 2,883 MiB: main saves 76,000 of these shapes at 2,894 MiB, and the check refuses from 78,000, where main aborts) is refused **before anything is made**, in words, and not
/// left to abort the process. **Gives what the save holds beside what the session holds** (the peak less the session's hold: the copy and the writer's own), beside which the threads of the
/// save are held to the address space where the process has a limit ([`crate::threads::save_threads_within`]: a drawing near the edge of what a save may hold is saved on one thread).
fn check_save_peak(cmd: &str, s: &Session, doc: &Document) -> Result<u64> {
    let held = s.model_held().unwrap_or(0);
    let copy = diacraft_sheetxml::model::held_bytes_of([doc], u64::MAX);
    let (need, peak, most) = match save_peak(held, copy) {
        Ok(beside) => return Ok(beside),
        Err(figures) => figures,
    };
    Err(failed(
        cmd,
        format!(
            "the drawing could not be saved: the save reads the file it makes back to check it, which holds a second copy of the drawing beside the first (the drawing and the copy are {} MiB \
             of model, and the save would hold about {} MiB, more than the {} MiB a save may hold); remove shapes or pages, or save the drawing in parts",
            need >> 20,
            peak >> 20,
            most >> 20
        ),
    ))
}

/// The save of a drawing that came from an `.odg` (`odgfile::save`): the bytes are made whole in memory and the writer reads them back before they are
/// returned, so a change it cannot write is refused in its own words and leaves the disk and the drawing as they were; then they go to a temporary
/// file beside the target and are renamed over it. Only then is the session told the drawing is saved, and it keeps the file just written with the
/// index the writer gave for it: the next save compares the drawing with that, and an unchanged one is no edit.
/// → `{bytes, variant: "odg" | "otg", kind: "drawing" | "template", form: "package" | "flat", edited, macros_dropped: 0, dirty: false, warnings, warning_count, notes}`: `notes` is the save note
/// (`odgfile/note.rs`), an array of `{class, words, cross_shape_formulas, shape_data}`, empty when the drawing holds nothing a LibreOffice save would drop; it is not a warning.
///
/// **The kind of document**. `wanted` is the kind the extension of a Save As names (`.odg` a drawing, `.otg` a template), `None` for a Save, which keeps the kind the
/// package has. The kind is asked of the writer only when it is not the kind the package says it is (a package saved as the kind it is is saved as it was, byte for byte when nothing
/// changed): the writer changes the media type in the two places a package states it and nothing else, and a package with no place to state the other kind is refused in words.
///
/// This is the making of it ([`make_save`]): the file in memory, which writes no file and changes no session.
fn make_odg(
    s: &Session,
    cmd: &str,
    path: &Path,
    target: std::path::PathBuf,
    wanted: Option<diacraft_odg::Variant>,
    options: Options,
    time: Option<Arc<str>>,
) -> Result<Made> {
    let crate::session::SaveInputs { doc, source, baseline } = s.save_inputs().ok_or_else(|| failed(cmd, "no document open"))?;
    let source = source.ok_or_else(|| internal(cmd, "an .odg drawing with no file"))?;
    let own = diacraft_odg::sniff(source.bytes());
    let ask = wanted.filter(|kind| Some(*kind) != own);
    // **An `.odg` drawing keeps the built-in stencils open at that moment**, as a VSDX and a `.diacraft` one do: the list rides in DiaCraft's data, which the writer
    // splices into the file's document part. It goes into the copy the writer is given, and a drawing takes that list when the save commits (not dirty, no undo step), so the reopened drawing
    // is the one saved and an unchanged save writes the file as it was.
    let (write_doc, not_recorded, listed_drawn) = match ask.or(own) {
        Some(diacraft_odg::Variant::Template) => (std::borrow::Cow::Borrowed(&*doc), None, false),
        _ => with_stencil_list(s, &doc, StencilList::Drawing),
    };
    let write_doc = match write_doc {
        std::borrow::Cow::Borrowed(_) => Arc::clone(&doc),
        std::borrow::Cow::Owned(listed) => Arc::new(listed),
    };
    let written_for_drawing = if listed_drawn { Some(Arc::clone(&write_doc)) } else { None };
    let mut saved = crate::odgfile::save::save(
        cmd,
        &write_doc,
        &source,
        s.is_dirty(),
        crate::odgfile::save::Beside { history: s.history(), baseline: baseline.as_deref(), modified: time.as_ref(), save_as: wanted.is_some() },
        ask,
        options,
    )?;
    // The splice writes the time into an edited file and into every Save As: a Save with no edit keeps its own, and the drawing with it.
    let saved_at = time.filter(|_| saved.edited || wanted.is_some());
    let restamp = (saved_at.is_some() && s.is_as_stamped()).then_some(Restamp::Pending);
    if let Some(what) = not_recorded {
        saved.warnings.insert(0, not_recorded_words(what));
    }
    // A field made since the file was read is written as the text it shows: an `.odg` edited in place holds a field only where the file had one, and the save says so.
    if let Some(words) = crate::draw::fields::new_fields_note(&doc, baseline.as_deref()) {
        saved.warnings.push(words);
    }
    // The comments of the drawing: an `.odg` does not hold them, and the save says so.
    saved.warnings.extend(crate::draw::comments::odg_words(&doc));
    // A flat drawing has no document file of DiaCraft's, which is where an `.odg` keeps the window settings: one whose settings were set is told so on every save.
    if source.is_flat() && doc.window_flags().is_some() {
        saved.warnings.push(crate::view::NOT_IN_A_FLAT_FILE.to_owned());
    }
    let warnings: Vec<String> = saved.warnings.iter().take(WARNINGS_SHOWN).cloned().collect();
    // What the package says now, which the writer's own check of what it made has settled.
    let kind = diacraft_odg::sniff(&saved.bytes).or(ask).or(own).unwrap_or(diacraft_odg::Variant::Drawing);
    let result = json!({
        "bytes": saved.bytes.len(),
        "variant": kind.extension(),
        "kind": odg_kind_word(kind),
        "form": if source.is_flat() { "flat" } else { "package" },
        "edited": saved.edited,
        "macros_dropped": 0,
        "dirty": false,
        "carried": saved.carried.to_json(),
        // A save into the file the drawing was opened from is read back and compared with the drawing, as every other save is.
        "checked": checked_json(saved.checked.as_ref()),
        "warnings": warnings,
        "warning_count": saved.warnings.len(),
        "notes": saved.notes,
    });
    let state = saved.state;
    let settle: Settle = Box::new(move |s, file| {
        let file = file.with_odg(state).with_extension(Some(kind.extension()));
        if let Some(written) = written_for_drawing {
            let written = Arc::try_unwrap(written).unwrap_or_else(|shared| Document::clone(&shared));
            let baseline = Document::clone(&written);
            s.adopt_saved_with(written, file, baseline);
        } else {
            let baseline = Document::clone(&doc);
            s.mark_saved(&doc, file, baseline);
        }
    });
    Ok(Made::new(Writer::OdgSplice, FileFormat::Odg, result, saved.bytes, path, target, settle).records(saved_at, restamp))
}

/// The save of a drawing that has no `.odg` to splice into as an `.odg` or an `.otg`: a `.diacraft` drawing, or a new one. The bytes are made whole in memory by the
/// model writer (`odgfile::save::save_model`: `diacraft_odg::write_with(doc, None, ..)`, the thumbnail and the generator following the content stamp), which reads them back before they are
/// returned, so a drawing it cannot write is refused in words with nothing written; then they go to a temporary file beside the target and are renamed over it. Only then is the session told the
/// drawing is saved, and **the file written is the drawing's own** from then on: it keeps the file just written with the index the writer gave, so the next save splices into it and an unchanged
/// drawing is no edit.
/// → `{bytes, variant: "odg" | "otg", kind: "drawing" | "template", form: "package", edited, macros_dropped: 0, dirty: false, warnings, warning_count, notes}`, as `file.save` gives it for an `.odg`:
/// `edited` is whether the content is not what a file it was read from held (a drawing made new has no such file, and is edited).
///
/// This is the making of it ([`make_save`]): the file in memory, which writes no file and changes no session.
fn make_odg_model(
    s: &Session,
    cmd: &str,
    path: &Path,
    target: std::path::PathBuf,
    variant: diacraft_odg::Variant,
    options: Options,
    saved_at: Option<Arc<str>>,
) -> Result<Made> {
    let crate::session::SaveInputs { doc, source, .. } = s.save_inputs().ok_or_else(|| failed(cmd, "no document open"))?;
    // A drawing that stands on an `.odg` (a Save As of it to another `.odg` that leaves something out) takes the package data of that file as it is now, as every save from the model of one does, and
    // what the file was written without stays out of the file written.
    let working = source.as_ref().filter(|f| f.format() == Some(FileFormat::Odg));
    let earlier = working.and_then(OpenFile::odg).map(|state| state.left_out().asked).unwrap_or_default();
    let choice = earlier.union(options);
    let given_doc = match working {
        Some(file) => Arc::new(with_file_package_data(cmd, Some(file), std::borrow::Cow::Borrowed(&*doc))?.into_owned()),
        None => Arc::clone(&doc),
    };
    let stands_on_an_odg = working.is_some();
    // **A drawing saved as an `.odg` keeps the built-in stencils open at that moment**: the list rides in DiaCraft's data, which the `.odg` writer carries in its
    // document file, as the VSDX and `.diacraft` writers do. The list goes into the copy the writer is given, and the drawing takes it when the save commits (no undo step, not dirty).
    let (write_doc, not_recorded, listed_drawn) = match variant {
        diacraft_odg::Variant::Drawing => match with_stencil_list(s, &given_doc, StencilList::Drawing) {
            (std::borrow::Cow::Owned(listed), said, drawn) => (Arc::new(listed), said, drawn),
            (std::borrow::Cow::Borrowed(_), said, drawn) => (Arc::clone(&given_doc), said, drawn),
        },
        // A template keeps the behaviour it had: a Save As to `.otg` writes no list from the model yet.
        diacraft_odg::Variant::Template => (Arc::clone(&given_doc), None, false),
    };
    let write_doc = crate::view::with_modified(write_doc, saved_at.as_ref());
    let listed_diacraft = if listed_drawn { write_doc.diacraft.clone() } else { None };
    let mut saved = crate::odgfile::save::save_model(cmd, s, &write_doc, variant, choice)?;
    if let Some(what) = not_recorded {
        saved.warnings.insert(0, not_recorded_words(what));
    }
    // The comments of the drawing: an `.odg` does not hold them, and the save says so.
    saved.warnings.extend(crate::draw::comments::odg_words(&doc));
    let warnings: Vec<String> = saved.warnings.iter().take(WARNINGS_SHOWN).cloned().collect();
    let result = json!({
        "bytes": saved.bytes.len(),
        "variant": variant.extension(),
        "kind": odg_kind_word(variant),
        "form": "package",
        "edited": saved.edited,
        "macros_dropped": saved.macros_dropped,
        "dirty": false,
        "carried": saved.carried.to_json(),
        "checked": checked_json(saved.checked.as_ref()),
        "warnings": warnings,
        "warning_count": saved.warnings.len(),
        "notes": saved.notes,
    });
    let state = saved.state;
    let settle: Settle = Box::new(move |s, file| {
        // The content stamp the drawing has is the drawing's, and the file written keeps it (`Session::mark_saved`).
        let file = file.with_odg(state).with_extension(Some(variant.extension()));
        // **The drawing leaves the `.odg` it stood on as the model the file was written from**, as a Save As to `.diacraft` does (`save_native`): the model writer was given the package data
        // of that `.odg` as it is now, with its parts, relationships and properties, which the drawing does not hold, and every save into the new file is given the drawing. A Save after a Save As with
        // `drop_objects` was an edit: the first file holds the VSDX object as its own, so the model given lacked the part and kept the relationship that named it, and the drawing has the part, which
        // `drop_objects` leaves out with the relationship. No undo step.
        if stands_on_an_odg {
            let base = Arc::try_unwrap(given_doc).unwrap_or_else(|shared| Document::clone(&shared));
            let written = keeping_diacraft(base, listed_diacraft.as_ref());
            let baseline = Document::clone(&written);
            s.adopt_saved_with(written, file, baseline);
        } else if let Some(diacraft) = &listed_diacraft {
            let written = keeping_diacraft(Document::clone(&doc), Some(diacraft));
            let baseline = Document::clone(&written);
            s.adopt_saved_with(written, file, baseline);
        } else {
            let baseline = Document::clone(&doc);
            s.mark_saved(&doc, file, baseline);
        }
    });
    let restamp = (saved_at.is_some() && s.is_as_stamped()).then_some(Restamp::Pending);
    Ok(Made::new(Writer::OdgModel, FileFormat::Odg, result, saved.bytes, path, target, settle).records(saved_at, restamp))
}

/// Whether a save as `.diacraft` is checked: the drawing's working file is a VSDX file or an `.odg`, or it has none and **holds the data of one** (a drawing
/// made from a `.vstx`, `.vstm` or `.otg` template, or from a built-in template, which is a `.vstx`): it came from that format's reader. A `.diacraft` drawing, and one made new, which holds no
/// other format's data, are not checked: the file holds the whole model.
fn native_save_checked(working: Option<FileFormat>, doc: &Document) -> bool {
    match working {
        Some(FileFormat::Vsdx | FileFormat::Odg) => true,
        Some(FileFormat::Diacraft) => false,
        // A drawing that stands on a draw.io file or on a scene is written as a new one is: what it holds of another format says whether it is checked.
        Some(FileFormat::Drawio | FileFormat::Excalidraw) | None => {
            doc.ext.get().is_some()
                || doc.parts.iter().any(|p| matches!(p.format, diacraft_doc::Format::Vsdx | diacraft_doc::Format::Odf))
                || doc.pages.iter().any(|p| p.ext.get().is_some())
        }
    }
}

/// The save result's `checked` field: what the check after a save found, or `null` for a save that is not checked (a `.diacraft` file written from a `.diacraft` drawing or a new one,
/// and a draw.io file).
fn checked_json(checked: Option<&check::Outcome>) -> Value {
    checked.map_or(Value::Null, check::Outcome::to_json)
}

/// The word for an OpenDocument package's kind, as the VSDX types' are (`drawing`, `template`).
fn odg_kind_word(kind: diacraft_odg::Variant) -> &'static str {
    match kind {
        diacraft_odg::Variant::Drawing => "drawing",
        diacraft_odg::Variant::Template => "template",
    }
}

/// → the document: `{title, version, pages: [{id, name, background}], history: {undo, redo}}`, the pages in the order they are numbered: the foreground pages first,
/// then the background pages, each in the file's order, so page N is the N-th.
fn inspect(s: &mut Session, _: &Value) -> Result<Value> {
    describe("document.inspect", s)
}

/// Replaces the document, if any, with a new one and a fresh history, and does not go on the history:
/// there is no save yet, so nothing the old document held can be lost to a step that undo could not bring back.
///
/// **Blank**, when `template` is left out: one page and the root style, and Basic Shapes the only built-in stencil open (the list of the catalogue's blank drawing). **From a template**:
/// `template` is the id of a built-in template (`template.list`: it is made into the bytes of a `.vstx` and read as a template file is, so there is one
/// way to start from a template) or the path of a template file (`.diacraft-template`, `.vstx` or `.vstm`, read as `file.open` reads a file; a drawing or a stencil is refused,
/// in words). The new drawing is the template's content with its page setup, styles and theme, **unsaved and with no file** (`file.save` says to use
/// `file.save_as`), **keeping its model and no file's bytes** (NP10: the package it was read from is let go, and the model holds every part of it), so its first save is `.diacraft`
/// (the window's default) or, by Save As to a VSDX type, written from the model; and **the stencils the template names are open**.
/// A template that cannot be read leaves the open document as it is.
/// **A variant** of a built-in template makes the drawing that `variant` names: [`start_variant`].
/// → the new document, as `document.inspect`; and, when a template was used, `template` (`{id, name, builtin: true, units}`, with `variant` when one was asked for, or `{id: null, name: null,
/// builtin: false}`), `stencils` (`{open: [ids], ignored}`: the built-in stencils now open, and how many names in the template were not opened),
/// `warnings`, and for a template file `file`: `{variant, kind, bytes, warning_count, skipped_count}`.
fn new(s: &mut Session, p: &Value) -> Result<Value> {
    const ID: &str = "file.new";
    // Before any work: a batch cannot hold a new document, and a template would otherwise be made, or a file read, before `replace_document` says so.
    if s.in_group() {
        return Err(failed(ID, format!("`{ID}` cannot run inside a batch or other undo group")));
    }
    let units = template::requested_units(p)?;
    let key = optional_text(p, "template", ID)?;
    let variant = optional_text(p, "variant", ID)?;
    let wizard_asked = p.get("wizard").is_some_and(|v| !v.is_null());
    if let Some(sample) = optional_text(p, "sample", ID)? {
        if key.is_some() || variant.is_some() || wizard_asked {
            return Err(bad(ID, "give `sample` alone (with `units` if you like), not with `template`, `variant` or `wizard`"));
        }
        return start_sample(s, ID, sample, units);
    }
    let chosen = variant.map(|word| chosen_variant(ID, key, word)).transpose()?;
    if chosen.is_some() && wizard_asked {
        return Err(bad(ID, "`variant` is not given with `wizard`"));
    }
    let (started, completed) = if let Some((spec, kind)) = chosen {
        // The first of a template's variants is its own drawing.
        let started = if template::variants_of(spec.id).first() == Some(&kind) {
            let (mut started, _) = start_builtin(s, ID, spec, units, None)?;
            started.template["variant"] = json!(kind.id);
            started
        } else {
            start_variant(s, ID, spec, units, kind)?
        };
        (Some(started), None)
    } else if let Some(setup) = p.get("wizard").filter(|v| !v.is_null()) {
        let spec = key.and_then(template::find).ok_or_else(|| bad(ID, "wizard requires an available built-in wizard template"))?;
        let wizard = crate::startup_wizard::StartupWizard::for_template(spec).ok_or_else(|| bad(ID, "this template has no startup wizard"))?;
        let (start, result) = start_builtin(s, ID, spec, units, Some(wizard.completion(setup)?))?;
        (Some(start), result)
    } else if let Some(key) = key {
        (Some(start_from(s, ID, key, units)?), None)
    } else {
        let blank = template::document(ID, &template::BLANK, template::BLANK.start(units))?;
        let blank = in_new_language(s, ID, blank)?;
        begin_from_template(s, ID, blank, None)?;
        (None, None)
    };
    let mut result = describe(ID, s)?;
    if let Some(completed) = completed {
        result["wizard"] = completed;
    }
    // A blank drawing is answered as it always was; the keys below are there when a template was used.
    if let Some(started) = started {
        result["template"] = started.template;
        result["stencils"] = stencils_json(s, started.told.ignored);
        result["warnings"] = json!(started.warnings);
        if let Some(file) = started.file {
            result["file"] = file;
        }
    }
    Ok(result)
}

/// The sample diagram `id` as a new drawing: its script runs in a session of its own and only a drawing it finished is installed, so a script
/// that fails leaves the drawing on view as it was. → the new drawing as `document.inspect`, with `sample` (`{id, name}`), `stencils` (`{open, ignored}`) and `warnings`.
fn start_sample(s: &mut Session, cmd: &str, id: &str, units: crate::stencil::Units) -> Result<Value> {
    let Some(found) = crate::sample::find(id) else {
        let ids: Vec<&str> = crate::sample::SAMPLES.iter().map(|sample| sample.id).collect();
        return Err(bad(cmd, format!("no sample `{}` (see sample.list): {}", shown(id), ids.join(", "))));
    };
    let not_made = |e: String| failed(cmd, format!("the sample `{}` was not made: {e}", found.id));
    let script = crate::sample::parse(found.script).map_err(not_made)?;
    let doc = crate::sample::build(s.budget(), &script, units).map_err(not_made)?;
    let doc = in_new_language(s, cmd, doc)?;
    begin_from_template(s, cmd, doc, None)?;
    let warnings = super::stencils::open_listed(s, &script.header.stencils);
    let mut result = describe(cmd, s)?;
    result["sample"] = json!({ "id": found.id, "name": script.header.name });
    result["stencils"] = stencils_json(s, 0);
    result["warnings"] = json!(warnings);
    Ok(result)
}

/// The built-in stencils that are open, and how many names the template that opened them gave that were not opened.
fn stencils_json(s: &Session, ignored: usize) -> Value {
    json!({ "open": s.stencils().open_builtins(), "ignored": ignored })
}

/// Opens the built-in stencils a template names → what the list told. `None`, a document with no
/// list in DiaCraft's part (or a file that is not a template), opens the stencils a new session has.
///
/// **The read of the file is over when the stencils it names are opened**: `reading`, the room it holds, is given back first. The drawing is installed by then and charged
/// by its own holds (the session's, the open file's), the file's bytes are in the drawing or gone, and each stencil is read under a reservation of its own and charges its model before it
/// gives that back, so nothing is held uncharged. Kept, the reservation was all that was left of the budget, and each stencil was given only the slice of a read that must not wait: a large
/// one was refused as if another file were being read.
fn open_template_stencils(s: &mut Session, names: Option<template::StencilNames>, reading: Option<Reservation>) -> Told {
    drop(reading);
    match names {
        Some(names) => {
            let not_opened = super::stencils::open_listed(s, &names.opens());
            Told { ignored: names.ignored, cut: names.cut, report: true, what: "template", not_opened }
        }
        None => {
            s.stencils_mut().reset_builtins();
            Told { report: true, what: "template", ..Told::default() }
        }
    }
}

/// A new drawing in the language the person edits in: `DocLangID`, the core properties' language and the root style's, and `en-US` for a session that was given no
/// editing language. A drawing made from a template keeps the template's languages: [`begin_from_template`] gives one only to a template that states none, when the person has
/// a preferred language.
fn in_new_language(s: &Session, cmd: &str, mut doc: Document) -> Result<Document> {
    crate::language::give_new_drawing(&mut doc, &s.new_drawing_language()).map_err(|problem| internal(cmd, problem.to_string()))?;
    Ok(doc)
}

/// Makes `doc`, read from a template, the document as **a new unsaved drawing**, and opens the stencils it names. **A new drawing keeps no file's bytes** (NP10):
/// the template's package is let go by the caller before this is called, and the model carries everything the package held (the parts the model has slots for, held whole). The drawing has no file,
/// so its first save is `.diacraft` (the window's default) or, by Save As to a VSDX type, the VSDX model writer's. `reading` is the room of the read the template came from, if a file
/// was read: it is given back once the drawing holds it ([`open_template_stencils`]). → what the template's list told.
fn begin_from_template(s: &mut Session, cmd: &str, mut doc: Document, reading: Option<Reservation>) -> Result<Told> {
    // **A drawing made from a template is a new drawing with its own dates**: the template's are not
    // carried over, and its fields are worked out once, with the session's clock.
    crate::draw::fields::new_from_template(&mut doc, &crate::draw::fields::Env::new(s.now(), None));
    if s.preferred_language().is_some() && diacraft_doc::lang::stated_language(&doc).is_none() {
        doc = in_new_language(s, cmd, doc)?;
    }
    let names = template::stencil_names(&doc);
    s.replace_document(cmd, doc)?;
    Ok(open_template_stencils(s, names, reading))
}

/// Build and finish a new template before installing it. A failing builder cannot disturb the
/// active drawing, its history, clipboard or file. New starts a fresh history at the completed result.
fn start_builtin(
    s: &mut Session,
    cmd: &str,
    spec: &template::TemplateSpec,
    units: crate::stencil::Units,
    completion: Option<crate::startup_wizard::Completion>,
) -> Result<(Started, Option<Value>)> {
    use crate::startup_wizard::Completion;
    let start = spec.start(units);
    let built = template::build_variant(cmd, spec, start)?;
    drop(built.bytes);
    let (doc, result) = match completion {
        None => (built.document, None),
        Some(Completion::Empty) => (built.document, Some(json!({"empty": true}))),
        Some(Completion::Input(command, input)) => {
            // The drawing the wizard makes is held beside this session's: on its budget.
            let mut drawing = Session::with_budget(s.budget().clone());
            drawing.wizard_progress.clone_from(&s.wizard_progress);
            begin_from_template(&mut drawing, cmd, built.document, None)?;
            let result = drawing.run_spec(command, input)?;
            if command.id == "orgchart.import" && result.get("cancelled").and_then(Value::as_bool) == Some(true) && s.document().is_some() {
                return Err(failed(cmd, "import cancelled; the current drawing was kept"));
            }
            let doc = drawing.document().ok_or_else(|| failed(cmd, "the wizard produced no drawing"))?.clone();
            (doc, Some(result))
        }
    };
    let told = begin_from_template(s, cmd, doc, None)?;
    let warnings = listed_warnings(None, &built.warnings, told.words());
    let started =
        Started { template: json!({ "id": spec.id, "name": spec.name, "builtin": true, "units": start.units.word() }), told, warnings, file: None };
    Ok((started, result))
}

/// The built-in template that `key` names and its variant `word`: a variant belongs to a template that has some (`template.list`'s `variant_choices`).
fn chosen_variant(cmd: &str, key: Option<&str>, word: &str) -> Result<(&'static template::TemplateSpec, template::TemplateVariant)> {
    let spec = key.and_then(template::find);
    let choices = spec.map_or(&[][..], |spec| template::variants_of(spec.id));
    match (spec, choices.iter().find(|v| v.id == word)) {
        (Some(spec), Some(kind)) => Ok((spec, *kind)),
        (Some(spec), None) if !choices.is_empty() => {
            let ids: Vec<&str> = choices.iter().map(|v| v.id).collect();
            Err(bad(cmd, format!("no variant `{}` of `{}`: it has {}", shown(word), spec.id, ids.join(", "))))
        }
        _ => Err(bad(
            cmd,
            "`variant` is for a built-in template that has variants (template.list's variant_choices), such as `template: cross_functional_flowchart`",
        )),
    }
}

/// A built-in template's variant as a new drawing: the template's page with nothing on it, the variant's lanes and sample drawn on it by commands in a session of its own,
/// and only a drawing that was finished installed, so that a failure leaves the drawing on view as it was.
fn start_variant(
    s: &mut Session,
    cmd: &str,
    spec: &template::TemplateSpec,
    units: crate::stencil::Units,
    kind: template::TemplateVariant,
) -> Result<Started> {
    let start = spec.start(units);
    let built = template::build_variant(cmd, &template::TemplateSpec { seed: None, ..*spec }, start)?;
    drop(built.bytes);
    let mut empty = built.document;
    // The page grows with what is put past it, as the template's own drawing's does.
    if let Some(page) = empty.first_foreground_page().map(|p| p.id) {
        crate::draw::set_auto_size(&mut empty, page, true).map_err(|e| e.into_engine(cmd))?;
    }
    // The drawing the sample is made in is held beside this session's: on its budget.
    let mut drawing = Session::with_budget(s.budget().clone());
    begin_from_template(&mut drawing, cmd, empty, None)?;
    template::draw_variant(cmd, &mut drawing, kind.id, start.units)?;
    let doc = drawing.document().ok_or_else(|| failed(cmd, "the sample left no drawing"))?.clone();
    let told = begin_from_template(s, cmd, doc, None)?;
    let warnings = listed_warnings(None, &built.warnings, told.words());
    let template = json!({ "id": spec.id, "name": spec.name, "builtin": true, "units": start.units.word(), "variant": kind.id });
    Ok(Started { template, told, warnings, file: None })
}

/// The template `key` names (an id, or a file) as a new drawing.
fn start_from(s: &mut Session, cmd: &str, key: &str, units: crate::stencil::Units) -> Result<Started> {
    if key.len() > MAX_PATH_BYTES {
        return Err(bad(cmd, format!("`template` is longer than {MAX_PATH_BYTES} bytes")));
    }
    if let Some(spec) = template::find(key) {
        return start_builtin(s, cmd, spec, units, None).map(|(started, _)| started);
    }
    // Not an id: a path. A word with nothing of a path in it is most likely an id that is wrong, and is told so (`template::is_path`, the window's rule too).
    if !template::is_path(key) {
        return Err(bad(cmd, format!("no template `{}` (see template.list), and to start from a file give its path", shown(key))));
    }
    // The room for the file is taken **before it is loaded**, and the file is held to it: two reads at once do not load two files beside a budget a read already holds.
    // (The file is kept whole, a [`Loaded`] that drops its bytes before its room, here and in the readers it is handed to: the room is given back to the next read only once the file is out of
    // memory.)
    let loaded = load_for_read(s, cmd, Path::new(key), || crate::memory::reserve_read_waiting(crate::memory::read_wait()))?;
    // The file's own bytes decide: a `.diacraft` file is read by its own reader, under the same reservation of the budget as a VSDX read takes.
    if diacraft_native::sniff(&loaded.bytes).is_some() {
        return start_from_native(s, cmd, key, loaded);
    }
    // An OpenDocument drawing template is started from by its own reader (the package's own type decides, as for `file.open`).
    if let Some(variant) = diacraft_odg::sniff(&loaded.bytes) {
        return start_from_odg(s, cmd, key, loaded, variant);
    }
    // The reservation of the read is kept until the template is held (the drawing is installed): `begin_from_template` gives it back then, before the stencils are opened.
    let (doc, report) = read_package(s, cmd, &loaded.bytes, &loaded.room, Path::new(key).extension().and_then(|e| e.to_str()))?;
    match report.variant {
        Some(v) if v.kind == Kind::Template => {}
        Some(v) => {
            return Err(failed(
                cmd,
                format!("this is a {}, not a template: open it with file.open, or choose a .vstx or .vstm file", v.kind_word_macros()),
            ));
        }
        None => return Err(failed(cmd, "this is not a template: choose a .vstx or .vstm file")),
    }
    let mut warning_count: u64 = report.warning_counts.values().sum();
    let extension_note = Path::new(key).extension().and_then(|e| e.to_str()).and_then(|extension| check_extension(report.variant, extension));
    if extension_note.is_some() {
        warning_count = warning_count.saturating_add(1);
    }
    let (variant, size, skipped_count) = (report.variant.map(|v| v.extension()), loaded.bytes.len(), report.skipped_counts.values().sum::<u64>());
    // A new drawing keeps no file's bytes (NP10): the template's package is let go before the drawing is made, and not held beside it until the command ends.
    drop(loaded.bytes);
    let told = begin_from_template(s, cmd, doc, Some(loaded.room))?;
    // The words about names that were not opened are one more warning, and are counted with the others.
    let ignored_note = told.words();
    if ignored_note.is_some() {
        warning_count = warning_count.saturating_add(1);
    }
    // The notes are listed with the reader's, at most `WARNINGS_SHOWN` in all, and none of them is cut.
    let warnings = listed_warnings(extension_note, &report.warnings, ignored_note);
    let file = json!({ "variant": variant, "kind": "template", "bytes": size, "warning_count": warning_count, "skipped_count": skipped_count });
    Ok(Started { template: json!({ "id": null, "name": null, "builtin": false }), told, warnings, file: Some(file) })
}

/// The template file `key` (an `.otg`, told by its own type) as a new drawing: read by the `odg` reader, and **a new drawing keeps no file's bytes**
/// (NP10): the model holds everything the package held, so the first save is `.diacraft` (the window's default) or an `.odg` or `.otg` written from the model. A drawing is refused in words,
/// and so is the flat form of a template. A template package names the stencils it opens in DiaCraft's own data when it holds a list, and the seven stencils of a new session are open otherwise.
fn start_from_odg(s: &mut Session, cmd: &str, key: &str, loaded: Loaded, variant: diacraft_odg::Variant) -> Result<Started> {
    if variant != diacraft_odg::Variant::Template {
        return Err(failed(
            cmd,
            "this is an OpenDocument drawing, not a template: open it with file.open, or choose a .diacraft-template, .otg, .vstx or .vstm file",
        ));
    }
    refuse_a_flat_template(cmd, &loaded.bytes)?;
    let limits = odg_limits(&loaded.room, loaded.bytes.len());
    let (doc, report) = crate::odgfile::read_odg(&loaded.bytes, &limits).map_err(|e| odg_cannot_open(s, cmd, key, &loaded, &limits, &e))?;
    let mut warning_count: u64 = report.warning_counts.values().sum();
    let extension_note = odg_extension_note(key, variant);
    if extension_note.is_some() {
        warning_count = warning_count.saturating_add(1);
    }
    let (size, skipped_count) = (loaded.bytes.len(), report.kept.values().sum::<u64>());
    // A new drawing keeps no file's bytes: the package is let go before the drawing is made.
    drop(loaded.bytes);
    let told = begin_from_template(s, cmd, doc, Some(loaded.room))?;
    let ignored_note = told.words();
    if ignored_note.is_some() {
        warning_count = warning_count.saturating_add(1);
    }
    let warnings = listed_warnings(extension_note, &report.warnings, ignored_note);
    let file =
        json!({ "variant": variant.extension(), "kind": "template", "bytes": size, "warning_count": warning_count, "skipped_count": skipped_count });
    Ok(Started { template: json!({ "id": null, "name": null, "builtin": false }), told, warnings, file: Some(file) })
}

/// A `.diacraft-template` as a new drawing (`file.new {template: path}`): read as `file.open` reads one, **a new drawing keeps no file's bytes** (NP10), and the stencils it names are open. A
/// `.diacraft` drawing or stencil is refused in words, by its content and not its name.
fn start_from_native(s: &mut Session, cmd: &str, key: &str, loaded: Loaded) -> Result<Started> {
    // The file is kept whole ([`Loaded`]): a file refused after it was loaded is out of memory before its room is given back.
    let held = nativefile::open::held_by(s, &loaded.room);
    let read = nativefile::read_native(&loaded.bytes, &nativefile::open::limits_of(&loaded.room))
        .map_err(|e| cannot_open(cmd, nativefile::open::problem(&e, &held), nativefile::open::refused(&e, &held, loaded.room.beside_reads())))?;
    // A new drawing keeps no file's bytes (NP10): the template's package is let go before the drawing is made, and before the read's room is given back.
    let size = loaded.bytes.len();
    drop(loaded.bytes);
    let nativefile::Read { mut doc, opened, warnings: reader_warnings, .. } = read;
    if opened.kind != NativeKind::Template {
        return Err(failed(
            cmd,
            format!(
                "this is a DiaCraft {}, not a template: open it with file.open, or choose a .diacraft-template, .vstx or .vstm file",
                opened.kind.word()
            ),
        ));
    }
    let mut warning_count = u64::try_from(reader_warnings.len()).unwrap_or(u64::MAX);
    let extension_note = Path::new(key).extension().and_then(|e| e.to_str()).and_then(|extension| nativefile::extension_note(opened.kind, extension));
    if extension_note.is_some() {
        warning_count = warning_count.saturating_add(1);
    }
    let names = template::stencil_names(&doc);
    // **A drawing made from a template is a new drawing with its own dates**: the template's are not
    // carried over, and its fields are worked out once, with the session's clock.
    crate::draw::fields::new_from_template(&mut doc, &crate::draw::fields::Env::new(s.now(), None));
    s.replace_document(cmd, doc)?;
    s.seed_ledger(&opened.state.ledger);
    let told = open_template_stencils(s, names, Some(loaded.room));
    let ignored_note = told.words();
    if ignored_note.is_some() {
        warning_count = warning_count.saturating_add(1);
    }
    let warnings = listed_warnings(extension_note, &reader_warnings, ignored_note);
    let file = json!({
        "variant": nativefile::variant_word(opened.kind),
        "kind": "template",
        "bytes": size,
        "warning_count": warning_count,
        "skipped_count": opened.kept_parts,
    });
    Ok(Started { template: json!({ "id": null, "name": null, "builtin": false }), told, warnings, file: Some(file) })
}

/// Reads the file at `path` and makes it the document, with a fresh history, as `file.new` does: the old document is replaced, and not
/// put on the history, since M2 does not save. **A file that cannot be opened leaves the open document as it is**: the file is read whole
/// and checked before anything is replaced, and every way it can fail (no such file, a folder, no permission, too large, not a package,
/// damaged, past a limit of the reader) is an error with words for a person, the kind of trouble as a typed field
/// ([`crate::EngineError::CannotOpen`]), and no text from the file.
///
/// **The file's own bytes decide what it is**, in this order: a `.diacraft` file ([`open_native`]), an OpenDocument drawing ([`open_odg`]), then a VSDX package, and the extension
/// only gets a warning. **A drawing read from a VSDX file is fingerprinted once** (the content stamp: [`nativefile::stamp_of`]).
///
/// **The session keeps the file's bytes and its path** ([`Session::source`]): the model holds what it has slots for, the
/// reader counts the rest in `skipped_count`, and the writer of M3 takes every part it does not edit from the bytes. The bytes are the
/// file's size, held once behind an `Arc` while the document is open.
/// → the document as `document.inspect` gives it, and `file`: `{variant, bytes, warnings: [..first 20..], warning_count, skipped_count,
/// diacraft}`, where `diacraft` is `{state: "absent"}`, `{state: "loaded", version, children}` or `{state: "unreadable", why}`.
fn open(s: &mut Session, p: &Value) -> Result<Value> {
    let cmd = "file.open";
    let as_copy = optional_bool(p, "as_copy", cmd)?.unwrap_or(false);
    let mut result = open_file(s, p)?;
    if as_copy {
        result = become_copy(s, cmd, result)?;
    }
    note_missing_colour_sets(s, &mut result);
    Ok(result)
}

/// A page that takes a custom set of theme colours the drawing does not hold is drawn with its theme's own colours, and the open says so.
/// The note goes in front and is not cut; a reader's warning makes room for it, and the cells stay as read.
fn note_missing_colour_sets(s: &Session, result: &mut Value) {
    let pages = s.document().map_or_else(Vec::new, crate::theme::pages_missing_their_set);
    if pages.is_empty() {
        return;
    }
    let note = format!("{} page(s) take custom theme colors that the drawing does not hold, so their theme's own colors are drawn", pages.len());
    let Some(file) = result.get_mut("file").and_then(Value::as_object_mut) else { return };
    let count = file.get("warning_count").and_then(Value::as_u64).unwrap_or(0);
    file.insert("warning_count".to_owned(), json!(count.saturating_add(1)));
    if let Some(list) = file.entry("warnings").or_insert_with(|| json!([])).as_array_mut() {
        list.insert(0, json!(note));
        if list.len() > WARNINGS_SHOWN {
            // The second after this note is a reader's: a note the open makes itself stands first or last.
            list.remove(2);
        }
    }
}

/// **Open a copy**: the drawing just read from its file becomes a new drawing that has no file, as a drawing made from a template has
/// none: the same model (which holds every part the file held, NP10), a fresh history, clean, and no file's bytes, so that no save can write the file it came from. → the answer of the open, with
/// `file.as_copy` true and the document described again.
fn become_copy(s: &mut Session, cmd: &str, opened: Value) -> Result<Value> {
    let Some(doc) = s.document().cloned() else { return Err(internal(cmd, "the drawing that was opened is not there")) };
    let untitled_stencil = s.is_untitled_stencil();
    s.replace_document(cmd, doc)?;
    if untitled_stencil {
        s.be_an_untitled_stencil();
    }
    let mut result = describe(cmd, s)?;
    for key in ["stencils", "imported", "template"] {
        if let Some(value) = opened.get(key) {
            result[key] = value.clone();
        }
    }
    let mut file = opened.get("file").cloned().unwrap_or_else(|| json!({}));
    file["as_copy"] = json!(true);
    result["file"] = file;
    Ok(result)
}

/// The open itself (`file.open` without `as_copy`).
fn open_file(s: &mut Session, p: &Value) -> Result<Value> {
    let cmd = "file.open";
    // Before any work: a batch cannot hold a new document, and the file would otherwise be read and checked before `replace_document_from` says so.
    if s.in_group() {
        return Err(failed(cmd, format!("`{cmd}` cannot run inside a batch or other undo group")));
    }
    let path = required_text(p, "path", cmd)?;
    let edit_template = optional_bool(p, "edit_template", cmd)?.unwrap_or(false);
    // The room for the file is taken **before it is loaded**: the file's size is looked at first (a path that names nothing is refused at once, and a file the room cannot
    // hold is refused from its size, in words, before a byte of it is read), the reservation of what is left of the budget is taken (waiting for a read that is running), and the file is
    // loaded held to it. Two large opens at the same moment do not load two files beside a budget one of them holds.
    // **The file is kept whole, a [`Loaded`] that drops its bytes before its room**, here and in the readers it is handed to: the room is given back to the next read
    // only once the file is out of memory, on every way out, errors included. Where the drawing is installed and the stencils it names are opened, the room is given to them
    // ([`open_template_stencils`]), and the file's bytes are in the drawing or dropped by then.
    let loaded = load_for_read(s, cmd, Path::new(path), || crate::memory::reserve_read_waiting(crate::memory::read_wait()))?;
    let loaded = match openers::try_formats(s, cmd, path, loaded, edit_template)? {
        openers::Tried::Done(value) => return Ok(value),
        openers::Tried::Declined(loaded) => loaded,
    };
    open_package(s, cmd, path, loaded, edit_template)
}

/// Opens the VSDX package that no format reader claimed, and tells what it read.
fn open_package(s: &mut Session, cmd: &str, path: &str, loaded: Loaded, edit_template: bool) -> Result<Value> {
    // The read holds the memory it may use while it runs, and the session's file makes its own hold: the reservation is kept until it has, and is given back before the stencils are opened.
    let (doc, report, as_read) = read_package_as_read(s, cmd, &loaded.bytes, &loaded.room, Path::new(path).extension().and_then(|e| e.to_str()))?;
    let size = loaded.bytes.len();
    let mut warning_count: u64 = report.warning_counts.values().sum();
    // The extension against what the package is. The bytes carry no name, so this is the one place that can say so.
    let extension_note = Path::new(path).extension().and_then(|e| e.to_str()).and_then(|extension| check_extension(report.variant, extension));
    if extension_note.is_some() {
        warning_count = warning_count.saturating_add(1);
    }
    let skipped_count: u64 = report.skipped_counts.values().sum();
    let variant = report.variant.map(|v| v.extension());
    let diacraft = match &report.diacraft {
        None | Some(DiacraftPart::Absent) => json!({ "state": "absent" }),
        Some(DiacraftPart::Loaded { version, children }) => json!({ "state": "loaded", "version": shown(version), "children": children }),
        Some(DiacraftPart::Unreadable(why)) => json!({ "state": "unreadable", "why": why }),
    };
    // A template opens as a new drawing made from it (leaves it to the command layer, and the file holds no flag):
    // the document is the template's content, the drawing keeps no file's bytes (NP10: the model holds every part the package held), and it has no file until `file.save_as` gives
    // it one. The package's own type decides, not the extension; a template opened to be changed (`edit_template`) is the file itself.
    let is_template = report.variant.is_some_and(|v| v.kind == Kind::Template);
    let from_template = !edit_template && is_template;
    // The stencils the template names are open in it, whether it is started from or opened to be changed, and the stencils a drawing names, or its masters came from, are open in
    // it; a stencil file has the stencils a new session has.
    let told = if from_template {
        // A new drawing keeps no file's bytes (NP10): the template's package is let go before the drawing is made.
        drop(loaded.bytes);
        begin_from_template(s, cmd, doc, Some(loaded.room))?
    } else {
        let plan = Plan::of(&doc, report.variant.map_or(StencilList::Drawing, |v| StencilList::of_vsdx(v.kind)));
        // The file the path leads to now, if it is a link, is the file a save writes: resolved once, here.
        // **The content stamp**: the fingerprint of the model as it was read from this foreign file is **pending** here, and made by the first thing that
        // needs it, from the document the drawing was read as, which the pending stamp keeps (`Session::content_stamp`, `Session::replace_document_from` gives it the `Arc`): a Save As to
        // `.diacraft`, and the decision of a model writer once the drawing is not that document. **No open and no save of a VSDX file makes the pass** (it is a third of the open's time,
        // and a drawing that is only looked at, or only saved as VSDX, pays nothing). A named VSDX file is the one place it is armed: a template opened as a new drawing, and a new
        // drawing saved as VSDX, are not read from a foreign file.
        let source = OpenFile::new(Path::new(path), loaded.bytes)
            .with_stamp(Some(loaded.stamp))
            .with_target(resolved_link(Path::new(path)))
            .with_extension(report.variant.map(|v| v.extension()))
            .with_pending_content_stamp()
            .with_model_bytes(report.stats.memory_bytes);
        s.replace_document_from(cmd, doc, source)?;
        // The open broke a loop of containers: the file as it is read is the baseline, so a save into it writes the repaired ties.
        if let Some(read) = as_read {
            s.set_read_baseline(read);
        }
        plan.open(s, Some(loaded.room))
    };
    let ignored_note = told.words();
    if ignored_note.is_some() {
        warning_count = warning_count.saturating_add(1);
    }
    let invisible = no_visible_pixels_note(s);
    if invisible.is_some() {
        warning_count = warning_count.saturating_add(1);
    }
    // The notes are listed with the reader's, at most `WARNINGS_SHOWN` in all, and none of them is cut.
    let warnings = listed_warnings(extension_note, &report.warnings, ignored_note.into_iter().chain(invisible));
    let mut result = describe(cmd, s)?;
    if told.report {
        result["stencils"] = stencils_json(s, told.ignored);
    }
    result["file"] = json!({
        "variant": variant,
        "kind": report.variant.map(|v| v.kind_word()),
        "new_from_template": from_template,
        "bytes": size,
        "warnings": warnings,
        "warning_count": warning_count,
        "skipped_count": skipped_count,
        "diacraft": diacraft,
    });
    Ok(result)
}
/// Opens a legacy XML drawing, stencil or template (`legacyxmlfile`), as a new drawing or a new stencil with no file. → the document as `document.inspect` gives it, `file`:
/// `{variant: "vdx" | "vsx" | "vtx", kind: "drawing" | "stencil", form: "xml", new_from_import: true, bytes, pages, warnings: [..first 20..], warning_count, skipped_count: 0, diacraft:
/// {state: "absent"}}`, `imported` as any import gives it ([`open_import_result`]), and `stencils` when the masters came from stencils that are opened with it.
fn open_legacy_xml(s: &mut Session, cmd: &str, path: &str, loaded: Loaded) -> Result<Value> {
    let Loaded { bytes, stamp: _, room } = loaded;
    let opened = crate::legacyxmlfile::open(s, cmd, path, bytes, &room)?;
    let list = if opened.is_stencil() { StencilList::Stencil } else { StencilList::Drawing };
    let plan = s.document().map_or(Plan::Defaults, |doc| Plan::of(doc, list));
    let told = plan.open(s, Some(room));
    let (variant, kind) = (opened.variant, if opened.is_stencil() { "stencil" } else { "drawing" });
    let done = crate::drawiofile::Done { imported: opened.imported, form: "xml", pages: opened.pages, bytes: opened.bytes };
    let mut result = open_import_result(cmd, s, variant, &done)?;
    result["file"]["kind"] = json!(kind);
    if told.report {
        result["stencils"] = stencils_json(s, told.ignored);
    }
    Ok(result)
}

/// Opens a BPMN model as a new drawing (`bpmnfile`), with the stencil its masters came from open beside it. → [`open_import_result`]'s answer, and `stencils` when the drawing opened one.
fn open_bpmn(s: &mut Session, cmd: &str, path: &str, loaded: Loaded) -> Result<Value> {
    let Loaded { bytes, stamp: _, room } = loaded;
    let done = crate::bpmnfile::open(s, cmd, path, bytes, &room)?;
    let plan = s.document().map_or(Plan::Defaults, |doc| Plan::of(doc, StencilList::Drawing));
    let told = plan.open(s, Some(room));
    let mut result = open_import_result(cmd, s, "bpmn", &done)?;
    if told.report {
        result["stencils"] = stencils_json(s, told.ignored);
    }
    if let Some(note) = told.words() {
        result["file"]["warning_count"] = json!(done.imported.warning_count().saturating_add(1));
        if let Some(warnings) = result["file"]["warnings"].as_array_mut().filter(|warnings| warnings.len() < WARNINGS_SHOWN) {
            warnings.push(json!(note));
        }
    }
    Ok(result)
}

/// Opens an SVG or an SVGZ as a new drawing, as `file.new` makes one, holding it as one picture (`svgfile`). → the document as `document.inspect` gives it, and `file`: `{variant: "svg",
/// kind: "drawing", form: "plain" | "compressed", new_from_import: true, bytes, pages: 1, warnings, warning_count, skipped_count: 0, diacraft: {state: "absent"}}`, where `warnings` says why a
/// picture shows as a placeholder.
fn open_svg(s: &mut Session, cmd: &str, path: &str, loaded: Loaded) -> Result<Value> {
    // The file goes into the drawing's making and is let go with it before its room is.
    let Loaded { bytes, stamp: _, room } = loaded;
    let opened = crate::svgfile::drawing(bytes, path)?.map_err(|refused| cannot_open(cmd, OpenProblem::NotAPackage, refused.message))?;
    begin_from_template(s, cmd, opened.doc, Some(room))?;
    let mut result = describe(cmd, s)?;
    let warnings: Vec<String> = opened.note.into_iter().collect();
    let warning_count = warnings.len();
    result["file"] = json!({
        "variant": "svg",
        "kind": "drawing",
        "form": if opened.compressed { "compressed" } else { "plain" },
        "new_from_import": true,
        "bytes": opened.bytes,
        "pages": 1,
        "warnings": warnings,
        "warning_count": warning_count,
        "skipped_count": 0,
        "diacraft": { "state": "absent" },
    });
    Ok(result)
}

/// The result of the open of an import, a draw.io file (`drawiofile`, `variant` `drawio`), a scene (`scenejsonfile`, `variant` `excalidraw`), a graph (`dotfile`, `graphmlfile` and `mermaidfile`, `variant` `dot`, `graphml` and `mermaid`,
/// `form` `text`) or a BPMN model (`bpmnfile`, `variant` `bpmn`, `form` `xml`): the document as `document.inspect` gives it,
/// `file`: `{variant, kind: "drawing", form, new_from_import: true, bytes, pages, warnings: [..first 20..], warning_count, skipped_count: 0, diacraft: {state: "absent"}}`, and
/// **`imported`**: `{name, notes: [{class, count, cases: [..up to 5..]}], routed, left_unrouted}`, which the window turns into the card's words (`import::words`). `form` is how the file
/// stored its drawing: `plain`, `compressed`, `svg`, `png` or `page` for draw.io, `scene` or `clipboard` for a scene. The `warnings` are the sentences of what the import changed, the lines
/// of the card after its first: what was left out, drawn plainly or not understood, and the connectors the engine routed. An import is a new drawing: no file, no bytes, nothing to undo.
fn open_import_result(cmd: &str, s: &Session, variant: &str, done: &crate::drawiofile::Done) -> Result<Value> {
    let mut result = describe(cmd, s)?;
    let sentences = crate::import::what_changed(&done.imported);
    let warnings: Vec<String> = sentences.into_iter().take(WARNINGS_SHOWN).collect();
    result["file"] = json!({
        "variant": variant,
        "kind": "drawing",
        "form": done.form,
        "new_from_import": true,
        "bytes": done.bytes,
        "pages": done.pages,
        "warnings": warnings,
        "warning_count": done.imported.warning_count(),
        "skipped_count": 0,
        "diacraft": { "state": "absent" },
    });
    result["imported"] = done.imported.to_json();
    Ok(result)
}

/// Opens a `.diacraft` file (`nativefile`): the package is read within what the process leaves of the memory budget, under the read's reservation (`nativefile::open::limits_of`,
/// never more than `READ_BUDGET`), the themes are read from their bytes,
/// the identifier ledger raises the session's marks, and the drawing keeps the package with what the next save copies from it. **A template is a new drawing made from it**, as a VSDX
/// template is, unless `edit_template` is true, and **a new drawing keeps no file's bytes** (NP10): the model carries everything. A file that cannot be opened leaves the open drawing as it is.
/// → the document as `document.inspect` gives it, and `file`: `{variant: "diacraft" | "diacraft-stencil" | "diacraft-template", kind, format: "1.1", new_from_template, bytes, warnings:
/// [..first 20..], warning_count, skipped_count, diacraft: {state: "absent"}}`; `skipped_count` is how many parts of a role this build does not know were kept as bytes.
fn open_native(s: &mut Session, cmd: &str, path: &str, loaded: Loaded, edit_template: bool) -> Result<Value> {
    // The read holds what is left of the budget while it runs, as a VSDX read does, and the room is kept until the session's file has made its own hold. The file is
    // kept whole ([`Loaded`]), so that a file refused after it was loaded is out of memory before its room is given back.
    let held = nativefile::open::held_by(s, &loaded.room);
    let read = nativefile::read_native(&loaded.bytes, &nativefile::open::limits_of(&loaded.room))
        .map_err(|e| cannot_open(cmd, nativefile::open::problem(&e, &held), nativefile::open::refused(&e, &held, loaded.room.beside_reads())))?;
    let nativefile::Read { mut doc, opened, warnings: reader_warnings, model_bytes } = read;
    let (kind, size) = (opened.kind, loaded.bytes.len());
    let mut warning_count = u64::try_from(reader_warnings.len()).unwrap_or(u64::MAX);
    let extension_note = Path::new(path).extension().and_then(|e| e.to_str()).and_then(|extension| nativefile::extension_note(kind, extension));
    if extension_note.is_some() {
        warning_count = warning_count.saturating_add(1);
    }
    let is_template = kind == NativeKind::Template;
    let from_template = !edit_template && is_template;
    // The stencils the template names are open in it, whether it is started from or opened to be changed, the stencils a drawing names or its masters came from are open in it,
    // and a stencil file has the stencils a new session has.
    let plan = Plan::of(&doc, StencilList::of_native(kind));
    if from_template {
        // A new drawing keeps no file's bytes: the package is let go before the drawing is made, not held beside it until the command ends.
        drop(loaded.bytes);
        // **A drawing made from a template is a new drawing with its own dates**: the template's are not
        // carried over, and its fields are worked out once, with the session's clock.
        crate::draw::fields::new_from_template(&mut doc, &crate::draw::fields::Env::new(s.now(), None));
        s.replace_document(cmd, doc)?;
    } else {
        // The file the path leads to now, if it is a link, is the file a save writes: resolved once, here.
        let source = OpenFile::new(Path::new(path), loaded.bytes)
            .with_stamp(Some(loaded.stamp))
            .with_target(resolved_link(Path::new(path)))
            .with_content_stamp(opened.state.content_stamp)
            .with_model_bytes(model_bytes)
            .with_native(NativeState::new(kind, opened.decoded));
        s.replace_document_from(cmd, doc, source)?;
    }
    // The ledger still stands: an `ID` that was a shape of the file's pages and is not now is not given to a shape of the drawing.
    s.seed_ledger(&opened.state.ledger);
    let told = plan.open(s, Some(loaded.room));
    let ignored_note = told.words();
    if ignored_note.is_some() {
        warning_count = warning_count.saturating_add(1);
    }
    let invisible = no_visible_pixels_note(s);
    if invisible.is_some() {
        warning_count = warning_count.saturating_add(1);
    }
    let warnings = listed_warnings(extension_note, &reader_warnings, ignored_note.into_iter().chain(invisible));
    let mut result = describe(cmd, s)?;
    if told.report {
        result["stencils"] = stencils_json(s, told.ignored);
    }
    result["file"] = json!({
        "variant": nativefile::variant_word(kind),
        "kind": kind.word(),
        "format": format!("{}.{}", opened.format.0, opened.format.1),
        "new_from_template": from_template,
        "bytes": size,
        "warnings": warnings,
        "warning_count": warning_count,
        "skipped_count": opened.kept_parts,
        "diacraft": { "state": "absent" },
    });
    Ok(result)
}

/// Opens an OpenDocument drawing or drawing template (`odgfile`): read by the `odg` crate, kept with the index that maps its shapes to its bytes, so that a save splices an
/// edit into them. **A drawing template (`.otg`) opens as a new drawing made from it** (`.otg` is a format to open and save, and no built-in template), as a VSDX template does:
/// the document is the template's content, the drawing keeps no file's bytes (NP10) and has no file until `file.save_as` gives it one. With `edit_template` the template file itself is opened,
/// to change it, and a save writes a template. **An `.odg` read from a file has its content stamp pending** (the fingerprint of the model as it was read, made when a
/// Save As to `.diacraft` or a model writer needs it), so that a drawing that visits `.diacraft` and comes back keeps the thumbnail and the generator it was read with.
/// → the document as `document.inspect` gives it, and `file`: `{variant: "odg" | "otg", kind: "drawing" | "template", form: "package" | "flat", new_from_template, bytes, warnings: [..first
/// 20..], warning_count, skipped_count, diacraft: {state: "absent"}}`, and, for a template, `stencils`. `skipped_count` is what the reader kept in the file's bytes without modelling it.
/// **A flat drawing (`.fodg`) is told by its content and not by its name** (`sniff`), is read as the package that holds the same elements, says `form: "flat"` and says first, among the
/// warnings, what Save does with it. A flat template is not opened.
fn open_odg(s: &mut Session, cmd: &str, path: &str, loaded: Loaded, variant: diacraft_odg::Variant, edit_template: bool) -> Result<Value> {
    // The file is kept whole ([`Loaded`]): a file refused after it was loaded is out of memory before its room is given back.
    refuse_a_flat_template(cmd, &loaded.bytes)?;
    let limits = odg_limits(&loaded.room, loaded.bytes.len());
    // The one way an `.odg` is read: the `odg` crate's read, and the themes the document file carries (`odgfile::read_odg`).
    let (doc, report) = crate::odgfile::read_odg(&loaded.bytes, &limits).map_err(|e| odg_cannot_open(s, cmd, path, &loaded, &limits, &e))?;
    let size = loaded.bytes.len();
    let is_template = variant == diacraft_odg::Variant::Template;
    let from_template = is_template && !edit_template;
    let mut warning_count: u64 = report.warning_counts.values().sum();
    let skipped_count: u64 = report.kept.values().sum();
    // A flat file (`.fodg`) is told by what it is, whatever it is called, and Save writes it back as a flat file: the person is told first, at the
    // open, what Save does with it and that Save As is not offered.
    let flat = report.form == diacraft_odg::Form::Flat;
    if flat {
        warning_count = warning_count.saturating_add(1);
    }
    // A name that says one OpenDocument type for a package that is the other is told, last: the package's own type decides, as for a VSDX file.
    let extension_note = odg_extension_note(path, variant);
    if extension_note.is_some() {
        warning_count = warning_count.saturating_add(1);
    }
    // The stencils the template names are open in it, and the stencils a drawing names or its masters came from are open in it: the list rides in the DiaCraft data of the
    // package. An `.otg` opened to be changed has the stencils a new session has (no save writes a list into an `.odg` yet).
    let plan = if is_template { Plan::Defaults } else { Plan::of(&doc, StencilList::Drawing) };
    let told = if from_template {
        // A new drawing keeps no file's bytes (NP10): the template's package is let go before the drawing is made.
        drop(loaded.bytes);
        begin_from_template(s, cmd, doc, Some(loaded.room))?
    } else {
        // The file the path leads to now, if it is a link, is the file a save writes: resolved once, here. **The content stamp** is pending: the
        // fingerprint of the model as it was read is made when something needs it, from the document the drawing was read as. A flat drawing has one as a package has (a Save As takes it to
        // `.diacraft` and to the model writers, which keep the generator and write no new thumbnail while the drawing is what the file held).
        let model_bytes = report.index.read_cost().model_bytes();
        let source = OpenFile::new(Path::new(path), loaded.bytes)
            .with_stamp(Some(loaded.stamp))
            .with_target(resolved_link(Path::new(path)))
            .with_model_bytes(model_bytes)
            .with_odg(crate::odgfile::OdgState::new(report.index))
            .with_extension(Some(variant.extension()))
            .with_pending_content_stamp();
        s.replace_document_from(cmd, doc, source)?;
        plan.open(s, Some(loaded.room))
    };
    let told_note = told.words();
    if told_note.is_some() {
        warning_count = warning_count.saturating_add(1);
    }
    let invisible = no_visible_pixels_note(s);
    if invisible.is_some() {
        warning_count = warning_count.saturating_add(1);
    }
    // The notes are listed with the reader's, at most `WARNINGS_SHOWN` in all.
    let warnings = listed_warnings(
        flat.then(|| crate::odgfile::FLAT_OPEN_NOTE.to_owned()),
        &report.warnings,
        [extension_note, told_note, invisible].into_iter().flatten(),
    );
    let mut result = describe(cmd, s)?;
    if is_template || told.report {
        result["stencils"] = stencils_json(s, told.ignored);
    }
    result["file"] = json!({
        "variant": variant.extension(),
        "kind": odg_kind_word(variant),
        "form": if flat { "flat" } else { "package" },
        "new_from_template": from_template,
        "bytes": size,
        "warnings": warnings,
        "warning_count": warning_count,
        "skipped_count": skipped_count,
        "diacraft": { "state": "absent" },
    });
    Ok(result)
}

/// What a person is told when the file could not be read from disk. Nothing in it is the path.
pub(super) fn can_not_open(e: &FileError) -> String {
    format!("cannot open the file: {e}")
}

/// The kind of trouble a disk error is.
pub(super) fn file_problem(e: &FileError) -> OpenProblem {
    match e {
        FileError::NotFound => OpenProblem::NotFound,
        FileError::Denied => OpenProblem::Denied,
        FileError::NotAFile => OpenProblem::NotAFile,
        FileError::TooLarge { .. } => OpenProblem::FileTooLarge,
        FileError::OutOfMemory => OpenProblem::OutOfMemory,
        FileError::Failed => OpenProblem::Unreadable,
        FileError::Refused(_) => OpenProblem::NotGranted,
    }
}

/// The kind of trouble a refusal by the reader is.
pub(super) fn package_problem(e: &VsdxError) -> OpenProblem {
    match e.kind() {
        ErrorKind::NotAPackage => OpenProblem::NotAPackage,
        ErrorKind::TooBig => OpenProblem::TooBig,
        ErrorKind::Damaged => OpenProblem::Damaged,
    }
}

/// What a person is told when the file is not a drawing we open: by what kind of trouble it is, and then the reader's own words, which hold
/// numbers, class words and part names escaped, and no content. **A compound file is told what it is by its extension**:
/// the sentence is DiaCraft's own and is not cut, and the reader's class word stays in brackets for scripts.
pub(super) fn refused(e: &VsdxError, extension: Option<&str>) -> String {
    if e.class() == "ole_with_package_extension" {
        return older_binary_words(extension);
    }
    // A file named as a legacy XML drawing, stencil or template that is no archive and holds no XML: its own words, not a word of a ZIP archive.
    if let Some(words) = crate::legacyxmlfile::no_xml_words(e.class(), extension) {
        return words.to_owned();
    }
    let how = match package_problem(e) {
        OpenProblem::NotAPackage => "this is not a drawing file",
        OpenProblem::TooBig => "this file is too big to open safely",
        _ => "this file is damaged",
    };
    shown(&format!("{how} ({}): {e}", e.class()))
}

/// The refusal of an old binary (compound) file, in DiaCraft's words by the file's extension, and whole: a `.vsd` is a drawing, a `.vss` a stencil
/// and a `.vst` a template, each in an older binary format; any other extension is an older binary format or an encrypted package.
/// The class word the reader gives is kept in brackets, as it is for scripts.
fn older_binary_words(extension: Option<&str>) -> String {
    let what = extension.and_then(|extension| {
        if extension.eq_ignore_ascii_case("vsd") {
            Some(("drawing", ".vsd"))
        } else if extension.eq_ignore_ascii_case("vss") {
            Some(("stencil", ".vss"))
        } else if extension.eq_ignore_ascii_case("vst") {
            Some(("template", ".vst"))
        } else {
            None
        }
    });
    match what {
        Some((what, extension)) => {
            format!("this is a {what} in an older binary format ({extension}), which DiaCraft cannot open yet (ole_with_package_extension)")
        }
        None => {
            "this file is in an older binary format or is an encrypted package, which DiaCraft cannot open (ole_with_package_extension)".to_owned()
        }
    }
}

/// The inflated bytes of the parts of the package in `bytes` that the reader parses as XML (the parts and relationships named `.xml` and `.rels`), from the central directory, which is
/// read and nothing is inflated. `None` when the directory does not read: a refusal is then judged on the file and the package alone.
pub(super) fn xml_part_bytes(bytes: &[u8]) -> Option<u64> {
    let archive = diacraft_container::zip::Archive::read(bytes, &diacraft_container::Limits::default()).ok()?;
    let is_xml = |name: &str| {
        let name = name.as_bytes();
        [b".xml".as_slice(), b".rels".as_slice()]
            .iter()
            .any(|ext| name.len() >= ext.len() && name[name.len() - ext.len()..].eq_ignore_ascii_case(ext))
    };
    Some(archive.entries().iter().filter(|entry| !entry.folder && is_xml(&entry.name)).fold(0u64, |total, entry| total.saturating_add(entry.size)))
}

/// **Whether a file that was refused for memory beside what is held would be read alone**, from the report of the refusal ([`diacraft_vsdx::read_partial`]): the reader
/// does not say what a file needs, only how far it got. What a read holds before it builds anything is the file and the package inflated, so a file whose bytes and parts are the whole
/// budget are too big for it. Otherwise **only the XML is scaled**: what the read had charged for it when it was refused (`memory_peak` less the pictures it had kept), taken at the same
/// rate to the end of the XML of the package (`xml_package`, [`xml_part_bytes`]; the bytes of XML the read had taken in are `xml_bytes`), with the file and the package beside it and the
/// pictures it had kept **once, unscaled**: pictures that come after are not counted, since they are not known to be shown, and the figure is the lower. A read that was refused before an
/// eighth of the XML was in, and one whose XML is not known, say nothing, and are [`Alone::MayFit`]: **the doubt is for the file**, since a file told it is too big is a file given up.
pub(super) fn judged_alone(report: &ReadReport, xml_package: Option<u64>) -> Alone {
    let stats = &report.stats;
    let (file, package, budget) = (stats.file_bytes, stats.uncompressed_bytes, diacraft_vsdx::MAX_MEMORY);
    if file.saturating_add(package) >= budget {
        return Alone::TooBig;
    }
    let Some(xml_package) = xml_package.filter(|total| *total > 0) else { return Alone::MayFit };
    let seen = stats.xml_bytes.min(xml_package);
    if seen.saturating_mul(SEEN_AT_LEAST) < xml_package {
        return Alone::MayFit;
    }
    let pictures = stats.media_bytes;
    let charged_for_all = u128::from(stats.memory_peak.saturating_sub(pictures)) * u128::from(xml_package) / u128::from(seen);
    let needs = u128::from(file) + u128::from(package) + charged_for_all + u128::from(pictures);
    if needs * CLEARLY_PAST > u128::from(budget) * (CLEARLY_PAST + 1) { Alone::TooBig } else { Alone::MayFit }
}

/// [`package_problem`], for a read made beside what the process holds: a refusal for memory when something is held is that there is not enough memory beside it, **unless the file is too
/// big for the whole budget alone** (`alone`), when closing what is open would not help and the problem is the one it is without it (the window says which).
pub(super) fn problem_beside(e: &VsdxError, held: &crate::HeldMemory, alone: Alone) -> OpenProblem {
    if e.class() == "too_much_memory" && held.total() > 0 && alone == Alone::MayFit { OpenProblem::OutOfMemory } else { package_problem(e) }
}

/// [`refused`], for a read made beside what the process holds: a refusal for memory says that it is beside what is open, what is held and what to do (`HeldMemory`), or,
/// when a file is being read at this moment and holds the budget (`reads` bytes of it), to wait for that to finish; and **a file that is too big alone is told as it is told alone**.
pub(super) fn refused_beside(e: &VsdxError, held: &crate::HeldMemory, alone: Alone, reads: u64, extension: Option<&str>) -> String {
    if e.class() != "too_much_memory" || held.total() == 0 || alone == Alone::TooBig {
        return refused(e, extension);
    }
    // What is held is told in the engine's own words and numbers, none of the file's, and is not cut as the reader's text is.
    let head = shown(&format!("not enough memory beside what is open ({}): {e}", e.class()));
    if reads > 0 {
        format!(
            "{head}: another file is being read, and holds {reads} of the {} bytes that reading a file may use at once until it has been read: wait for it to finish, and open this file again",
            diacraft_vsdx::MAX_MEMORY
        )
    } else {
        format!("{head}: {}", held.words())
    }
}

/// Loads the file at `path` **for a read that holds the room for it**: the answer is the file as a [`Loaded`]: the bytes, how the file looked, and the reservation `take`
/// made, to be given to the read.
///
/// 1. The size of the file is looked at first, with no wait: a path that names nothing, a folder or a device is refused at once (before a read that is running is waited for), and so is a file past
///    the package cap.
/// 2. The reservation is taken (`take`: `file.open` and a template wait for a read that is running, `stencil.open` waits for none). **A file whose size is more than what it holds is refused from
///    its size, in words, and not a byte of it is read**: `out_of_memory` beside what is held, or `too_big` when the file is more than the whole budget alone.
/// 3. The file is loaded held to what was reserved, so a file that grew meanwhile is refused too.
///
/// Before this, the file was loaded whole to the package cap before the read took or waited for its room, and two large opens at the same moment held two files beside a budget one of them held.
pub(super) fn load_for_read(s: &Session, cmd: &str, path: &Path, take: impl FnOnce() -> Reservation) -> Result<Loaded> {
    let unreadable = |e: FileError| cannot_open(cmd, file_problem(&e), can_not_open(&e));
    // A file of My Shapes is the session's store's, and no path of the disk.
    if let Some(name) = super::my_shapes::place::name_of(path) {
        return load_from_store(s, cmd, &name, take, unreadable);
    }
    let cap = package_file_cap(&diacraft_vsdx::Limits::default());
    let size = crate::file::file_len(path).map_err(unreadable)?;
    if size > cap {
        return Err(unreadable(FileError::TooLarge { limit: cap }));
    }
    let reservation = take();
    let room = reservation.bytes();
    let extension = path.extension().and_then(|e| e.to_str());
    let no_room = |size: u64| {
        // What the process held when the reservation was made: the session's own drawing and stencils, other sessions and the reads that were running, and not this read's own.
        let held = HeldMemory { process: reservation.beside(), ..s.held_memory() };
        let e = VsdxError::Limit { kind: LimitKind::Memory, max: room };
        let alone = if size >= diacraft_vsdx::MAX_MEMORY { Alone::TooBig } else { Alone::MayFit };
        cannot_open(cmd, problem_beside(&e, &held, alone), refused_beside(&e, &held, alone, reservation.beside_reads(), extension))
    };
    // The read needs the file and more (the reader counts the file in its budget), so a file that is all the room is refused as the read refuses it.
    if size >= room {
        return Err(no_room(size));
    }
    let read = if cmd == "file.open" { crate::file::read_drawing_stamped } else { read_file_stamped };
    match read(path, cap.min(room)) {
        Ok((bytes, stamp)) => Ok(Loaded { bytes, stamp, room: reservation }),
        // The room is what it passed, and not the most its reader takes.
        Err(FileError::TooLarge { limit }) if limit == room && room < cap => Err(no_room(size.max(limit))),
        Err(e) => Err(unreadable(e)),
    }
}

/// [`load_for_read`] for a file of My Shapes: the bytes come from the session's store, within the reader's cap and the room.
fn load_from_store(
    s: &Session,
    cmd: &str,
    name: &diacraft_prefs::MyShapesName,
    take: impl FnOnce() -> Reservation,
    unreadable: impl Fn(FileError) -> crate::EngineError,
) -> Result<Loaded> {
    if let Err(refusal) = super::my_shapes::place::permit(s, Some(name), crate::file_access::Access::Read) {
        return Err(unreadable(FileError::Refused(refusal)));
    }
    let cap = package_file_cap(&diacraft_vsdx::Limits::default());
    let reservation = take();
    let limit = cap.min(reservation.bytes());
    match s.my_shapes_store().read(name, limit) {
        Ok(Some(bytes)) => {
            let stamp = super::my_shapes::place::stamp(s, name, u64::try_from(bytes.len()).unwrap_or(u64::MAX));
            Ok(Loaded { stamp, bytes, room: reservation })
        }
        Ok(None) => Err(unreadable(FileError::NotFound)),
        Err(diacraft_prefs::MyShapesError::TooLarge { limit }) => Err(unreadable(FileError::TooLarge { limit })),
        Err(e) => Err(cannot_open(cmd, OpenProblem::Unreadable, format!("cannot open the file: {e}"))),
    }
}

/// Reads the package in `bytes` with what is left of the process's budget, **reserved while the read runs**: the reader is given the reservation's room as the memory it
/// may use, a read made at the same moment finds none and is refused in words, and a file the reader refuses for memory is told by what it was beside (`problem_beside`). → the
/// document, the report and **the reservation, to be kept until whoever keeps the document has made its own hold** (the session's file, the stencil): it is given back when it is dropped.
/// The file is loaded before this is called, and not under it, so that a disk that does not answer holds nothing. **The reservation is the caller's** ([`crate::memory`]): `file.open` and a
/// template read wait for a read that is running ([`crate::memory::reserve_read_waiting`], [`crate::memory::read_wait`]: they run on a thread of their own in the window), and are read
/// against what that read left, or refused in words where the two do not fit together or the wait ends; `stencil.open`, which the window runs on its own thread, waits for none and is
/// given a slice beside the read that runs ([`crate::memory::reserve_read_brief`]).
pub(super) fn read_package(
    s: &Session,
    cmd: &str,
    bytes: &[u8],
    reservation: &Reservation,
    extension: Option<&str>,
) -> Result<(Document, ReadReport)> {
    read_package_as_read(s, cmd, bytes, reservation, extension).map(|(doc, report, _)| (doc, report))
}

/// [`read_package`], and **the document as the file holds it** where the open changed the one it gives (a loop of containers broken): `file.open` makes it the
/// drawing's baseline, so that a save into the file writes the ties the open repaired. `None` when the open changed nothing. The two share every page the
/// break did not touch.
pub(super) fn read_package_as_read(
    s: &Session,
    cmd: &str,
    bytes: &[u8],
    reservation: &Reservation,
    extension: Option<&str>,
) -> Result<(Document, ReadReport, Option<Document>)> {
    // What the process held when the reservation was made: the session's own drawing and stencils, other sessions and the reads that were running, and not this read's own.
    let held = crate::HeldMemory { process: reservation.beside(), ..s.held_memory() };
    let (file, room) = (u64::try_from(bytes.len()).unwrap_or(u64::MAX), reservation.bytes());
    if room <= file {
        // The reader counts the file in its budget, and would inflate the package before it found that nothing is left: it is not read (a file's bytes past what is left of the budget
        // cannot be read, whatever the file is).
        let e = VsdxError::Limit { kind: LimitKind::Memory, max: room };
        return Err(cannot_open(
            cmd,
            problem_beside(&e, &held, Alone::MayFit),
            refused_beside(&e, &held, Alone::MayFit, reservation.beside_reads(), extension),
        ));
    }
    let limits = diacraft_vsdx::Limits { threads: crate::open_threads(), ..reservation.limits() };
    let (read, mut report) = diacraft_vsdx::read_partial(bytes, &limits);
    match read {
        Ok(mut doc) => {
            // A loop of containers the file holds is broken, and said first. The document as read is kept beside it when the break changed it (a clone shares
            // every page and part, and the break unshares only the shapes whose ties it takes out).
            let read = doc.clone();
            let notes = crate::draw::container::cycles::untangle(&mut doc);
            // (A note of a page too large to look at changes nothing: the document kept is then the same as the one given, and a save finds nothing to write.)
            let read = (!notes.is_empty()).then_some(read);
            if !notes.is_empty() {
                let count = report.warning_counts.entry("container_loop").or_insert(0);
                *count = count.saturating_add(u64::try_from(notes.len()).unwrap_or(u64::MAX));
                report.warnings.splice(0..0, notes);
            }
            Ok((doc, report, read))
        }
        Err(e) => {
            let alone = judged_alone(&report, xml_part_bytes(bytes));
            Err(cannot_open(cmd, problem_beside(&e, &held, alone), refused_beside(&e, &held, alone, reservation.beside_reads(), extension)))
        }
    }
}

fn describe(cmd: &str, s: &Session) -> Result<Value> {
    let doc = s.document_or(cmd)?;
    let history = s.history().ok_or_else(|| internal(cmd, "a document without a history"))?;
    // In the order the pages are numbered (public issue #19), which is not the file's when it lists a background page first.
    let pages: Vec<Value> = doc.numbered_pages().map(|p| json!({ "id": p.id, "name": p.name, "background": p.background })).collect();
    let mut info = json!({
        "title": doc.title,
        "version": doc.version,
        "pages": pages,
        "history": { "undo": history.undo_len(), "redo": history.redo_len() },
    });
    if let Some((template, units)) = template::origin(doc) {
        info["source_template"] = json!({"id":template.id,"units":units.word()});
    }
    Ok(info)
}

#[cfg(test)]
#[path = "../../../../unit-tests/crates/engine/src/cmd/file/fixtures.rs"]
mod fixtures;

#[cfg(test)]
#[path = "../../../../unit-tests/crates/engine/src/cmd/file/package_data_tests.rs"]
mod package_data_tests;

#[cfg(test)]
#[path = "../../../../unit-tests/crates/engine/src/cmd/file/tests.rs"]
mod tests;
