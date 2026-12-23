//! The data sets the clock found due, refreshed one after another: the next file is read when the rows of the one before are in the drawing, each in an undo step of its own.

use std::collections::VecDeque;

use serde_json::json;

use super::Asked;
use crate::app::DiacraftApp;
use crate::dialogs::shape_data::words;

/// The data sets the clock found due and that are not refreshed yet.
pub(super) struct Due {
    pub(super) sets: VecDeque<u32>,
    /// The one whose file is being read.
    pub(super) reading: Option<Asked>,
}

impl DiacraftApp {
    /// Takes what was read for the data set the clock is at, and goes on with the next, until a file has still to be read or none is left.
    pub(super) fn refresh_due_sets(&mut self) {
        while let Some(due) = self.ui.refresh.due.as_mut() {
            if let Some(asked) = due.reading.take() {
                let Some(read) = asked.read.take() else {
                    due.reading = Some(asked);
                    return;
                };
                match self.refresh_with(asked.params, read) {
                    Ok(answer) => self.refreshed(&answer, false),
                    Err(e) => self.set_notice(&words(&e)),
                }
                continue;
            }
            let Some(set) = due.sets.pop_front() else {
                self.ui.refresh.due = None;
                return;
            };
            let params = json!({"sets": [set]});
            match self.read_for_command("data.refresh", &params) {
                Ok(read) => {
                    if let Some(due) = self.ui.refresh.due.as_mut() {
                        due.reading = read.map(|read| Asked { params, read });
                    }
                }
                // The data set was removed since the clock found it due.
                Err(e) => log::debug!("the refresh by the clock left out data set {set}: {e}"),
            }
        }
    }
}
