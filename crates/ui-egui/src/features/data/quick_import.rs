//! Quick Import: a small box that takes a file, then a progress box of four phases. It reads the file, imports its rows and links them to the
//! shapes whose text is a value of the data in one step of Undo, **Quick Link** (`data.import` with `quick_link`, which gives the linked shapes a data graphic), brings up the External Data
//! window, and says how far it got. A file that cannot be imported says why, offers Custom Import and changes nothing. Each phase shows in a frame after the one that showed the one before.
//! The file is read once, beside the window's thread (`reads.rs`), and Cancel lets go of the read: until the rows are imported nothing has changed.

mod outcome;
mod phase;
mod stage;

use outcome::Outcome;
use phase::Phase;
use stage::Stage;

use diacraft_engine::FilesRead;
use diacraft_engine::file_access::ScopeHandle;
use egui::{Context, Id, Key, Modifiers, RichText, Ui, vec2};
use serde_json::{Value, json};

use crate::app::DiacraftApp;
use crate::features::data::file::{self as data_file, FileKind, PathBox, Seen, Wanted};
use crate::features::data::reads::DataRead;
use crate::features::data::selector::{self as data_selector, Selector};
use crate::window::theme::{self, Tokens, size};

/// The phases of the progress box, in order.
const PHASES: [&str; 4] = ["Identify source data", "Import rows", "Link data to diagram shapes", "Apply data graphics"];

enum Act {
    Close,
    Done,
    Browse,
    PathChanged,
    CustomImport,
}

/// Quick Import, from its box to the end of its progress.
pub(crate) struct Quick {
    stage: Stage,
    file: PathBox,
    phases: [Phase; 4],
    /// The phase that runs next.
    next: usize,
    /// The read of the file, which the first phase waits for.
    reading: Option<DataRead>,
    /// What was read, until its rows are imported.
    read: Option<FilesRead>,
    /// The data set made.
    set: Option<u32>,
    /// What the import's link did, as `data.import` answers it under `quick`: none when there was no page to link on.
    linked: Option<Value>,
    message: Option<String>,
    /// The automation roots in force when Done was pressed: the phases run in later frames, and under them.
    scope: ScopeHandle,
}

impl Quick {
    fn new() -> Quick {
        Quick {
            stage: Stage::Box,
            file: PathBox::default(),
            phases: Default::default(),
            next: 0,
            reading: None,
            read: None,
            set: None,
            linked: None,
            message: None,
            scope: ScopeHandle::default(),
        }
    }

    fn path(&self) -> &str {
        self.file.path.trim()
    }

    /// Whether Done was chosen and no row is imported yet: Cancel leaves the drawing as it is.
    pub(crate) fn can_stop(&self) -> bool {
        self.stage == Stage::Running && self.set.is_none()
    }

    /// What `data.import` is given: the file, and its kind by its name.
    fn params(&self) -> Value {
        json!({"kind": FileKind::of_path(self.path()).word(), "path": self.path()})
    }

    /// Done on the box: the phases start.
    fn start(&mut self) {
        if self.path().is_empty() {
            self.message = Some("Choose the file to import.".to_owned());
            return;
        }
        self.message = None;
        self.scope = ScopeHandle::capture();
        self.stage = Stage::Running;
    }

    /// Runs the next phase, once the file is read. A file that cannot be read or imported ends the run: nothing was changed.
    fn step(&mut self, app: &mut DiacraftApp) {
        let n = self.next;
        let ran = match n {
            0 => match self.identify(app) {
                Some(ran) => ran,
                None => return,
            },
            1 => self.import_rows(app),
            2 => Ok(self.link_rows()),
            _ => Ok(self.graphics_applied()),
        };
        match ran {
            Ok(phase) => {
                if let Some(slot) = self.phases.get_mut(n) {
                    *slot = phase;
                }
                self.next = n.saturating_add(1);
                if self.next >= PHASES.len() {
                    self.stage = Stage::Done;
                }
            }
            Err(words) => {
                if let Some(slot) = self.phases.get_mut(n) {
                    *slot = Phase { outcome: Outcome::Failed, words: words.clone() };
                }
                self.stage = Stage::Failed;
                self.message = Some(named(&words, self.path()));
            }
        }
    }

    /// Has the file read, and says what is in it. `None` while it is being read.
    fn identify(&mut self, app: &mut DiacraftApp) -> Option<Result<Phase, String>> {
        if self.reading.is_none() {
            match app.read_for_command("data.import", &self.params()) {
                Ok(read) => self.reading = read,
                Err(error) => return Some(Err(data_file::words(&error))),
            }
            if let Some(first) = self.phases.first_mut() {
                first.words = data_file::reading_words(self.file.path.trim());
            }
        }
        let read = self.reading.as_ref()?.take()?;
        self.reading = None;
        let size = read.and_then(|read| {
            let size = read.imported_size()?;
            self.read = Some(read);
            Ok(size)
        });
        Some(size.map(|(columns, rows)| Phase::done(format!("{columns} columns, {rows} rows"))).map_err(|error| data_file::words(&error)))
    }

    fn import_rows(&mut self, app: &mut DiacraftApp) -> Result<Phase, String> {
        let mut params = self.params();
        // The rows are linked to the shapes of the page on view in the import's own step.
        if let Some(page) = app.current_page() {
            params["quick_link"] = json!(true);
            params["page"] = json!(page);
        }
        let read = self.read.take().ok_or("The file was not read.")?;
        let answer = app.execute_read("data.import", &params, read).map_err(|e| data_file::words(&e))?;
        self.set = answer["set"].as_u64().and_then(|n| u32::try_from(n).ok());
        self.linked = answer.get("quick").cloned();
        app.imported_data_file(&self.file);
        app.set_notice(&data_selector::said_of_import(&answer, self.path()));
        app.show_external_data();
        Ok(Phase::done(format!("{} rows", answer["sets"][0]["rows"].as_u64().unwrap_or(0))))
    }

    /// What the link of the import did: the shapes of the page on view whose text is a value of the data were linked. The import stands whatever comes of it.
    fn link_rows(&self) -> Phase {
        let Some(quick) = &self.linked else { return Phase::skipped("There is no page to link on.") };
        if let Some(words) = quick["refused"].as_str() {
            return Phase { outcome: Outcome::Failed, words: words.to_owned() };
        }
        let Some(column) = quick["column"].as_str() else { return Phase::skipped("No shape on this page has a value of the data as its text.") };
        match quick["linked"].as_array().map_or(0, Vec::len) {
            0 => Phase::skipped("No shape was linked."),
            linked => Phase::done(format!("{linked} {} linked by the column {column}", if linked == 1 { "shape" } else { "shapes" })),
        }
    }

    /// The link gave the shapes it linked their data graphic: this phase says how many got one.
    fn graphics_applied(&self) -> Phase {
        match self.linked.as_ref().and_then(|quick| quick["graphics"].as_array()).map_or(0, Vec::len) {
            0 => Phase::skipped("No shape got a data graphic."),
            1 => Phase::done("1 shape shows its data"),
            n => Phase::done(format!("{n} shapes show their data")),
        }
    }

    // ---------------------------------------------------------------------------------------------------------- what a frame asked

    /// Escape closes it. Enter is Done on the box and closes the finished progress. A list that is open takes the keys itself.
    fn keys(&self, ctx: &Context) -> Vec<Act> {
        let mut acts = Vec::new();
        if egui::Popup::is_any_open(ctx) {
            return acts;
        }
        if ctx.input_mut(|i| i.consume_key(Modifiers::NONE, Key::Escape)) {
            acts.push(Act::Close);
        }
        if crate::window::widgets::take_default_enter(ctx) {
            match self.stage {
                Stage::Box => acts.push(Act::Done),
                Stage::Done => acts.push(Act::Close),
                Stage::Running | Stage::Failed => {}
            }
        }
        acts
    }

    /// Does what the frame asked. → whether Quick Import is done with.
    fn act(&mut self, app: &mut DiacraftApp, ctx: &Context, act: Act) -> bool {
        match act {
            Act::Close => return true,
            Act::Done => self.start(),
            Act::PathChanged => self.message = None,
            Act::Browse => {
                if let Err(words) = app.browse_data_file(ctx, &mut self.file, Wanted::Any) {
                    self.message = Some(words);
                }
            }
            Act::CustomImport => {
                app.ui.data.selector = Some(Box::new(Selector::on_file(std::mem::take(&mut self.file))));
                ctx.request_repaint();
                return true;
            }
        }
        false
    }

    // ---------------------------------------------------------------------------------------------------------- drawing

    fn draw(&mut self, ui: &mut Ui, t: &Tokens, recent: &[String], seen: &mut Seen, acts: &mut Vec<Act>) {
        let title = if self.stage == Stage::Box { "Quick Import" } else { "Quick Import Data" };
        ui.label(RichText::new(title).font(theme::font(size::TAB + 1.0)).color(t.text));
        ui.add_space(6.0);
        match self.stage {
            Stage::Box => {
                let asked = self.file.show(ui, t, "Workbook", "data.quick", recent, seen);
                if asked.changed {
                    acts.push(Act::PathChanged);
                }
                if asked.browse {
                    acts.push(Act::Browse);
                }
                self.message_line(ui, t, seen);
            }
            Stage::Running | Stage::Done => self.progress(ui, t, seen),
            Stage::Failed => {
                self.message_line(ui, t, seen);
                let words = "Nothing was imported. Custom Import can import the file with more choices.";
                ui.add(egui::Label::new(RichText::new(words).font(theme::font(size::LABEL)).color(t.text_dim)).wrap());
            }
        }
        ui.add_space(10.0);
        self.buttons(ui, seen, acts);
    }

    fn message_line(&self, ui: &mut Ui, t: &Tokens, seen: &mut Seen) {
        let Some(message) = &self.message else { return };
        ui.add_space(4.0);
        let said = ui.add(egui::Label::new(RichText::new(message).font(theme::font(size::LABEL)).color(t.notice_text)).wrap());
        seen.push(("data.quick.message".to_owned(), said.rect, true));
        ui.add_space(4.0);
    }

    fn progress(&self, ui: &mut Ui, t: &Tokens, seen: &mut Seen) {
        for (n, (name, phase)) in PHASES.iter().zip(&self.phases).enumerate() {
            let row = ui
                .horizontal(|ui| {
                    let mark = RichText::new(phase.outcome.shown()).font(theme::font(size::LABEL)).color(t.text_dim);
                    ui.add_sized(vec2(56.0, 18.0), egui::Label::new(mark));
                    ui.label(RichText::new(*name).font(theme::font(size::LABEL)).color(t.text));
                })
                .response;
            seen.push((format!("data.quick.phase.{n}"), row.rect, true));
            if !phase.words.is_empty() {
                ui.indent(("data_phase", n), |ui| {
                    ui.add(egui::Label::new(RichText::new(&phase.words).font(theme::font(size::LABEL)).color(t.text_dim)).wrap());
                });
            }
        }
    }

    fn buttons(&self, ui: &mut Ui, seen: &mut Seen, acts: &mut Vec<Act>) {
        ui.horizontal_wrapped(|ui| {
            // The dialog's help button and F1 open the topic's section on the dialog.
            crate::window::widgets::dialog_help(ui, "quick_import", None);
            let mut button = |ui: &mut Ui, label: &str, name: &str, enabled: bool| {
                let b = ui.add_enabled(enabled, egui::Button::new(RichText::new(label).font(theme::font(size::LABEL))).min_size(vec2(84.0, 26.0)));
                seen.push((name.to_owned(), b.rect, enabled));
                b.clicked()
            };
            match self.stage {
                Stage::Box => {
                    if button(ui, "Done", "data.quick.done", true) {
                        acts.push(Act::Done);
                    }
                    if button(ui, "Cancel", "data.quick.cancel", true) {
                        acts.push(Act::Close);
                    }
                }
                Stage::Running | Stage::Done => {
                    // Once the rows are imported there is nothing to stop: each phase after that is over within a frame.
                    if button(ui, "Cancel", "data.quick.cancel", self.can_stop()) {
                        acts.push(Act::Close);
                    }
                    if button(ui, "Close", "data.quick.close", true) {
                        acts.push(Act::Close);
                    }
                    if button(ui, "Done", "data.quick.done", self.stage == Stage::Done) {
                        acts.push(Act::Close);
                    }
                }
                Stage::Failed => {
                    if button(ui, "Custom Import", "data.quick.custom", true) {
                        acts.push(Act::CustomImport);
                    }
                    if button(ui, "Close", "data.quick.close", true) {
                        acts.push(Act::Close);
                    }
                }
            }
        });
    }

    fn state(&self, recent: &[String]) -> Value {
        let phases: Vec<Value> =
            PHASES.iter().zip(&self.phases).map(|(name, phase)| json!({"name": name, "state": phase.outcome.word(), "words": phase.words})).collect();
        json!({
            "stage": self.stage.word(),
            "path": self.file.path,
            "recent": recent,
            "set": self.set,
            "message": self.message,
            "phases": phases,
            "reading": self.reading.is_some(),
        })
    }
}

impl DiacraftApp {
    /// Opens Quick Import's box.
    pub(crate) fn open_quick_import(&mut self) {
        self.ui.data.selector = None;
        self.ui.data.quick = Some(Box::new(Quick::new()));
    }

    pub(crate) fn close_quick_import(&mut self) {
        self.ui.data.quick = None;
    }

    /// What `ui.inspect` says of Quick Import (`null` while it is closed).
    pub(crate) fn quick_import_state(&self) -> Value {
        let recent = self.ui.data.recent.offered(Wanted::Any);
        self.ui.data.quick.as_ref().map_or(Value::Null, |q| q.state(&recent))
    }

    pub(crate) fn quick_import_dialog(&mut self, ctx: &Context, t: Tokens) {
        let Some(mut quick) = self.ui.data.quick.take() else { return };
        match quick.file.poll() {
            Ok(true) => quick.message = None,
            Ok(false) => {}
            Err(words) => quick.message = Some(words),
        }
        let recent = self.ui.data.recent.offered(Wanted::Any);
        let width = (ctx.content_rect().width() - 60.0).clamp(300.0, 460.0);
        // The phases run only once the box that shows them has been drawn.
        let was_running = quick.stage == Stage::Running;
        let mut seen: Seen = Vec::new();
        let mut acts = Vec::new();
        let modal = egui::Modal::new(Id::unique("quick_import_dialog")).backdrop_color(t.scrim).frame(Self::card_frame(&t)).show(ctx, |ui| {
            ui.set_width(width);
            quick.draw(ui, &t, &recent, &mut seen, &mut acts);
        });
        crate::dialogs::ask::keep_centred(ctx, modal.response.rect);
        seen.push(("data.quick.dialog".to_owned(), modal.response.rect, true));
        for (name, rect, enabled) in seen {
            self.note(name, rect, enabled);
        }
        acts.extend(quick.keys(ctx));
        for act in acts {
            if quick.act(self, ctx, act) {
                return;
            }
        }
        if was_running && quick.stage == Stage::Running {
            quick.scope.clone().run_beneath(|| quick.step(self));
        }
        // The end of a read asks for a frame itself.
        if quick.stage == Stage::Running && quick.reading.is_none() {
            ctx.request_repaint();
        }
        self.ui.data.quick = Some(quick);
    }
}

/// `words` with the file's name in front, when they do not name it.
fn named(words: &str, path: &str) -> String {
    let name = data_file::name_of(path);
    if words.contains(&name) { words.to_owned() } else { format!("{name}: {words}") }
}

#[cfg(test)]
#[path = "../../../../../unit-tests/crates/ui-egui/src/features/data/quick_import/tests.rs"]
mod tests;

#[cfg(any(test, feature = "test-support"))]
#[path = "../../../../../unit-tests/crates/ui-egui/src/features/data/quick_import/seams.rs"]
mod seams;
