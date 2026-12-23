//! A file chooser of the window: it answers later, and what it answers is for the drawing it was asked for and for no other.
//!
//! The desktop's chooser runs on a thread of its own and the browser's page answers when the person has chosen, so the drawing in the window when the answer comes can be
//! another than the one it was asked for (File, New; a drawing a program opens). A [`Chooser`] keeps the generation of the drawing it was asked for (`ui.generation`) and
//! [`Chooser::take`] gives no file when the drawing is another: the window then says that nothing was saved, exported or put in. A choice that is not about the drawing (a
//! drawing to open, a dictionary, the file of a stencil) is taken whatever drawing is in the window ([`Chooser::of_any_drawing`]).
//!
//! A dialog of the window that is closed while its chooser is up leaves it to the window (`Drop`): the desktop's dialog is still on the screen, so it still counts as the
//! one file dialog that is open (`file_dialog.rs`), and its answer is still taken.

use std::path::PathBuf;
use std::sync::mpsc::{Receiver, TryRecvError, channel};
use std::sync::{Arc, Mutex, MutexGuard, PoisonError, Weak};
use std::time::Duration;

use diacraft_engine::guard;
use diacraft_i18n::tl;
use egui::Context;

use crate::app::DiacraftApp;
use crate::files::file_dialog::FileDialog;
use crate::host::file_host::{FileHost, Purpose, Want};

/// How long the window waits before it looks again for the answer of a chooser.
pub(crate) const POLL: Duration = Duration::from_millis(250);

/// What a window keeps of its choosers.
#[derive(Default)]
pub(crate) struct Kept {
    /// The generation of the drawing in the window.
    drawing: u64,
    /// The choosers that are up: the mark of each lives until its answer is taken.
    up: Vec<Weak<FileDialog>>,
    /// The choosers whose dialog of the window was closed before they answered.
    left: Vec<Chooser>,
    /// A file was chosen for a drawing that is gone, or a card about one was closed, and the person has not been told.
    missed: bool,
}

/// What a chooser answered.
pub(crate) enum Answer {
    /// A file, for the drawing that was asked about.
    Chosen(PathBuf),
    /// There is nothing to do: the person cancelled, or the file is for a drawing that is gone.
    Nothing,
    /// The chooser closed without an answer: it failed.
    Failed,
}

/// A chooser that is up.
pub(crate) struct Chooser {
    window: Weak<Mutex<Kept>>,
    /// The generation of the drawing it was asked for, or none when the choice is not about a drawing.
    drawing: Option<u64>,
    /// Counts the chooser among the file dialogs that are open, until its answer is taken.
    mark: Option<Arc<FileDialog>>,
    /// Where the answer comes; gone once it is taken.
    answer: Option<Receiver<Option<PathBuf>>>,
    /// The page that holds the file that is chosen, in the browser.
    host: Option<Arc<dyn FileHost>>,
}

/// The choosers of a window.
pub(crate) type Choosers = Arc<Mutex<Kept>>;

impl Chooser {
    /// The page that holds the file that is chosen, in the browser.
    pub(crate) fn host(&self) -> Option<Arc<dyn FileHost>> {
        self.host.clone()
    }

    /// A choice that is not about the drawing: it is taken whatever drawing is in the window.
    pub(crate) fn of_any_drawing(mut self) -> Chooser {
        self.drawing = None;
        self
    }

    /// The chooser of the name a save writes: a stencil's file is not of the drawing.
    pub(crate) fn of_purpose(self, purpose: Purpose) -> Chooser {
        match purpose {
            Purpose::SaveStencil => self.of_any_drawing(),
            Purpose::Save | Purpose::Export | Purpose::PrintPdf => self,
        }
    }

    /// The answer, when it has come: none while the chooser is up. A file chosen for a drawing that is gone is let go, and the answer is [`Answer::Nothing`].
    pub(crate) fn take(&mut self) -> Option<Answer> {
        let answer = self.answer.as_ref()?;
        let chosen = match answer.try_recv() {
            Err(TryRecvError::Empty) => return None,
            answered => answered,
        };
        self.answer = None;
        self.mark = None;
        let Ok(chosen) = chosen else { return Some(Answer::Failed) };
        let Some(path) = chosen else { return Some(Answer::Nothing) };
        if let Some(window) = self.window.upgrade() {
            let mut kept = kept(&window);
            if self.drawing.is_some_and(|asked| asked != kept.drawing) {
                kept.missed = true;
                if let Some(host) = &self.host {
                    host.release(&path);
                }
                return Some(Answer::Nothing);
            }
        }
        Some(Answer::Chosen(path))
    }
}

impl DiacraftApp {
    /// A chooser of `dialog` for the drawing in the window, answered through `answer`.
    pub(crate) fn chooser(&mut self, dialog: FileDialog, answer: Receiver<Option<PathBuf>>) -> Chooser {
        let mark = Arc::new(dialog);
        {
            let mut kept = kept(&self.ui.choosers);
            kept.up.retain(|other| other.strong_count() > 0);
            kept.up.push(Arc::downgrade(&mark));
        }
        Chooser {
            window: Arc::downgrade(&self.ui.choosers),
            drawing: Some(self.ui.generation),
            mark: Some(mark),
            answer: Some(answer),
            host: self.hosting.host.clone(),
        }
    }

    /// Starts the desktop's chooser `pick` on a thread of its own named `thread`, and wakes the window when it answers. A chooser that panics answers nothing, so that the
    /// window says it closed: an answer of no file would look like Cancel. The `Err` says, for the person, that the chooser could not be started.
    pub(crate) fn start_chooser(
        &mut self,
        ctx: &Context,
        dialog: FileDialog,
        thread: &str,
        pick: impl FnOnce() -> Option<PathBuf> + Send + 'static,
    ) -> Result<Chooser, String> {
        let (tx, rx) = channel();
        let wake = ctx.clone();
        std::thread::Builder::new()
            .name(thread.to_owned())
            .spawn(move || {
                if let Ok(chosen) = guard::catch_panic(pick) {
                    // The window may be gone meanwhile: there is nobody to answer.
                    let _ = tx.send(chosen);
                }
                wake.request_repaint();
            })
            .map_err(|e| format!("The file dialog could not be started: {e}"))?;
        Ok(self.chooser(dialog, rx))
    }

    /// The same, for the page of the browser: asks it for a file for `want`. None when the window has no page.
    pub(crate) fn host_chooser(&mut self, ctx: &Context, dialog: FileDialog, want: Want) -> Option<Chooser> {
        let answer = self.host_choose(ctx, want)?;
        Some(self.chooser(dialog, answer))
    }

    /// The file dialog of a chooser that is up, whatever asked for it.
    pub(crate) fn chooser_up(&self) -> Option<FileDialog> {
        kept(&self.ui.choosers).up.iter().find_map(|mark| mark.upgrade().map(|dialog| *dialog))
    }

    /// Another drawing replaced the one in the window: an answer for the old one is not for this one.
    pub(crate) fn choosers_of_another_drawing(&mut self) {
        kept(&self.ui.choosers).drawing = self.ui.generation;
    }

    /// Says that a card or a question about the drawing that is gone was closed, so that the person is told nothing was done.
    pub(crate) fn tell_that_the_drawing_changed(&mut self) {
        kept(&self.ui.choosers).missed = true;
    }

    /// Takes the answers of the choosers that no dialog of the window waits for, tells the person of a choice made for a drawing that is gone, and writes to the log which
    /// file dialog opened or closed. Runs before every frame, after every dialog has taken its answer.
    pub(crate) fn advance_file_dialogs(&mut self) {
        let left = std::mem::take(&mut kept(&self.ui.choosers).left);
        for mut chooser in left {
            match chooser.take() {
                None => kept(&self.ui.choosers).left.push(chooser),
                // The dialog of the window that asked for it is gone: the file is let go.
                Some(Answer::Chosen(path)) => self.release_file(&path),
                Some(Answer::Nothing | Answer::Failed) => {}
            }
        }
        if std::mem::take(&mut kept(&self.ui.choosers).missed) {
            self.set_notice(tl!("The drawing changed, so nothing was saved, exported or put in."));
        }
        self.log_file_dialog();
    }
}

impl Drop for Chooser {
    fn drop(&mut self) {
        let Some(answer) = self.answer.take() else { return };
        match self.window.upgrade() {
            Some(window) => kept(&window).left.push(Chooser {
                window: self.window.clone(),
                drawing: self.drawing,
                mark: self.mark.take(),
                answer: Some(answer),
                host: self.host.take(),
            }),
            // The window is gone with it: a file that the page holds for it is let go.
            None => {
                if let (Some(host), Ok(Some(path))) = (&self.host, answer.try_recv()) {
                    host.release(&path);
                }
            }
        }
    }
}

/// Takes the answer of the chooser in `pick`, when it has come, and empties the box. While the chooser is up the window looks again a little later.
pub(crate) fn answered(pick: &mut Option<Chooser>, ctx: &Context) -> Option<Answer> {
    let chooser = pick.as_mut()?;
    let Some(answer) = chooser.take() else {
        ctx.request_repaint_after(POLL);
        return None;
    };
    *pick = None;
    Some(answer)
}

/// The choosers, whatever thread failed while it held them.
fn kept(choosers: &Mutex<Kept>) -> MutexGuard<'_, Kept> {
    choosers.lock().unwrap_or_else(PoisonError::into_inner)
}
