//! File, Open of an SVG or an SVGZ: a new drawing, as `file.new` makes it with no template
//! (the system's measurement region chooses its units), holding the SVG as one picture where `insert.picture` with no params places it, named by the file's stem. It is an
//! import, as a draw.io file's open is: the session keeps no file and no bytes, and the drawing opens clean with nothing to undo. The command line's `export` and `convert` read
//! the same drawing.

use std::path::Path;
use std::sync::Arc;

use diacraft_doc::Document;

use crate::draw::Problem;
use crate::draw::pictures::{self, Where, svg};
use crate::error::Result;
use crate::picture_standin;

/// The command the drawing is made for, in the words of an error of the making.
const CMD: &str = "file.open";

/// The extensions taken off a file's name to make the drawing's, in any case.
const NAME_ENDS: [&str; 2] = [".svgz", ".svg"];

/// The longest the drawing's name is, in characters.
const NAME_CHARS: usize = 128;

/// The new drawing of an SVG.
pub(crate) struct Opened {
    pub doc: Document,
    /// Whether the file was an SVGZ.
    pub compressed: bool,
    /// The size of the file.
    pub bytes: usize,
    /// Why the picture shows as a placeholder, in words.
    pub note: Option<String>,
}

/// Whether `bytes`, the file called `name`, are an SVG, or an SVGZ: a gzip stream whose start inflates to one. A gzip stream whose start cannot be read at all is taken for an SVGZ too, so that
/// it is refused in its words, unless its name is that of compressed GraphML, which has words of its own.
pub(crate) fn is_ours(name: &str, bytes: &[u8]) -> bool {
    if !svg::is_gzip(bytes) {
        return diacraft_doc::standin::is_svg(bytes);
    }
    svg::inflate_head(bytes).map_or(!crate::graphmlfile::is_compressed(name), |head| diacraft_doc::standin::is_svg(&head))
}

/// The name of the drawing for a file called `name`: its name less `.svg` or `.svgz` (in any case), or the name as it is.
fn stem_of(name: &str) -> &str {
    let lower = name.to_ascii_lowercase();
    NAME_ENDS.iter().find(|end| lower.ends_with(*end)).and_then(|end| name.get(..name.len().saturating_sub(end.len()))).unwrap_or(name)
}

/// The new drawing holding the SVG in `bytes`, the file at `path`, as one picture, with its stand-in drawn.
///
/// # Errors
/// What refuses, in its words; a drawing that could not be made.
pub(crate) fn drawing(bytes: Vec<u8>, path: &str) -> Result<std::result::Result<Opened, Problem>> {
    let size = bytes.len();
    let taken = match pictures::read_picture(bytes) {
        Ok(taken) => taken,
        Err(refused) => return Ok(Err(refused)),
    };
    let mut doc = crate::template::document(CMD, &crate::template::BLANK, crate::template::BLANK.start(crate::template::system_units()))?;
    let Some(page) = doc.pages.iter().next().map(|p| p.id) else { return Ok(Err(Problem::failed("a new drawing has no page"))) };
    let inserted =
        pictures::insert_picture(&mut doc, page, &taken.info, Arc::clone(&taken.bytes), &Where::default(), 0).map_err(|e| e.into_engine(CMD))?;
    let media = doc.pages.get(0).and_then(|p| p.shapes.iter().find(|s| s.id == inserted.id)).and_then(|s| s.foreign.as_ref()?.picture.clone());
    let drawn = media.and_then(|media| picture_standin::fill_one(&mut doc, page, &media, picture_standin::OPEN));
    let note = pictures::note_of(&taken, drawn);
    let name = Path::new(path).file_name().and_then(|n| n.to_str()).unwrap_or_default();
    let stem = stem_of(name);
    if !stem.is_empty() {
        doc.title = Arc::from(crate::text::shown(stem, NAME_CHARS));
    }
    Ok(Ok(Opened { doc, compressed: taken.compressed, bytes: size, note }))
}

/// An SVG or an SVGZ read with no session, for the command line's `export` and `convert` to a picture, which draw the drawing and keep nothing: `Ok(None)` when the bytes are none, else the new
/// drawing `file.open` makes of them and, when its picture shows as a placeholder, why, in words. `name` is the file's name.
///
/// # Errors
/// In words, what refuses.
pub fn read_unattended(bytes: &[u8], name: &str) -> std::result::Result<Option<(Document, Option<String>)>, String> {
    if !is_ours(name, bytes) {
        return Ok(None);
    }
    match drawing(bytes.to_vec(), name) {
        Ok(Ok(opened)) => Ok(Some((opened.doc, opened.note))),
        Ok(Err(refused)) => Err(refused.message),
        Err(failed) => Err(failed.to_string()),
    }
}

#[cfg(test)]
#[path = "../../../../../unit-tests/crates/engine/src/io/formats/svgfile/tests.rs"]
mod tests;
