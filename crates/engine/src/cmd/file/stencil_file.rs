//! A stencil file as a document of the session, and the save of the stencil that is the active document (`stencil.edit`, `stencil.save`, `stencil.save_as`).
//!
//! A stencil is edited as the document its file reads as, so that a save splices into the file as a drawing's does: a `.vssx` or `.vssm` keeps the parts DiaCraft does not read, and a
//! `.diacraft-stencil` is written from the model and copies what did not change. The reads are `file.open`'s, within the reader's limits and under a brief reservation of the room.

use std::path::Path;
use std::sync::Arc;

use diacraft_native::Kind as NativeKind;
use diacraft_vsdx::{Kind, check_extension};
use serde_json::Value;

use super::{Loaded, Options, Why, load_for_read, read_package_as_read, refused_save, save_to};
use crate::Session;
use crate::error::{Result, bad, cannot_open, failed};
use crate::file::{FileStamp, OpenFile, resolved_link};
use crate::nativefile::{self, NativeState};
use crate::session::State;

/// The most reader warnings one read keeps to say.
const WARNINGS_KEPT: usize = 20;

/// What a stencil is saved as, for the words of a refusal.
const STENCIL_TYPES: &str = ".diacraft-stencil, .vssx or .vssm";

/// A stencil file read as a document the session can hold beside its drawing.
pub(in crate::cmd) struct AsDocument {
    /// The state of the document: the model, no history, and the file it was read from.
    pub state: State,
    /// How the file looked when it was read.
    pub stamp: FileStamp,
    /// What the reader said of the file, in words, the first few.
    pub warnings: Vec<String>,
}

/// Reads the stencil file at `path` as a document.
///
/// # Errors
/// In words that hold no text of the file: it cannot be read, is no stencil (a drawing or a template), is damaged or is past a limit of the reader.
pub(in crate::cmd) fn read_as_document(s: &Session, cmd: &str, path: &Path) -> Result<AsDocument> {
    let loaded = load_for_read(s, cmd, path, crate::memory::reserve_read_brief)?;
    if diacraft_native::sniff(&loaded.bytes).is_some() { read_native(s, cmd, path, loaded) } else { read_vsdx(s, cmd, path, loaded) }
}

fn read_native(s: &Session, cmd: &str, path: &Path, loaded: Loaded) -> Result<AsDocument> {
    let held = nativefile::open::held_by(s, &loaded.room);
    let read = nativefile::read_native(&loaded.bytes, &nativefile::open::limits_of(&loaded.room))
        .map_err(|e| cannot_open(cmd, nativefile::open::problem(&e, &held), nativefile::open::refused(&e, &held, loaded.room.beside_reads())))?;
    let nativefile::Read { doc, opened, warnings: said, model_bytes } = read;
    let kind = opened.kind;
    if kind != NativeKind::Stencil {
        return Err(failed(
            cmd,
            format!("this is a DiaCraft {}, not a stencil: open it with file.open, or choose a .diacraft-stencil, .vssx or .vssm file", kind.word()),
        ));
    }
    let mut warnings: Vec<String> = said.into_iter().take(WARNINGS_KEPT).collect();
    if let Some(why) = path.extension().and_then(|e| e.to_str()).and_then(|extension| nativefile::extension_note(kind, extension)) {
        warnings.insert(0, why);
    }
    let stamp = loaded.stamp;
    let source = OpenFile::new(path, loaded.bytes)
        .with_stamp(Some(stamp))
        .with_target(resolved_link(path))
        .with_content_stamp(opened.state.content_stamp)
        .with_model_bytes(model_bytes)
        .with_native(NativeState::new(kind, opened.decoded, opened.room));
    Ok(AsDocument { state: State::read_from(Arc::new(doc), source), stamp, warnings })
}

fn read_vsdx(s: &Session, cmd: &str, path: &Path, loaded: Loaded) -> Result<AsDocument> {
    let extension = path.extension().and_then(|e| e.to_str());
    let (doc, report, _) = read_package_as_read(s, cmd, &loaded.bytes, &loaded.room, extension)?;
    match report.variant {
        Some(variant) if variant.kind == Kind::Stencil => {}
        Some(variant) => {
            return Err(failed(
                cmd,
                format!(
                    "this is a {}, not a stencil: open it with file.open, or choose a .diacraft-stencil, .vssx or .vssm file",
                    variant.kind_word_macros()
                ),
            ));
        }
        None => return Err(failed(cmd, "this is not a stencil: choose a .diacraft-stencil, .vssx or .vssm file")),
    }
    let mut warnings: Vec<String> = report.warnings.iter().take(WARNINGS_KEPT).cloned().collect();
    if let Some(why) = extension.and_then(|extension| check_extension(report.variant, extension)) {
        warnings.insert(0, why);
        warnings.truncate(WARNINGS_KEPT);
    }
    let stamp = loaded.stamp;
    let source = OpenFile::new(path, loaded.bytes)
        .with_stamp(Some(stamp))
        .with_target(resolved_link(path))
        .with_extension(report.variant.map(|v| v.extension()))
        .with_pending_content_stamp()
        .with_model_bytes(report.stats.memory_bytes);
    Ok(AsDocument { state: State::read_from(Arc::new(doc), source), stamp, warnings })
}

/// Saves the active document, a stencil, to the file it stands on → the answer of a save: `{bytes, variant, dirty, parts, warnings, warning_count, ..}`.
///
/// # Errors
/// In words: the stencil has no file yet, the file changed on the disk (unless `force`), or the file cannot be written.
pub(in crate::cmd) fn save_active(s: &mut Session, cmd: &str, force: bool) -> Result<Value> {
    let path = s.path().map(Path::to_path_buf).ok_or_else(|| failed(cmd, "this stencil has no file yet: use stencil.save_as to give it one"))?;
    save_to(s, cmd, &path, false, force, Options::default())
}

/// Saves the active document, a stencil, to `path`, which becomes its file; the type is the file name's, one of [`STENCIL_TYPES`].
///
/// # Errors
/// In words: the name is no stencil type, the file cannot be written, or the stencil is the file of another that is open.
pub(in crate::cmd) fn save_active_as(s: &mut Session, cmd: &str, path: &Path, force: bool) -> Result<Value> {
    check_stencil_type(cmd, path)?;
    save_to(s, cmd, path, true, force, Options::default())
}

/// Whether the name of `path` is one of a stencil's types, or the words that say what a stencil is saved as: `.diacraft-stencil`, `.vssx` and `.vssm`. An OpenDocument name and a
/// draw.io name are refused in the words a save of a stencil gives them.
///
/// # Errors
/// The words, as a bad parameter of `cmd`.
pub(in crate::cmd) fn check_stencil_type(cmd: &str, path: &Path) -> Result<()> {
    let name = path.file_name().map(|n| n.to_string_lossy().to_lowercase()).unwrap_or_default();
    let ends = |tail: &str| name.ends_with(tail);
    if ends(".diacraft-stencil") || ends(".vssx") || ends(".vssm") {
        Ok(())
    } else if ends(".odg") || ends(".otg") || ends(".fodg") {
        Err(refused_save(cmd, Why::StencilToOdg, true))
    } else if ends(".drawio") || ends(".dio") || ends(".drawio.svg") || ends(".drawio.png") {
        Err(refused_save(cmd, Why::StencilToDrawio, true))
    } else {
        Err(bad(cmd, format!("a stencil is saved as {STENCIL_TYPES}: the file name must end in one of them")))
    }
}
