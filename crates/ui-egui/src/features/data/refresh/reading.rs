//! The files of a refresh the person asked for, read beside the window's thread (`reads.rs`). The Refresh Data box says of each data set that its file is being read, Stop lets go of the
//! read, and the drawing changes when every file has been read, in one undo step.

use std::path::Path;
use std::sync::Arc;

use base64::Engine as _;
use diacraft_engine::{FilesRead, Result};
use serde_json::{Value, json};

use super::refresh_state::sets_of;
use super::{Asked, CANCELED, READING, Run, UNABLE, Web};
use crate::app::DiacraftApp;
use crate::dialogs::shape_data::words;
use crate::host::file_host::FileHost;

/// What the status bar says while the files are read.
const READING_FILES: &str = "Reading the data files...";

impl DiacraftApp {
    /// Whether the files of a refresh the person asked for are being read.
    pub(crate) fn refreshing_now(&self) -> bool {
        self.ui.refresh.asked().is_some()
    }

    /// Whether a question, the box of a data set that could not be read, Configure Refresh or a wizard stands over the Refresh Data box.
    pub(super) fn refresh_box_covered(&self) -> bool {
        self.ui.refresh.card_up()
            || self.ui.refresh.configure.is_open()
            || self.ui.data.is_open()
            || self.ui.link_data.is_open()
            || self.ui.refresh.conflicts.is_open()
    }

    /// What `data.refresh` is given for `run`, whose questions are answered: the data sets the person did not decline, all in one call and one undo step. `None` when none is left.
    fn refresh_call(&mut self, run: &Run) -> Option<Value> {
        for set in &run.declined {
            self.ui.refresh.progress.insert(*set, CANCELED);
        }
        let ids: Vec<u32> = run.sets.iter().copied().filter(|id| !run.declined.contains(id)).collect();
        if ids.is_empty() {
            return None;
        }
        let mut params = json!({"sets": ids});
        // A yes holds for the file it was asked about: a data set whose file is not that one now is not trusted.
        let current = self.refresh_status().0;
        let holds = |(set, path): &&(u32, String)| current.iter().any(|s| s.set == *set && s.path.as_deref() == Some(path.as_str()));
        let trusted: Vec<u32> = run.yes.iter().filter(holds).map(|(set, _)| *set).collect();
        if !trusted.is_empty() {
            params["trust"] = json!(trusted);
        }
        Some(params)
    }

    /// The refresh itself, for a command that answers with what it did: the files are read here.
    pub(super) fn finish_refresh(&mut self) -> Result<Value> {
        let nothing = json!({"changed": false, "results": []});
        let Some(run) = self.ui.refresh.run.take() else { return Ok(nothing) };
        let Some(mut params) = self.refresh_call(&run) else { return Ok(nothing) };
        self.add_autolink(&mut params);
        let answer = run.scope.run_beneath(|| self.execute("data.refresh", &params))?;
        self.refreshed(&answer, true);
        Ok(answer)
    }

    /// Has the files of the refresh read, once every question is answered. A yes a program gave is under its roots, whoever answered the question.
    pub(super) fn read_refresh(&mut self) {
        let Some(mut run) = self.ui.refresh.run.take() else { return };
        let Some(params) = self.refresh_call(&run) else { return };
        match run.scope.clone().run_beneath(|| self.read_for_command("data.refresh", &params)) {
            Ok(Some(read)) => {
                self.ui.refresh.progress.extend(sets_of(&params).into_iter().map(|set| (set, READING)));
                self.set_work_notice(READING_FILES);
                run.reading = Some(Asked { params, read });
                self.ui.refresh.run = Some(run);
                self.take_refresh();
            }
            // `data.refresh` always reads.
            Ok(None) => {}
            Err(e) => self.set_notice(&words(&e)),
        }
    }

    /// Puts the rows that were read in the drawing. They wait while a text is being edited, and while a dialog is up that is not the Refresh Data box itself: it may name a row or a shape that
    /// the refresh changes.
    pub(super) fn take_refresh(&mut self) {
        let covered = if self.ui.refresh.dialog.is_some() { self.refresh_box_covered() } else { self.is_modal_open() };
        if covered || self.ui.edit.editing_text() {
            return;
        }
        let Some(read) = self.ui.refresh.run.as_ref().and_then(|run| run.reading.as_ref()).and_then(|asked| asked.read.take()) else { return };
        let Some(Run { scope, reading: Some(asked), .. }) = self.ui.refresh.run.take() else { return };
        let sets = sets_of(&asked.params);
        match scope.run_beneath(|| self.refresh_with(asked.params, read)) {
            Ok(answer) => self.refreshed(&answer, true),
            Err(e) => self.refresh_refused(&sets, &words(&e)),
        }
    }

    /// Runs `data.refresh` with what was read for it, on the page on view.
    pub(super) fn refresh_with(&mut self, mut params: Value, read: Result<FilesRead>) -> Result<Value> {
        self.add_autolink(&mut params);
        self.execute_read("data.refresh", &params, read?)
    }

    fn refresh_refused(&mut self, sets: &[u32], why: &str) {
        self.ui.refresh.progress.extend(sets.iter().map(|set| (*set, UNABLE)));
        self.set_notice(why);
    }

    /// Stop: lets go of the files being read. Nothing has changed, and the box says Canceled of every data set that was not refreshed.
    pub(super) fn stop_refresh(&mut self) {
        let mut stopped = Vec::new();
        if let Some(asked) = self.ui.refresh.run.take_if(|run| run.reading.is_some()).and_then(|run| run.reading) {
            stopped.extend(sets_of(&asked.params));
        }
        if let Some(web) = self.ui.refresh.web.take_if(|web| web.reading.is_some()) {
            stopped.extend(web.reading.map(|(set, _)| set));
            stopped.extend(web.queue);
        }
        self.ui.refresh.progress.extend(stopped.into_iter().map(|set| (set, CANCELED)));
    }

    /// Has the file read that the browser put at `path` in the engine's memory for the data set `set`, and lets go of it there. `None` when it cannot be read, which is said.
    pub(super) fn read_chosen(&mut self, set: u32, path: &Path, host: &Arc<dyn FileHost>) -> Option<Asked> {
        let bytes = diacraft_engine::memfs::take(path);
        host.release(path);
        let Some(bytes) = bytes else {
            self.refresh_refused(&[set], "The file the browser chose could not be read.");
            return None;
        };
        let params = json!({"sets": [set], "bytes": base64::engine::general_purpose::STANDARD.encode(bytes)});
        match self.read_for_command("data.refresh", &params) {
            Ok(read) => {
                self.ui.refresh.progress.insert(set, READING);
                self.set_work_notice(READING_FILES);
                read.map(|read| Asked { params, read })
            }
            Err(e) => {
                self.refresh_refused(&[set], &words(&e));
                None
            }
        }
    }

    /// Puts the rows of the file the browser chose in the drawing, once they are read. → whether no file is being read any more.
    pub(super) fn take_chosen(&mut self, web: &mut Web) -> bool {
        let Some((set, asked)) = web.reading.take() else { return true };
        let Some(read) = asked.read.take() else {
            web.reading = Some((set, asked));
            return false;
        };
        match self.refresh_with(asked.params, read) {
            Ok(answer) => self.refreshed(&answer, true),
            Err(e) => self.refresh_refused(&[set], &words(&e)),
        }
        true
    }
}
