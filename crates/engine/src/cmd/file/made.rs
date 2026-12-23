//! **A save made in memory and not yet written**: the bytes of the file, what the save will answer, and what the session is told once the file is on the disk.

use std::path::Path;
use std::sync::Arc;

use serde_json::{Value, json};

use crate::Session;
use crate::error::{Result, failed};
use crate::file::{FileFormat, OpenFile, write_target};
use crate::session::{Recorded, Restamp};

use super::{Settle, WARNINGS_SHOWN, Writer, stamp_of_target};

/// **A save made in memory and not yet written**: the bytes of the file, what the save will answer, and what the session is told once the file is on the disk.
///
/// A save is two halves. **Making** ([`make_save`](crate::cmd::file::make_save)) is everything up to the disk: the target judged, the drawing given to the writer, the file written in memory and read back, and the check and `carried`
/// made of what was read back. It reads the session and **changes nothing in it** (it is given `&Session`), so a caller that stops there has written no file and changed no state: the drawing, its
/// history, the working file, the dirty flag, the identifier ledger and every baseline are as they were. (The one thing it may fill is a cache that the next save fills the same way: the pending
/// content stamp, worked out when a model writer asks whether the drawing is as it was read.) **Committing** ([`Made::commit`]) is the disk write through the crash-safe replacement and then the
/// session told the drawing is saved: the working file, the dirty flag, the adoption of the model the file reads as, the ledger and the baselines.
pub(crate) struct Made {
    writer: Writer,
    pub(super) format: FileFormat,
    /// What the save answers: `{bytes, variant, dirty: false, carried, checked, warnings, warning_count, ..}`, as its command gives it.
    result: Value,
    pub(super) bytes: Vec<u8>,
    /// The path the caller named, which becomes the drawing's own, and the file that is written (the file a link led to).
    pub(super) path: std::path::PathBuf,
    pub(super) target: std::path::PathBuf,
    settle: Settle,
    /// What the drawing records once the file is on the disk ([`save_time`](crate::cmd::file::save_time)).
    recorded: Recorded,
}

impl Made {
    pub(super) fn new(
        writer: Writer,
        format: FileFormat,
        result: Value,
        bytes: Vec<u8>,
        path: &Path,
        target: std::path::PathBuf,
        settle: Settle,
    ) -> Made {
        crate::file::note_save_made();
        Made { writer, format, result, bytes, path: path.to_path_buf(), target, settle, recorded: Recorded::default() }
    }

    /// The save records `at` as the drawing's modified time, and takes the content stamp again as `restamp` says.
    pub(super) fn records(mut self, at: Option<Arc<str>>, restamp: Option<Restamp>) -> Made {
        self.recorded = Recorded { at, restamp };
        self
    }

    /// Puts `words` before the warnings of the answer, which shows no more of them than it did.
    pub(super) fn say_first(&mut self, words: &str) {
        if let Some(warnings) = self.result.get_mut("warnings").and_then(Value::as_array_mut) {
            warnings.insert(0, Value::from(words));
            warnings.truncate(WARNINGS_SHOWN);
        }
        let count = self.result.get("warning_count").and_then(Value::as_u64).unwrap_or(0);
        self.result["warning_count"] = Value::from(count.saturating_add(1));
    }

    /// **What `file.check_compatibility` answers** (plan PL8): `{writer, format, variant, carried, checked, bytes}`, the fields of the save's own result that a person is asked about, and the writer that made the file.
    pub(crate) fn answer(&self) -> Value {
        let field = |name: &str| self.result.get(name).cloned().unwrap_or(Value::Null);
        json!({
            "writer": self.writer.word(),
            "format": self.format.word(),
            "variant": field("variant"),
            "carried": field("carried"),
            "checked": field("checked"),
            "bytes": field("bytes"),
        })
    }

    /// Writes the file (to a temporary file beside the target, renamed over it, so a disk that cannot be written leaves the old file as it was) and only then tells the session the drawing is saved.
    /// → the save's result.
    pub(super) fn commit(self, s: &mut Session, cmd: &str) -> Result<Value> {
        let Made { format, result, bytes, path, target, settle, recorded, .. } = self;
        write_file(s, &target, &bytes).map_err(|e| failed(cmd, e))?;
        // The file as it is now, and where the path led: the next save compares with this, and writes there.
        let stamp = stamp_of_target(s, &target);
        let led_to = (target != path).then_some(target);
        // **No byte of a draw.io file or of a scene is kept**: every save writes it whole from the model, so nothing is spliced into it.
        let kept = if matches!(format, FileFormat::Drawio | FileFormat::Excalidraw) { Vec::new() } else { bytes };
        s.record_save(recorded);
        settle(s, OpenFile::new(&path, kept).with_stamp(stamp).with_target(led_to));
        Ok(result)
    }
}

/// Writes the file a save made: through the session's store for a file of My Shapes, else to the disk as [`write_target`] does. → the words of a refusal.
fn write_file(s: &Session, target: &Path, bytes: &[u8]) -> std::result::Result<(), String> {
    match super::super::my_shapes::place::name_of(target) {
        Some(name) => {
            super::super::my_shapes::place::permit(s, Some(&name), crate::file_access::Access::Write)
                .map_err(|e| format!("the stencil could not be saved: {e}"))?;
            s.my_shapes_store().write(&name, bytes).map_err(|e| format!("the stencil could not be saved: {e}"))
        }
        None => write_target(target, bytes).map_err(|e| format!("the drawing could not be saved: {e}")),
    }
}
