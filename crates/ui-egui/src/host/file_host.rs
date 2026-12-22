//! Files in a window that has no file system and no threads of its own: the browser.
//!
//! On the desktop the window asks the app's native dialog for a path (`FilePicker`, `SavePicker`, `ExportPicker`, each on a thread of its
//! own), the engine reads and writes that path, and a file is read and made on a thread so that the window is never held. In a browser a
//! file is chosen by a control the page makes, its bytes arrive later, a result is handed over as a download or a write to a file the person
//! chose, and work on the page's one thread holds the page. So the window is given a [`FileHost`] (`DiacraftApp::with_file_host`), the
//! page's side of all this, and the rest of the window is the same code: a chosen file is a path in the engine's memory
//! ([`diacraft_engine::memfs`], [`place`]), what a command wrote there is handed over ([`FileHost::deliver`]), a save the host cannot name is
//! named in a card of the window's ([`NameCard`]), and work is done one frame after the progress card ([`DiacraftApp::run_in_background`]).
//! `docs/web-app.md`, "Files in the browser", gives the budgets; the tests of this flow run on the desktop with a host of their own.

mod delivery;
mod dropped_file;
mod name_card;
mod purpose;
mod want;

pub use dropped_file::DroppedFile;
pub use want::Want;

pub(crate) use name_card::NameCard;
pub(crate) use purpose::Purpose;

use std::cell::Cell;
use std::path::{Path, PathBuf};
use std::sync::Arc;
use std::sync::mpsc::{Receiver, channel};
use std::time::Duration;

use diacraft_engine::file::ExcalidrawExport;
use diacraft_engine::file_access::ScopeHandle;
use egui::{Context, Id, Key, Modifiers, vec2};

use crate::app::DiacraftApp;
use crate::files::chooser::Chooser;
use crate::files::file_dialog::FileDialog;
use crate::files::save_kinds::{DRAWIO_EXTENSION, DRAWIO_PNG, DRAWIO_SVG, EXCALIDRAW_EXTENSION, SaveKind, SaveRequest, kind_of};
use crate::window::theme::{self, Tokens, size};

thread_local! {
    static PLACES: Cell<u64> = const { Cell::new(0) };
}

/// The longest name a place keeps, in bytes: a browser's file name can be any length, and a path is no place for a megabyte.
const NAME_BYTES: usize = 160;

/// The height of the list of kinds in the name card: thirteen rows of a radio button, the most kinds a save is offered.
const KINDS_HEIGHT: f32 = 334.0;

/// The frames that are drawn between work being asked for and being done: one at least, so the progress card is on the screen before the page is held.
const FRAMES_BEFORE_WORK: u64 = 2;

/// The most export/print deliveries and deferred jobs the window keeps. The drawing's save has one slot of its own.
const MOST_PENDING: usize = 16;

/// How a host handed a file over.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Delivered {
    /// The browser downloaded it.
    Downloaded,
    /// It was written to the file the person chose.
    Wrote,
    /// It could not be written to the file the person chose (the reason, in words) and was downloaded instead.
    Fallback(String),
}

/// The page's side of the window's files. Every call returns at once: an answer that needs the person or the browser comes later, on the channel, and the host wakes the window (`Context::request_repaint`)
/// when it has sent it.
pub trait FileHost: Send + Sync {
    /// Asks the person to choose a file for `want`. The answer is the path in the engine's memory the file was put at ([`place`]), or `None` when nothing was chosen. A file that cannot be
    /// taken (it is past what a read may hold, it could not be read) is told in words through [`FileHost::refusals`] and is `None`.
    fn choose(&self, ctx: &Context, want: Want) -> Receiver<Option<PathBuf>>;

    /// Whether the host has a dialog of its own to name a file to save to (the File System Access API): if it has not, the window asks for the name itself ([`NameCard`]).
    fn names_saves(&self) -> bool {
        false
    }

    /// Asks the person, with the host's own dialog, where to save: the name to start with and the kinds offered, **the first the one selected**. The answer is the path in the engine's
    /// memory ([`place`]) with the name the person chose, or `None` when nothing was chosen. Called only when [`FileHost::names_saves`] says so.
    fn choose_save(&self, ctx: &Context, request: &SaveRequest) -> Receiver<Option<PathBuf>> {
        let _ = (ctx, request);
        let (_, never) = channel();
        never
    }

    /// Hands over what a command wrote at `path` in the engine's memory: the host takes the bytes out and downloads them, or writes them to the file the person chose for this path. The answer
    /// says how it went. The window gives up on a save of the drawing that has no answer after a time, and the person may save again: **a host that is still writing the file then must not finish
    /// after the newer save of the same path**, which would leave the older drawing in the file.
    fn deliver(&self, ctx: &Context, path: &Path) -> Receiver<Result<Delivered, String>>;

    /// The window has given up on the hand-over of the drawing's own file at `path` (the host gave no answer in time): **whatever the host answers to it later, it writes nothing**. A write that has
    /// not begun is never begun, one that is open is aborted (the file is left as it was), and a file that cannot be written is not downloaded instead. A download the browser has begun is out of reach.
    /// A host that finishes a hand-over before it returns from [`FileHost::deliver`] has nothing to stop.
    fn give_up(&self, path: &Path) {
        let _ = path;
    }

    /// The files dropped on the page since the last call, each already put in the engine's memory ([`place`]), the first dropped first.
    fn dropped(&self) -> Vec<DroppedFile>;

    /// What the host has to say of a file it could not take (one dropped, or chosen), in words for the person; each is said once.
    fn refusals(&self) -> Vec<String>;

    /// Lets go of whatever the host keeps for `path`: the file in memory that was not opened, the handle to the file a save writes in place.
    fn release(&self, path: &Path);
}

/// A file handed to the host, and what to say when it has been delivered.
struct Delivery {
    /// The first sentence of what the save, export or print said ("Saved plan.vsdx."), which the way the file was delivered follows.
    head: String,
    /// What the save said after that (a note about the file), which follows the way it was delivered.
    tail: String,
    rx: Receiver<Result<Delivered, String>>,
}

/// Work to do on the page's thread, and the frame it may be done from.
struct Deferred {
    /// The name `run_in_background` was given: what `cancel_background` finds the job by.
    name: String,
    from_frame: u64,
    body: Box<dyn FnOnce() + Send>,
}

/// What the window keeps of files in a place with no file system.
#[derive(Default)]
pub(crate) struct Hosting {
    pub(crate) host: Option<Arc<dyn FileHost>>,
    card: Option<NameCard>,
    /// The current drawing's save, or a stencil's, which must finish before the drawing can be replaced.
    save_delivery: Option<delivery::SaveDelivery>,
    deliveries: Vec<Delivery>,
    deferred: Vec<Deferred>,
    /// Files dropped on the page that have not had their turn.
    drops: std::collections::VecDeque<DroppedFile>,
    /// The drawings a drop handed to the open, kept until the next drop: one the person cancelled is let go then.
    handed: Vec<PathBuf>,
}

impl DiacraftApp {
    /// Gives the window the page's side of its files ([`FileHost`]). With one, the window opens, saves, exports and prints with no dialog of the desktop's and no thread: the file controls work.
    pub fn with_file_host(mut self, host: Arc<dyn FileHost>) -> DiacraftApp {
        self.hosting.host = Some(host);
        self
    }

    /// Whether the window has a host for files.
    pub fn has_file_host(&self) -> bool {
        self.hosting.host.is_some()
    }

    /// Asks the host to choose a file for `want`. `None` when the window has no host.
    pub(crate) fn host_choose(&self, ctx: &Context, want: Want) -> Option<Receiver<Option<PathBuf>>> {
        self.hosting.host.as_ref().map(|host| host.choose(ctx, want))
    }

    /// Whether the name card is on the screen for `purpose`.
    pub(crate) fn name_card_for(&self, purpose: Purpose) -> bool {
        self.hosting.card.as_ref().is_some_and(|card| card.purpose == purpose)
    }

    /// Whether the name card is on the screen.
    pub fn name_card_open(&self) -> bool {
        self.hosting.card.is_some()
    }

    /// Closes the name card when what it names is the drawing's (a stencil's file is not). → whether it did.
    pub(crate) fn close_name_card_of_the_drawing(&mut self) -> bool {
        self.hosting.card.take_if(|card| card.purpose != Purpose::SaveStencil).is_some()
    }

    /// Runs `body` where the window runs its slow work: **on a thread of its own on the desktop**, and **on the page's thread, once the window has drawn what it is doing, with a host** (a browser has no
    /// thread to give). `name` is the thread's. A body that cannot be started is an error, as a thread that will not start is.
    ///
    /// **The automation roots in force where the work is asked for go with it** (`file_access::ScopeHandle`): a file a control request has read, an export or a print it asks for
    /// is read or written under the roots the request had, on the thread it is given or on the page's, and the work the person starts is under none.
    pub(crate) fn run_in_background(&mut self, name: &str, body: impl FnOnce() + Send + 'static) -> std::io::Result<()> {
        let scope = ScopeHandle::capture();
        let body = move || scope.run(body);
        if self.hosting.host.is_none() {
            return std::thread::Builder::new().name(name.to_owned()).spawn(body).map(|_| ());
        }
        if self.hosting.deferred.len() >= MOST_PENDING {
            return Err(std::io::Error::other("too much work is waiting"));
        }
        self.hosting.deferred.push(Deferred {
            name: name.to_owned(),
            from_frame: self.frames.saturating_add(FRAMES_BEFORE_WORK),
            body: Box::new(body),
        });
        Ok(())
    }

    /// Drops the work `run_in_background` was given under `name` that has not begun (a file whose opening was cancelled before it was read). Work that is under way on a thread cannot be stopped, and
    /// work done on the page's thread cannot be interrupted: this is for what is still waiting. What the work held (a read's count) is let go with it.
    pub(crate) fn cancel_background(&mut self, name: &str) {
        self.hosting.deferred.retain(|job| job.name != name);
    }

    /// Lets go of what the host keeps for `path`, if the window has a host.
    pub(crate) fn release_file(&self, path: &Path) {
        if let Some(host) = &self.hosting.host {
            host.release(path);
        }
    }

    /// Does the work that has waited long enough: one job in a frame, so that what the first leaves (a card that says "Opening...") is drawn before the second holds the page. Runs before every frame.
    pub(crate) fn run_deferred(&mut self, ctx: &Context) {
        let due = self.hosting.deferred.first().is_some_and(|job| self.frames >= job.from_frame);
        if !due {
            if !self.hosting.deferred.is_empty() {
                ctx.request_repaint();
            }
            return;
        }
        let job = self.hosting.deferred.remove(0);
        (job.body)();
        ctx.request_repaint();
    }

    /// Takes what the host has for the window: files dropped on the page, what it could not take, and the end of what it was handing over. Runs before every frame.
    pub(crate) fn advance_host(&mut self, ctx: &Context) {
        let Some(host) = self.hosting.host.clone() else { return };
        for words in host.refusals() {
            self.opening.banner = Some(words);
        }
        let dropped = host.dropped();
        if !dropped.is_empty() {
            self.take_drops(&host, dropped);
        }
        self.advance_drops(ctx, &host);
        let mut waiting = Vec::new();
        for delivery in std::mem::take(&mut self.hosting.deliveries) {
            match delivery.rx.try_recv() {
                Ok(Ok(how)) => self.report_delivery(delivery, how),
                Ok(Err(why)) => {
                    self.opening.banner = Some(format!("The file could not be handed over: {why} The drawing was not changed."));
                }
                Err(std::sync::mpsc::TryRecvError::Empty) => waiting.push(delivery),
                Err(std::sync::mpsc::TryRecvError::Disconnected) => {
                    self.opening.banner = Some("The file could not be handed over: the browser gave no answer.".to_owned());
                }
            }
        }
        if !waiting.is_empty() {
            ctx.request_repaint_after(Duration::from_millis(250));
        }
        self.hosting.deliveries = waiting;
        self.advance_save_delivery(ctx);
    }

    fn report_delivery(&mut self, delivery: Delivery, how: Delivered) {
        let Delivery { head, tail, .. } = delivery;
        let clause = match &how {
            Delivered::Downloaded | Delivered::Fallback(_) => "Your browser has downloaded the file.",
            Delivered::Wrote => "It was written to the file you chose.",
        };
        self.set_drawing_notice(&if tail.is_empty() { format!("{head} {clause}") } else { format!("{head} {clause} {tail}") });
        if let Delivered::Fallback(why) = how {
            self.opening.banner = Some(format!(
                "The file could not be written where you chose ({}), so your browser downloaded it instead.",
                diacraft_engine::shown(&why, 160)
            ));
        }
    }

    /// Queues the files of a drop. Under a question or a file being read nothing is taken: they are let go, and said.
    fn take_drops(&mut self, host: &Arc<dyn FileHost>, dropped: Vec<DroppedFile>) {
        if self.is_modal_open() || self.save_delivery_pending() || !self.hosting.drops.is_empty() {
            for file in &dropped {
                host.release(&file.path);
            }
            self.set_notice(
                "A file dropped on the page was not opened: answer the question or wait for the file being read or saved, and drop it again.",
            );
            return;
        }
        for path in std::mem::take(&mut self.hosting.handed) {
            host.release(&path);
        }
        self.hosting.drops.extend(dropped);
    }

    /// Gives the next dropped file its turn: a picture is placed under where it was let go, a drawing opens (after the question about unsaved changes), and the ones after it wait for it.
    fn advance_drops(&mut self, ctx: &Context, host: &Arc<dyn FileHost>) {
        if self.hosting.drops.is_empty() {
            return;
        }
        // A save that the browser has not answered holds the drops back, and `advance_save_delivery` asks for the frame that sees its answer: asking for one at once, every frame, would redraw the window for as long as the write takes.
        if self.save_delivery_pending() {
            return;
        }
        if self.is_modal_open() {
            ctx.request_repaint();
            return;
        }
        let Some(file) = self.hosting.drops.pop_front() else { return };
        // CSS pixels are the window's points but for its own zoom.
        let zoom = ctx.zoom_factor().max(f32::MIN_POSITIVE);
        let at = file.at.map(|(x, y)| egui::pos2(x / zoom, y / zoom));
        match self.drop_for_person(ctx, &file.path, at) {
            crate::files::drop_files::Dropped::Opened => self.hosting.handed.push(file.path),
            // The drawing holds the picture's bytes, or it was refused: what the host kept of the file is not needed.
            _ => host.release(&file.path),
        }
        ctx.request_repaint();
    }

    /// Hands over the file a command wrote at `path`: the host takes the bytes out of the engine's memory and downloads them or writes them to the file the person chose. `head` is the first sentence of
    /// what the save said and `tail` the rest (a note about the file); what the host reports goes between them. Without a host, nothing happens: the command wrote a file on a disk.
    pub(crate) fn hand_over(&mut self, ctx: &Context, path: &Path, head: &str, tail: &str) {
        let Some(host) = self.hosting.host.clone() else { return };
        if self.hosting.deliveries.len() >= MOST_PENDING {
            // A host that has not answered sixteen files: the bytes are let go, and the person is told.
            host.release(path);
            self.opening.banner = Some(
                "The browser has not finished handing over the earlier files, so this one was not handed over. Wait, and save again.".to_owned(),
            );
            return;
        }
        let rx = host.deliver(ctx, path);
        self.hosting.deliveries.push(Delivery { head: head.to_owned(), tail: tail.to_owned(), rx });
        ctx.request_repaint();
    }

    /// Asks for the name of a file to write for `purpose`: with the host's own dialog when it has one, or with the window's card. A save's answer is taken by `advance_save`, an export's by
    /// `advance_export` and a print's by `advance_print`, through the channel the host's dialog answers on; the card's answer goes to the same place by `name_card`.
    /// → the chooser of the host's dialog, when it was asked; `None` when the card was opened (it answers itself) or the window has no host.
    pub(crate) fn ask_for_name(&mut self, ctx: &Context, purpose: Purpose, request: SaveRequest) -> Option<Chooser> {
        let host = self.hosting.host.clone()?;
        if host.names_saves() {
            let answer = host.choose_save(ctx, &request);
            let dialog = match purpose {
                Purpose::Save | Purpose::SaveStencil => FileDialog::Save,
                Purpose::Export => FileDialog::Export,
                Purpose::PrintPdf => FileDialog::Print,
            };
            return Some(self.chooser(dialog, answer).of_purpose(purpose));
        }
        if request.kinds.is_empty() {
            self.set_notice("There is no type this can be saved as.");
            return None;
        }
        self.hosting.card = Some(NameCard::new(purpose, request));
        ctx.request_repaint();
        None
    }

    /// The name card, when there is one: a heading, the name, the kinds, and Save and Cancel. Escape cancels, Enter saves.
    pub(crate) fn name_card(&mut self, ctx: &Context, t: Tokens) {
        let Some(mut card) = self.hosting.card.take() else { return };
        let screen = ctx.content_rect();
        let mut picked: Option<usize> = None;
        let mut saved = false;
        let mut cancelled = false;
        let mut seen: Vec<(String, egui::Rect, bool)> = Vec::new();
        let answer = card.answer();
        // In a window too short for the whole list the list shrinks and scrolls, and the card still fits: the rest of the card is about 240 points.
        let kinds_height = (screen.height() - 240.0).clamp(72.0, KINDS_HEIGHT);
        let modal = egui::Modal::new(Id::unique("card_name")).backdrop_color(t.scrim).frame(Self::card_frame(&t)).show(ctx, |ui| {
            ui.set_max_width((screen.width() - 80.0).clamp(240.0, 440.0));
            let heading = card.purpose.heading();
            let label = ui.add(egui::Label::new(egui::RichText::new(heading).font(theme::font(size::TAB + 1.0)).color(t.text)).wrap());
            label.widget_info(|| egui::WidgetInfo::labeled(egui::Role::Label, true, heading));
            ui.add(
                egui::Label::new(
                    egui::RichText::new("Your browser saves the file to its downloads folder, under the name you give.")
                        .font(theme::font(size::LABEL))
                        .color(t.text_dim),
                )
                .wrap(),
            );
            ui.add_space(8.0);
            let edit = name_field(ui, t, &mut card, &mut seen);
            picked = kind_list(ui, t, &card, kinds_height, &mut seen);
            ui.add_space(10.0);
            let (save, cancel) = card_buttons(ui, answer.is_some(), &mut seen);
            saved = save;
            cancelled = cancel;
            // Enter in the name field saves, as it does in a dialog.
            if enter_saves(ui, &edit, answer.is_some()) {
                saved = true;
            }
        });
        crate::dialogs::ask::keep_centred(ctx, modal.response.rect);
        self.note_card_elements(seen);
        if card_escape(ctx) {
            cancelled = true;
        }
        choose_picked_kind(&mut card, picked);
        if self.cancel_name_card(&card, cancelled) {
            return;
        }
        if !self.save_name_card(ctx, &card, saved) {
            self.hosting.card = Some(card);
        }
    }

    fn note_card_elements(&mut self, seen: Vec<(String, egui::Rect, bool)>) {
        for (name, rect, enabled) in seen {
            self.note(name, rect, enabled);
        }
    }

    fn cancel_name_card(&mut self, card: &NameCard, cancelled: bool) -> bool {
        if !cancelled {
            return false;
        }
        // A save that waited on the name (a New, an Open or the close that asked about unsaved changes) does not happen.
        if matches!(card.purpose, Purpose::Save | Purpose::SaveStencil) {
            self.saving.after = None;
            self.saving.closing.picking = None;
        }
        true
    }

    fn save_name_card(&mut self, ctx: &Context, card: &NameCard, saved: bool) -> bool {
        if !saved {
            return false;
        }
        let Some(name) = card.answer() else { return false };
        let path = place(&name);
        // A save or an export named after the diagram the drawing was opened from is asked about first: a download may replace it.
        if matches!(card.purpose, Purpose::Save | Purpose::Export) && self.names_the_opened_diagram(&name) {
            self.saving.replacing = Some(crate::dialogs::ask::Replacing::Opened { path, export: card.purpose == Purpose::Export });
            self.saving.replacing_scope = ScopeHandle::capture();
            ctx.request_repaint();
            return true;
        }
        match card.purpose {
            Purpose::Save => self.save_to(ctx, path),
            Purpose::SaveStencil => {
                if let Some(id) = self.saving.closing.picking.take() {
                    self.save_stencil_to(ctx, &id, path);
                }
            }
            Purpose::Export => self.export_to(ctx, path),
            Purpose::PrintPdf => self.print_pdf_to(ctx, path),
        }
        true
    }

    /// The kinds an export is offered as: what the engine writes, as the desktop's dialog lists them. A diagram of every page and a scene of one come last, and only where the engine writes
    /// them for this drawing (never for a stencil).
    pub(crate) fn export_kinds(&self) -> Vec<SaveKind> {
        let mut kinds = vec![
            SaveKind { label: "PNG image (.png)", extension: "png" },
            SaveKind { label: "SVG drawing (.svg)", extension: "svg" },
            SaveKind { label: "PDF document (.pdf)", extension: "pdf" },
            SaveKind { label: "Web page (.html)", extension: "html" },
            SaveKind { label: "Presentation (.pptx)", extension: "pptx" },
        ];
        for extension in [DRAWIO_EXTENSION, DRAWIO_SVG, DRAWIO_PNG] {
            if self.session.save_as_allows(extension) {
                kinds.extend(kind_of(extension));
            }
        }
        if self.session.save_as_allows(EXCALIDRAW_EXTENSION) {
            kinds.extend(ExcalidrawExport::ALL.map(|form| SaveKind { label: form.label(), extension: form.extension() }));
        }
        kinds
    }

    /// The only kind a print to a file is offered as.
    pub(crate) fn pdf_kinds() -> Vec<SaveKind> {
        vec![SaveKind { label: "PDF document (.pdf)", extension: "pdf" }]
    }
}

fn name_field(ui: &mut egui::Ui, t: Tokens, card: &mut NameCard, seen: &mut Vec<(String, egui::Rect, bool)>) -> egui::Response {
    ui.label(egui::RichText::new("File name").font(theme::font(size::LABEL)).color(t.text_dim));
    let edit =
        ui.add(egui::TextEdit::singleline(&mut card.name).desired_width(ui.available_width()).char_limit(NAME_BYTES).font(theme::font(size::LABEL)));
    edit.widget_info(|| egui::WidgetInfo::labeled(egui::Role::TextInput, true, "name_card.name"));
    seen.push(("name_card.name".to_owned(), edit.rect, true));
    if card.fresh {
        card.fresh = false;
        edit.request_focus();
    }
    edit
}

fn kind_list(ui: &mut egui::Ui, t: Tokens, card: &NameCard, kinds_height: f32, seen: &mut Vec<(String, egui::Rect, bool)>) -> Option<usize> {
    if card.request.kinds.len() <= 1 {
        return None;
    }
    ui.add_space(6.0);
    ui.label(egui::RichText::new("Type").font(theme::font(size::LABEL)).color(t.text_dim));
    // As wide as the card, so the scroll bar is at the card's edge and not over the end of the longest label; tall enough for every kind there is (thirteen) without scrolling.
    let mut picked = None;
    egui::ScrollArea::vertical().max_height(kinds_height).auto_shrink([false, true]).id_salt("name_card_kinds").show(ui, |ui| {
        for (n, kind) in card.request.kinds.iter().enumerate() {
            let chosen = card.kind_named().unwrap_or(card.kind) == n;
            let row = ui.radio(chosen, egui::RichText::new(kind.label).font(theme::font(size::LABEL)));
            seen.push((format!("name_card.kind.{}", kind.extension), row.rect, true));
            if row.clicked() {
                picked = Some(n);
            }
        }
    });
    picked
}

fn card_buttons(ui: &mut egui::Ui, can_save: bool, seen: &mut Vec<(String, egui::Rect, bool)>) -> (bool, bool) {
    let mut saved = false;
    let mut cancelled = false;
    ui.horizontal(|ui| {
        crate::window::widgets::dialog_help(ui, "card_name", None);
        let save = ui.add_enabled(can_save, egui::Button::new(egui::RichText::new("Save").font(theme::font(size::LABEL))).min_size(vec2(84.0, 26.0)));
        seen.push(("name_card.save".to_owned(), save.rect, can_save));
        saved = save.clicked();
        let cancel = ui.add(egui::Button::new(egui::RichText::new("Cancel").font(theme::font(size::LABEL))).min_size(vec2(84.0, 26.0)));
        seen.push(("name_card.cancel".to_owned(), cancel.rect, true));
        cancelled = cancel.clicked();
    });
    (saved, cancelled)
}

fn enter_saves(ui: &egui::Ui, edit: &egui::Response, can_save: bool) -> bool {
    edit.lost_focus() && ui.input(|i| i.key_pressed(Key::Enter)) && can_save
}

fn card_escape(ctx: &Context) -> bool {
    ctx.input_mut(|i| i.consume_key(Modifiers::NONE, Key::Escape))
}

fn choose_picked_kind(card: &mut NameCard, picked: Option<usize>) {
    if let Some(n) = picked {
        card.choose_kind(n);
    }
}

/// The path in the engine's memory for a file called `name`: `/web/N/name`, N a number no other place has, so that two files called alike never meet, and **the name never holds a separator or a
/// control character** (they become `_`) and is never empty, so the path is one name in one folder and nothing in it leads anywhere else. A name longer than [`NAME_BYTES`] is cut in its stem and
/// keeps its extension.
pub fn place(name: &str) -> PathBuf {
    let n = PLACES.with(|c| {
        let n = c.get().wrapping_add(1);
        c.set(n);
        n
    });
    PathBuf::from(format!("/web/{n}/{}", safe_name(name)))
}

/// `name` as one file name: separators and control characters made `_`, ends trimmed, `file` for what is left empty or only dots, and cut to [`NAME_BYTES`] in its stem.
pub(crate) fn safe_name(name: &str) -> String {
    let cleaned: String = name.chars().map(|c| if c == '/' || c == '\\' || c.is_control() { '_' } else { c }).collect();
    let cleaned = cleaned.trim();
    if cleaned.chars().all(|c| c == '.') {
        return "file".to_owned();
    }
    if cleaned.len() <= NAME_BYTES {
        return cleaned.to_owned();
    }
    // The extension is what follows the last dot, when it is short: it is kept, and the stem is cut to what room is left.
    let (stem, extension) = match cleaned.rfind('.') {
        Some(dot) if cleaned.len() - dot <= 24 => cleaned.split_at(dot),
        _ => (cleaned, ""),
    };
    let room = NAME_BYTES - extension.len();
    let mut end = room.min(stem.len());
    while !stem.is_char_boundary(end) {
        end -= 1;
    }
    format!("{}{extension}", &stem[..end])
}

#[cfg(test)]
#[path = "../../../../unit-tests/crates/ui-egui/src/host/file_host/tests.rs"]
mod tests;
