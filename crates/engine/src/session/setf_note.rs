//! What an edit says of the `SETF` calls it dropped (the effects past the cap "are dropped with a note").
//!
//! `calc` makes the writes a `SETF` asks for within a loop budget (`diacraft_calc::rules::MAX_SETF_WRITES` writes, `MAX_SETF_ROUNDS` rounds, `MAX_SETF_QUEUED` calls to a
//! working-out) and **counts** the calls past it in the report of each commit (`CommitReport::setf_dropped`). The commits of an edit are made deep inside its command, where the
//! command's answer is not in reach, so the count is kept for the edit as the connectors an edit left are (`draw::EditRoutes`): [`EditSetf`] is held by `Session::edit_step` for
//! as long as the edit runs, every commit the commands make through `calc_index::commit_changed` adds its report's count ([`note`]), and the session takes the total when the edit
//! is made and puts it in the command's answer (`setf_dropped`, and [`dropped_words`] among its `notes`), from where the window shows the same words in its status bar.

use std::cell::Cell;

use diacraft_calc::CommitReport;
use diacraft_calc::rules::{MAX_SETF_ROUNDS, MAX_SETF_WRITES};

thread_local! {
    /// The calls the commits of the edit that is running on this thread have dropped, while an edit is running.
    static DROPPED: Cell<Option<u64>> = const { Cell::new(None) };
}

/// For as long as it lives, the commits made on this thread add the `SETF` calls they drop to one count, the edit's. An edit that runs inside another (a command that
/// runs a command) adds to the outer one's count, and only the outer one takes it.
pub(crate) struct EditSetf {
    entered: bool,
}

impl EditSetf {
    pub(crate) fn enter() -> EditSetf {
        let entered = DROPPED.with(|dropped| {
            if dropped.get().is_some() {
                return false;
            }
            dropped.set(Some(0));
            true
        });
        EditSetf { entered }
    }

    /// The calls dropped since the edit began or since the last take: taken, so that each is said once. An edit that is inside another takes none.
    pub(crate) fn take(&self) -> u64 {
        if !self.entered {
            return 0;
        }
        DROPPED.with(|dropped| dropped.replace(Some(0)).unwrap_or(0))
    }
}

impl Drop for EditSetf {
    fn drop(&mut self) {
        if self.entered {
            DROPPED.with(|dropped| dropped.set(None));
        }
    }
}

/// Adds the `SETF` calls a commit dropped to the count of the edit that is running on this thread, if one is: a commit made outside an edit has no answer to say them in.
pub(crate) fn note(report: &CommitReport) {
    note_dropped(report.setf_dropped);
}

/// [`note`] for `calls` calls that no commit counted: those of a menu item's own formula (`draw/behavior/actions/set_cells.rs`).
pub(crate) fn note_dropped(calls: u64) {
    if calls == 0 {
        return;
    }
    DROPPED.with(|dropped| {
        if let Some(so_far) = dropped.get() {
            dropped.set(Some(so_far.saturating_add(calls)));
        }
    });
}

/// The words an edit says of `dropped` `SETF` calls it did not make: how many, and the caps they were past (the window shows these words in its status bar).
#[must_use]
pub fn dropped_words(dropped: u64) -> String {
    let calls = if dropped == 1 { "1 SETF call was".to_owned() } else { format!("{dropped} SETF calls were") };
    format!(
        "{calls} dropped: one edit makes at most {MAX_SETF_WRITES} SETF writes and {MAX_SETF_ROUNDS} rounds of them, so a SETF that sets itself off again stops there"
    )
}

#[cfg(test)]
#[path = "../../../../unit-tests/crates/engine/src/session/setf_note/tests.rs"]
mod tests;
