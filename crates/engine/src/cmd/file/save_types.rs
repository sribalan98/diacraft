//! **Which types Save As may write** for the drawing a session holds: the save-path table ([`super::save_path`]) asked without saving.
//!
//! The window offers the person a list of file types in its Save dialog. The list must not be a table of its own, because the engine is what refuses a
//! save across formats (and lifts the refusal, one writer at a time): so the window asks the engine, for each type it might offer, and keeps what is
//! allowed. The answer is the one `file.save_as` would give for a name of that type, before anything is made: a type the table sends to [`SavePath::Refused`]
//! is not offered. A drawing that came from a flat file is offered what any other drawing is (it is written from the model, as a `.diacraft` file, an `.odg`
//! package or a VSDX type), and `.fodg`, which is no type of the table, is offered to none.

use super::{OpenFile, SavePath, Target, save_path};

/// Whether `file.save_as` takes a name that ends in `extension` (in any case, without the dot) for a drawing whose working file is `source` (`None`: a new drawing, or one made from a
/// template) and which is a `stencil` or not. The table's own answer, from the working file's format, whether the drawing is a stencil, and what the name says to write.
pub fn save_as_allows(source: Option<&OpenFile>, stencil: bool, extension: &str) -> bool {
    let working = source.and_then(OpenFile::format);
    !matches!(save_path(working, stencil, Target::of(Some(extension))), SavePath::Refused(_))
}

#[cfg(test)]
#[path = "../../../../../unit-tests/crates/engine/src/cmd/file/save_types/tests.rs"]
mod tests;
