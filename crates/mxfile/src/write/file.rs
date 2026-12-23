//! A whole draw.io file, written (W-R1 to W-R13): the `mxfile` element and a `diagram` for each page, plain or compressed (W-R4), with its root, layers and cells (W-R6 to W-R11).
//!
//! The caller says what every cell is; this module says how it is written, with the cell, escaping, numbers and style strings of the selection writer ([`crate::write`]).
//!
//! **W-R12: it never writes a file its own reader refuses**. The pages and cells are counted before anything is written, each attribute is measured
//! before it is written, and the bytes, elements and XML items are held as the text grows. A compressed page is measured as the reader measures it, and is
//! written as stored blocks where DEFLATE would pass the reader's ratio. The reader's budgets of work and memory count what a read walks and makes, which
//! only a read can tell, so every file is read back by the reader itself before it is given, and refused in the reader's words when the reader refuses it.
//!
//! **W-R13: the same file gives the same bytes**: no time, no random id, and no order that a hash map chooses.

mod file_limits;
mod file_write_error;
mod layers;
mod names;
mod out;
mod page;
mod wrapper;

pub use file_limits::FileLimits;
pub use file_write_error::FileWriteError;
pub use page::{BackgroundPage, Layer, Page};

use names::Names;
use out::Out;
pub(crate) use out::deflate;
use std::collections::HashSet;

use crate::error::shown;
use crate::read::decode::keep_char;
use crate::read::embed::{self, Image};
use crate::report::NAME_CHARS;
use crate::write::{Cell, MAX_CELLS, WriteError};

/// The start of the name of a page row that holds a layer's data: the reader makes such a row, and the save gives it back to the layer its label names.
pub const LAYER_ROW_PREFIX: &str = "drawio_layer_";

/// The wrapper's own attributes, which no property may take (W-R9).
const WRAPPER_ATTRIBUTES: [&str; 7] = ["id", "label", "tooltip", "link", "linkTarget", "placeholders", "tags"];

/// A whole draw.io file (W-R1 to W-R6).
#[derive(Clone, Debug, Default, PartialEq)]
pub struct File {
    /// `agent` (W-R2): `DiaCraft <version>`.
    pub agent: String,
    /// `modified` (W-R2): the drawing's modified time; left out when the drawing holds none.
    pub modified: Option<String>,
    /// The compressed form (W-R4).
    pub compressed: bool,
    /// `vars`: name and text, in order. Written as a JSON object when not empty.
    pub vars: Vec<(String, String)>,
    pub pages: Vec<Page>,
}

/// A cell of a page: the selection writer's cell and what a file holds beside it.
#[derive(Clone, Debug, PartialEq)]
pub struct FileCell {
    /// Its id (`s<ID>`), parent, label, style, link and shape: the selection writer's cell.
    pub cell: Cell,
    pub wrapper: Wrapper,
    /// A connector's label place (W-R11); `None` for a shape, or a label at (0, 0) with no offset.
    pub label_place: Option<LabelPlace>,
    /// `visible="0"` when false.
    pub visible: bool,
}

/// What a wrapper carries beside the link, which stays in `cell.link` (W-R8). A cell is wrapped when it has a link or any of these.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Wrapper {
    pub tooltip: Option<String>,
    pub link_new_window: bool,
    pub placeholders: bool,
    /// The wrapper's `tags` attribute (W-R8), written when not empty.
    pub tags: Option<String>,
    /// Name and value, in order; names are held again by W-R9.
    pub properties: Vec<(String, String)>,
}

/// Where a connector's label is (W-R11).
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct LabelPlace {
    pub x: f64,
    pub y: f64,
    pub dx: f64,
    pub dy: f64,
}

/// The file's bytes (W-R1 to W-R13). Pure: no time, no randomness.
pub fn write_file(file: &File, limits: &FileLimits) -> Result<Vec<u8>, FileWriteError> {
    let bytes = made(file, limits)?;
    // W-R12: never a file the reader refuses. It is counted as the reader will count it.
    read_back(&bytes, limits)?;
    Ok(bytes)
}

/// The file's bytes, written within the caps and not yet read back.
fn made(file: &File, limits: &FileLimits) -> Result<Vec<u8>, FileWriteError> {
    // W-R12: what is counted is counted before anything is written.
    if file.pages.len() > limits.max_pages {
        return Err(FileWriteError::TooManyPages { pages: file.pages.len(), cap: limits.max_pages });
    }
    for page in &file.pages {
        // R38 counts the root cell and the layers as cells.
        let cells = page.cells.len().saturating_add(page.layers.len().max(1)).saturating_add(1);
        if cells > limits.max_cells_per_page {
            return Err(FileWriteError::TooManyCells { page: shown(&page.name, NAME_CHARS), cells, cap: limits.max_cells_per_page });
        }
    }
    let mut out = Out::new(limits);
    out.open("mxfile")?;
    out.attr("host", "DiaCraft")?;
    if let Some(modified) = &file.modified {
        out.attr("modified", modified)?;
    }
    out.attr("agent", &file.agent)?;
    out.attr("compressed", if file.compressed { "true" } else { "false" })?;
    if file.pages.len() > 1 {
        out.attr("pages", &file.pages.len().to_string())?;
    }
    if !file.vars.is_empty() {
        out.attr("vars", &json_object(&file.vars))?;
    }
    out.raw(">")?;
    let mut decoded = 0usize;
    for page in &file.pages {
        if file.compressed {
            out.compressed_page(page, &mut decoded)?;
        } else {
            out.plain_page(page)?;
        }
    }
    out.raw("</mxfile>")?;
    Ok(out.text.into_bytes())
}

/// The drawing as an image, `picture` with the whole file inside (W-R14): the file as [`write_file`] makes it, put into the picture, and the image read back whole as an open
/// reads it (W-R12), so that a written image reopens as the drawing a `.drawio` file would.
///
/// # Errors
/// What [`write_file`] refuses; a file past the cap of an SVG's `content`, an image past the cap of a file, and a picture that cannot hold the file.
pub fn write_image_file(file: &File, picture: Image<'_>, limits: &FileLimits) -> Result<Vec<u8>, FileWriteError> {
    let image = embed::wrap(&made(file, limits)?, picture, limits)?;
    read_back(&image, limits)?;
    Ok(image)
}

/// Refuses a written file that the reader refuses, held to the budgets of work and of memory of `limits`: its other limits are its own, which the writer holds as it writes. The
/// read is the counting one ([`crate::count`]): the same charges and refusals as an open, and a drawing that is let go as it is counted, so that a save does not hold a second
/// drawing beside the one that is open.
fn read_back(bytes: &[u8], limits: &FileLimits) -> Result<(), FileWriteError> {
    let reader = crate::Limits {
        max_read_work: limits.max_read_work,
        max_model_bytes: limits.max_model_bytes,
        max_svg_content: limits.max_svg_content,
        ..crate::Limits::default()
    };
    crate::count(bytes, &reader).map(drop).map_err(|e| FileWriteError::ReadBackRefused { class: e.class, reason: e.words })
}

/// The XML of one model (`mxGraphModel`, its root cell `0` and its layer `1` first) holding `cells` as a page of a file writes them, wrappers and geometry too (W-R8 to W-R11),
/// at most `max_bytes` bytes: what Copy as draw.io Diagram puts on the clipboard. The caps are a page's (W-R12), with `max_bytes` for its bytes.
pub fn write_cells_model(cells: &[FileCell], max_bytes: usize) -> Result<String, WriteError> {
    if cells.len() > MAX_CELLS {
        return Err(WriteError::TooManyCells(cells.len()));
    }
    let limits = FileLimits { max_attr_bytes: max_bytes, max_page_bytes: max_bytes, max_file_bytes: max_bytes, ..FileLimits::default() };
    let mut out = Out::new(&limits);
    // Every cap that a model alone can pass is a size: the model is too large for what holds it.
    out.cells_model(cells).map_err(|_| WriteError::TooLarge(max_bytes))?;
    Ok(out.text)
}

/// `text` as a JSON string, the characters XML cannot hold left out (what is left below U+0020 is the tab, the line feed and the return).
fn json_string(out: &mut String, text: &str) {
    out.push('"');
    for c in text.chars().filter(|c| keep_char(*c)) {
        match c {
            '"' => out.push_str("\\\""),
            '\\' => out.push_str("\\\\"),
            '\n' => out.push_str("\\n"),
            '\r' => out.push_str("\\r"),
            '\t' => out.push_str("\\t"),
            c => out.push(c),
        }
    }
    out.push('"');
}

/// Names and texts as a JSON object, in order, with no white space.
fn json_object(pairs: &[(String, String)]) -> String {
    let mut out = String::from("{");
    for (at, (name, value)) in pairs.iter().enumerate() {
        if at > 0 {
            out.push(',');
        }
        json_string(&mut out, name);
        out.push(':');
        json_string(&mut out, value);
    }
    out.push('}');
    out
}

/// Whether XML takes `c` as a name by itself (`alone`), or else as a character that follows another in one.
fn xml_takes(c: char, alone: bool) -> bool {
    // An `a` and the character: a name is one of the two, with the `a` in front or without it.
    let mut buffer = [b'a'; 5];
    let Some(room) = buffer.get_mut(1..) else { return false };
    let end = c.encode_utf8(room).len().saturating_add(1);
    let name = buffer.get(usize::from(alone)..end).and_then(|bytes| std::str::from_utf8(bytes).ok());
    name.is_some_and(diacraft_container::xml::is_name)
}

/// `name` as a name XML takes (W-R9): the other characters as `_`, a leading `_` where it does not start with a letter or `_`, or starts with `xml`.
fn clean_name(name: &str) -> String {
    let mut out: String =
        name.chars().map(|c| if matches!(c, '_' | '-' | '.') || (c.is_alphanumeric() && xml_takes(c, false)) { c } else { '_' }).collect();
    if out.is_empty() {
        return "_".to_owned();
    }
    let starts = out.chars().next().is_some_and(|c| c == '_' || (c.is_alphabetic() && xml_takes(c, true)));
    let reserved = out.as_bytes().get(..3).is_some_and(|start| start.eq_ignore_ascii_case(b"xml"));
    if !starts || reserved {
        out.insert(0, '_');
    }
    out
}

/// `base`, or `base_2`, `base_3` and so on, the first that is free (W-R9), looking from the number `from`; and the number to look from next. `held` is how many names
/// `taken` can say yes to, so that one of the next `held + 1` numbers is free.
fn free_name(base: &str, from: usize, taken: impl Fn(&str) -> bool, held: usize) -> (String, usize) {
    if !WRAPPER_ATTRIBUTES.contains(&base) && !taken(base) {
        return (base.to_owned(), from);
    }
    let last = from.saturating_add(held);
    let number = (from..last).find(|n| !taken(&format!("{base}_{n}"))).unwrap_or(last);
    (format!("{base}_{number}"), number.saturating_add(1))
}

/// W-R9's name for `name`, given the names already taken in this wrapper (for the mapping's own use and the tests).
pub fn property_name(name: &str, taken: &[String]) -> String {
    let held: HashSet<&str> = taken.iter().map(String::as_str).collect();
    free_name(&clean_name(name), 2, |name| held.contains(name), held.len()).0
}

#[cfg(test)]
#[path = "../../../../unit-tests/crates/mxfile/src/write/file/tests.rs"]
mod tests;
