//! The language of a drawing and of its text, as the engine's commands write and read it.
//!
//! * [`drawing`] writes a drawing's language into its cells: the document's, and what a new drawing is made in.
//! * [`held`] reads what a drawing holds of languages and of kinds of text, once a revision.
//! * [`list`] lists the languages a person can pick, the person's own first.
//!
//! The commands are in `cmd/text/language.rs`, and the language of a run in `formatting/language.rs`.

pub mod proof;

mod drawing;
mod held;
mod list;

pub(crate) use drawing::{give_new_drawing, set_document_language};
pub(crate) use held::{Held, Kept};
pub(crate) use list::{Ask, list_languages};
