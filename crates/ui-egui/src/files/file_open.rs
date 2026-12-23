//! Opening a file from the window: choosing it, reading it off the UI thread, and what the person is told.
//!
//! **Nothing here waits on the UI thread.** The Open dialog runs on a thread of its own (`pick_and_open`), and the file is read on another
//! (`open_path`), which runs `file.open` in a session of its own: it reads the file whole, checks it and builds the document. A finished
//! session replaces the drawing only if that is still the version Open began with, so **a file that cannot be opened leaves the open
//! document exactly as it was**, and a panic in reading is caught on that thread and is a message. The dialog is the desktop app's
//! (`FilePicker`, [`DiacraftApp::with_file_picker`]), since this crate depends on no windowing back end; in the browser the page chooses the
//! file (`file_host.rs`), and it is read on the page's thread a frame after the progress card is drawn. A refusal is told by its **kind**
//! ([`OpenProblem`]: "is damaged", "is not a drawing file"), never by a class name or the reader's own text, and the reader's warnings go to
//! the status bar's list (`findings.rs`), not to a dialog.

mod opening;
mod reading;
mod swap;

pub(crate) use opening::Opening;

use reading::Reading;

use std::path::{Path, PathBuf};
use std::sync::atomic::Ordering;
use std::sync::mpsc::{Receiver, Sender, TryRecvError, channel};
use std::sync::{Arc, Weak};
use std::time::Duration;

use diacraft_engine::{EngineError, OpenProblem, Session, guard, memory::Turn, shown};
use egui::{Align2, Context, CornerRadius, Frame, Margin, Order, Rect, Sense, Stroke, Ui, vec2};
use serde_json::{Value, json};

use crate::app::DiacraftApp;
use crate::features::data::file::chooser_closed;
use crate::files::chooser::{self, Answer, Chooser};
use crate::files::file_dialog::FileDialog;
use crate::help::ScreenTips as _;
use crate::host::control::ControlReply;
use crate::host::file_host::Want;
use crate::window::findings;
use crate::window::theme::{self, Tokens, size};
use crate::window::widgets;

/// The most characters of a file's name the messages hold.
const NAME_CHARS: usize = 64;

/// How often the window looks again at a thread it is waiting for, if the thread has not woken it.
const POLL: Duration = Duration::from_millis(250);

/// The most reading threads that may be alive at once. A thread blocked on a disk that does not answer (a network mount that hung) cannot
/// be stopped, only left: Cancel lets the person go on, and this keeps a person who cancels again and again from piling threads up.
const MAX_READERS: usize = 4;

/// What a thread that opened a file brings back.
struct Opened {
    session: Session,
    /// The reply of `file.open`: the document and `file`, the reader's counts and warnings.
    result: Value,
    /// The stencils the window had open that did not open again in the session, in words (`stencil_files::reopen`).
    stencil_notes: Vec<String>,
}

/// Why a file was not opened.
enum Failure {
    Refused(EngineError),
    Panicked(String),
    DrawingChanged,
    /// The path is not text a command can be given.
    NotText,
}

/// What a thread reads a file for.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum OpenKind {
    /// `file.open`: the drawing, stencil or template at the path. With `edit_template`, a template file is opened itself, to be changed; without
    /// it a template opens as a new drawing made from it, as the engine's own flag says.
    Open { edit_template: bool },
    /// `file.new {template: path}`: a new drawing made from the template file at the path. It is a new unsaved drawing; its answer says it was made
    /// from a template, and `began_opened_drawing` counts it as another unnamed drawing, as it counts `file.open` of a template.
    NewFromTemplate,
    /// `file.open {as_copy}`: a copy of the drawing at the path, a new drawing that has no file (Open a copy on a recent drawing's row). `began_opened_drawing` names it
    /// "Copy of {name}". `edit_template` is [`OpenKind::Open`]'s, taken with it as the engine takes the two flags.
    Copy { edit_template: bool },
}

/// A file being read on a thread.
pub(crate) struct OpenJob {
    name: String,
    /// The drawing Open was allowed to replace. Its history and contents can still be released while the file is being read.
    outgoing: Weak<diacraft_engine::doc::Document>,
    /// The path being read: a host that keeps something for it lets go when the reading ends.
    path: PathBuf,
    /// When the reading began, by the window's clock.
    started: Duration,
    done: Receiver<Result<Opened, Failure>>,
    /// The control channel's caller, waiting for the answer.
    reply: Option<Sender<ControlReply>>,
    /// Who asked for it: what a person opens in the window is put on the list of recent drawings, and a program's open is not.
    origin: Origin,
    kind: OpenKind,
}

/// Who asked for a file to be opened.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Origin {
    /// The person, in the window: the Open dialog or the Open page's Browse, the file given at the start, a drop.
    Person,
    /// The person, from a row of the list of recent drawings: a file that is gone is told.
    Recent,
    /// A program: the control channel, the MCP server, a window command run by a program. Never recorded.
    Program,
}

/// What chooses a file: the desktop app's native dialog. It blocks until the person chooses or cancels, so the window runs it on
/// a thread of its own. `None`: nothing was chosen.
pub type FilePicker = Arc<dyn Fn() -> Option<PathBuf> + Send + Sync>;

impl DiacraftApp {
    /// Gives the window a native Open dialog. Without one, the Open controls stay disabled.
    pub fn with_file_picker(mut self, picker: FilePicker) -> DiacraftApp {
        self.opening.picker = Some(picker);
        self
    }

    /// Whether this start names a file: one on the command line, or a request of the desktop's that is waiting.
    pub(crate) fn starts_with_a_file(&self) -> bool {
        #[cfg(not(target_arch = "wasm32"))]
        if self.opening.desktop.as_ref().is_some_and(crate::DocumentOpens::waiting) {
            return true;
        }
        self.opening.start.is_some()
    }

    /// Opens `path` when the first frame is drawn, as `diacraft FILE` does.
    pub fn opening_at_start(mut self, path: impl Into<PathBuf>) -> DiacraftApp {
        self.opening.start = Some(path.into());
        self
    }

    /// Whether there is a dialog to choose a file with, and nothing is being opened and no file dialog is open now: whether Open can be used.
    pub fn can_pick_file(&self) -> bool {
        (self.opening.picker.is_some() || self.has_file_host()) && self.opening.job.is_none() && self.file_dialog().is_none()
    }

    /// Whether the Open dialog is on the screen (its thread has not answered yet). A caller that waits for a chosen file waits on this, then on
    /// `opening_now` and `prompt_open`: the answer is taken in the frame after the thread sends it.
    pub fn open_dialog_open(&self) -> bool {
        self.opening.pick.is_some()
    }

    /// The file being opened and the seconds it has taken, while one is.
    pub fn opening_now(&self) -> Option<(&str, u64)> {
        self.opening.job.as_ref().map(|j| (j.name.as_str(), self.clock.now().saturating_sub(j.started).as_secs()))
    }

    /// The message of the last file that could not be opened.
    pub fn open_error(&self) -> Option<&str> {
        self.opening.banner.as_deref()
    }

    /// Shows the open dialog on a thread of its own, and opens what it chooses. The File view closes when a file is chosen.
    pub fn pick_and_open(&mut self, ctx: &Context) {
        // One file dialog at a time (`file_dialog.rs`): a key or a click that comes while another is open says so and starts nothing.
        if self.opening.job.is_none() && self.refuse_while_a_file_dialog_is_open() {
            return;
        }
        // With a host (the browser) the page chooses the file, and answers later with a path in the engine's memory (`file_host.rs`).
        if self.has_file_host() {
            if self.can_pick_file() {
                self.opening.pick = self.host_chooser(ctx, FileDialog::Open, Want::Drawing).map(Chooser::of_any_drawing);
            }
            return;
        }
        let Some(picker) = self.opening.picker.clone() else {
            self.set_notice("Opening a file needs a file dialog, which this build does not have.");
            return;
        };
        if !self.can_pick_file() {
            return;
        }
        match self.start_chooser(ctx, FileDialog::Open, "diacraft-open-dialog", move || picker()) {
            Ok(chooser) => self.opening.pick = Some(chooser.of_any_drawing()),
            Err(words) => self.set_notice(&words),
        }
    }

    /// Opens the file at `path` on a thread. A file is opened at a time: while one is read, another request is told to wait.
    pub fn open_path(&mut self, ctx: &Context, path: PathBuf) {
        self.open_path_as(ctx, path, Origin::Person);
    }

    /// [`DiacraftApp::open_path`], saying who asked: a row of the list of recent drawings is [`Origin::Recent`].
    pub(crate) fn open_path_as(&mut self, ctx: &Context, path: PathBuf, origin: Origin) {
        if let Err(message) = self.start_open_as(ctx, path, None, OpenKind::Open { edit_template: false }, origin) {
            self.set_notice(&message);
        }
    }

    /// Starts reading `path`. With a `reply`, the control channel's caller is answered when the reading ends, one way or the other.
    pub(crate) fn start_open(&mut self, ctx: &Context, path: PathBuf, reply: Option<Sender<ControlReply>>, kind: OpenKind) -> Result<(), String> {
        self.start_open_as(ctx, path, reply, kind, Origin::Person)
    }

    /// [`DiacraftApp::start_open`], saying who asked. **A request with a `reply`, or made while the control channel's request or input is being handled, is a program's**
    /// whatever `origin` says: it is never put on the list of recent drawings.
    pub(crate) fn start_open_as(
        &mut self,
        ctx: &Context,
        path: PathBuf,
        reply: Option<Sender<ControlReply>>,
        kind: OpenKind,
        origin: Origin,
    ) -> Result<(), String> {
        let origin = if reply.is_some() || !self.person_acts() { Origin::Program } else { origin };
        if let Some(job) = &self.opening.job {
            return Err(format!("Still opening {}: wait for it to finish.", job.name));
        }
        let name = name_of(&path);
        if self.opening.readers.load(Ordering::SeqCst) >= MAX_READERS {
            return Err(format!(
                "{name} was not opened: earlier files that were cancelled are still waiting on the disk. Wait for them to give up, or restart DiaCraft."
            ));
        }
        // A label being typed is part of the drawing the person is leaving.
        self.commit_pending_text();
        let outgoing = self.session.document_version();
        let (tx, done) = channel();
        let wake = ctx.clone();
        let reader = self.opening.reader;
        // The stencils the window has open are opened in the session this thread makes, as the window holds them where their files are as they were (`stencil_files.rs`).
        let stencils = self.stencil_paths();
        let reading = Reading::begin(&self.opening.readers);
        let name_for_job = path.clone();
        let spawned = self.run_in_background("diacraft-open", move || {
            // Counted until the thread ends, even if nobody is waiting for its answer any more. The next read waits until the drawing of this one is handed over or dropped.
            let (_reading, _turn) = (reading, Turn::begin());
            let outcome = guard::catch_panic(|| {
                let read = match kind {
                    OpenKind::Open { edit_template } => reader(&path, edit_template),
                    OpenKind::NewFromTemplate => new_from_template_in_new_session(&path),
                    OpenKind::Copy { edit_template } => read_copy_in_new_session(&path, edit_template),
                };
                read.map(|mut opened| {
                    opened.stencil_notes = crate::stencils::stencil_files::reopen(&mut opened.session, &stencils);
                    // A program that waits on the control channel is told too: the answer of the open lists the stencils that were left out.
                    if !opened.stencil_notes.is_empty()
                        && let Some(answer) = opened.result.as_object_mut()
                    {
                        answer.insert("stencil_notes".to_owned(), json!(opened.stencil_notes));
                    }
                    opened
                })
            })
            .unwrap_or_else(|msg| Err(Failure::Panicked(msg)));
            // The window may have been closed, or the opening cancelled, meanwhile: there is nobody to tell, and the drawing is dropped here.
            let _ = tx.send(outcome);
            wake.request_repaint();
        });
        if spawned.is_err() {
            return Err(format!("{name} could not be opened: this build cannot read a file in the background."));
        }
        self.ui.backstage = None;
        self.opening.job = Some(OpenJob { name, outgoing, path: name_for_job, started: self.clock.now(), done, reply, origin, kind });
        ctx.request_repaint();
        Ok(())
    }

    /// Gives up on the file being opened (the Cancel button, Escape). A disk that does not answer (a network mount that hung) leaves its thread
    /// blocked and nothing can stop it; the window stops waiting for it. **What the thread brings back, if it ever does, is thrown away**: the
    /// drawing that is open stays as it is, and another file can be opened at once. A caller waiting on the control channel is told it was
    /// cancelled. → whether a file was being opened.
    pub(crate) fn cancel_open(&mut self) -> bool {
        let Some(job) = self.opening.job.take() else { return false };
        log::warn!("opening {} was cancelled after {} s", job.name, self.clock.now().saturating_sub(job.started).as_secs());
        // With a host the reading may not have begun: it is dropped. What the host keeps of the file is let go.
        self.cancel_background("diacraft-open");
        self.release_file(&job.path);
        // The receiver goes with the job, so the thread's answer has nowhere to go and is dropped when it arrives.
        if let Some(reply) = job.reply {
            let _ = reply.send(Err(format!("Opening {} was cancelled.", job.name)));
        }
        // About the opening, not the window: it goes when another drawing is shown.
        self.set_drawing_notice(&format!("Cancelled opening {}.", job.name));
        true
    }

    /// Moves opening along: starts the file given on the command line, takes the dialog's answer, and takes in a file that has been
    /// read. Runs before every frame.
    pub(crate) fn advance_open(&mut self, ctx: &Context) {
        if let Some(path) = self.opening.start.take() {
            self.open_path(ctx, path);
        }
        // A program's `window.recent {action: "open"}`: no question, nothing recorded.
        // It is read under the automation roots that were in force when the program asked.
        if let Some((path, scope)) = self.opening.queued.take()
            && let Err(message) = scope.run(|| self.start_queued_open(ctx, path))
        {
            self.set_notice(&message);
        }
        match chooser::answered(&mut self.opening.pick, ctx) {
            // Asks first if the drawing has unsaved changes: a file replaces it without a word otherwise.
            Some(Answer::Chosen(path)) => self.ask_then(ctx, crate::files::save::Then::Open(path)),
            Some(Answer::Failed) => self.set_notice(chooser_closed()),
            Some(Answer::Nothing) | None => {}
        }
        let finished = match self.opening.job.as_ref().map(|j| j.done.try_recv()) {
            None => return,
            Some(Ok(outcome)) => outcome,
            Some(Err(TryRecvError::Empty)) => {
                // The seconds on the progress card move.
                ctx.request_repaint_after(POLL);
                return;
            }
            Some(Err(TryRecvError::Disconnected)) => Err(Failure::Panicked("the reading stopped without an answer".to_owned())),
        };
        if let Some(job) = self.opening.job.take() {
            self.finish_open(job, finished);
        }
    }

    fn finish_open(&mut self, job: OpenJob, outcome: Result<Opened, Failure>) {
        // In the browser, a file whose reading needs a stencil's file that has not come (a draw.io diagram's library shapes) is kept, with what the file host holds of it, and read
        // again when the stencil's file has come or failed (`stencil_wait.rs`). The drawing on view stays as it was meanwhile.
        if let Err(Failure::Refused(EngineError::NotLoaded { stencil, .. })) = &outcome
            && self.has_stencil_host()
            && self.ui.stencil_files.open_reruns < crate::host::stencil_host::MOST_RERUNS
        {
            let stencil = stencil.clone();
            self.gather_for_open(&stencil, job.name, job.path, job.kind, job.origin, job.reply);
            return;
        }
        self.ui.stencil_files.open_reruns = 0;
        // Whatever the reading was, what the host kept of the file is not needed now: the engine has the bytes, or has refused them.
        self.release_file(&job.path);
        let outcome = match outcome {
            Ok(_) if !job.outgoing.ptr_eq(&self.session.document_version()) => Err(Failure::DrawingChanged),
            // The stencils open for editing stay open, with their changes, as `file.open` keeps them.
            Ok(mut opened) => {
                opened.session.carry_comment_author_from(&self.session);
                opened.session.carry_editable_stencils(&mut self.session).map(|()| opened).map_err(Failure::Refused)
            }
            other => other,
        };
        match outcome {
            Ok(opened) => {
                self.replace_session(opened.session);
                self.began_opened_drawing(&opened.result, Some(&job.path));
                // After the drawing's own notices are cleared: the stencils that did not open again are said beside the drawing that was read.
                if !opened.stencil_notes.is_empty() {
                    self.set_drawing_notice(&crate::stencils::stencil_files::notes_message(&opened.stencil_notes));
                }
                // What the person opened in the window goes to the top of the list of recent drawings: a drawing with a file of its own, and no template
                // made into a new drawing, no import with no file, no stencil.
                if job.origin != Origin::Program && matches!(job.kind, OpenKind::Open { .. }) {
                    self.record_recent(&job.path);
                }
                if let Some(reply) = job.reply {
                    let _ = reply.send(Ok(opened.result));
                }
            }
            Err(failure) => {
                if let Failure::Panicked(msg) = &failure {
                    log::error!("opening {} stopped on a panic: {msg}", job.name);
                }
                let gone = job.origin == Origin::Recent
                    && matches!(&failure, Failure::Refused(EngineError::CannotOpen { problem: OpenProblem::NotFound, .. }));
                let text = if gone { self.gone_words(&job.path) } else { failure_text(&job.name, &failure, self.session.document().is_some()) };
                self.opening.banner = Some(text.clone());
                // A recent drawing that is gone keeps its row, and the message offers to take it off.
                self.opening.banner_recent = gone.then(|| job.path.to_str().map(|p| (text.clone(), p.to_owned()))).flatten();
                if let Some(reply) = job.reply {
                    let message = match &failure {
                        Failure::Refused(e) => e.to_string(),
                        _ => text,
                    };
                    let _ = reply.send(Err(message));
                }
            }
        }
    }

    /// A file replaced the drawing: it shows its first page, fitted, with its View settings as the drawing holds them (`window_settings.rs`). `from` is the file, when
    /// it is known: a draw.io diagram's card says what the open did (`open_note.rs`), and the Save dialog of the drawing made of it starts in the file's folder.
    pub(crate) fn began_opened_drawing(&mut self, result: &Value, from: Option<&Path>) {
        self.drawing_replaced();
        // A copy of a file (Open a copy) is named after it until it is saved: "Copy of plan.vsdx".
        if result.get("file").and_then(|f| f.get("as_copy")).and_then(Value::as_bool) == Some(true) {
            self.recent_menu.named_copy(from.map(name_of));
        }
        // A template makes a new unnamed drawing, and is counted as one: whether it came by `file.open` of a template file or by `file.new` with a template
        // that is a file. A file that is not a template has the name of its file.
        let new_from_template = result.get("file").and_then(|f| f.get("new_from_template")).and_then(Value::as_bool) == Some(true);
        if new_from_template || result.get("template").is_some() {
            self.numbered_another_drawing();
        }
        self.ui.stencils.forget_list();
        self.showed_template_stencils(result);
        self.ui.page = None;
        self.ui.views.clear();
        self.ui.pictures.reset();
        self.ui.print.began_another_drawing();
        self.ui.backstage = None;
        self.edit_reset();
        self.clear_drawing_notice();
        // What the drawing shows: a new drawing's settings with no windows part, its drawing window's with one, and where that holds no
        // value the grid and the rulers off, the guides on, the connection points off (`window_settings.rs`).
        self.showed_drawings_window_settings();
        self.opening.banner = None;
        let file = result.get("file");
        // `file.open` lists the reader's warnings under `file`; `file.new {template}` lists them at the top of its answer (and counts them in `file`).
        let warnings: Vec<String> = file
            .and_then(|f| f.get("warnings"))
            .or_else(|| result.get("warnings"))
            .and_then(Value::as_array)
            .map(|a| a.iter().filter_map(|w| w.as_str().map(str::to_owned)).collect())
            .unwrap_or_default();
        let total = file.and_then(|f| f.get("warning_count")).and_then(Value::as_u64).unwrap_or(warnings.len() as u64);
        // An import's `warning_count` adds up the counts of every class (forty shapes are forty), and its warnings are the sentences, one for each class: the list says how many
        // sentences there are past the first twenty, not how many times something happened.
        let total = crate::files::open_note::sentences_of(result).unwrap_or(total);
        self.opening.reading = findings::from_reading(&warnings, total);
        self.opening.read_notes = (warnings, total);
        // The card of an import, and its folder, or none for any other drawing.
        self.set_import_note(result, from);
        self.set_diagram_origin(result, from);
        // In the browser, the files of the drawing's stencils are fetched now, behind everything else (`stencil_host.rs`).
        self.prefetch_stencils_of_drawing();
        // A drawing saved with Show this dialog box on file open ticked shows Refresh Data; nothing is read until the person presses Refresh.
        self.show_refresh_on_open();
    }

    /// `engine.execute file.open` from the control channel: read on a thread, answered when the reading ends. `edit_template` is the engine's own
    /// flag, carried through as it is: true opens a template file itself, to be changed; false, left out or null opens it as a new drawing made from it.
    pub(crate) fn control_open(&mut self, ctx: &Context, params: &Value, reply: Sender<ControlReply>) -> Result<(), String> {
        let object = params.as_object().ok_or("invalid parameters for `file.open`: they must be an object")?;
        if let Some(key) = object.keys().find(|k| !matches!(k.as_str(), "path" | "edit_template" | "as_copy")) {
            return Err(format!(
                "invalid parameters for `file.open`: unknown parameter `{}`; the command takes: path, edit_template, as_copy",
                shown(key, 64)
            ));
        }
        let Some(Value::String(path)) = object.get("path") else {
            return Err("invalid parameters for `file.open`: `path` must be text".to_owned());
        };
        // The engine's own optional-flag semantics: true or false, and null as left out; anything else is refused before a file is read.
        let edit_template = match object.get("edit_template") {
            None | Some(Value::Null) => false,
            Some(Value::Bool(edit)) => *edit,
            Some(_) => return Err("invalid parameters for `file.open`: `edit_template` must be true or false".to_owned()),
        };
        // Open a copy: the file read as a new drawing with no file, on the same thread and with the same answer. The two flags go together,
        // as the engine's `file.open` takes them: a template opened itself and made a copy.
        let kind = match object.get("as_copy") {
            None | Some(Value::Null | Value::Bool(false)) => OpenKind::Open { edit_template },
            Some(Value::Bool(true)) => OpenKind::Copy { edit_template },
            Some(_) => return Err("invalid parameters for `file.open`: `as_copy` must be true or false".to_owned()),
        };
        self.start_open(ctx, PathBuf::from(path), Some(reply), kind)
    }

    /// `engine.execute file.new` from the control channel with a template that is a file: read on a thread, answered when the reading ends.
    pub(crate) fn control_new_from_file(&mut self, ctx: &Context, params: &Value, reply: Sender<ControlReply>) -> Result<(), String> {
        let object = params.as_object().ok_or("invalid parameters for `file.new`: they must be an object")?;
        if let Some(key) = object.keys().find(|k| !matches!(k.as_str(), "template" | "units")) {
            return Err(format!("invalid parameters for `file.new`: unknown parameter `{}`; the command takes: template, units", shown(key, 64)));
        }
        let Some(Value::String(path)) = object.get("template") else {
            return Err("invalid parameters for `file.new`: `template` must be text".to_owned());
        };
        diacraft_engine::template::requested_units(params).map_err(|e| e.to_string())?;
        self.start_open(ctx, PathBuf::from(path), Some(reply), OpenKind::NewFromTemplate)
    }

    /// The message over the drawing area about a file that could not be opened, and the progress card while one is read.
    pub(crate) fn open_overlay(&mut self, ui: &mut Ui, t: Tokens) {
        let ctx = ui.ctx().clone();
        let area = self.ui.canvas_rect.unwrap_or_else(|| ctx.content_rect());
        if let Some((name, seconds)) = self.opening_now().map(|(n, s)| (n.to_owned(), s)) {
            let mut cancelled = false;
            let text = if seconds >= 2 { format!("Opening {name}... {seconds} s") } else { format!("Opening {name}...") };
            // A modal: while the file is read the window takes no edits from the person, and Cancel is the one thing to press.
            let modal =
                egui::Modal::new(egui::Id::unique("card_opening")).backdrop_color(t.scrim).frame(DiacraftApp::card_frame(&t)).show(&ctx, |ui| {
                    // The words wrap inside the room the area has, and Cancel sits under them, so that a long name or a narrow
                    // window cuts nothing off.
                    ui.set_max_width((area.width() - 80.0).clamp(160.0, 420.0));
                    ui.horizontal_top(|ui| {
                        ui.add(egui::Spinner::new().color(t.accent));
                        let label = ui.add(egui::Label::new(egui::RichText::new(&text).font(theme::font(size::TAB)).color(t.text)).wrap());
                        label.widget_info(|| egui::WidgetInfo::labeled(egui::Role::Label, true, &text));
                    });
                    ui.add_space(8.0);
                    ui.horizontal(|ui| {
                        crate::window::widgets::dialog_help(ui, "card_opening", None);
                        let cancel =
                            ui.add(egui::Button::new(egui::RichText::new("Cancel").font(theme::font(size::LABEL))).min_size(vec2(84.0, 26.0)));
                        self.note("opening.cancel", cancel.rect, true);
                        if cancel.screen_tip("Stop waiting for this file (Esc)").clicked() {
                            cancelled = true;
                        }
                    });
                });
            crate::dialogs::ask::keep_centred(&ctx, modal.response.rect);
            // Escape is Cancel, as in a dialog. Nothing else is under way that Escape could mean while a file is being read.
            if ctx.input_mut(|i| i.consume_key(egui::Modifiers::NONE, egui::Key::Escape)) {
                cancelled = true;
            }
            if cancelled {
                self.cancel_open();
            }
        }
        // The import card and the save note are drawn under the message when there is one, in the same place, the card first.
        let mut below = area.top() + 10.0;
        if let Some(message) = self.opening.banner.clone() {
            below = self.banner_overlay(&ctx, t, area, &message);
        }
        let both = self.save_note().is_some();
        below = self.import_note_overlay(&ctx, t, area, below, both);
        self.save_note_overlay(&ctx, t, area, below);
    }

    /// The message about a file that could not be opened (or a save, an export or a print that did not work, or the note of an `.odg`) over the top of the drawing area, or of the File view's
    /// page (`backstage.rs`), with the button that dismisses it. Gives the bottom of the card, where the save note starts.
    pub(crate) fn banner_overlay(&mut self, ctx: &Context, t: Tokens, area: Rect, message: &str) -> f32 {
        let mut dismissed = false;
        // A recent drawing that is gone: the message offers to take its row off the list.
        let gone = self.opening.banner_recent.as_ref().filter(|(said, _)| said == message).map(|(_, path)| path.clone());
        let mut remove = false;
        let shown = egui::Area::new(egui::Id::unique("open_error"))
            .order(Order::Foreground)
            .pivot(Align2::CENTER_TOP)
            .fixed_pos(area.center_top() + vec2(0.0, 10.0))
            .show(ctx, |ui| {
                Frame::new()
                    .fill(t.ribbon_fill)
                    .stroke(Stroke::new(1.0, t.notice_text))
                    .corner_radius(CornerRadius::same(6))
                    .inner_margin(Margin::symmetric(12, 8))
                    .show(ui, |ui| {
                        // The words wrap inside the room the area has, whatever its width, and the close button stays beside them.
                        let words_width = (area.width() - 40.0 - 24.0 - 30.0).clamp(120.0, 520.0);
                        ui.horizontal_top(|ui| {
                            ui.scope(|ui| {
                                ui.set_max_width(words_width);
                                let label = ui.add(egui::Label::new(egui::RichText::new(message).font(theme::font(size::TAB)).color(t.text)).wrap());
                                label.widget_info(|| egui::WidgetInfo::labeled(egui::Role::Label, true, message));
                                if gone.is_some() {
                                    ui.add_space(6.0);
                                    let words = "Remove from list";
                                    let button = ui.add(
                                        egui::Button::new(egui::RichText::new(words).font(theme::font(size::LABEL))).min_size(vec2(120.0, 24.0)),
                                    );
                                    widgets::name_button(&button, true, words);
                                    self.note("open-error.removeFromList", button.rect, true);
                                    if button.screen_tip("Take this drawing off the list of recent drawings. The file is not touched.").clicked() {
                                        remove = true;
                                    }
                                }
                            });
                            let (rect, resp) = ui.allocate_exact_size(vec2(22.0, 22.0), Sense::click());
                            widgets::name_button(&resp, true, "Dismiss message");
                            widgets::paint_button_bg(ui, rect, &resp, true, false, &t, 4);
                            let c = rect.center();
                            let ink = Stroke::new(1.4, t.text);
                            ui.painter().line_segment([c + vec2(-4.0, -4.0), c + vec2(4.0, 4.0)], ink);
                            ui.painter().line_segment([c + vec2(-4.0, 4.0), c + vec2(4.0, -4.0)], ink);
                            if resp.screen_tip("Dismiss").clicked() {
                                dismissed = true;
                            }
                            self.note("open-error.dismiss", rect, true);
                        });
                    })
                    .response
                    .rect
                    .bottom()
            });
        if dismissed {
            self.opening.banner = None;
        }
        if remove && let Some(path) = gone {
            // The person's Remove from list, through the window's command: it writes the list at once, and the message goes with the row.
            if let Err(e) = self.execute("window.recent", &json!({"action": "remove", "path": path})) {
                self.set_notice(&e.to_string());
            }
        }
        shown.inner + 8.0
    }
}

/// Reads the file at `path` as a copy, a new drawing with no file, in a session of its own (Open a copy).
fn read_copy_in_new_session(path: &Path, edit_template: bool) -> Result<Opened, Failure> {
    let text = path.to_str().ok_or(Failure::NotText)?;
    let mut session = Session::new();
    let result = session.execute("file.open", &json!({ "path": text, "as_copy": true, "edit_template": edit_template })).map_err(Failure::Refused)?;
    Ok(Opened { session, result, stencil_notes: Vec::new() })
}

/// Makes a new drawing from the template file at `path` in a session of its own (`file.new {template}`): the file is read here, off the window's thread.
fn new_from_template_in_new_session(path: &Path) -> Result<Opened, Failure> {
    let text = path.to_str().ok_or(Failure::NotText)?;
    let mut session = Session::new();
    let result = session.execute("file.new", &json!({ "template": text })).map_err(Failure::Refused)?;
    Ok(Opened { session, result, stencil_notes: Vec::new() })
}

/// The file's name for a message: no folders, escaped, cut short.
pub(crate) fn name_of(path: &Path) -> String {
    let name = path.file_name().map_or_else(|| path.to_string_lossy().into_owned(), |n| n.to_string_lossy().into_owned());
    shown(&name, NAME_CHARS)
}

/// What a person is told when `name` could not be opened for this `problem`, in words and without the reader's own text.
pub fn refusal_text(name: &str, problem: OpenProblem) -> String {
    match problem {
        OpenProblem::NotFound => format!("{name} was not found. It may have been moved, renamed or deleted."),
        OpenProblem::Denied => format!("{name} could not be opened: this account is not allowed to read it."),
        OpenProblem::NotAFile => format!("{name} is not a file: it is a folder or a device."),
        OpenProblem::FileTooLarge => format!("{name} is too large to open."),
        OpenProblem::OutOfMemory => format!("There is not enough memory to open {name}."),
        OpenProblem::Unreadable => format!("{name} could not be read from the disk."),
        OpenProblem::NotAPackage => {
            format!(
                "{name} is not a drawing file DiaCraft can open. It opens .diacraft, .diacraft-stencil and .diacraft-template files, .vsdx, .vsdm, .vssx, .vssm, .vstx and .vstm files, OpenDocument drawings and templates (.odg, .otg and .fodg), legacy XML drawings, stencils and templates (.vdx, .vsx and .vtx), .drawio and .dio files, scene JSON drawings (.excalidraw and .json), DOT graphs (.dot and .gv), GraphML graphs (.graphml), BPMN process models (.bpmn), and Mermaid flowcharts (.mmd and .mermaid)."
            )
        }
        OpenProblem::TooBig => format!("{name} is too big to open safely: it holds more than DiaCraft will read."),
        OpenProblem::Damaged => format!("{name} is damaged, so DiaCraft cannot read it."),
        OpenProblem::NotGranted => {
            format!("{name} could not be opened: it is outside the folders this window's control channel may read (--automation-read-root).")
        }
    }
}

/// What a person is told when `name` could not be opened for this `problem`, as [`refusal_text`] says it, **except for a `.diacraft` file the engine refuses for a reason that is
/// not that the file is no drawing**: one made by a newer version of the format, or one that needs a part this DiaCraft does not know. The engine reports both as
/// [`OpenProblem::NotAPackage`] and says which in its own words (they begin `made by a newer DiaCraft (format 2.0)` and `the file needs a part`, the words of the format's
/// section 2.4), and a person is told so: the file is not damaged and is no wrong kind, and a newer DiaCraft opens it. **A damaged legacy XML drawing** says what is wrong, with the line and the column.
pub(crate) fn refusal_words(name: &str, problem: OpenProblem, engine_words: &str) -> String {
    if problem == OpenProblem::NotAPackage {
        if let Some(rest) = engine_words.strip_prefix("made by a newer DiaCraft") {
            // ` (format 2.0): ...`: the version, when it is the plain numbers it is.
            let version = rest
                .strip_prefix(" (format ")
                .and_then(|after| after.split_once(')'))
                .map(|(version, _)| version)
                .filter(|version| version.len() <= 24 && !version.is_empty() && version.chars().all(|c| c.is_ascii_digit() || c == '.'))
                .map_or_else(String::new, |version| format!(" (format {version})"));
            return format!(
                "{name} was made by a newer DiaCraft{version}, which this DiaCraft cannot open. It is not damaged: a newer DiaCraft opens it."
            );
        }
        if engine_words.starts_with("the file needs a part") {
            return format!(
                "{name} needs a part that this DiaCraft does not know, so it cannot be opened. It is not damaged: a newer DiaCraft may open it."
            );
        }
    }
    // A file named as a legacy XML type that holds no XML says so, in the engine's words: the same words the command line gives.
    if problem == OpenProblem::NotAPackage && engine_words == diacraft_engine::legacyxmlfile::NO_XML {
        return format!("{name} cannot be read: {engine_words}.");
    }
    // A Mermaid flowchart, a DOT graph, a GraphML graph or a BPMN model says why it is refused in its own words: a person can mend a text file.
    if diacraft_engine::mermaidfile::is_refusal(name, engine_words)
        || diacraft_engine::dotfile::is_refusal(name, engine_words)
        || diacraft_engine::graphmlfile::is_refusal(name, engine_words)
        || diacraft_engine::bpmnfile::is_refusal(name, engine_words)
    {
        return engine_words.to_owned();
    }
    // A legacy XML drawing says what is wrong with it and where, in the engine's words: a person can mend a text file.
    if problem == OpenProblem::Damaged
        && let Some(what) = engine_words.strip_prefix(diacraft_engine::legacyxmlfile::DAMAGED)
    {
        return format!("{name} cannot be read: {what}.");
    }
    refusal_text(name, problem)
}

/// The whole message for a failure: what happened, and that the drawing that was open is still open.
fn failure_text(name: &str, failure: &Failure, had_document: bool) -> String {
    let what = match failure {
        Failure::Refused(EngineError::CannotOpen { problem, msg, .. }) => refusal_words(name, *problem, msg),
        Failure::Refused(EngineError::Internal { .. }) | Failure::Panicked(_) => {
            format!("DiaCraft met an internal problem while opening {name}, so it was not opened. Please report this bug.")
        }
        Failure::Refused(other) => format!("{name} could not be opened: {other}"),
        Failure::NotText => format!("{name} could not be opened: its name is not text DiaCraft can use."),
        Failure::DrawingChanged => {
            return format!("The drawing changed while {name} was opening. DiaCraft kept your current drawing. Choose the file again to open it.");
        }
    };
    if had_document { format!("{what} The drawing that was open is still open.") } else { what }
}

#[cfg(test)]
#[path = "../../../../unit-tests/crates/ui-egui/src/files/file_open/tests.rs"]
mod tests;
