//! File > New keeps the selected template and units until the person finishes. The drawing
//! behind setup remains usable after Back, Cancel or an error. Command callers never enter here.
//!
//! In the browser, Finish waits for the files of the stencils the drawing needs, with the card of
//! File > New (`stencil_wait.rs`): the setup is hidden while it waits, and Cancel brings it back
//! as it was.
//!
//! A page that needs a file has it read beside the window's thread (`features/data/reads.rs`): the setup says so, and Cancel lets go of the read.

mod job;
mod setup;

use job::Job;
use setup::Reading;
pub(crate) use setup::Setup;

use std::any::Any;
use std::sync::{
    Arc,
    mpsc::{self, TryRecvError},
};

use diacraft_engine::{
    EngineError, FileWork, FilesRead,
    startup_wizard::{Prepared, Progress, StartupWizard},
    template,
};
use egui::{Context, Id};
use serde_json::{Value, json};

use crate::{app::DiacraftApp, files::chooser::Chooser, files::save::Then, state::BackstagePage, window::theme::Tokens};

/// Each feature keeps its own Rust controls and draft. Advancing returns no completion while
/// another screen remains. On its last screen it returns {input: ...} for its engine command.
/// A body is `Any`, so that the tests' support tells which feature's it is.
pub(crate) trait Body: Send + Any {
    fn show(&mut self, ui: &mut egui::Ui);
    /// Whether the body asked for a file since the window last looked: the window then starts the chooser (`chooses`), since the body cannot.
    fn asks_for_file(&mut self) -> bool {
        false
    }
    /// The chooser of the file the body asked for, or why there is none.
    fn chooses(&mut self, _chooser: Result<Chooser, String>) {}
    fn dismiss(&self) -> bool {
        false
    }
    fn forward_label(&self) -> &'static str {
        "Finish"
    }
    fn back(&mut self) -> bool {
        false
    }
    /// What the page on view has to read before the next can show. The window has it read, and gives what was read to `takes`, which shows the next page.
    fn reads(&self) -> Option<FileWork> {
        None
    }
    fn takes(&mut self, _read: FilesRead) -> Result<(), String> {
        Ok(())
    }
    fn advance(&mut self) -> Result<Option<Value>, String>;
}

/// What the wizard's buttons chose.
struct WizardPresses {
    back: bool,
    cancel: bool,
    next: bool,
}

impl DiacraftApp {
    pub(crate) fn close_wizard(&mut self) {
        self.ui.new_page.wizard = None;
        if matches!(self.saving.asking, Some(Then::FinishWizard(_))) {
            self.saving.asking = None;
        }
        if matches!(self.saving.after, Some(Then::FinishWizard(_))) {
            self.saving.after = None;
        }
        self.cancel_background("diacraft-wizard");
        self.forget_setup_wait();
    }

    pub(crate) fn wizard_dialog(&mut self, ctx: &Context, t: Tokens) {
        // The save flow has its own modal controls (including Escape) and asynchronous pickers; so has the card of a wait for stencils' files.
        if self.prompt_open() || self.saving.after.is_some() || self.name_card_open() || self.opening_now().is_some() || self.is_gathering_stencils()
        {
            return;
        }
        let Some(setup) = self.ui.new_page.wizard.take() else { return };
        let Some(mut setup) = self.take_setup_read(setup) else { return };
        let working = setup.job.is_some() || setup.reading.is_some();
        let pressed = self.wizard_body(ctx, &t, &mut setup, working);
        if setup.body.asks_for_file() {
            let chooser = self.choose_employee_file(ctx);
            setup.body.chooses(chooser);
        }
        if pressed.back {
            self.wizard_back(setup);
            return;
        }
        if pressed.cancel {
            self.wizard_cancel(setup);
        } else if pressed.next {
            self.wizard_advance(ctx, setup);
        } else {
            self.poll_setup(ctx, setup);
        }
    }

    /// The wizard's modal: its progress, its body, its error and its buttons. → what the buttons chose.
    fn wizard_body(&mut self, ctx: &Context, t: &Tokens, setup: &mut Setup, working: bool) -> WizardPresses {
        let mut pressed = WizardPresses { back: false, cancel: false, next: false };
        egui::Modal::new(Id::unique("template_setup")).backdrop_color(t.scrim).frame(Self::card_frame(t)).show(ctx, |ui| {
            ui.set_width((ctx.content_rect().width() - 60.0).clamp(180.0, 400.0));
            ui.heading(setup.spec.name);
            ui.add_space(6.0);
            if let Some(job) = &setup.job {
                let (message, can_stop) = job.progress.status();
                ui.horizontal_wrapped(|ui| {
                    ui.spinner();
                    let stopping = job.progress.stop_requested();
                    ui.label(if stopping {
                        "Stopping…"
                    } else if message.is_empty() {
                        "Creating the drawing…"
                    } else {
                        &message
                    });
                    if can_stop {
                        let button = ui.add_enabled(!stopping, egui::Button::new("Stop"));
                        self.note("wizard.stop", button.rect, !stopping);
                        if button.clicked() {
                            job.progress.request_stop();
                        }
                    }
                });
            } else if setup.reading.is_some() {
                ui.horizontal_wrapped(|ui| {
                    ui.spinner();
                    ui.label("Reading the file…");
                });
            } else {
                setup.body.show(ui);
            }
            if let Some(error) = &setup.error {
                ui.label(error);
            }
            ui.add_space(12.0);
            ui.horizontal_wrapped(|ui| {
                crate::window::widgets::dialog_help(ui, "template_setup", None);
                for (key, label, target) in [
                    ("wizard.back", "Back", &mut pressed.back),
                    ("wizard.cancel", "Cancel", &mut pressed.cancel),
                    ("wizard.finish", setup.body.forward_label(), &mut pressed.next),
                ] {
                    let enabled = !working || key == "wizard.cancel";
                    let button = ui.add_enabled(enabled, egui::Button::new(label));
                    self.note(key, button.rect, enabled);
                    *target = button.clicked();
                }
            });
        });
        pressed.cancel |= setup.body.dismiss();
        pressed.cancel |= ctx.input_mut(|input| input.consume_key(egui::Modifiers::NONE, egui::Key::Escape));
        pressed
    }

    /// Back: back within the wizard, or to the New page when it is on its first screen.
    fn wizard_back(&mut self, mut setup: Setup) {
        if setup.body.back() {
            setup.error = None;
            self.ui.new_page.wizard = Some(setup);
        } else if setup.existing.is_none() {
            self.ui.backstage = Some(BackstagePage::New);
        }
    }

    /// Cancel: closes the wizard and, when nothing was done to the start's drawing, leaves it as it was.
    fn wizard_cancel(&mut self, setup: Setup) {
        self.close_wizard();
        self.ui.backstage = None;
        // A first-screen cancellation with no previous drawing leaves the selected empty page.
        // The start's drawing with nothing done to it counts as none: the revision it was made at, no file, no change, no stencil file, and exactly the built-in stencils a
        // blank drawing opens, as the catalogue's entry for it says (so a change of that list is no change here). A person who opened or closed a stencil has begun to work in it.
        let untouched_start = self.ui.new_page.initial_blank == Some(self.session.revision())
            && self.session.drawing_path().is_none()
            && !self.drawing_has_unsaved_work()
            && self.session.stencils().open_builtins() == template::BLANK.default_start().stencils
            && self.session.stencils().iter().next().is_none();
        if setup.existing.is_none()
            && (self.session.document().is_none() || untouched_start)
            && let Err(error) = self.execute("file.new", &json!({"template":setup.spec.id,"units": setup.units.word()}))
        {
            self.set_notice(&error.to_string());
        }
    }

    /// Finish: has the file of the page read, advances the body, finishes an employee import, or asks to make the drawing.
    fn wizard_advance(&mut self, ctx: &Context, mut setup: Setup) {
        if let Some(work) = setup.body.reads() {
            setup.error = None;
            setup.reading = Some(Reading::Page(setup.scope.clone().run_beneath(|| self.read_data_files(work))));
            self.ui.new_page.wizard = self.take_setup_read(setup);
            return;
        }
        match setup.scope.clone().run_beneath(|| setup.body.advance()) {
            Ok(Some(completion)) => {
                if let Some((page, revision)) = setup.existing {
                    let asked = setup.scope.clone().run_beneath(|| self.finish_employee_import(page, revision, completion));
                    match asked {
                        Ok((params, read)) => (setup.error, setup.reading) = (None, Some(Reading::Import(params, read))),
                        Err(error) => setup.error = Some(error),
                    }
                    self.ui.new_page.wizard = self.take_setup_read(setup);
                } else {
                    let params = setup.parameters(completion);
                    self.ui.new_page.wizard = Some(setup);
                    self.ask_then(ctx, Then::FinishWizard(Arc::new(params)));
                }
            }
            advanced => {
                setup.error = advanced.err();
                self.ui.new_page.wizard = Some(setup);
            }
        }
    }

    /// Gives the setup the file it waits for, once it is read: the next page shows, or the import is done and there is no setup any more.
    fn take_setup_read(&mut self, mut setup: Setup) -> Option<Setup> {
        let read = match &setup.reading {
            Some(Reading::Page(read) | Reading::Import(_, read)) => read.take(),
            None => None,
        };
        let Some(read) = read else { return Some(setup) };
        let done = match (setup.reading.take(), setup.existing) {
            (Some(Reading::Import(params, _)), Some((_, revision))) => {
                let scope = setup.scope.clone();
                let imported =
                    read.map_err(|e| e.to_string()).and_then(|read| scope.run_beneath(|| self.imported_employees(revision, &params, read)));
                if imported.is_ok() {
                    return None;
                }
                imported
            }
            _ => read.map_err(|e| e.to_string()).and_then(|read| setup.body.takes(read)),
        };
        setup.error = done.err();
        Some(setup)
    }

    /// Whether an import into the drawing on view waits for its file.
    pub(crate) fn importing_employees_now(&self) -> bool {
        self.ui.new_page.wizard.as_ref().is_some_and(|setup| matches!(setup.reading, Some(Reading::Import(..))))
    }

    /// Takes the answer of the setup's drawing, if it has come: the drawing is made, or the setup says why not, or it waits for a stencil's file the drawing needs.
    fn poll_setup(&mut self, ctx: &Context, mut setup: Setup) {
        let Some(job) = &setup.job else {
            self.ui.new_page.wizard = Some(setup);
            return;
        };
        let outcome = match job.done.try_recv() {
            Ok(_) if self.session.revision() != job.revision => Err("The current drawing changed. Choose Finish to try again.".to_owned()),
            // The drawing needs a stencil's file that has not come.
            Ok(Err(EngineError::NotLoaded { stencil, .. })) if self.has_stencil_host() => {
                let (params, waits) = (Arc::clone(&job.params), job.waits);
                self.wait_in_setup(ctx, setup, params, &stencil, waits);
                return;
            }
            Ok(done) => done
                .and_then(|ready| self.close_the_drawings_windows().and_then(|()| self.session.accept_wizard(ready)))
                .map_err(|error| error.to_string()),
            Err(TryRecvError::Disconnected) => Err("Drawing creation stopped. Choose Finish to try again.".to_owned()),
            Err(TryRecvError::Empty) => {
                self.ui.new_page.wizard = Some(setup);
                return;
            }
        };
        match outcome {
            Ok(result) => self.began_new_drawing(&result),
            Err(error) => {
                setup.job = None;
                setup.error = Some(error);
                self.ui.new_page.wizard = Some(setup);
                ctx.request_repaint();
            }
        }
    }

    /// The setup's drawing needs `stencil`, whose file has not come (`waits` waits so far): it waits for it with the card, unless a wait before could not get it, which the setup then says.
    fn wait_in_setup(&mut self, ctx: &Context, mut setup: Setup, params: Arc<Value>, stencil: &str, waits: u8) {
        setup.job = None;
        let said = setup.failed.iter().find(|(id, _)| id == stencil).map(|(_, words)| words.clone());
        let give_up = said.is_some() || waits >= crate::host::stencil_host::MOST_RERUNS;
        if give_up {
            setup.error = Some(said.unwrap_or_else(|| format!("{} is not loaded yet.", diacraft_engine::stencil::store::title_of(stencil))));
        }
        self.ui.new_page.wizard = Some(setup);
        if !give_up {
            self.gather_for_setup(params, stencil, waits);
        }
        ctx.request_repaint();
    }

    pub(crate) fn finish_wizard(&mut self, ctx: &Context, params: Arc<Value>) {
        let Some(setup) = &mut self.ui.new_page.wizard else { return };
        setup.error = None;
        setup.failed.clear();
        // In the browser the files of the stencils the template needs come first (`stencil_wait.rs`).
        if !self.wait_for_setup(&params) {
            self.run_setup(ctx, params, Vec::new(), 0);
        }
        ctx.request_repaint();
    }

    /// Makes the setup's drawing in the background: `failed` are the stencils a wait before it could not get, and `waits` how many waits there were.
    pub(crate) fn run_setup(&mut self, ctx: &Context, params: Arc<Value>, failed: Vec<(String, String)>, waits: u8) {
        let Some(setup) = &mut self.ui.new_page.wizard else { return };
        if self.ui.new_page.wizard_worker.upgrade().is_some() {
            setup.error = Some("An earlier setup is still stopping. Choose Finish to try again.".to_owned());
            return;
        }
        // Cancel drops the receiver. At most one worker may outlive a cancelled setup.
        let worker = Arc::new(());
        self.ui.new_page.wizard_worker = Arc::downgrade(&worker);
        let (send, done) = mpsc::channel();
        let wake = ctx.clone();
        setup.error = None;
        setup.failed = failed;
        let progress = Arc::new(Progress::default());
        setup.job = Some(Job { progress: Arc::clone(&progress), revision: self.session.revision(), done, params: Arc::clone(&params), waits });
        ctx.request_repaint();
        let scope = setup.scope.clone();
        if let Err(error) = self.run_in_background("diacraft-wizard", move || {
            let result = scope.run_beneath(|| Prepared::create(Arc::unwrap_or_clone(params), progress));
            drop(worker);
            // The person may already have cancelled or switched drawings.
            let _ = send.send(result);
            wake.request_repaint();
        }) && let Some(setup) = &mut self.ui.new_page.wizard
        {
            setup.job = None;
            setup.error = Some(error.to_string());
        }
    }
}

// The installed host can finish a template page while its feature-specific builder is absent.
impl Body for StartupWizard {
    fn show(&mut self, ui: &mut egui::Ui) {
        ui.label(match self {
            StartupWizard::OrganizationChart => "Import employee data.",
            StartupWizard::DrillDown => "Data selection is unavailable in this build. Finish to start an empty drill-down diagram.",
            StartupWizard::SpacePlan => "Room setup is unavailable in this build. Finish to start an empty space plan.",
            StartupWizard::SiteMap => "Site discovery is unavailable in this build. Finish to start an empty site map.",
        });
    }

    fn advance(&mut self) -> Result<Option<Value>, String> {
        Ok(Some(json!({"empty": true})))
    }
}

#[cfg(all(test, not(target_arch = "wasm32")))]
#[path = "../../../../unit-tests/crates/ui-egui/src/backstage/startup_wizard/tests.rs"]
mod tests;

#[cfg(any(test, feature = "test-support"))]
#[path = "../../../../unit-tests/crates/ui-egui/src/backstage/startup_wizard/seams.rs"]
mod seams;
