//! **The way out for a drawing that one type of file refuses for its size**: the types that take it, named first in the refusal, where a window that cuts a long message still shows them.

use std::path::Path;

use diacraft_container::limits::{MAX_PART_BYTES, MAX_XML_NODES};
use diacraft_doc::{Document, Format, PartRole};
use diacraft_sheetxml::model::{SaveCaps, SaveFigures, save_check_within, save_figures};

use super::SaveAsk;
use super::room::{Needs, makes_room};
use crate::Session;
use crate::across::crossing_refusal;
use crate::cmd::file::Target;
use crate::error::{EngineError, NotMade};
use crate::file::{FileFormat, OpenFile};
use crate::odgfile::save::MEMORY_WAY_OUT;

/// The items and the bytes a page of a VSDX file may have as it is read. The writer refuses a larger page before it makes it.
pub(super) const PAGE_ITEMS: u64 = MAX_XML_NODES as u64;
pub(super) const PAGE_BYTES: u64 = MAX_PART_BYTES;

/// The refusal `not` of a save of `s`, **with the types that take the drawing named first** when it is one of a size. Nothing is added when no type takes it.
pub(super) fn named_first(s: &Session, path: &Path, ask: SaveAsk, not: NotMade) -> EngineError {
    let of_a_size = !matches!(not, NotMade::Refused(_));
    let refusal = EngineError::from(not);
    let refused = if ask.by_extension { format_of(Target::of_path(path)) } else { s.source().and_then(OpenFile::format) };
    match (refusal, refused.filter(|_| of_a_size)) {
        // The types are named by whether they take this drawing, so what the save of an `.odg` says of any drawing is left out.
        (EngineError::Failed { cmd, msg }, Some(refused)) => {
            EngineError::Failed { cmd, msg: with_the_way_out(s, refused, msg.replace(MEMORY_WAY_OUT, "")) }
        }
        (other, _) => other,
    }
}

/// `words` after the types that take the drawing.
fn with_the_way_out(s: &Session, refused: FileFormat, words: String) -> String {
    let types = that_take(s, refused);
    let Some((first, rest)) = types.split_first() else { return words };
    let named = rest.iter().fold((*first).to_owned(), |all, one| all + " or " + one);
    format!("the drawing is too large for this type of file, so save it as {named} (Save As): {words}")
}

/// The types a drawing that is too large for a `refused` file is saved as: a VSDX type, which has the most room, and DiaCraft's own.
fn that_take(s: &Session, refused: FileFormat) -> Vec<&'static str> {
    let Some(doc) = s.document() else { return Vec::new() };
    let figures = save_figures(doc);
    let (own, vsdx) = names(s, doc);
    let mut types = Vec::new();
    if refused != FileFormat::Vsdx && vsdx_takes(s, doc, &figures) {
        types.push(vsdx);
    }
    // The check of DiaCraft's own type costs what a save does, so it is made only when no other type is named.
    if refused != FileFormat::Diacraft && own_takes(s, doc, &figures, types.is_empty()) {
        types.push(own);
    }
    types
}

/// Whether a save as a VSDX type has the room, once it let go of what it may, and its largest page is one the reader opens.
fn vsdx_takes(s: &Session, doc: &Document, figures: &SaveFigures) -> bool {
    let within = |(items, bytes): (u64, u64)| items <= PAGE_ITEMS && bytes <= PAGE_BYTES;
    // The figures say more of a page than it has, so past them the page is made as the writer makes it.
    let fits = within((figures.part_items, figures.part_bytes)) || diacraft_vsdx::largest_part(doc).is_some_and(within);
    fits && crossing_refusal(doc).is_none() && makes_room(s, Needs::of(doc, doc, figures).least).is_some()
}

/// Whether a save as a `.diacraft` file has the room: by the drawing's figures, which are never under what the save makes, and, when they do not say so and `ask` does, by the save's own check.
fn own_takes(s: &Session, doc: &Document, figures: &SaveFigures, ask: bool) -> bool {
    let Ok(limits) = diacraft_native::Limits::for_save(s.held_memory().total()) else { return false };
    let has_room = figures.package_bytes.saturating_add(figures.blob_bytes) <= limits.max_memory;
    has_room && (crate::session::saveable::fits_an_open(figures) || (ask && save_check_within(doc, &SaveCaps::open()).is_ok()))
}

/// What the drawing's kind of document is called as DiaCraft's own file and as a VSDX file, which keeps a macro project only in a type that allows macros.
fn names(s: &Session, doc: &Document) -> (&'static str, &'static str) {
    let macros = doc.parts.iter().any(|part| part.format == Format::Vsdx && part.role == PartRole::MacroProject);
    let template = matches!(s.source().and_then(OpenFile::extension), Some("vstx" | "vstm" | "otg" | "diacraft-template"));
    match (s.is_stencil(), template, macros) {
        (true, _, false) => ("a .diacraft-stencil file", "a .vssx file"),
        (true, _, true) => ("a .diacraft-stencil file", "a .vssm file"),
        (false, true, false) => ("a .diacraft-template file", "a .vstx file"),
        (false, true, true) => ("a .diacraft-template file", "a .vstm file"),
        (false, false, false) => ("a .diacraft file", "a .vsdx file"),
        (false, false, true) => ("a .diacraft file", "a .vsdm file"),
    }
}

/// The format of the file a name says to write.
fn format_of(target: Target) -> Option<FileFormat> {
    match target {
        Target::Diacraft(_) => Some(FileFormat::Diacraft),
        Target::Vsdx(_) => Some(FileFormat::Vsdx),
        Target::Odg(_) => Some(FileFormat::Odg),
        Target::Drawio | Target::DrawioImage(_) => Some(FileFormat::Drawio),
        Target::Excalidraw => Some(FileFormat::Excalidraw),
        Target::Other => None,
    }
}

#[cfg(test)]
#[path = "../../../../../../unit-tests/crates/engine/src/cmd/file/save_plan/ways/tests.rs"]
mod tests;
