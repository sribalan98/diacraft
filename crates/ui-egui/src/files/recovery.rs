//! Desktop AutoRecover. Timers use the testable window clock; package work is a worker job.

mod cleaning;
mod running;
mod store;

use std::path::{Path, PathBuf};
use std::sync::{Arc, Mutex, Weak, mpsc};
use std::time::Duration;

use diacraft_engine::doc::Document;
use diacraft_engine::file_access::{Access, ScopeHandle, allow_entry};
use diacraft_engine::prefs::recent::{TimeZone, Timestamp, when_text};
use egui::{Context, Id, RichText};

use crate::app::DiacraftApp;
use crate::host::prefs_host::{DEFAULT_RECOVERY_MINUTES, MOST_RECOVERY_MINUTES};
use crate::window::theme::{self, Tokens, size};
use cleaning::Cleaning;
use running::Running;
use store::{Deadline, Record, Slot, Snapshot};

/// How long a window that closes waits for the store's lock to take its copy away (the store's lock is held by a window that writes a copy, at most one at a time and
/// for as long as it takes to stage a drawing of at most 64 MB). A person does not notice the close taking this long, and a copy that is still locked after it is left
/// marked retired, which the next start removes without offering it.
const EXIT_WAIT: Duration = Duration::from_secs(2);

/// How long after a scan that failed the next one starts, on the window's clock. The copies are still on disk, and what stopped the scan (another window that holds the
/// store for a long time, a folder that is not there yet) may be over.
const SCAN_RETRY: Duration = Duration::from_secs(30);

/// How many times the scan of the store is tried in all: the failure of the last is said, and the next start lists the copies.
const SCAN_TRIES: u8 = 3;

enum Finished {
    /// A job that found nothing to work on: its copy's folder was not handed to it.
    Nothing,
    Scan(Result<Vec<Record>, String>),
    Write {
        slot: Slot,
        version: Weak<Document>,
        result: Result<(), String>,
    },
    /// The drawing of a copy, read and locked: boxed, as it holds a whole model. `gone`: the read failed because the copy was no longer there.
    Read {
        record: Record,
        result: Box<Result<(std::fs::File, diacraft_engine::recovery::Recovered), String>>,
        gone: bool,
    },
    Discard {
        path: PathBuf,
        result: Result<(), String>,
    },
}

#[derive(Default)]
pub(crate) struct Recovery {
    root: Option<PathBuf>,
    slot: Option<Slot>,
    slot_path: Option<PathBuf>,
    worker: Option<mpsc::Receiver<Finished>>,
    deadline: Option<Duration>,
    interval: u16,
    /// The minutes between copies of a window with no settings, set by `window.recoveryInterval` for its run.
    minutes: Option<u16>,
    saved_version: Weak<Document>,
    records: Vec<Record>,
    scan: bool,
    /// When a scan that failed starts again, on the window's clock.
    scan_retry: Option<Duration>,
    /// How many scans have failed since one answered.
    scan_failures: u8,
    offers_open: bool,
    opened_record: Option<(Record, std::fs::File)>,
    error: Option<String>,
    /// How long a closing window waits for the store: `None` is [`EXIT_WAIT`], and a test sets a number of its own.
    exit_wait: Option<Duration>,
    /// How a job is started: `None` is [`start_thread`].
    starter: Option<Starter>,
    cleaning: Cleaning,
}

/// Where a retired copy is taken away.
#[derive(Clone, Copy)]
enum Removal {
    /// On a thread of its own: the window goes on, and the marker already keeps the copy from being offered if the thread is cut short.
    Later,
    /// Before the call returns, waiting for the store's lock until this time at most.
    Before(Deadline),
}

/// How a job is put on a thread of its own: [`start_thread`], or what a test puts in its place.
type Starter = fn(Box<dyn FnOnce() + Send>) -> std::io::Result<()>;

impl Recovery {
    fn purge(&self, slot: Slot, how: Removal) {
        match how {
            Removal::Later => self.cleaning.spawn(move || slot.purge()),
            Removal::Before(until) => left_marked(slot.purge_within(until.left())),
        }
    }

    fn discard(&self, root: PathBuf, record: Record, how: Removal) {
        match how {
            Removal::Later => self.cleaning.spawn(move || store::discard(&root, &record)),
            Removal::Before(until) => left_marked(store::discard_within(&root, &record, until.left())),
        }
    }
}

impl DiacraftApp {
    /// Enable desktop recovery under a private application state directory.
    pub fn with_recovery(mut self, root: PathBuf) -> Self {
        self.recovery.root = Some(root);
        self.recovery.scan = true;
        self
    }

    /// The minutes between recovery copies (File, Options, Save): 0 writes none. A window with no settings keeps the number for its run.
    pub(crate) fn recovery_interval(&self) -> u16 {
        let minutes = match self.prefs() {
            Some(profile) => profile.get().interface.recovery_minutes,
            None => self.recovery.minutes.unwrap_or(DEFAULT_RECOVERY_MINUTES),
        };
        minutes.min(MOST_RECOVERY_MINUTES)
    }

    /// Sets the minutes between recovery copies, 0 for none: kept with the person's settings, shortly after and when the window closes.
    pub(crate) fn set_recovery_interval(&mut self, minutes: u16) {
        let minutes = minutes.min(MOST_RECOVERY_MINUTES);
        match self.prefs_mut() {
            Some(profile) => {
                profile.update(|prefs| prefs.interface.recovery_minutes = minutes);
            }
            None => self.recovery.minutes = Some(minutes),
        }
    }

    pub(crate) fn recovery_available(&self) -> bool {
        !self.recovery.records.is_empty()
    }

    /// Whether `window.recover` can run: only with copies to list, as the File view's Recover entry is greyed without them.
    pub(crate) fn recover_verdict(&self) -> std::result::Result<(), String> {
        if self.recovery_available() { Ok(()) } else { Err("no recovery copies are listed".to_owned()) }
    }

    pub(crate) fn show_recovery(&mut self) {
        self.recovery.offers_open = self.recovery_available();
    }

    pub(crate) fn recovery_modal_open(&self) -> bool {
        self.recovery.offers_open
    }

    /// The window's recovery as the window state says it: the minutes between copies (0: off), how many copies the list holds and whether its card is open.
    pub(crate) fn recovery_state(&self) -> serde_json::Value {
        serde_json::json!({"interval": self.recovery_interval(), "copies": self.recovery.records.len(), "card": self.recovery.offers_open})
    }

    /// A saved or intentionally replaced drawing is no longer a recovery candidate. Its copy is marked retired at once and taken away on a thread of its own,
    /// so that the window goes on at once.
    pub(crate) fn retire_recovery(&mut self) {
        self.retire_recovery_by(Removal::Later);
    }

    /// The window is closing: its copy is taken away before this returns, as the process may end as soon as the window does and a thread would end
    /// with it. The marker is written first, as for any retirement. Every step waits for the store's lock until the same time, `EXIT_WAIT` from now, and a copy
    /// that is still locked then stays marked retired: the next start takes it away and offers nothing.
    ///
    /// **A drawing with unsaved changes keeps its copy when no question was answered** (a program's `app.quit`, or any way the window ends that asked nothing): nobody said to
    /// throw it away, and the next start offers it. An answer to the question is `may_close` ([`DiacraftApp::watch_close`]).
    pub(crate) fn retire_recovery_at_exit(&mut self) {
        let until = Deadline::after(self.recovery.exit_wait.unwrap_or(EXIT_WAIT));
        if self.saving.may_close || !self.session.drawing_is_dirty() {
            // A copy that is being written has its slot with the worker. The marker keeps the write from publishing, and the slot comes back when the write ends.
            let writing = self.recovery.slot_path.is_some() && self.recovery.slot.is_none();
            self.retire_recovery_by(Removal::Before(until));
            if writing {
                self.take_back_slot(until);
            }
        }
        // The removals a save or a new drawing began on threads of their own are waited for too: they would end with the process.
        if !self.recovery.cleaning.wait(until) {
            log::warn!("recovery cleanup still ran when the window closed: the next start finishes it");
        }
    }

    fn retire_recovery_by(&mut self, how: Removal) {
        self.retire_checkpoint(how);
        if let Some((record, lock)) = self.recovery.opened_record.take()
            && let Some(path) = record.drawing.parent()
        {
            match Slot::retire(path) {
                Ok(()) => {
                    self.recovery.records.retain(|item| item.drawing != record.drawing);
                    drop(lock);
                    if let Some(root) = self.recovery.root.clone() {
                        self.recovery.discard(root, record, how);
                    }
                }
                Err(why) => {
                    self.recovery.opened_record = Some((record, lock));
                    self.set_notice(&format!("Could not retire the opened recovery: {why}"));
                }
            }
        }
    }

    fn retire_checkpoint(&mut self, how: Removal) {
        if let Some(path) = self.recovery.slot_path.take()
            && let Err(why) = Slot::retire(&path)
        {
            self.recovery.slot_path = Some(path);
            self.set_notice(&format!("Could not retire the recovery copy: {why}"));
            return;
        }
        if let Some(slot) = self.recovery.slot.take() {
            self.recovery.purge(slot, how);
        }
        self.recovery.deadline = None;
        self.recovery.saved_version = Weak::new();
    }

    /// The slot of a copy that was being written, which the worker gives back when the write ends: waited for until `until`, and taken away.
    fn take_back_slot(&mut self, until: Deadline) {
        let Some(worker) = self.recovery.worker.take() else { return };
        if let Ok(Finished::Write { slot, .. }) = worker.recv_timeout(until.left()) {
            self.recovery.purge(slot, Removal::Before(until));
        }
    }

    /// Starts `work` on a thread of its own: whether it started. A job that did not start is dropped with what it held.
    fn recovery_work(&mut self, ctx: &Context, work: impl FnOnce() -> Finished + Send + 'static) -> bool {
        let (send, receive) = mpsc::channel();
        let wake = ctx.clone();
        let job = Box::new(move || {
            let result = work();
            // The window may have closed while its snapshot was being written.
            let _ = send.send(result);
            wake.request_repaint();
        });
        match self.recovery.starter.unwrap_or(start_thread)(job) {
            Ok(()) => {
                self.recovery.worker = Some(receive);
                true
            }
            Err(_) => {
                self.set_notice("The recovery worker could not start.");
                false
            }
        }
    }

    pub(crate) fn advance_recovery(&mut self, ctx: &Context) {
        let Some(root) = self.recovery.root.clone() else { return };
        if let Some(worker) = &self.recovery.worker {
            match worker.try_recv() {
                Ok(loaded) => {
                    self.recovery.worker = None;
                    self.recovery_finished(loaded);
                }
                Err(mpsc::TryRecvError::Disconnected) => {
                    self.recovery.worker = None;
                    self.set_notice("The recovery worker stopped before it could finish.");
                }
                Err(mpsc::TryRecvError::Empty) => {}
            }
        }
        self.rescan_when_due(ctx);
        if self.recovery.scan {
            self.recovery.scan = false;
            self.recovery_work(ctx, move || Finished::Scan(store::list(&root).map_err(|why| why.to_string())));
            return;
        }
        let interval = self.recovery_interval();
        // The drawing's own changes decide, whichever document is active: a master window with no changes holds none of the drawing's.
        if !self.session().drawing_is_dirty() {
            self.retire_recovery();
            return;
        }
        if interval == 0 {
            self.retire_checkpoint(Removal::Later);
            return;
        }
        let now = self.clock.now();
        let wait = Duration::from_secs(u64::from(interval) * 60);
        if self.recovery.interval != interval {
            self.recovery.deadline = None;
            self.recovery.interval = interval;
        }
        let deadline = *self.recovery.deadline.get_or_insert(now.saturating_add(wait));
        if let Some(left) = deadline.checked_sub(now).filter(|left| !left.is_zero()) {
            ctx.request_repaint_after(left);
            return;
        }
        if self.recovery.worker.is_some() {
            return;
        }
        self.recovery.deadline = Some(now.saturating_add(wait));
        // The next attempt is asked for before this one can fail: a failure that comes before the worker starts gives no answer to wake the window.
        ctx.request_repaint_after(wait);
        self.write_checkpoint(ctx, root, now);
    }

    /// Starts the scan that follows a failed one when its time has come, and asks for the frame that finds it so when it has not.
    fn rescan_when_due(&mut self, ctx: &Context) {
        let Some(at) = self.recovery.scan_retry else { return };
        match at.checked_sub(self.clock.now()).filter(|left| !left.is_zero()) {
            Some(left) => ctx.request_repaint_after(left),
            None if self.recovery.worker.is_none() => {
                self.recovery.scan_retry = None;
                self.recovery.scan = true;
            }
            None => {}
        }
    }

    /// A scan failed: it is tried again [`SCAN_RETRY`] later, up to [`SCAN_TRIES`] scans in all, and the failure of the last is said.
    fn scan_failed(&mut self, error: &str) {
        self.recovery.scan_failures = self.recovery.scan_failures.saturating_add(1);
        if self.recovery.scan_failures < SCAN_TRIES {
            self.recovery.scan_retry = Some(self.clock.now().saturating_add(SCAN_RETRY));
        } else {
            self.set_notice(&format!("Recovery copies could not be listed: {error}"));
        }
    }

    /// Writes a copy of the drawing on a worker when it changed since the last one: the interval is over and no worker is busy.
    fn write_checkpoint(&mut self, ctx: &Context, root: PathBuf, now: Duration) {
        let version = self.session().drawing_version();
        if version.ptr_eq(&self.recovery.saved_version) {
            return;
        }
        let Some(capture) = self.session().recovery_capture() else { return };
        let snapshot = Snapshot {
            title: diacraft_engine::shown(&self.drawing_name(), 128),
            original: self.session().drawing_path().and_then(Path::to_str).map(|name| diacraft_engine::shown(name, 2048)),
            saved: self
                .session()
                .now()
                .and_then(|seconds| jiff::Timestamp::from_second(seconds).ok())
                .unwrap_or_else(jiff::Timestamp::now)
                .to_string(),
        };
        // Creating only an empty slot is cheap. Hold the slot while sending file bytes to the worker.
        let slot = match self.recovery.slot.take().map(Ok).unwrap_or_else(|| Slot::create(&root)) {
            Ok(slot) => slot,
            Err(error) if error.kind() == std::io::ErrorKind::WouldBlock => {
                let retry = Duration::from_secs(2);
                self.recovery.deadline = Some(now.saturating_add(retry));
                ctx.request_repaint_after(retry);
                return;
            }
            Err(error) => {
                self.set_notice(&format!("Could not create a recovery slot: {error}"));
                return;
            }
        };
        self.recovery.slot_path = Some(slot.path().to_path_buf());
        // The slot goes to the job through a place that the window keeps a hold of: a job that does not start is dropped, and the slot with it, which would leave the copy in
        // its folder with no window to retire it, and the next copy in a folder of its own.
        let handed = Arc::new(Mutex::new(Some(slot)));
        let job_slot = Arc::clone(&handed);
        let started = self.recovery_work(ctx, move || {
            let Some(mut slot) = take_slot(&job_slot) else { return Finished::Nothing };
            let result = diacraft_engine::guard::catch_panic(|| {
                slot.write(&snapshot, |path| capture.write(path).map_err(std::io::Error::other)).map_err(|why| why.to_string())
            })
            .unwrap_or_else(Err);
            Finished::Write { slot, version, result }
        });
        if !started {
            self.recovery.slot = take_slot(&handed);
        }
    }

    fn recovery_finished(&mut self, finished: Finished) {
        match finished {
            Finished::Nothing => {}
            Finished::Scan(Ok(records)) => {
                self.recovery.scan_failures = 0;
                self.recovery.offers_open = !records.is_empty();
                self.recovery.records = records;
            }
            Finished::Scan(Err(error)) => self.scan_failed(&error),
            Finished::Write { slot, version, result } => {
                if self.recovery.slot_path.as_deref() != Some(slot.path()) {
                    self.recovery.purge(slot, Removal::Later);
                    return;
                }
                self.recovery.slot = Some(slot);
                match result {
                    Ok(()) => self.recovery.saved_version = version,
                    Err(error) => self.set_notice(&format!("Recovery copy could not be written: {error}")),
                }
            }
            Finished::Read { record, result, gone } => match *result {
                Ok((lock, recovered)) if !self.session().drawing_is_dirty() => {
                    let name = record.info.as_ref().map_or("Drawing", |info| info.title.as_str());
                    match self.session.accept_recovery(recovered) {
                        Ok(()) => {
                            self.began_opened_drawing(&serde_json::json!({}), None);
                            self.recent_menu.named_recovered(name);
                            // The copy is the drawing on view now: listed, it would offer an Open and a Discard that its own lease refuses.
                            self.recovery.records.retain(|item| item.drawing != record.drawing);
                            self.recovery.opened_record = Some((record, lock));
                            self.recovery.offers_open = false;
                            self.set_notice("Recovered drawing. Use Save As to give it a file.");
                        }
                        Err(error) => self.recovery.error = Some(error.to_string()),
                    }
                }
                Ok(_) => self.recovery.error = Some("Save or close the drawing on view before opening a recovery copy.".to_owned()),
                Err(error) => {
                    // A copy that another window took away while its row was shown: the row goes, and the card with it when it was the last.
                    if gone {
                        self.drop_row(&record.drawing);
                        if !self.recovery.offers_open {
                            self.set_notice(&error);
                        }
                    }
                    self.recovery.error = Some(error);
                }
            },
            Finished::Discard { path, result } => match result {
                Ok(()) => self.drop_row(&path),
                Err(error) => self.recovery.error = Some(error),
            },
        }
    }

    /// Takes the row of the copy `drawing` off the list. The card closes when nothing is left to show; it is never opened from here, as Later may have closed it while the copy went.
    fn drop_row(&mut self, drawing: &Path) {
        self.recovery.records.retain(|record| record.drawing != drawing);
        if self.recovery.records.is_empty() {
            self.recovery.offers_open = false;
        }
    }

    pub(crate) fn recovery_dialog(&mut self, ctx: &Context, t: Tokens) {
        if !self.recovery.offers_open {
            return;
        }
        let Some(root) = self.recovery.root.clone() else { return };
        let busy = self.recovery.worker.is_some();
        let dirty = self.session().drawing_is_dirty();
        let (now, zone) = (self.recent().now(), self.time_zone());
        let width = (ctx.content_rect().width() - 60.0).clamp(280.0, 480.0);
        let mut selected = None;
        let mut later = false;
        let mut seen: Vec<(String, egui::Rect, bool)> = Vec::new();
        let modal = egui::Modal::new(Id::unique("recovery_dialog")).backdrop_color(t.scrim).frame(Self::card_frame(&t)).show(ctx, |ui| {
            ui.set_width(width);
            ui.label(RichText::new("Recover drawings").font(theme::font(size::TAB + 1.0)).color(t.text));
            ui.add_space(6.0);
            if dirty {
                ui.add(egui::Label::new(words("Save the drawing on view before opening another recovery copy.", &t)).wrap());
            }
            egui::ScrollArea::vertical().max_height(380.0).show(ui, |ui| {
                selected = copy_rows(ui, &t, &self.recovery.records, (!busy && !dirty, !busy), (now, &zone), &mut seen);
            });
            if let Some(error) = &self.recovery.error {
                ui.add(egui::Label::new(RichText::new(error).font(theme::font(size::LABEL)).color(t.notice_text)).wrap());
            }
            ui.add_space(6.0);
            ui.horizontal(|ui| {
                crate::window::widgets::dialog_help(ui, "recovery", None);
                let button = ui.add(egui::Button::new(words("Later", &t)).min_size(egui::vec2(84.0, 26.0)));
                seen.push(("recovery.later".to_owned(), button.rect, true));
                later = button.clicked();
            });
        });
        crate::dialogs::ask::keep_centred(ctx, modal.response.rect);
        for (name, rect, enabled) in seen {
            self.note(name, rect, enabled);
        }
        if later || modal.should_close() {
            self.recovery.offers_open = false;
            return;
        }
        if let Some((index, discard)) = selected
            && let Some(record) = self.recovery.records.get(index).cloned()
        {
            self.recovery.error = None;
            // The thread works under the automation roots of the press: a program's reaches only the copies inside them.
            let scope = ScopeHandle::capture();
            self.recovery_work(ctx, move || scope.run(|| if discard { discard_copy(&root, record) } else { open_copy(&root, record) }));
        }
    }
}

/// Runs `job` on a thread of its own.
fn start_thread(job: Box<dyn FnOnce() + Send>) -> std::io::Result<()> {
    std::thread::Builder::new().name("diacraft-recovery".to_owned()).spawn(job).map(drop)
}

/// Takes the slot out of the place it was handed in.
fn take_slot(place: &Mutex<Option<Slot>>) -> Option<Slot> {
    place.lock().unwrap_or_else(std::sync::PoisonError::into_inner).take()
}

/// What a press of Discard does, on the worker: a copy that is gone already is discarded.
fn discard_copy(root: &Path, record: Record) -> Finished {
    let allowed = allow_entry(&record.drawing, Access::Write).map_err(|refusal| refusal.to_string());
    let result = allowed.and_then(|_| store::discard(root, &record).map_err(|why| why.to_string()));
    Finished::Discard { path: record.drawing, result }
}

/// What a press of Open does, on the worker: takes the copy's lease and reads it, and says when the copy was no longer there.
fn open_copy(root: &Path, record: Record) -> Finished {
    let result = diacraft_engine::guard::catch_panic(|| {
        let lock = store::lease(root, &record).map_err(|why| why.to_string())?;
        let drawing = diacraft_engine::recovery::read(&record.drawing)?;
        Ok((lock, drawing))
    })
    .unwrap_or_else(Err);
    let gone = result.is_err() && store::is_gone(&record);
    Finished::Read { record, result: Box::new(result), gone }
}

/// Words of the card in its font and the theme's colour of text.
fn words(text: &str, t: &Tokens) -> RichText {
    RichText::new(text).font(theme::font(size::LABEL)).color(t.text)
}

/// The card's row of each copy: its name, the file it came from and when it was written, then Open and Discard (`can`: whether each can be pressed).
/// → the copy pressed, and whether to discard it.
fn copy_rows(
    ui: &mut egui::Ui,
    t: &Tokens,
    records: &[Record],
    (can_open, can_discard): (bool, bool),
    (now, zone): (Timestamp, &TimeZone),
    seen: &mut Vec<(String, egui::Rect, bool)>,
) -> Option<(usize, bool)> {
    let mut selected = None;
    for (index, record) in records.iter().enumerate() {
        ui.push_id(index, |ui| {
            if let Some(info) = &record.info {
                ui.add(egui::Label::new(RichText::new(&info.title).font(theme::font_strong(size::LABEL)).color(t.text)).wrap());
                let line = format!("{} — {}", info.original.as_deref().unwrap_or("Never saved"), saved_words(&info.saved, now, zone));
                ui.add(egui::Label::new(RichText::new(line).font(theme::font(size::LABEL)).color(t.text_dim)).wrap());
            } else {
                ui.add(egui::Label::new(words("Recovery details unreadable", t)));
            }
            ui.horizontal(|ui| {
                let can_open = can_open && record.bytes <= diacraft_engine::recovery::MAX_BYTES;
                let open = ui.add_enabled(can_open, egui::Button::new(words("Open", t)));
                seen.push((format!("recovery.open.{index}"), open.rect, can_open));
                if open.clicked() {
                    selected = Some((index, false));
                }
                let discard = ui.add_enabled(can_discard, egui::Button::new(words("Discard", t)));
                seen.push((format!("recovery.discard.{index}"), discard.rect, can_discard));
                if discard.clicked() {
                    selected = Some((index, true));
                }
            });
        });
        ui.separator();
    }
    selected
}

/// When a copy was written, as the list of recent drawings tells a time (`when_text`): the time of day for today, Yesterday, or the date, in the
/// window's time zone. Details whose time cannot be read show it as written, cut short.
fn saved_words(saved: &str, now: Timestamp, zone: &TimeZone) -> String {
    match saved.parse::<Timestamp>() {
        Ok(at) => when_text(at, now, zone),
        Err(_) => diacraft_engine::shown(saved, 40),
    }
}

/// What a removal that could not finish says: the copy is marked retired, so the next start takes it away without offering it.
fn left_marked(result: std::io::Result<()>) {
    if let Err(why) = result {
        log::warn!("recovery cleanup deferred to the next start: {why}");
    }
}

#[cfg(test)]
#[path = "../../../../unit-tests/crates/ui-egui/src/files/recovery/tests.rs"]
mod tests;

#[cfg(any(test, feature = "test-support"))]
#[path = "../../../../unit-tests/crates/ui-egui/src/files/recovery/seams.rs"]
mod seams;
