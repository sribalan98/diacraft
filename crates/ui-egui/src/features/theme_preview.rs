//! The live preview of a theme or a variant ("pointing at a tile previews it on the page"),
//! and of the other menus and galleries (`ribbon/gallery_preview.rs`): the engine's command of the press on a copy.
//!
//! `docs/commands/themes.md` gives the rules. A preview is not an edit: the engine makes it as a copy of
//! the drawing (`Session::preview_theme`, `Session::preview_command`, under the budget of `theme/preview.rs`), so nothing in the session
//! changes, and when the pointer goes the page is as it was. The window's part is cheap (`Session::prepare_preview`); the copy is made on the
//! preview worker's thread (`canvas/preview_worker.rs`) and drawn on a render worker of its own, in place of the page's picture. Each tile
//! under the pointer asks while the ribbon is drawn ([`DiacraftApp::ask_theme_preview`]), the drawing area takes the ask, and a frame with
//! no ask ends the preview. Moving to another tile stops the picture being drawn (`canvas/render_worker.rs`), and the one before stays
//! for [`HOLD`] at most.

use std::sync::Arc;
use std::time::Duration;

use diacraft_engine::PreviewAsk;
use diacraft_engine::doc::Document;
use diacraft_engine::theme::PreviewRequest;
use egui::Context;
use serde_json::{Value, json};

use crate::app::DiacraftApp;
use crate::canvas::picture::{Pictures, Want};
use crate::canvas::preview_worker::{Made, PreviewHold, PreviewWorker};
use crate::ribbon::gallery_preview::Pointing;

/// How long the preview of the tile before stays on the page while the next is being made, by the window's clock: past it the page shows its own picture until the next preview comes.
const HOLD: Duration = Duration::from_millis(150);

/// What the page is asked to show.
#[derive(Clone, Debug, PartialEq)]
pub enum Asked {
    /// A theme, a variant or a colour set of the Design tab.
    Theme(PreviewRequest),
    /// The engine command and params of a row or tile under the pointer.
    Command { command: &'static str, params: Value },
}

/// The copy of the drawing a preview shows, and the version of it the pictures are keyed by.
struct Built {
    key: Key,
    doc: Arc<Document>,
    version: u64,
}

/// A preview being made on the worker: what it is of, the serial its answer carries, and when it was asked for by the window's clock.
struct Pending {
    key: Key,
    serial: u64,
    since: Duration,
}

/// What the window holds of a preview.
pub(crate) struct ThemePreview {
    /// What a tile under the pointer asked for in this frame: set while the ribbon is drawn and taken by the drawing area.
    asked: Option<Asked>,
    /// The row or tile of a menu the pointer is on, for the rows and tiles that wait before they preview.
    pub(crate) pointing: Pointing,
    built: Option<Built>,
    /// What was refused and why: not asked of the engine again, and not said again, while the same tile is under the pointer.
    refused: Option<(Key, String)>,
    /// The preview the worker is making. It stays when the pointer leaves, so that a pointer that comes back to the tile in time finds it made; its answer is dropped if it is not
    /// the tile under the pointer when it arrives.
    pending: Option<Pending>,
    /// Where the copies are made: started when the first is asked for.
    worker: Option<PreviewWorker>,
    /// Whether the copies are made on the calling thread, which a test that wants the preview in the frame that asked for it says.
    inline: bool,
    /// The gate a test puts before the worker's thread, to say when a copy is made.
    hold: Option<Arc<PreviewHold>>,
    /// The pictures of the copy, drawn on a worker of their own.
    pub(crate) pictures: Pictures,
    /// Counts the copies made: the version a picture is of (a picture of an older version never replaces a newer one).
    counter: u64,
    /// How many copies have been made and how many pictures of them were asked for, since the window began: for tests and `ui.inspect`.
    pub(crate) made: u64,
}

/// What a preview is of: the drawing's generation and revision, the page, and what was asked.
type Key = (u64, u64, u32, Asked);

impl ThemePreview {
    pub fn new() -> ThemePreview {
        ThemePreview {
            asked: None,
            pointing: Pointing::default(),
            built: None,
            refused: None,
            pending: None,
            worker: None,
            inline: false,
            hold: None,
            pictures: Pictures::new(),
            counter: 0,
            made: 0,
        }
    }

    /// Lets go of the copy and its pictures: nothing is previewed.
    fn end(&mut self) {
        if self.built.take().is_some() {
            self.pictures.reset();
        }
        self.refused = None;
    }

    /// What the page shows, if a preview is on.
    pub fn showing(&self) -> Option<&Asked> {
        self.built.as_ref().map(|b| &b.key.3)
    }

    /// Whether the page shows what a command would make: the selection's marks stand at the old places then.
    pub(crate) fn shows_command(&self) -> bool {
        matches!(self.showing(), Some(Asked::Command { .. }))
    }

    /// Whether a copy is being made on the worker's thread, whose answer the window has not taken.
    pub(crate) fn working(&self) -> bool {
        self.pending.is_some()
    }

    fn worker(&mut self, ctx: &Context) -> &mut PreviewWorker {
        let (inline, hold) = (self.inline, self.hold.clone());
        self.worker.get_or_insert_with(|| {
            if inline { PreviewWorker::inline() } else { PreviewWorker::spawn(ctx.clone(), hold).unwrap_or_else(PreviewWorker::inline) }
        })
    }

    /// The answer of the preview that was asked for, if it has arrived: what it is of, and the copy or the words. An answer of a job the worker was not last given is of no use and is dropped.
    fn arrived(&mut self) -> Option<(Key, Made)> {
        let answers = self.worker.as_mut().map(PreviewWorker::poll).unwrap_or_default();
        let mut found = None;
        for answer in answers {
            if self.pending.as_ref().is_some_and(|p| p.serial == answer.serial) {
                found = self.pending.take().map(|p| (p.key, answer.made));
            }
        }
        found
    }

    /// Whether the window holds the preview of `key`: made, refused, or on its way.
    fn holds(&self, key: &Key) -> bool {
        self.built.as_ref().is_some_and(|b| b.key == *key)
            || self.refused.as_ref().is_some_and(|(k, _)| k == key)
            || self.pending.as_ref().is_some_and(|p| p.key == *key)
    }
}

impl DiacraftApp {
    /// A tile under the pointer asks for its theme to be shown on the page, in this frame.
    pub(crate) fn ask_theme_preview(&mut self, request: PreviewRequest) {
        self.ui.theme_preview.asked = Some(Asked::Theme(request));
    }

    /// A row or tile under the pointer asks for what the engine command `command` with `params` would make, in this frame.
    pub(crate) fn ask_command_preview(&mut self, command: &'static str, params: Value) {
        self.ui.theme_preview.asked = Some(Asked::Command { command, params });
    }

    /// Takes in the preview that has come, asks for the one that is wanted, and draws what is to be shown. → whether a picture of a preview is on the screen, in place of the page's own: the caller
    /// paints that.
    pub(crate) fn update_theme_preview(&mut self, ctx: &Context, want: &Want) -> bool {
        let arrived = self.ui.theme_preview.arrived();
        let Some(request) = self.ui.theme_preview.asked.take() else {
            self.ui.theme_preview.end();
            return false;
        };
        let key: Key = (self.ui.generation, self.session.revision(), want.page, request);
        // An answer for a tile the pointer has left is dropped.
        if let Some((of, made)) = arrived.filter(|(of, _)| *of == key) {
            self.take_in(of, made);
        }
        if !self.ui.theme_preview.holds(&key) {
            self.ask_for(ctx, &key);
        }
        self.show(ctx, want, &key)
    }

    /// Asks for the preview of `key`: refused at once if the engine says so, and else sent to the worker. A worker that makes it on the calling thread has its answer at once.
    fn ask_for(&mut self, ctx: &Context, key: &Key) {
        let ask = match &key.3 {
            Asked::Theme(request) => PreviewAsk::Theme(request),
            Asked::Command { command, params } => PreviewAsk::Command { id: command, params },
        };
        match self.session.prepare_preview(key.2, ask) {
            Ok(work) => {
                let since = self.clock.now();
                let pv = &mut self.ui.theme_preview;
                let serial = pv.worker(ctx).submit(work);
                pv.pending = Some(Pending { key: key.clone(), serial, since });
                if let Some((of, made)) = pv.arrived().filter(|(of, _)| of == key) {
                    self.take_in(of, made);
                }
            }
            Err(words) => self.refuse(key.clone(), words),
        }
    }

    /// The copy that came, or why there is none.
    fn take_in(&mut self, key: Key, made: Made) {
        match made {
            Ok(document) => {
                let pv = &mut self.ui.theme_preview;
                pv.counter = pv.counter.saturating_add(1);
                pv.made = pv.made.saturating_add(1);
                pv.refused = None;
                pv.built = Some(Built { key, doc: Arc::new(document), version: pv.counter });
            }
            Err(words) => self.refuse(key, words),
        }
    }

    fn refuse(&mut self, key: Key, words: String) {
        self.ui.theme_preview.built = None;
        self.ui.theme_preview.refused = Some((key, words.clone()));
        // What a press would refuse says nothing: the words are empty.
        if !words.is_empty() {
            self.set_notice(&words);
        }
    }

    /// Draws the copy that is to be shown for `key`. The preview of the tile before is kept while the one for `key` is made, for [`HOLD`] and as long as it is of the same page of the same drawing.
    fn show(&mut self, ctx: &Context, want: &Want, key: &Key) -> bool {
        let now = self.clock.now();
        let pv = &mut self.ui.theme_preview;
        if pv.refused.as_ref().is_some_and(|(k, _)| k == key) {
            return false;
        }
        if let Some(old) = pv.built.as_ref().filter(|b| b.key != *key) {
            let waited = pv.pending.as_ref().map(|p| now.saturating_sub(p.since));
            match waited {
                Some(waited) if waited < HOLD && old.key.0 == key.0 && old.key.1 == key.1 && old.key.2 == key.2 => {
                    ctx.request_repaint_after(HOLD - waited)
                }
                _ => {
                    pv.built = None;
                    pv.pictures.reset();
                }
            }
        }
        let Some(built) = pv.built.as_ref() else { return false };
        let (doc, version) = (Arc::clone(&built.doc), built.version);
        let failure = pv.pictures.update_doc(ctx, &doc, version, want, now);
        if let Some(failure) = failure {
            // A preview that could not be drawn is no reason to stop the window: the page's own picture shows.
            self.set_notice(&format!("the preview could not be drawn: {failure}"));
        }
        self.ui.theme_preview.pictures.image(want.page).is_some()
    }

    /// What the window knows of the preview, for the window state: the tile shown, how many copies were made, what was refused, and whether one is on its way.
    pub(crate) fn theme_preview_state(&self) -> Value {
        let pv = &self.ui.theme_preview;
        json!({
            "showing": pv.showing().map(|asked| match asked {
                Asked::Theme(request) => format!("{request:?}"),
                Asked::Command { command, params } => format!("{command} {params}"),
            }),
            "made": pv.made,
            "pending": pv.working(),
            "refused": pv.refused.as_ref().map(|(_, words)| words),
            "pictureShown": pv.built.is_some() && self.ui.page.is_some_and(|p| pv.pictures.image(p).is_some()),
        })
    }
}

impl Default for ThemePreview {
    fn default() -> ThemePreview {
        ThemePreview::new()
    }
}

#[cfg(any(test, feature = "test-support"))]
#[path = "../../../../unit-tests/crates/ui-egui/src/features/theme_preview/seams.rs"]
mod seams;
