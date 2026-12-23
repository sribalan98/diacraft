//! The step while it is open.

use std::path::PathBuf;

use egui::Context;
use serde_json::{Value, json};

use super::Choices;
use crate::features::data::file::chooser_closed;
use crate::files::chooser::{self, Answer, Chooser};

pub(crate) struct RunStep {
    pub(crate) csv: bool,
    pub(crate) path: String,
    pub(crate) separator: &'static str,
    pub(crate) all_pages: bool,
    pub(crate) message: Option<String>,
    /// The path came from the system's Save dialog with its `.csv`, so the dialog asked about replacing the very file that OK writes.
    pub(super) browsed: bool,
    /// A typed file that is already there, which the next OK replaces.
    pub(super) replace: Option<String>,
    /// The place in the engine's memory a host's own dialog named (the browser), for the name in the box.
    pub(super) hosted: Option<PathBuf>,
    /// The Save dialog that is running is a host's: its answer is a place in the engine's memory.
    pub(super) host_pick: bool,
    /// The Save dialog, running on its thread.
    pub(super) pick: Option<Chooser>,
}

impl RunStep {
    pub(crate) fn new(choices: &Choices, path: String) -> RunStep {
        RunStep {
            csv: choices.csv,
            path,
            separator: choices.separator,
            all_pages: choices.all_pages,
            message: None,
            browsed: false,
            replace: None,
            hosted: None,
            host_pick: false,
            pick: None,
        }
    }

    /// What the window state says of the step: `{format, path, separator, pages, message}`.
    pub(crate) fn state(&self) -> Value {
        json!({
            "format": if self.csv { "csv" } else { "table" },
            "path": self.path,
            "separator": self.separator,
            "pages": if self.all_pages { "all" } else { "this" },
            "message": self.message,
        })
    }

    /// The Save dialog's answer, when it comes.
    pub(crate) fn take_pick(&mut self, ctx: &Context) {
        let Some(answer) = chooser::answered(&mut self.pick, ctx) else { return };
        match answer {
            Answer::Chosen(path) => {
                // A name without `.csv` gets it at OK, and that is not the name the dialog asked about.
                let asked_about = path.extension().is_some_and(|e| e.eq_ignore_ascii_case("csv"));
                // A host's own dialog named a file in the engine's memory: the box shows its name alone.
                let name = path.file_name().filter(|_| self.host_pick);
                // A name that is not text is refused: the nearest text would name another file.
                let Some(text) = name.unwrap_or(path.as_os_str()).to_str().map(str::to_owned) else {
                    self.message = Some("The name of the chosen file is not text DiaCraft can use.".to_owned());
                    return;
                };
                self.hosted = name.is_some().then_some(path);
                self.path = text;
                self.browsed = asked_about;
                self.replace = None;
                self.message = None;
            }
            Answer::Failed => self.message = Some(chooser_closed().to_owned()),
            Answer::Nothing => {}
        }
    }

    /// The box was edited: what was chosen with Browse no longer stands.
    pub(super) fn edited(&mut self) {
        self.browsed = false;
        self.replace = None;
        self.hosted = None;
        self.message = None;
    }
}

#[cfg(test)]
#[path = "../../../../../unit-tests/crates/ui-egui/src/dialogs/reports_run/run_step/tests.rs"]
mod tests;
