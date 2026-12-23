//! The reads of the Data Selector. The file is read beside the window's thread (`reads.rs`): the dialog says that it reads, Next, Finish and OK of a box wait for the answer, and Cancel lets
//! go of the read. **A later choice takes the place of the read before it**, whose answer is never shown. What the file said is kept for each way it was read while the file stays as it was.

use std::sync::Arc;

use diacraft_engine::{FilesRead, Result};
use egui::{Label, RichText, Ui};
use serde_json::{Map, Value, json};

use super::boxed::Boxed;
use super::page::Page;
use super::{ALL_ROWS, GRID_COLUMNS, GRID_ROWS, Picks, RangeBox, Selector, cut, range_text, said_of_import};
use crate::app::DiacraftApp;
use crate::features::data::file::{self as data_file, Preview, Seen};
use crate::features::data::reads::DataRead;
use crate::window::theme::{self, Tokens, size};

/// What the answer of a read is for.
pub(super) enum Then {
    /// Next on the file page: the page of its table.
    Table,
    /// The table on view, read as it is chosen now.
    Again,
    /// Next on the page of the columns and rows: the key page, with the key the engine suggests for those kept.
    Key,
    /// Select Rows opens over the page.
    Rows,
    /// Select Custom Range opens over the page, on the worksheet of this name.
    Range(String),
    /// OK of Select Custom Range: this range becomes the table.
    TakeRange(String),
    /// Finish of Change Data Source: the file can be read, and the choice goes to Configure Refresh.
    Source,
}

/// A read whose answer has not come: what `data.preview` or `data.import` is given, and the read.
pub(super) struct Reading {
    params: Value,
    read: DataRead,
}

impl Selector {
    /// Whether the dialog waits for the file.
    pub(super) fn reading(&self) -> bool {
        self.asked.is_some() || self.importing.is_some()
    }

    /// Whether Finish was chosen and waits for the file: nothing can be chosen meanwhile, except Cancel.
    pub(crate) fn finishing(&self) -> bool {
        self.importing.is_some() || matches!(self.asked, Some((_, Then::Source)))
    }

    /// Whether the table on view is being read another way.
    pub(super) fn reading_again(&self) -> bool {
        matches!(self.asked, Some((_, Then::Again)))
    }

    /// Lets go of a read whose answer would open or change what is on the screen.
    pub(super) fn stop_reading(&mut self) {
        self.asked = None;
        self.importing = None;
    }

    /// Asks the file what it says to `params`, for `then`. → whether the Data Selector is done, which it is when the answer is there already and ends it.
    fn ask(&mut self, app: &mut DiacraftApp, params: Map<String, Value>, then: Then) -> bool {
        self.stop_reading();
        self.message = None;
        let params = Value::Object(params);
        let path = self.path().to_owned();
        if let Some(answer) = self.kept.of(&params, &path) {
            return self.answered(app, then, answer);
        }
        match app.read_for_command("data.preview", &params) {
            Ok(Some(read)) => {
                self.asked = Some((Reading { params, read }, then));
                self.take_answer(app)
            }
            // `data.preview` always reads its file.
            Ok(None) => false,
            Err(error) => {
                self.message = Some(data_file::words(&error));
                false
            }
        }
    }

    /// Takes the answer of the read the dialog waits for, once it has come. → whether the Data Selector is done.
    pub(super) fn take_answer(&mut self, app: &mut DiacraftApp) -> bool {
        // The range was typed or dragged anew since OK: the answer would be of the one before.
        if let (Some((_, Then::TakeRange(asked))), Some(Boxed::Range(range))) = (&self.asked, &self.boxed)
            && range.text.trim() != asked
        {
            self.stop_reading();
        }
        if let Some(read) = self.importing.as_ref().and_then(|reading| reading.read.take()) {
            let Some(Reading { params, .. }) = self.importing.take() else { return false };
            return self.imported(app, &params, read);
        }
        let Some(read) = self.asked.as_ref().and_then(|(reading, _)| reading.read.take()) else { return false };
        let Some((Reading { params, .. }, then)) = self.asked.take() else { return false };
        match data_file::preview(app, &params, read) {
            Ok((answer, stamp)) => {
                let answer = Arc::new(answer);
                if let Some(stamp) = stamp {
                    self.kept.keep(params, &answer, stamp);
                }
                self.answered(app, then, answer)
            }
            Err(words) => {
                self.message = Some(words);
                // The key page is of the person's own choices: it opens without a suggestion.
                if matches!(then, Then::Key) {
                    self.page = Page::Key;
                }
                false
            }
        }
    }

    /// What the file said, put to its use. → whether the Data Selector is done.
    fn answered(&mut self, app: &mut DiacraftApp, then: Then, answer: Arc<Preview>) -> bool {
        match then {
            Then::Table => {
                // A file the reader refuses whole stays on the page; one it lists tables of goes on, where another table can be chosen.
                let whole = answer.refusal.is_some() && answer.choices.is_empty();
                self.show_table(answer);
                if !whole {
                    self.page = Page::Table;
                }
            }
            Then::Again => self.show_table(answer),
            Then::Key => {
                self.suggested.clone_from(&answer.key);
                self.page = Page::Key;
            }
            Then::Rows => {
                let ticked = (0..answer.row_count).map(|i| !self.picks.skipped_rows.contains(&i)).collect();
                let listed = answer.rows.iter().enumerate().map(|(i, row)| format!("{}.  {}", i.saturating_add(1), cut(&row.join(", ")))).collect();
                self.boxed = Some(Boxed::Rows { ticked, listed });
            }
            Then::Range(sheet) => {
                self.boxed = Some(Boxed::Range(RangeBox { text: String::new(), sheet, cells: answer.rows.clone(), anchor: (0, 0) }));
            }
            Then::TakeRange(text) => {
                self.message.clone_from(&answer.refusal);
                if answer.refusal.is_none() {
                    self.options.selection = answer.selection.clone().or(Some(text));
                    self.options.named_range = false;
                    self.preview = Some(answer);
                    self.picks = Picks::default();
                    self.boxed = None;
                }
            }
            Then::Source => {
                self.show_table(answer);
                return self.table_read() && self.give_source(app);
            }
        }
        false
    }

    fn show_table(&mut self, answer: Arc<Preview>) {
        self.message.clone_from(&answer.refusal);
        self.preview = Some(answer);
    }

    /// The table is read another way: what was left out and the key were of the table as it was read before.
    pub(super) fn reread(&mut self, app: &mut DiacraftApp) {
        self.picks = Picks::default();
        self.ask(app, self.file_params(), Then::Again);
    }

    pub(super) fn next(&mut self, app: &mut DiacraftApp) {
        match self.page {
            Page::Source => self.page = Page::File,
            Page::File => {
                self.ask(app, self.file_params(), Then::Table);
            }
            Page::Table => {
                self.message = None;
                self.page = Page::Choose;
            }
            Page::Choose => {
                self.ask(app, self.kept_params(), Then::Key);
            }
            Page::Key => {}
        }
    }

    pub(super) fn open_rows(&mut self, app: &mut DiacraftApp) {
        let mut params = self.file_params();
        params.insert("count".to_owned(), json!(ALL_ROWS));
        self.ask(app, params, Then::Rows);
    }

    pub(super) fn open_range(&mut self, app: &mut DiacraftApp) {
        let Some(sheet) = self.sheet_now() else { return };
        let mut params = self.file_params();
        params.insert("selection".to_owned(), json!(range_text(&sheet, (0, 0), (GRID_ROWS - 1, GRID_COLUMNS - 1))));
        params.remove("named_range");
        params.insert("headers".to_owned(), json!(false));
        params.insert("count".to_owned(), json!(GRID_ROWS));
        self.ask(app, params, Then::Range(sheet));
    }

    /// The range typed or dragged becomes the table, when the workbook has it. The box stays until the file says so.
    pub(super) fn take_range(&mut self, app: &mut DiacraftApp, range: RangeBox) {
        let text = range.text.trim().to_owned();
        self.boxed = Some(Boxed::Range(range));
        if text.is_empty() {
            self.message = Some("Drag over the cells, or type a range such as A1:D20.".to_owned());
            return;
        }
        let mut params = self.file_params();
        params.insert("selection".to_owned(), json!(text));
        params.remove("named_range");
        self.ask(app, params, Then::TakeRange(text));
    }

    /// Finish: one `data.import`, once its file is read. → whether the Data Selector is done.
    pub(super) fn finish(&mut self, app: &mut DiacraftApp) -> bool {
        if self.changing {
            return self.ask(app, self.file_params(), Then::Source);
        }
        let read = self.import_params().and_then(|params| match app.read_for_command("data.import", &params) {
            Ok(read) => Ok((params, read)),
            Err(error) => Err(data_file::words(&error)),
        });
        self.stop_reading();
        match read {
            Ok((params, read)) => {
                self.message = None;
                self.importing = read.map(|read| Reading { params, read });
                self.take_answer(app)
            }
            Err(words) => {
                self.message = Some(words);
                false
            }
        }
    }

    /// The file of the import was read: its rows come into the drawing. → whether the Data Selector is done.
    fn imported(&mut self, app: &mut DiacraftApp, params: &Value, read: Result<FilesRead>) -> bool {
        match read.and_then(|read| app.execute_read("data.import", params, read)) {
            Ok(answer) => {
                app.imported_data_file(&self.file);
                app.set_notice(&said_of_import(&answer, self.path()));
                app.show_external_data();
                true
            }
            Err(error) => {
                self.message = Some(data_file::words(&error));
                false
            }
        }
    }

    /// The file chosen for Change Data Source can be read: the choice goes to Configure Refresh, which sends it with its OK. → that the Data Selector is done.
    fn give_source(&mut self, app: &mut DiacraftApp) -> bool {
        let selection = self.preview.as_ref().and_then(|p| p.selection.clone());
        let source = Value::Object(self.file_params());
        let path = self.path().to_owned();
        app.imported_data_file(&self.file);
        // The browser's file goes with the choice: it is let go of when Configure Refresh is done with it.
        let held = self.file.take_held();
        app.chose_new_source(source, &path, selection.as_deref(), held);
        true
    }

    /// The line under a page: that the file is being read, else what the dialog has to say.
    pub(super) fn line_under_the_page(&self, ui: &mut Ui, t: &Tokens, seen: &mut Seen) {
        let (name, words, colour) = match &self.message {
            _ if self.reading() => ("data.selector.reading", data_file::reading_words(self.path()), t.text_dim),
            Some(message) => ("data.selector.message", message.clone(), t.notice_text),
            None => return,
        };
        ui.add_space(4.0);
        let said = ui.add(Label::new(RichText::new(words).font(theme::font(size::LABEL)).color(colour)).wrap());
        seen.push((name.to_owned(), said.rect, true));
    }
}
