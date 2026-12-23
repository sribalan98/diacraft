//! Why a drawing was not saved.

use super::budget::{items_refusal, past_what_a_save_may_take};
use crate::ext::docfile::read_check::WORDS_READER_ITEMS;
use crate::write::PAST_A_LIMIT;
use crate::{ErrorKind, OdgError};
use diacraft_container::ContainerError;
use std::fmt;

/// Why a drawing was not saved. Nothing was written. A message holds words, numbers and part names that are package structure, never the
/// content of the drawing.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum WriteError {
    /// The original cannot be read again.
    Original(OdgError),
    /// The archive could not be written.
    Package(ContainerError),
    /// A change to the model that the writer does not write yet.
    Unsupported(&'static str),
    /// A change to a shape that the writer does not write yet, with where it is: the page (its place in the file, from 0; the words count from 1),
    /// the shape and, where one cell is the cause, the cell.
    UnsupportedOnShape { what: &'static str, page: usize, shape: u32, cell: Option<String> },
    /// The original, its index and the model do not agree: the original is not the file the model was read from, or the index is not the file's.
    Mismatch(&'static str),
    /// A cap of the writer passed.
    Limit { what: &'static str, max: u64 },
    /// The thumbnail is not one the writer accepts.
    Thumbnail(&'static str),
    /// The bytes written do not read back as planned.
    SelfCheck(String),
    /// The package cannot state the media type that was asked for ([`WriteOptions::variant`](crate::write::WriteOptions::variant)): its manifest has no root entry to put it in, or a
    /// root entry with no media type to change.
    MediaType(&'static str),
    /// A part of the other formats that the drawing carries cannot be carried in the file: its name is not one a package of its format can hold, or it is past the cap of an entry, or the
    /// carried parts are past the file's. `part` names it (empty when it is all of them). Nothing is cut: leave the part out, or save a `.diacraft` file.
    Carried { part: String, why: &'static str },
    /// A group of a page that the save cannot write as it is: `why` in words, and the group named by the page it is on (its name, and `page_nth` among the pages of that name) and
    /// its number among the groups with no name of that page (`nth`), so that a person can find it and name it.
    Group { page: String, page_nth: u32, nth: u32, why: &'static str },
    /// A group of a flat drawing that holds data of its own: a cell beyond what its markup gives it, a section, or a title and description it was given or changed. A package keeps that data in
    /// DiaCraft's document file, **a flat file has no such file**, and the flat save wrote none of it and called the change no edit; it is refused in words instead, with nothing written. The group is named
    /// by the page it is on (its name, and `page_nth` among the pages of that name) and by its own `name` (empty for a group with none) and its number `nth` among the groups of that name.
    FlatGroup { page: String, page_nth: u32, name: String, nth: u32 },
}

impl WriteError {
    /// A word for a harness to compare.
    pub fn class(&self) -> &'static str {
        match self {
            WriteError::Original(e) => e.class(),
            WriteError::Package(e) => e.class(),
            WriteError::Unsupported(_) | WriteError::UnsupportedOnShape { .. } => "write_unsupported",
            WriteError::Mismatch(_) => "write_mismatch",
            WriteError::Limit { .. } => "write_limit",
            WriteError::Thumbnail(_) => "write_thumbnail",
            WriteError::SelfCheck(_) => "write_self_check",
            WriteError::MediaType(_) => "write_media_type",
            WriteError::Carried { .. } => "carried_entry_refused",
            WriteError::Group { .. } | WriteError::FlatGroup { .. } => "write_unsupported",
        }
    }

    /// Whether the drawing, or the file made of it, is past what a save or the read that checks it may take: a file of another type may hold it.
    pub fn is_too_large(&self) -> bool {
        past_what_a_save_may_take(self) || matches!(self, WriteError::Original(e) if e.kind() == ErrorKind::TooBig)
    }

    /// Whether the save was refused for the memory it may hold, or for the items a read of the file it makes may take: the limits that a drawing whose shapes take much
    /// passes, of which a caller says one thing, and not what the writer counted.
    pub fn is_past_room(&self) -> bool {
        items_refusal(self)
            || matches!(self, WriteError::Limit { what, .. } if what.contains("bytes of memory a save holds") || *what == WORDS_READER_ITEMS)
    }
}

impl fmt::Display for WriteError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            WriteError::Original(e) => write!(f, "the file this drawing was opened from cannot be read again: {e}"),
            WriteError::Package(e) => write!(f, "the file cannot be made: {e}"),
            WriteError::Unsupported(what) => write!(f, "saving does not yet write this change: {what}"),
            WriteError::UnsupportedOnShape { what, page, shape, cell } => {
                write!(f, "saving does not yet write this change: {what}; it is shape {shape} on page {}", page.saturating_add(1))?;
                cell.as_deref().map_or(Ok(()), |cell| write!(f, ", cell {cell}"))
            }
            WriteError::Mismatch(what) => write!(f, "the file on record is not the one this drawing was opened from: {what}"),
            WriteError::Limit { what, max } => write!(f, "{PAST_A_LIMIT}: more than {max} {what}"),
            WriteError::Thumbnail(what) => write!(f, "{what}"),
            WriteError::SelfCheck(why) => write!(f, "the file just made does not read back, so it was not kept: {why}"),
            WriteError::MediaType(what) => write!(f, "the file cannot be saved as the other kind of document: {what}"),
            WriteError::Carried { part, why } if part.is_empty() => write!(f, "the file cannot carry the drawing's other data: {why}"),
            WriteError::Carried { part, why } => write!(f, "the file cannot carry the part \"{part}\": {why}"),
            WriteError::Group { page, page_nth, nth, why } => {
                let page_place = if *page_nth > 1 { format!(" (the page numbered {page_nth} of that name)") } else { String::new() };
                write!(
                    f,
                    "saving does not yet write this change: {why}; it is the group with no name numbered {nth} on the page \"{page}\"{page_place}"
                )
            }
            WriteError::FlatGroup { page, page_nth, name, nth } => {
                // The names are the file's: cut, and escaped, so that the sentence stays whole and no control character reaches a log or a dialog.
                let shown = |text: &str| crate::error::shown_escaped(text).escape_debug().to_string();
                let page_place = if *page_nth > 1 { format!(" (the page numbered {page_nth} of that name)") } else { String::new() };
                let group = match (name.is_empty(), *nth > 1) {
                    (true, _) => format!("the group with no name numbered {nth}"),
                    (false, false) => format!("the group \"{}\"", shown(name)),
                    (false, true) => format!("the group \"{}\" numbered {nth} of that name", shown(name)),
                };
                write!(
                    f,
                    "{group} on the page \"{}\"{page_place} has data of its own, and a flat file keeps none of it: put the data on a shape beside the group, or save the drawing as a .diacraft file, which holds it",
                    shown(page)
                )
            }
        }
    }
}

impl std::error::Error for WriteError {}
