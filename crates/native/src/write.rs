//! Writing a model as a `.diacraft` package (the public spec's sections 2 and 6.3).
//!
//! **No file is written that an open refuses** (6.3): the codec's save checks every part and the package as an open would
//! ([`save_parts`]), and this adds what the package holds beside the codec's parts (the parts of unknown roles, the preview, the
//! manifest and the state), refusing in words that name what is large. **The same model gives the same bytes**, in the order and at the
//! one level of 2.9 ([`DEFLATE_LEVEL`]), and no hash-map order reaches the output. **A part is copied as it is**, compressed bytes and
//! all, only when its model object and every blob it names are still the very allocations that were decoded ([`Decoded`]), so a save
//! that changed nothing writes the file it read. **On threads** ([`write_threads`], [`SaveThreads`]) the package is the same bytes at any
//! count, and each entry in flight is charged to the write's meter before it is made. What this crate makes (a part's serialized and
//! deflated bytes, the growing package, the archive's directory) is charged to [`Limits::max_memory`]; the model is the codec's.

pub(crate) mod emitter;
mod input;
mod meter;
mod prior;
mod shared_table;

pub use emitter::{Previous, Written, write, write_threads};

use crate::kind::Kind;
use crate::limits::Limits;

use input::Input;
use meter::Meter;
use prior::Prior;
use shared_table::SharedTable;

/// The most bytes of `written-by`: free text for people.
const WRITTEN_BY_MAX: usize = 256;

/// What a write is asked to make beyond the model.
#[derive(Clone, Debug)]
pub struct WriteOptions {
    /// The kind of file: the `mimetype` entry and the manifest's `kind` (1.2).
    pub kind: Kind,
    /// Who wrote the file (`DiaCraft 0.2.0`): free text for people, cut to 256 bytes and with anything XML forbids replaced.
    pub written_by: String,
    /// The preview picture, a PNG of the first page at most 256 pixels on its longer side (2.8), or `None`. A write whose model is unchanged since the file it is
    /// given as [`Previous`] copies the preview that file had.
    pub preview: Option<Vec<u8>>,
    /// What the write is held to: the entries, the file's length, and the memory.
    pub limits: Limits,
}

/// The method an entry is wanted in to be copied: the one the writer would pick for it, or any (a part of an unknown role is stored as it was, 2.2).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Wanted {
    Stored,
    Deflated,
    Any,
}

impl Default for WriteOptions {
    fn default() -> WriteOptions {
        WriteOptions { kind: Kind::Drawing, written_by: String::new(), preview: None, limits: Limits::default() }
    }
}

/// The text of `written-by`: cut to 256 bytes, with each character XML forbids replaced.
fn written_by(text: &str) -> String {
    let mut out = String::new();
    for c in text.chars() {
        let c = if diacraft_container::xml::xml_char(c) && c != '\r' && c != '\n' && c != '\t' { c } else { '\u{FFFD}' };
        if out.len() + c.len_utf8() > WRITTEN_BY_MAX {
            break;
        }
        out.push(c);
    }
    out
}
