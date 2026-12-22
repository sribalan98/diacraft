//! **The words of the follow rules** (the design's "Notices from a rule"): after an edit the rules of the garden and of the panel may have something to say (a breaker went to
//! the nearest free space, a block no longer fits its bed), and the command's answer lists it in `follow_notes`. The window shows those words as its notice, in the status bar. A
//! program that runs the command gets the words in the answer and no dialog.
//!
//! The words are the engine's, and nothing here chooses or changes them. Only their number is held: the status bar's notice is one line cut at its length, so the first few are
//! written out and the rest are counted, and the count is never the part that is cut.

use serde_json::Value;

use crate::app::DiacraftApp;

/// The most words one notice writes out.
const MAX_SHOWN: usize = 4;

/// The most characters of the words written out together, which leaves the notice its room for the count after them (`notice.rs` cuts a notice at 399 characters).
const MAX_CHARS: usize = 360;

impl DiacraftApp {
    /// Takes what the rules said in the answer of a command that ran into the notice, and keeps it until the outermost command ends: a window command that wraps an engine one takes the
    /// notice away when it succeeds (`notice.rs`), and the rules' words must outlast it.
    pub(crate) fn note_follow(&mut self, answer: &Value) {
        if let Some(said) = words(answer) {
            self.set_notice(&said);
            self.ui.follow_note = Some(said);
        }
    }
}

/// The notice for the `follow_notes` of `answer`, or `None` where it says nothing.
pub(crate) fn words(answer: &Value) -> Option<String> {
    let notes: Vec<&str> =
        answer.get("follow_notes").and_then(Value::as_array)?.iter().filter_map(Value::as_str).filter(|note| !note.is_empty()).collect();
    if notes.is_empty() {
        return None;
    }
    let (mut out, mut left, mut written) = (String::new(), MAX_CHARS, 0_usize);
    for note in notes.iter().take(MAX_SHOWN) {
        let space = usize::from(!out.is_empty());
        let length = note.chars().count();
        // The first is written whole or cut, a later one only whole.
        if written > 0 && length.saturating_add(space) > left {
            break;
        }
        if space > 0 {
            out.push(' ');
        }
        if length > left {
            out.extend(note.chars().take(left.saturating_sub(1)));
            out.push('\u{2026}');
            left = 0;
        } else {
            out.push_str(note);
            left = left.saturating_sub(length.saturating_add(space));
        }
        written = written.saturating_add(1);
    }
    let unlisted = answer.get("follow_notes_unlisted").and_then(Value::as_u64).unwrap_or(0);
    let more = u64::try_from(notes.len().saturating_sub(written)).unwrap_or(u64::MAX).saturating_add(unlisted);
    if more > 0 {
        out.push_str(&format!(" (and {more} more)"));
    }
    Some(out)
}

#[cfg(test)]
#[path = "../../../../unit-tests/crates/ui-egui/src/window/follow_notice/tests.rs"]
mod tests;
