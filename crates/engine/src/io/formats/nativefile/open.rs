//! The open of a `.diacraft` file: the read, the themes, and the words of a refusal.
//!
//! **The memory a read may use is the process's**, not a session's: `file.open`, a template path and `stencil.open` read under a reservation of what is left of the
//! process's budget beside everything the process holds (the open drawing and its file, the open stencils, every other session, the reads that are running: [`limits_of`]),
//! never more than [`READ_BUDGET`], so that two sessions and a read that is running share the one budget and never each take all of it. What the read may take of that is shared by the pools of the codec's budget **before anything is allocated** (`diacraft_native::limits`), and a file whose archive states
//! more than they hold is refused from the sizes the archive states, before a blob or a part is inflated.
//!
//! **A theme's derived data is not in the file**: its colours, fonts and scheme numbers are read from its bytes here, as the `.odg` open reads them, by the one reader of
//! a theme part. The content stamp, the ledger and the version are the file's own and are read by the package.

use std::borrow::Cow;

use diacraft_doc::Document;
use diacraft_native::{LazyPackage, Limits, NativeError, Opened, Visit};
use diacraft_sheetxml::model::{CodecError, held_bytes_of};

use crate::error::OpenProblem;
use crate::memory::Reservation;
use crate::{HeldMemory, Session};

/// The most a `.diacraft` read may use at once in this process, **the budget it is held to and the one its refusal names**: the process's budget, of which every read reserves what is left
/// ([`crate::memory`]: `diacraft_vsdx::MAX_MEMORY`, the VSDX reader's figure), and never more than the package's own ([`diacraft_native::MAX_MEMORY`]), so the smaller of the two. The two
/// are different figures, set apart and moved apart (the package's is the larger), and a person is told the one that was held against.
pub(crate) const READ_BUDGET: u64 =
    if diacraft_native::MAX_MEMORY < diacraft_vsdx::MAX_MEMORY { diacraft_native::MAX_MEMORY } else { diacraft_vsdx::MAX_MEMORY };

/// What reading a `.diacraft` file made.
pub struct Read {
    /// The model, with every theme read from its bytes.
    pub doc: Document,
    /// What the package learned of itself: its kind and version, the ledger and the content stamp, what a write copies from, and what was lost.
    pub opened: Opened,
    /// In words, what was lost or not understood (a count and no name from the file) and the themes that could not be read whole.
    pub warnings: Vec<String>,
    /// What the model holds, by the count a session keeps ([`held_bytes_of`]): what a read of another file must leave room for beside the file's bytes.
    pub model_bytes: u64,
}

/// Reads `bytes` as a `.diacraft` file within `limits`, **the one way a `.diacraft` file is opened** (the command line's export reads one with it too): the package's read, then the
/// themes it carries read from their bytes. A refusal is the package's, in words that name nothing from the file.
pub fn read_native(bytes: &[u8], limits: &Limits) -> Result<Read, NativeError> {
    let (mut doc, opened) = diacraft_native::read(bytes, limits)?;
    let mut warnings: Vec<String> = opened.notes.iter().map(ToString::to_string).collect();
    for note in crate::odgfile::read_themes(&mut doc) {
        warnings.extend(crate::odgfile::theme_note_words(&note).into_iter().map(|(_, words)| words));
    }
    // A loop of containers the file holds is broken, and said first.
    warnings.splice(0..0, crate::draw::container::cycles::untangle(&mut doc));
    let model_bytes = held_bytes_of([&doc], u64::MAX);
    Ok(Read { doc, opened, warnings, model_bytes })
}

/// Opens `bytes` as the stencil an opened stencil keeps: the package keeps the bytes and reads a master's part when it is asked for.
/// Every part is read once, one at a time, so that a damaged file is refused as [`read_native`] refuses it, and each master is handed to `visit`.
/// → the package, and in words what [`read_native`] would warn of: what was lost or not understood, and the themes that could not be read whole.
/// A stencil's pages are drawn by nothing, so they are read and let go, and no loop of containers of theirs is looked for.
pub(crate) fn read_stencil(bytes: Cow<'static, [u8]>, limits: &Limits, visit: &mut Visit<'_>) -> Result<(LazyPackage, Vec<String>), NativeError> {
    let file = LazyPackage::open_checked(bytes, limits, visit)?;
    let mut warnings: Vec<String> = file.notes().iter().map(ToString::to_string).collect();
    // The themes are read for what they warn of: nothing a drawing takes of a stencil is a theme's.
    let mut themed = file.skeleton().clone();
    for note in crate::odgfile::read_themes(&mut themed) {
        warnings.extend(crate::odgfile::theme_note_words(&note).into_iter().map(|(_, words)| words));
    }
    Ok((file, warnings))
}

/// What a person is told when a read is refused for memory beside what is held, whichever reader refused it: the reader's class and own words, then what is held and what to do
/// ([`HeldMemory::words_of`]), **or, when a file is being read at this moment and holds the budget (`reads` bytes of it), to wait for that to finish**. The budget
/// either names is the one the read was held to, [`READ_BUDGET`].
pub(crate) fn memory_beside(class: &str, words: &str, held: &HeldMemory, reads: u64) -> String {
    let head = crate::shown(&format!("not enough memory beside what is open ({class}): {words}"), 300);
    if reads > 0 {
        format!(
            "{head}: another file is being read, and holds {reads} of the {READ_BUDGET} bytes that reading a file may use at once until it has been read: wait for it to finish, and open this file again"
        )
    } else {
        format!("{head}: {}", held.words_of(READ_BUDGET))
    }
}

/// The limits of a `.diacraft` read made under `reservation` (**the read holds what is left of the process's budget while it runs**, as a VSDX read does): the memory it may
/// use is what was reserved, and never more than [`READ_BUDGET`]. The reservation counts the file the read holds, as the package's own pools do.
pub(crate) fn limits_of(reservation: &Reservation) -> Limits {
    // The threads are the engine's choice (`open_threads`) and no figure of the memory: `limits_with` is the integer code that a proof holds to the budget.
    Limits { threads: crate::open_threads(), ..limits_with(reservation.bytes()) }
}

/// The limits of a `.diacraft` read given `reserved` bytes: the package's defaults, with the memory what was reserved and never more than [`READ_BUDGET`].
pub(crate) fn limits_with(reserved: u64) -> Limits {
    Limits { max_memory: reserved.min(READ_BUDGET), ..Limits::default() }
}

/// What the process held when `reservation` was made, for the words of a refusal: the session's own drawing and stencils, other sessions and the reads that were running, **and not this read's
/// own**.
pub(crate) fn held_by(s: &Session, reservation: &Reservation) -> HeldMemory {
    HeldMemory { process: reservation.beside(), ..s.held_memory() }
}

/// Whether the refusal is for want of memory: the package's own, or the codec's pools of the model and of the blobs, which shrink with what the process leaves.
pub(crate) fn is_memory(e: &NativeError) -> bool {
    match e {
        NativeError::TooLarge(words) => words.contains("memory"),
        NativeError::Codec(CodecError::Limit { what, .. }) => {
            what.starts_with("bytes of the model in memory") || what.starts_with("bytes of pictures and parts")
        }
        _ => false,
    }
}

/// The kind of trouble a refusal by the `.diacraft` reader is, for a read made beside `held` bytes that the process holds: a refusal for memory when something is held is that there is
/// not enough memory beside it (the file may be one that opens when nothing else is open), and not that the file is too big.
pub(crate) fn problem(e: &NativeError, held: &HeldMemory) -> OpenProblem {
    if is_memory(e) && held.total() > 0 {
        return OpenProblem::OutOfMemory;
    }
    match e {
        NativeError::NotNative => OpenProblem::NotAPackage,
        // A file of a later major version is a drawing this build does not know how to read: not damaged, and not too big.
        NativeError::NewerMajor { .. } | NativeError::RequiredRole(_) => OpenProblem::NotAPackage,
        NativeError::Damaged(_) | NativeError::Unwritable(_) => OpenProblem::Damaged,
        NativeError::TooLarge(_) => OpenProblem::TooBig,
        NativeError::Container(c) => match c.class() {
            "not_zip" => OpenProblem::NotAPackage,
            "zip_ratio_exceeded" | "part_too_large" | "package_too_large" | "too_many_parts" | "xml_too_complex" | "out_of_memory" => {
                OpenProblem::TooBig
            }
            _ => OpenProblem::Damaged,
        },
        NativeError::Codec(c) => match c.class() {
            "model_too_complex" => OpenProblem::TooBig,
            _ => OpenProblem::Damaged,
        },
    }
}

/// What a person is told when the file is not a drawing we open: by what kind of trouble it is, and then the reader's own words, which hold numbers, class words and nothing from the
/// file. A refusal for memory beside what is held says what is held and what to do ([`HeldMemory::words_of`]), **or, when a file is being read at this moment and holds the budget (`reads` bytes of
/// it), to wait for that to finish**, as the refusal of a VSDX read says. The budget either names is the one the read was held to, [`READ_BUDGET`].
pub(crate) fn refused(e: &NativeError, held: &HeldMemory, reads: u64) -> String {
    if let NativeError::NewerMajor { .. } = e {
        // The words of the format (the spec's 2.4): the version is named, and it is no damage.
        return crate::shown(&format!("{e}: this DiaCraft cannot open it, and a newer one can ({})", e.class()), 300);
    }
    if let NativeError::RequiredRole(_) = e {
        // A drawing file, that says it needs a part this DiaCraft does not know: said as it is, and not as a file that is no drawing.
        return crate::shown(&format!("{e}: this DiaCraft cannot open it ({})", e.class()), 300);
    }
    if is_memory(e) && held.total() > 0 {
        return memory_beside(e.class(), &e.to_string(), held, reads);
    }
    let how = match problem(e, held) {
        OpenProblem::NotAPackage => "this is not a drawing file",
        OpenProblem::TooBig => "this file is too big to open safely",
        _ => "this file is damaged",
    };
    crate::shown(&format!("{how} ({}): {e}", e.class()), 300)
}

#[cfg(test)]
#[path = "../../../../../../unit-tests/crates/engine/src/io/formats/nativefile/open/tests.rs"]
mod tests;
