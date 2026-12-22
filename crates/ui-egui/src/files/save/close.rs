//! The questions about master windows and stencils open for editing: what the window asks about besides the drawing, and the saves it makes of them.
//!
//! A close asks about each master window with unsaved changes behind the document in front, then the drawing, then each stencil with unsaved changes. What takes the drawing's place (New, Open, a row
//! of the recent drawings, Open a copy) asks about each master window of the drawing with unsaved changes, in front or behind, then the drawing: the stencils stay open, with their master windows. Save
//! of a master window puts its changes into the master, so that what the master belongs to is unsaved and is asked about after. A Don't Save is kept until something is asked for anew, so that Cancel
//! at a later question loses nothing. Save writes a stencil to its file, or asks for one with the Save dialog, and a browser hands the file over; a stencil of My Shapes is written to the store. A
//! program is not asked: what would replace the drawing while a master window of it is open is refused in the engine's words.

use std::path::{Path, PathBuf};

use diacraft_engine::file_access::ScopeHandle;
use diacraft_engine::{CommandSpec, EditableStencil, EngineError, MasterWindow, find_command, shown};
use egui::Context;
use serde_json::{Value, json};

use super::{STENCIL_EXTENSION, Then, save_failure_of, save_notes, sentence};
use crate::app::DiacraftApp;
use crate::dialogs::ask::{Replacing, SaveAgain, is_there};
use crate::files::file_open::{OpenKind, Origin};
use crate::files::save_kinds::{SaveRequest, save_kinds};
use crate::host::file_host::Purpose;

/// The most characters of a stencil's title that a card shows.
const TITLE_SHOWN: usize = 64;

/// What the question about unsaved changes is about.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub(crate) enum Subject {
    #[default]
    Drawing,
    /// A master window: its id in `document.list`, and what the window calls it.
    Master { id: String, title: String },
    /// A stencil open for editing: its id in `stencil.list`, and what the window calls it.
    Stencil { id: String, title: String },
}

/// What the window keeps of the questions it asks one after another.
#[derive(Debug, Default)]
pub(crate) struct Closing {
    /// What the card on the screen is about.
    pub(crate) about: Subject,
    /// The person said Don't Save to the drawing.
    drawing_discarded: bool,
    /// The master windows and the stencils the person said Don't Save to, by their ids.
    discarded: Vec<String>,
    /// The stencil a Save dialog or the name card is open for; `None` when it is open for the drawing.
    pub(crate) picking: Option<String>,
    /// The stencils that were written, and whose files the browser did not hand over.
    pub(crate) undelivered: Vec<String>,
}

/// What the window keeps of a stencil for the save it makes of it.
struct Held {
    file: Option<PathBuf>,
    in_my_shapes: bool,
    title: String,
}

impl Closing {
    /// Forgets the Don't Save answers: something is asked for anew.
    fn forget_answers(&mut self) {
        self.drawing_discarded = false;
        self.discarded.clear();
    }

    /// Forgets the Don't Save said to the drawing: another one has taken its place.
    pub(crate) fn forget_the_drawings_answer(&mut self) {
        self.drawing_discarded = false;
    }

    fn discards(&self, id: &str) -> bool {
        self.discarded.iter().any(|d| d == id)
    }
}

impl DiacraftApp {
    /// The engine's answer to whether its command `spec` can run now, but for File > New and File > Open: a master window does not stop them in the window, which asks about each one that it would
    /// lose before the drawing is replaced. The engine cannot ask, and refuses.
    pub(crate) fn engine_verdict(&self, spec: &CommandSpec) -> Result<(), String> {
        if matches!(spec.id, "file.new" | "file.open") { Ok(()) } else { (spec.enabled)(self.session()) }
    }

    /// Refuses a program's `cmd`, which replaces the drawing and asks nothing, while the engine would refuse its own: in the engine's words.
    pub(crate) fn refuse_replacing(&self, cmd: &str) -> diacraft_engine::Result<()> {
        let enabled = find_command("file.open").map_or(Ok(()), |spec| (spec.enabled)(self.session()));
        enabled.map_err(|reason| EngineError::Disabled { cmd: cmd.to_owned(), reason })
    }

    /// The open a program queued for this frame (`window.recent`, a drawing's row of `window.search`): refused if a master window has come to stand in its way.
    pub(crate) fn start_queued_open(&mut self, ctx: &Context, path: PathBuf) -> Result<(), String> {
        self.refuse_replacing("file.open").map_err(|e| e.to_string())?;
        self.start_open_as(ctx, path, None, OpenKind::Open { edit_template: false }, Origin::Program)
    }

    /// Before the person's new drawing is made: the master windows of the drawing, asked about by now, close without Update, and the drawing comes in front of a stencil's window, which stays. The
    /// engine makes no drawing while one is open.
    pub(crate) fn close_the_drawings_windows(&mut self) -> diacraft_engine::Result<()> {
        let windows: Vec<String> = self.session.master_windows().filter(|window| window.of_drawing).map(|window| window.id).collect();
        for id in windows {
            self.execute("master.close", &json!({"document": id, "update": false}))?;
        }
        if self.session.master_windows().any(|window| window.in_front) {
            self.execute("document.activate", &json!({"document": "drawing"}))?;
        }
        Ok(())
    }

    /// The person's New: `file.new` with `params`, and the File view closes on the drawing it made.
    pub(super) fn new_drawing(&mut self, params: &Value) {
        match self.close_the_drawings_windows().and_then(|()| self.execute("file.new", params)) {
            Ok(_) => self.ui.backstage = None,
            Err(e) => self.set_notice(&e.to_string()),
        }
    }

    /// The stencils that closing the window would lose changes of: those with unsaved changes, and those whose file the browser has not handed over.
    fn unsaved_stencils(&self) -> impl Iterator<Item = EditableStencil<'_>> {
        self.session.editable_stencils().filter(|stencil| {
            stencil.unsaved
                || self.saving.closing.undelivered.iter().any(|id| id == stencil.id)
                || self.stencil_delivery_pending() == Some(stencil.id)
        })
    }

    /// The master windows that `then` would lose the changes of: for the close those behind the document in front, as one in front is asked about with the drawing; for what takes the drawing's
    /// place every one of the drawing's.
    fn windows_lost_by(&self, then: &Then) -> impl Iterator<Item = MasterWindow<'_>> {
        let closing = *then == Then::Close;
        self.session.master_windows().filter(move |window| window.unsaved && if closing { !window.in_front } else { window.of_drawing })
    }

    /// Whether closing the window, or leaving its page, would lose changes: a master window's, the drawing's (the window in front may be clean while the drawing is not), or a stencil's.
    pub(crate) fn has_unsaved_work(&self) -> bool {
        self.windows_lost_by(&Then::Close).next().is_some() || self.drawing_has_unsaved_work() || self.unsaved_stencils().next().is_some()
    }

    /// Whether what the window holds of the drawing has changes that would be lost, whichever document is in front: its own, or a change of the window in front.
    pub(crate) fn drawing_has_unsaved_work(&self) -> bool {
        self.is_dirty() || self.session.drawing_is_dirty()
    }

    /// What `then` would lose, and so what the question before it is about: a master window's changes, then the drawing's, and for the close a stencil's after them. `None` when nothing is lost,
    /// and when the person has said Don't Save to what would be.
    pub(super) fn lost_by(&self, then: &Then) -> Option<Subject> {
        if let Some(window) = self.windows_lost_by(then).find(|window| !self.saving.closing.discards(&window.id)) {
            return Some(Subject::Master { title: shown(window.title, TITLE_SHOWN), id: window.id });
        }
        // What takes the drawing's place takes the drawing's own changes: what the window in front holds was asked about above, or stays with its stencil.
        let drawing =
            if *then == Then::Close { self.drawing_has_unsaved_work() } else { self.session.drawing_is_dirty() || self.saving.delivery_failed };
        if drawing && !self.saving.closing.drawing_discarded {
            return Some(Subject::Drawing);
        }
        if *then != Then::Close {
            return None;
        }
        self.unsaved_stencils()
            .find(|stencil| !self.saving.closing.discards(stencil.id))
            .map(|stencil| Subject::Stencil { id: stencil.id.to_owned(), title: shown(stencil.title, TITLE_SHOWN) })
    }

    /// Puts the question about `then` on the screen, if it would lose changes. → whether it did.
    pub(super) fn raise_question(&mut self, then: &Then) -> bool {
        let Some(about) = self.lost_by(then) else { return false };
        self.saving.closing.about = about;
        self.saving.asking = Some(then.clone());
        self.saving.asking_scope = ScopeHandle::capture();
        true
    }

    /// Does `then`, after asking first if it would lose changes: the drawing's, a master window's, and for the close those of the stencils open for editing. A label being typed is sent first, so it
    /// counts (M1). **While a card is waiting for its answer another is not raised over it** (as `watch_close` does not): the card on the screen is answered first, and what was asked now is said not to
    /// have been done, so that a card a request raised keeps the place, and the roots, it was raised with. No Don't Save given for an earlier request counts for this one.
    pub(crate) fn ask_then(&mut self, ctx: &Context, then: Then) {
        if !self.a_card_waits() {
            self.forget_close_answers();
        }
        self.ask_on(ctx, then);
    }

    /// A close the person asks for anew: the answers of an earlier one are forgotten.
    pub(crate) fn forget_close_answers(&mut self) {
        self.saving.closing.forget_answers();
    }

    /// Don't Save: what was asked about is let go, and `then` goes on to the next question, or is done.
    pub(super) fn discard_and_go_on(&mut self, ctx: &Context) {
        let Some(then) = self.saving.asking.take() else { return };
        match self.saving.closing.about.clone() {
            Subject::Drawing => self.saving.closing.drawing_discarded = true,
            Subject::Master { id, .. } | Subject::Stencil { id, .. } => self.saving.closing.discarded.push(id),
        }
        self.ask_on(ctx, then);
    }

    /// The answer Save to the question about the master window `id`: its changes go into the master (Update), which closes the window, and `then` goes on to what that left unsaved.
    pub(super) fn answer_master_save(&mut self, ctx: &Context, id: &str, title: &str) {
        let Some(then) = self.saving.asking.take() else { return };
        // Saved or closed by a program while the card was up: `then` goes on to what is left.
        if self.session.master_windows().any(|window| window.id == id && window.unsaved)
            && let Err(e) = self.execute("master.close", &json!({"document": id, "update": true}))
        {
            if let Then::Open(path) = &then {
                // The browser staged these bytes for the Open that was waiting on this.
                self.release_file(path);
            }
            self.tell_save_failure(save_failure_of("master", title, &e));
            return;
        }
        self.ask_on(ctx, then);
    }

    /// Keeps `then` until the save that is starting has worked, with the automation roots in force now.
    pub(super) fn wait_on_save(&mut self, then: Then) {
        self.saving.after = Some(then);
        self.saving.after_scope = ScopeHandle::capture();
    }

    /// The save has worked: what waited on it goes on, under the automation roots it was asked for under. It is a later frame, which may be under none.
    pub(super) fn go_on_after_save(&mut self, ctx: &Context) {
        let scope = std::mem::take(&mut self.saving.after_scope);
        if let Some(then) = self.saving.after.take() {
            scope.run_beneath(|| self.ask_on(ctx, then));
        }
    }

    /// The heading and the words of the card about the master window or the stencil called `title`; `words` say why it is asked.
    pub(super) fn side_question(title: &str, words: &str) -> (String, String) {
        (format!("Do you want to save changes to {title}?"), format!("{words} Changes that are not saved will be lost."))
    }

    fn held_stencil(&self, id: &str) -> Option<Held> {
        self.session.editable_stencils().find(|stencil| stencil.id == id).map(|stencil| Held {
            file: stencil.file.map(Path::to_path_buf),
            in_my_shapes: stencil.in_my_shapes,
            title: shown(stencil.title, TITLE_SHOWN),
        })
    }

    /// The answer Save to the question about the stencil `id`: to its file, or to a file the Save dialog gives, and then the close goes on.
    pub(super) fn answer_stencil_save(&mut self, ctx: &Context, id: &str) {
        let Some(then) = self.saving.asking.take() else { return };
        // Saved or closed by a program while the card was up: the close goes on to what is left.
        if !self.unsaved_stencils().any(|stencil| stencil.id == id) {
            self.ask_on(ctx, then);
            return;
        }
        self.wait_on_save(then);
        if self.held_stencil(id).is_some_and(|held| held.file.is_some()) {
            self.save_stencil_in_place(ctx, id, false);
        } else {
            self.save_stencil_as(ctx, id);
        }
    }

    /// `stencil.save`, with `force` when the person has said to overwrite a file that changed on the disk.
    pub(crate) fn save_stencil_in_place(&mut self, ctx: &Context, id: &str, force: bool) {
        match self.execute("stencil.save", &json!({"stencil": id, "force": force})) {
            Ok(done) => self.after_stencil_save(ctx, id, &done),
            Err(EngineError::ChangedOnDisk { .. }) => self.ask_changed(ctx, SaveAgain::Stencil { id: id.to_owned() }),
            Err(e) => self.stencil_save_failed(id, &e),
        }
    }

    /// Asks for the file of the stencil `id`: its title with `.diacraft-stencil`, the types a stencil is saved as, starting in the folder of My Shapes where there is one.
    pub(crate) fn save_stencil_as(&mut self, ctx: &Context, id: &str) {
        let Some(held) = self.held_stencil(id) else {
            self.saving.after = None;
            return;
        };
        if self.save_dialog_open() || self.name_card_open() || self.refuse_while_a_file_dialog_is_open() {
            self.saving.after = None;
            return;
        }
        let request = SaveRequest {
            name: format!("{}.{STENCIL_EXTENSION}", held.title),
            kinds: save_kinds(STENCIL_EXTENSION, true, |_| true),
            directory: self.session.my_shapes_folder().map(Path::to_path_buf),
        };
        self.saving.closing.picking = Some(id.to_owned());
        self.choose_file_to_save(ctx, request, Purpose::SaveStencil);
        // No dialog could be opened: nothing will come back, and nothing is waiting.
        if !self.save_dialog_open() && !self.name_card_open() {
            self.saving.closing.picking = None;
            self.saving.after = None;
        }
    }

    /// Writes the stencil to the file the Save dialog returned. A name with no file type gets the stencil's own, and a file that is there under that name is asked about.
    pub(crate) fn save_stencil_to(&mut self, ctx: &Context, id: &str, path: PathBuf) {
        let Some(text) = path.to_str() else {
            self.opening.banner = Some("That file name is not text DiaCraft can use, so the stencil was not saved.".to_owned());
            self.saving.after = None;
            return;
        };
        if path.extension().is_some() {
            self.save_stencil_text(ctx, id, text, false);
            return;
        }
        let named = format!("{text}.{STENCIL_EXTENSION}");
        if matches!(is_there(&named), Ok(true)) {
            self.saving.replacing = Some(Replacing::Stencil { id: id.to_owned(), path: named });
            self.saving.replacing_scope = ScopeHandle::capture();
            ctx.request_repaint();
        } else {
            self.save_stencil_text(ctx, id, &named, false);
        }
    }

    /// `stencil.save_as` to `text`, with `force` when the person has said to overwrite the stencil's own file that changed on the disk.
    pub(crate) fn save_stencil_text(&mut self, ctx: &Context, id: &str, text: &str, force: bool) {
        match self.execute("stencil.save_as", &json!({"stencil": id, "path": text, "force": force})) {
            Ok(done) => self.after_stencil_save(ctx, id, &done),
            Err(EngineError::ChangedOnDisk { .. }) => self.ask_changed(ctx, SaveAgain::StencilAs { id: id.to_owned(), path: text.to_owned() }),
            Err(e) => self.stencil_save_failed(id, &e),
        }
    }

    /// The engine wrote the stencil: say so, hand it over in a browser, and go on with what the question was about.
    fn after_stencil_save(&mut self, ctx: &Context, id: &str, done: &Value) {
        let Some(held) = self.held_stencil(id) else {
            self.saving.after = None;
            return;
        };
        let name = held.file.as_deref().and_then(Path::file_name).map_or(held.title, |n| shown(&n.to_string_lossy(), TITLE_SHOWN));
        let (head, suffix) = (format!("Saved {name}."), save_notes(done, &name));
        self.opening.banner = None;
        // Writing it in the browser is not a save to a file: the host hands it over, except for a stencil of My Shapes, which the store keeps.
        if let Some(path) = held.file.filter(|_| self.has_file_host() && !held.in_my_shapes) {
            self.set_notice(&format!("Saving {name}…"));
            self.hand_over_stencil(ctx, &path, &head, suffix.trim(), id);
            return;
        }
        self.saving.closing.undelivered.retain(|other| other != id);
        self.set_notice(&format!("{head}{suffix}"));
        self.go_on_after_save(ctx);
    }

    /// The browser's answer to the hand-over of a stencil's file. One it did not hand over is unsaved still, and the close that waited on it is called off.
    pub(crate) fn finish_stencil_delivery(&mut self, ctx: &Context, id: &str, failure: Option<&str>) {
        self.saving.closing.undelivered.retain(|other| other != id);
        let Some(why) = failure else {
            self.go_on_after_save(ctx);
            return;
        };
        self.saving.closing.undelivered.push(id.to_owned());
        self.set_notice("The stencil was not saved to a file.");
        self.tell_save_failure(format!("The file could not be handed over. {} The stencil is still open and not saved.", sentence(why)));
    }

    fn stencil_save_failed(&mut self, id: &str, error: &EngineError) {
        let title = self.held_stencil(id).map_or_else(|| "The stencil".to_owned(), |held| held.title);
        self.tell_save_failure(save_failure_of("stencil", &title, error));
    }
}
