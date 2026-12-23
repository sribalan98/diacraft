//! What the Data Selector (`features/data/selector.rs`) and Quick Import (`quick_import.rs`) share: the box that holds a file's path, with the files used
//! before and Browse...; the kind of a file told by its name; `data.preview` as the window reads it; and the External Data window, which an import brings up.
//!
//! **The window opens no file.** A path typed or chosen is read by the engine's commands (`data.preview`, `data.import`), which hold it to their caps, and beside the window's thread
//! (`reads.rs`). In the browser there is no path: the page's chooser puts the file's bytes in the engine's memory under a name (`file_host.rs`), and the box lets the file go when the dialog does.

mod data_pickers;
mod data_ui;
mod file_kind;
mod held_file;
mod path_box;
mod preview;
mod recent;
mod wanted;

pub use data_pickers::DataPickers;

pub(crate) use data_ui::DataUi;
pub(crate) use file_kind::FileKind;
pub(crate) use held_file::HeldFile;
pub(crate) use path_box::{PathBox, Seen, chooser_closed};
pub(crate) use preview::{Choice, Preview};
pub(crate) use recent::{MOST_RECENT, Recent, tidy_files};
pub(crate) use wanted::Wanted;

use std::path::{Path, PathBuf};
use std::sync::Arc;

use diacraft_engine::file::FileStamp;
use diacraft_engine::{EngineError, FilesRead};
use serde_json::{Value, json};

use crate::app::DiacraftApp;
use crate::files::file_dialog::FileDialog;
use crate::host::file_host::FileHost;

/// The most characters a path box takes.
const PATH_MAX: usize = 4_096;

/// The command of the External Data window. The window task that builds it names it so.
const SHOW_EXTERNAL_DATA: &str = "window.externalData";

/// What the box says when there is no chooser to open.
const NO_CHOOSER: &str = "Browse needs a file dialog, which this build does not have: type the path of the file.";

/// A file the browser holds in memory, and the page that holds it.
type Held = (Arc<dyn FileHost>, PathBuf);

impl DiacraftApp {
    /// Gives the window the native choosers of the files a data set is read from.
    #[must_use]
    pub fn with_data_pickers(mut self, pickers: DataPickers) -> DiacraftApp {
        self.ui.data.pickers = Some(pickers);
        self
    }

    /// `window.quickImport` and `window.dataSelector`: opens the one `id` names, or closes it with `close`.
    pub(crate) fn data_import_command(&mut self, id: &str, close: bool) {
        match (id == "window.quickImport", close) {
            (true, false) => self.open_quick_import(),
            (true, true) => self.close_quick_import(),
            (false, false) => self.open_data_selector(),
            (false, true) => self.close_data_selector(),
        }
    }

    /// Opens the chooser of a file for `wanted`, which answers into `field`: the host's in the browser, else the desktop's on a thread.
    pub(crate) fn browse_data_file(&mut self, ctx: &egui::Context, field: &mut PathBox, wanted: Wanted) -> Result<(), String> {
        if field.choosing() {
            return Ok(());
        }
        if let Some(busy) = self.file_dialog_busy() {
            return Err(busy);
        }
        if self.has_file_host() {
            field.choosing = self.host_chooser(ctx, FileDialog::DataFile, wanted.want());
            return Ok(());
        }
        let Some(picker) = self.ui.data.pickers.as_ref().map(|p| p.of(wanted)) else { return Err(NO_CHOOSER.to_owned()) };
        field.choosing = Some(self.start_chooser(ctx, FileDialog::DataFile, "diacraft-data-file", move || picker())?);
        Ok(())
    }

    /// A file was imported: it is offered again, and on the desktop the list is kept with the settings, unless the browser holds the file.
    pub(crate) fn imported_data_file(&mut self, field: &PathBox) {
        if field.held.is_none() {
            self.ui.data.recent.remember(field.path.trim());
            self.keep_data_files();
        }
    }

    /// Brings up the External Data window after an import, when this build has it.
    pub(crate) fn show_external_data(&mut self) {
        if crate::commands::find_ui_command(SHOW_EXTERNAL_DATA).is_none() {
            return;
        }
        if let Err(error) = self.execute(SHOW_EXTERNAL_DATA, &json!({"shown": true})) {
            self.set_notice(&words(&error));
        }
    }
}

/// The words of a refused command as a person reads them.
pub(crate) fn words(error: &EngineError) -> String {
    match &error.clone().without_past_steps() {
        EngineError::BadParams { msg, .. } | EngineError::Failed { msg, .. } => msg.clone(),
        other => other.to_string(),
    }
}

/// Whether a command was refused as [`EngineError::Failed`] is, a recalculation past its steps among them.
pub(crate) fn is_failed(error: &EngineError) -> bool {
    matches!(error.clone().without_past_steps(), EngineError::Failed { .. })
}

/// The name of the file at `path` for a sentence.
pub(crate) fn name_of(path: &str) -> String {
    Path::new(path).file_name().map_or_else(|| "the file".to_owned(), |n| n.to_string_lossy().into_owned())
}

/// What a dialog says while it waits for the file at `path`.
pub(crate) fn reading_words(path: &str) -> String {
    format!("Reading {}...", name_of(path))
}

/// What the file said to `data.preview` with `params`, from what was read for it, and how the file looked then. An `Err` is words for the person: the file could not be read at all, or what was
/// asked is no table of it.
pub(crate) fn preview(
    app: &mut DiacraftApp,
    params: &Value,
    read: diacraft_engine::Result<FilesRead>,
) -> Result<(Preview, Option<FileStamp>), String> {
    let read = read.map_err(|e| words(&e))?;
    let stamp = read.stamp();
    let answer = app.execute_read("data.preview", params, read).map_err(|e| words(&e))?;
    let mut preview = Preview::of(&answer);
    if let Some(refusal) = preview.refusal.take() {
        let name = name_of(params["path"].as_str().unwrap_or_default());
        preview.refusal = Some(format!("{name}: {refusal}"));
    }
    Ok((preview, stamp))
}

#[cfg(test)]
#[path = "../../../../../unit-tests/crates/ui-egui/src/features/data/file/tests.rs"]
mod tests;
